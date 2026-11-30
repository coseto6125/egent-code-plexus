//! `ecp dev pr-gate` — post the `ecp/cross-pr-conflict` commit status of
//! every open PR, computed from the impact caches the PRs carry.
//!
//! `ecp dev pr-analyze` writes one cache comment per PR: the base branch and
//! head SHA it analysed, the symbols the PR changed, and the symbols those
//! changes reach. The gate reads the caches of all open PRs. It needs no
//! checkout, no build and no index, so `.github/workflows/ecp-pr-gate.yml`
//! runs it in seconds after each analysis, merge, close or label change and
//! on a schedule. That workflow is the only place the gate runs: its
//! concurrency group lets one run at a time post, so a run that read older
//! caches never posts over a newer run.
//!
//! Conflict rule: two PRs into the same base conflict when one changes a
//! symbol that the other changes or reaches. Only the newer PR (higher
//! number) of a conflicting pair goes `pending`. Without the order, the two
//! PRs block each other and neither can merge.

use crate::commands::impact::BaselinePayload;
use clap::Args;
use ecp_core::EcpError;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::process::Command;
use std::time::Duration;

pub const STATUS_CONTEXT: &str = "ecp/cross-pr-conflict";

// V2 keys every symbol by file path and name; V1 held bare names, so a V1
// comment reads as a cache miss and the next write replaces it in place.
const CACHE_MARKER: &str = "<!-- ecp-impact-cache:V2 -->";
const CACHE_MARKER_TRUNCATED: &str = "<!-- ecp-impact-cache:V2:truncated -->";
const CACHE_MARKER_PREFIX: &str = "<!-- ecp-impact-cache:V2";
const CACHE_MARKER_ANY_VERSION: &str = "<!-- ecp-impact-cache:";
// The repo is public: anyone can post a comment that starts with the marker.
// Only comments the workflow's GITHUB_TOKEN wrote count as caches.
const CACHE_AUTHOR: &str = "github-actions[bot]";
// Leaves ~700 chars for the <details> wrapper under GitHub's 65_535-byte
// comment limit.
const CACHE_JSON_CAP: usize = 64_800;

const ANALYSIS_WORKFLOW: &str = "ecp-pr-analyze.yml";
/// A commit whose analysis fails this many times stays unanalysed until the
/// PR is pushed again: a build failure repeats on every re-run.
const MAX_ANALYSIS_ATTEMPTS: u32 = 3;

/// How many times a `gh` call runs before its failure counts. A single
/// transient network failure (PR #725: `dial tcp ... i/o timeout`) must not
/// decide a required status.
const GH_ATTEMPTS: u32 = 3;
/// The wait before the first retry; it doubles before each later retry.
const GH_RETRY_DELAY: Duration = Duration::from_secs(2);

/// A symbol identity that two PRs' graphs agree on: file path plus name.
/// A bare name is not one: `new` and `parse` each name over a hundred nodes
/// in this repo, so a bare-name match blocks PRs that touch unrelated symbols.
#[derive(Serialize, Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SymbolKey {
    pub file: String,
    pub name: String,
}

impl SymbolKey {
    fn new(file: &str, name: &str) -> Self {
        Self {
            file: file.to_string(),
            name: name.to_string(),
        }
    }

    /// Anonymous nodes are named `<anonymous:line:col>`, so an edit that
    /// shifts lines renames every later one, and two PRs that edit one file
    /// share such names by coincidence. Their real overlap is undetectable
    /// by name, so they stay out of the cache and leave its size cap to
    /// named symbols.
    fn is_comparable(&self) -> bool {
        !self.name.starts_with("<anonymous:")
    }
}

impl BaselinePayload {
    /// Keys of the symbols this diff changed: the changed symbols and the
    /// depth-0 BFS entries (the same symbols as the BFS resolved them).
    pub fn changed_keys(&self) -> Vec<SymbolKey> {
        let mut seen = HashSet::new();
        self.changed_symbols
            .iter()
            .map(|s| SymbolKey::new(&s.file_path, &s.name))
            .chain(
                self.impact_entries()
                    .filter(|(d, _)| *d == 0)
                    .map(|(_, k)| k),
            )
            .filter(|key| key.is_comparable() && seen.insert(key.clone()))
            .collect()
    }

    /// Keys of the symbols the changes reach (BFS depth > 0) and that did not
    /// change themselves, nearest first, so a truncated cache drops the
    /// farthest callers first.
    pub fn reached_keys(&self) -> Vec<SymbolKey> {
        let mut seen: HashSet<SymbolKey> = self.changed_keys().into_iter().collect();
        let mut entries: Vec<(u64, SymbolKey)> =
            self.impact_entries().filter(|(d, _)| *d > 0).collect();
        entries.sort_by_key(|(depth, _)| *depth);
        entries
            .into_iter()
            .map(|(_, key)| key)
            .filter(|key| key.is_comparable() && seen.insert(key.clone()))
            .collect()
    }

    /// `(depth, key)` of every BFS entry. `validate_impact_entries` already
    /// rejected an entry without `name` or `depth`; one without `filePath`
    /// has no key and is skipped.
    fn impact_entries(&self) -> impl Iterator<Item = (u64, SymbolKey)> + '_ {
        self.impact_by_symbol
            .iter()
            .flat_map(|entry| entry.impact.iter())
            .filter_map(|e: &Value| {
                let depth = e.get("depth")?.as_u64()?;
                let name = e.get("name")?.as_str()?;
                let file = e.get("filePath")?.as_str()?;
                Some((depth, SymbolKey::new(file, name)))
            })
    }
}

/// One PR's cache as the gate reads it back.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PrImpact {
    pub base: String,
    pub head: String,
    pub changed: BTreeSet<SymbolKey>,
    pub reached: BTreeSet<SymbolKey>,
}

impl PrImpact {
    fn touches(&self, key: &SymbolKey) -> bool {
        self.changed.contains(key) || self.reached.contains(key)
    }
}

/// The symbols through which `a` and `b` conflict: what one changes and the
/// other changes or reaches. Symmetric in `a` and `b`.
fn overlap(a: &PrImpact, b: &PrImpact) -> Vec<SymbolKey> {
    let found: BTreeSet<&SymbolKey> = a
        .changed
        .iter()
        .filter(|key| b.touches(key))
        .chain(b.changed.iter().filter(|key| a.reached.contains(*key)))
        .collect();
    found.into_iter().cloned().collect()
}

#[derive(Serialize)]
struct CacheJsonOut<'a> {
    base: &'a str,
    head: &'a str,
    changed: BTreeMap<&'a str, Vec<&'a str>>,
    reached: BTreeMap<&'a str, Vec<&'a str>>,
}

#[derive(Deserialize)]
struct CacheJsonIn {
    base: String,
    head: String,
    changed: BTreeMap<String, Vec<String>>,
    reached: BTreeMap<String, Vec<String>>,
}

/// What a cache describes: the PR's base branch and head commit.
#[derive(Debug, Clone, Copy)]
pub struct Analysed<'a> {
    pub base: &'a str,
    pub head: &'a str,
}

/// Encode the cache JSON as `{"base", "head", "changed": {file: [names]},
/// "reached": {...}}`, keeping the longest prefix of `changed` then
/// `reached` that fits in `cap` bytes. Returns the JSON and the number of
/// keys kept. The JSON stays valid when truncated, and truncation drops
/// `reached` keys first.
fn encode_cache_json(
    at: Analysed,
    changed: &[SymbolKey],
    reached: &[SymbolKey],
    cap: usize,
) -> (String, usize) {
    let total = changed.len() + reached.len();
    let encode = |n: usize| {
        let mut json = CacheJsonOut {
            base: at.base,
            head: at.head,
            changed: BTreeMap::new(),
            reached: BTreeMap::new(),
        };
        for (i, key) in changed.iter().chain(reached).take(n).enumerate() {
            let map = if i < changed.len() {
                &mut json.changed
            } else {
                &mut json.reached
            };
            map.entry(key.file.as_str())
                .or_default()
                .push(key.name.as_str());
        }
        serde_json::to_string(&json).expect("a struct of strings always serializes")
    };
    let full = encode(total);
    if full.len() <= cap {
        return (full, total);
    }
    // The JSON grows with the prefix length. Invariant: `lo` keys fit and
    // `hi` keys do not.
    let (mut lo, mut hi) = (0, total);
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        if encode(mid).len() <= cap {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (encode(lo), lo)
}

/// The cache comment body. The JSON sits in a collapsed `<details>` block so
/// the PR conversation shows no raw JSON. The marker stays on line 1, and the
/// JSON stays on its own line so [`parse_cache_body`] can find it.
fn cache_comment_body(at: Analysed, changed: &[SymbolKey], reached: &[SymbolKey]) -> String {
    let total = changed.len() + reached.len();
    let (json, kept) = encode_cache_json(at, changed, reached, CACHE_JSON_CAP);
    let (marker, count) = if kept < total {
        (
            CACHE_MARKER_TRUNCATED,
            format!("{kept} of {total} symbols · truncated"),
        )
    } else {
        (CACHE_MARKER, format!("{total} symbols"))
    };
    format!(
        "{marker}\n\
         <details><summary>ecp impact cache ({count}) — internal, used by <code>ecp dev pr-gate</code></summary>\n\
         \n\
         {json}\n\
         \n\
         </details>"
    )
}

/// Read a cache comment body back. A body without the current marker (empty,
/// or written by an older version) is a cache miss.
fn parse_cache_body(body: &str) -> Result<Option<PrImpact>, EcpError> {
    if !body.starts_with(CACHE_MARKER_PREFIX) {
        return Ok(None);
    }
    let json_line = body
        .lines()
        .find(|line| line.starts_with('{'))
        .ok_or_else(|| EcpError::Serialization("cache body has no JSON line".into()))?;
    let json: CacheJsonIn = serde_json::from_str(json_line)
        .map_err(|e| EcpError::Serialization(format!("parse cached impact: {e}")))?;
    let keys = |by_file: &BTreeMap<String, Vec<String>>| -> BTreeSet<SymbolKey> {
        by_file
            .iter()
            .flat_map(|(file, names)| names.iter().map(|name| SymbolKey::new(file, name)))
            .collect()
    };
    Ok(Some(PrImpact {
        changed: keys(&json.changed),
        reached: keys(&json.reached),
        base: json.base,
        head: json.head,
    }))
}

// ── gh ───────────────────────────────────────────────────────────────────────

/// Runs one `gh` command and returns its stdout. The seam the tests replace.
pub trait GhExec {
    fn gh(&self, args: &[&str]) -> Result<Vec<u8>, EcpError>;
}

pub struct GhCli;

impl GhExec for GhCli {
    fn gh(&self, args: &[&str]) -> Result<Vec<u8>, EcpError> {
        let command = format!("gh {}", args[..args.len().min(2)].join(" "));
        let out = Command::new("gh")
            .args(args)
            .output()
            .map_err(|e| EcpError::Output(format!("{command}: cannot run gh: {e}")))?;
        if !out.status.success() {
            return Err(EcpError::Output(format!(
                "{command} failed ({}): {}",
                out.status,
                String::from_utf8_lossy(&out.stderr).trim()
            )));
        }
        Ok(out.stdout)
    }
}

/// Run `attempt` until it returns `Ok` or `attempts` tries are spent, and
/// return the last result. The wait between tries starts at `delay` and
/// doubles.
fn retry<T, E>(
    attempts: u32,
    delay: Duration,
    mut attempt: impl FnMut() -> Result<T, E>,
) -> Result<T, E> {
    let mut wait = delay;
    let mut result = attempt();
    for _ in 1..attempts {
        if result.is_ok() {
            break;
        }
        std::thread::sleep(wait);
        wait *= 2;
        result = attempt();
    }
    result
}

#[derive(Deserialize, Debug, Clone)]
pub struct OpenPr {
    pub number: u32,
    #[serde(rename = "baseRefName")]
    pub base: String,
    #[serde(rename = "headRefName")]
    pub branch: String,
    #[serde(rename = "headRefOid")]
    pub head: String,
    /// A fork PR's run has a read-only token: it writes no cache, and
    /// re-running it only rebuilds for nothing.
    #[serde(rename = "isCrossRepository")]
    pub cross_repo: bool,
    #[serde(default)]
    labels: Vec<Label>,
}

impl OpenPr {
    fn has_label(&self, name: &str) -> bool {
        self.labels.iter().any(|label| label.name == name)
    }
}

#[derive(Deserialize, Debug, Clone)]
struct Label {
    name: String,
}

#[derive(Deserialize)]
struct Comment {
    id: u64,
    body: String,
    /// `null` for a deleted account.
    user: Option<CommentUser>,
}

#[derive(Deserialize)]
struct CommentUser {
    login: String,
}

/// The first comment the workflow wrote whose body starts with `prefix`.
fn cache_comment<'a>(comments: &'a [Comment], prefix: &str) -> Option<&'a Comment> {
    comments.iter().find(|c| {
        c.user.as_ref().is_some_and(|u| u.login == CACHE_AUTHOR) && c.body.starts_with(prefix)
    })
}

#[derive(Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct AnalysisRun {
    #[serde(rename = "databaseId")]
    pub id: u64,
    pub status: String,
    #[serde(default)]
    pub conclusion: String,
    pub attempt: u32,
}

/// The GitHub reads and writes of the gate.
pub struct Gh<E> {
    exec: E,
    retry_delay: Duration,
}

impl<E: GhExec> Gh<E> {
    pub fn new(exec: E) -> Self {
        Self {
            exec,
            retry_delay: GH_RETRY_DELAY,
        }
    }

    /// Run a `gh` call that is safe to repeat: a read, a PATCH, or a status
    /// POST (posting one status twice leaves the same state).
    fn retried(&self, args: &[&str]) -> Result<Vec<u8>, EcpError> {
        retry(GH_ATTEMPTS, self.retry_delay, || self.exec.gh(args))
    }

    /// Every open PR, of every base branch.
    fn open_prs(&self) -> Result<Vec<OpenPr>, EcpError> {
        let stdout = self.retried(&[
            "pr",
            "list",
            "--state",
            "open",
            "--json",
            "number,baseRefName,headRefName,headRefOid,isCrossRepository,labels",
            "--limit",
            "1000",
        ])?;
        serde_json::from_slice(&stdout)
            .map_err(|e| EcpError::Serialization(format!("parse gh pr list: {e}")))
    }

    fn head_of(&self, pr: u32) -> Result<String, EcpError> {
        let stdout = self.retried(&[
            "pr",
            "view",
            &pr.to_string(),
            "--json",
            "headRefOid",
            "--jq",
            ".headRefOid",
        ])?;
        Ok(String::from_utf8_lossy(&stdout).trim().to_string())
    }

    /// Every comment of `pr`. `--paginate` prints one JSON array per page.
    fn comments(&self, pr: u32) -> Result<Vec<Comment>, EcpError> {
        let endpoint = format!("repos/{{owner}}/{{repo}}/issues/{pr}/comments?per_page=100");
        let stdout = self.retried(&["api", "--paginate", &endpoint])?;
        let pages: Vec<Vec<Comment>> = serde_json::Deserializer::from_slice(&stdout)
            .into_iter()
            .collect::<Result<_, _>>()
            .map_err(|e| EcpError::Serialization(format!("parse PR #{pr} comments: {e}")))?;
        Ok(pages.into_iter().flatten().collect())
    }

    /// The cache of `pr`. `Ok(None)` when it has no current-version cache;
    /// an error when GitHub cannot be read, so a flake never reads as "no
    /// cache" and drops a conflict.
    fn read_cache(&self, pr: u32) -> Result<Option<PrImpact>, EcpError> {
        let comments = self.comments(pr)?;
        match cache_comment(&comments, CACHE_MARKER_PREFIX) {
            Some(comment) => parse_cache_body(&comment.body),
            None => Ok(None),
        }
    }

    /// Create or update the cache comment of `pr`. A comment of any version
    /// is updated in place, so a V1 comment is replaced, not duplicated.
    pub fn write_cache(
        &self,
        pr: u32,
        at: Analysed,
        changed: &[SymbolKey],
        reached: &[SymbolKey],
    ) -> Result<(), EcpError> {
        let body = cache_comment_body(at, changed, reached);
        let comments = self.comments(pr)?;
        match cache_comment(&comments, CACHE_MARKER_ANY_VERSION) {
            // A re-run of the same head writes the same body.
            Some(existing) if existing.body == body => {}
            Some(existing) => {
                let endpoint = format!("repos/{{owner}}/{{repo}}/issues/comments/{}", existing.id);
                let field = format!("body={body}");
                self.retried(&["api", "-X", "PATCH", &endpoint, "-f", &field])?;
            }
            // Not retried: a POST that reached GitHub and lost its reply
            // would post a second comment.
            None => {
                self.exec
                    .gh(&["pr", "comment", &pr.to_string(), "--body", &body])?;
            }
        }
        Ok(())
    }

    /// `(state, description)` of the gate's status on `sha`, if posted.
    fn commit_status(&self, sha: &str) -> Result<Option<(String, String)>, EcpError> {
        let endpoint = format!("repos/{{owner}}/{{repo}}/commits/{sha}/status");
        let stdout = self.retried(&["api", &endpoint])?;
        let combined: Value = serde_json::from_slice(&stdout)
            .map_err(|e| EcpError::Serialization(format!("parse status of {sha}: {e}")))?;
        let found = combined["statuses"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|s| s["context"] == STATUS_CONTEXT)
            .map(|s| {
                let field = |k: &str| s[k].as_str().unwrap_or_default().to_string();
                (field("state"), field("description"))
            });
        Ok(found)
    }

    fn post_status(
        &self,
        sha: &str,
        state: CommitState,
        description: &str,
    ) -> Result<(), EcpError> {
        let endpoint = format!("repos/{{owner}}/{{repo}}/statuses/{sha}");
        let context = format!("context={STATUS_CONTEXT}");
        let state = format!("state={}", state.as_str());
        let description = format!("description={description}");
        self.retried(&[
            "api",
            "-X",
            "POST",
            &endpoint,
            "-f",
            &context,
            "-f",
            &state,
            "-f",
            &description,
        ])?;
        Ok(())
    }

    /// The latest analysis run of `pr`'s head that ran the analysis job.
    /// Filtered by branch too, so a fork PR at the same commit does not
    /// answer for a same-repo PR. A title or body edit starts a run whose
    /// job is skipped; re-running it would analyse nothing. More than 100
    /// such edits on one head hide the analysis run, and the PR then waits
    /// for its next push.
    fn latest_analysis_run(&self, pr: &OpenPr) -> Result<Option<AnalysisRun>, EcpError> {
        let stdout = self.retried(&[
            "run",
            "list",
            "--workflow",
            ANALYSIS_WORKFLOW,
            "--event",
            "pull_request",
            "--branch",
            &pr.branch,
            "--commit",
            &pr.head,
            "--limit",
            "100",
            "--json",
            "databaseId,status,conclusion,attempt",
        ])?;
        let runs: Vec<AnalysisRun> = serde_json::from_slice(&stdout)
            .map_err(|e| EcpError::Serialization(format!("parse gh run list: {e}")))?;
        Ok(runs.into_iter().find(|run| run.conclusion != "skipped"))
    }

    fn rerun(&self, run_id: u64) -> Result<(), EcpError> {
        self.exec.gh(&["run", "rerun", &run_id.to_string()])?;
        Ok(())
    }
}

// ── decision ─────────────────────────────────────────────────────────────────

#[derive(Serialize, Debug, PartialEq, Eq, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum CommitState {
    Success,
    Pending,
    Error,
}

impl CommitState {
    fn as_str(self) -> &'static str {
        match self {
            CommitState::Success => "success",
            CommitState::Pending => "pending",
            CommitState::Error => "error",
        }
    }
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct CrossPrConflict {
    pub pr: u32,
    pub overlap_symbols: Vec<SymbolKey>,
}

/// The status the gate posts on one head commit.
#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct Verdict {
    /// The open PRs whose head this is; usually one.
    pub prs: Vec<u32>,
    pub head: String,
    pub state: CommitState,
    pub description: String,
    pub conflicts: Vec<CrossPrConflict>,
}

/// GitHub cuts a status description at 140 characters.
const MAX_DESCRIPTION: usize = 140;

fn describe(conflicts: &[CrossPrConflict]) -> (CommitState, String) {
    if conflicts.is_empty() {
        return (
            CommitState::Success,
            "No semantic conflict with older queued PRs".to_string(),
        );
    }
    let prs: Vec<String> = conflicts.iter().map(|c| format!("#{}", c.pr)).collect();
    let mut description = format!("Conflicts with {}", prs.join(", "));
    if description.len() > MAX_DESCRIPTION {
        description.truncate(MAX_DESCRIPTION - 3);
        description.push_str("...");
    }
    (CommitState::Pending, description)
}

/// Compute one verdict per head commit. A status belongs to a commit, so the
/// same-repo PRs that share a head form one group and get one verdict. A
/// group gets a verdict only when every member has a cache for its own head
/// and base; otherwise its members without one are returned as unanalysed
/// (never analysed, analysis failed or still running, or retargeted to
/// another base). Fork PRs carry no cache and never block; their head shows
/// whatever its same-repo group decides.
///
/// Groups are ordered by their lowest PR number, and a group is blocked only
/// by an earlier group's member into the same base that carries
/// `queue_label` (auto-merge armed) and has a cache. The order is a total
/// order over groups, so blocking can never form a cycle. An older PR's
/// cache that predates its latest push still counts: it is the best
/// available view until that PR's own analysis triggers the gate again.
pub fn decide<'a>(
    open: &'a [OpenPr],
    caches: &BTreeMap<u32, PrImpact>,
    queue_label: &str,
) -> (Vec<Verdict>, Vec<&'a OpenPr>) {
    let mut by_head: BTreeMap<&str, Vec<&OpenPr>> = BTreeMap::new();
    for pr in open.iter().filter(|pr| !pr.cross_repo) {
        by_head.entry(pr.head.as_str()).or_default().push(pr);
    }
    let mut groups: Vec<Vec<&OpenPr>> = by_head.into_values().collect();
    for group in &mut groups {
        group.sort_by_key(|pr| pr.number);
    }
    groups.sort_by_key(|group| group[0].number);

    let fresh = |pr: &OpenPr| {
        caches
            .get(&pr.number)
            .filter(|c| c.head == pr.head && c.base == pr.base)
    };
    let mut verdicts = Vec::new();
    let mut unanalysed = Vec::new();
    for (i, group) in groups.iter().enumerate() {
        let analysed: Option<Vec<(&OpenPr, &PrImpact)>> = group
            .iter()
            .map(|pr| fresh(pr).map(|cache| (*pr, cache)))
            .collect();
        let Some(analysed) = analysed else {
            unanalysed.extend(group.iter().copied().filter(|pr| fresh(pr).is_none()));
            continue;
        };
        let older_queued = groups[..i]
            .iter()
            .flatten()
            .filter(|older| older.has_label(queue_label));
        let mut conflicts: Vec<CrossPrConflict> = older_queued
            .filter_map(|older| {
                // A cache computed against the PR's previous base lists the
                // changes against that base, not the one both PRs share now.
                let older_cache = caches
                    .get(&older.number)
                    .filter(|cache| cache.base == older.base)?;
                let symbols: BTreeSet<SymbolKey> = analysed
                    .iter()
                    .filter(|(pr, _)| pr.base == older.base)
                    .flat_map(|(_, cache)| overlap(cache, older_cache))
                    .collect();
                (!symbols.is_empty()).then(|| CrossPrConflict {
                    pr: older.number,
                    overlap_symbols: symbols.into_iter().collect(),
                })
            })
            .collect();
        conflicts.sort_by_key(|c| c.pr);
        let (state, description) = describe(&conflicts);
        verdicts.push(Verdict {
            prs: group.iter().map(|pr| pr.number).collect(),
            head: group[0].head.clone(),
            state,
            description,
            conflicts,
        });
    }
    (verdicts, unanalysed)
}

#[derive(Serialize, Debug, PartialEq, Eq, Clone, Copy)]
#[serde(rename_all = "kebab-case")]
pub enum RerunDecision {
    Rerun,
    /// `--rerun` was absent.
    NotRequested,
    NoRun,
    RunInProgress,
    AwaitingApproval,
    AttemptsSpent,
    /// The PR was pushed while the gate ran; the new head's run is its own.
    HeadMoved,
}

/// Whether to re-run the analysis of a PR that has no cache for its head.
fn rerun_decision(run: Option<&AnalysisRun>) -> RerunDecision {
    match run {
        None => RerunDecision::NoRun,
        // The run triggers the gate again when it ends.
        Some(run) if run.status != "completed" => RerunDecision::RunInProgress,
        // A first-time contributor's run waits for a maintainer's approval.
        Some(run) if run.conclusion == "action_required" => RerunDecision::AwaitingApproval,
        Some(run) if run.attempt >= MAX_ANALYSIS_ATTEMPTS => RerunDecision::AttemptsSpent,
        Some(_) => RerunDecision::Rerun,
    }
}

const ATTEMPTS_SPENT_DESCRIPTION: &str =
    "ecp pr-analyze failed 3 times for this commit; push or rebase to retry";
const AWAITING_DESCRIPTION: &str = "Awaiting ecp pr-analyze of this commit";

// ── command ──────────────────────────────────────────────────────────────────

#[derive(Args, Debug, Clone)]
pub struct PrGateArgs {
    /// Label an older PR must carry to block a newer one. `auto-merge.yml`
    /// adds it when it arms auto-merge.
    #[arg(long = "queue-label", default_value = "merge-queue")]
    pub queue_label: String,

    /// Re-run the analysis of each same-repo PR that has no cache for its
    /// head commit, at most 3 attempts per commit; then post `error` instead
    /// of `pending` on that commit. Needs `actions: write`.
    #[arg(long)]
    pub rerun: bool,

    /// Compute and print the statuses; post nothing and re-run nothing.
    #[arg(long = "dry-run")]
    pub dry_run: bool,
}

#[derive(Serialize, Debug, Default, PartialEq, Eq)]
pub struct GateReport {
    pub posted: Vec<Verdict>,
    /// Heads whose status already matched the verdict.
    pub unchanged: Vec<String>,
    pub unanalysed: Vec<UnanalysedPr>,
    /// Failed posts and status reads. A non-empty list fails the command.
    pub failures: Vec<String>,
    /// Failed re-runs (e.g. a run older than 30 days). They leave the PR
    /// unanalysed and do not fail the command, which runs hourly.
    pub warnings: Vec<String>,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct UnanalysedPr {
    pub pr: u32,
    pub action: RerunDecision,
}

pub fn run(args: PrGateArgs) -> Result<(), EcpError> {
    let report = gate(&Gh::new(GhCli), &args)?;
    println!(
        "{}",
        serde_json::to_string_pretty(&report)
            .map_err(|e| EcpError::Serialization(format!("emit JSON: {e}")))?
    );
    for warning in &report.warnings {
        eprintln!("warning: {warning}");
    }
    if report.failures.is_empty() {
        Ok(())
    } else {
        Err(EcpError::Output(format!(
            "pr-gate: {} GitHub call(s) failed: {}",
            report.failures.len(),
            report.failures.join("; ")
        )))
    }
}

/// Post `state` on `head` unless the posted status already matches. A failed
/// status read does not skip the post: a stale `success` must not survive a
/// new `pending`.
fn post_if_changed<E: GhExec>(
    gh: &Gh<E>,
    head: &str,
    state: CommitState,
    description: &str,
    dry_run: bool,
) -> Result<bool, EcpError> {
    let wanted = (state.as_str().to_string(), description.to_string());
    if let Ok(Some(current)) = gh.commit_status(head) {
        if current == wanted {
            return Ok(false);
        }
    }
    if !dry_run {
        gh.post_status(head, state, description)?;
    }
    Ok(true)
}

/// Read every cache, then post each verdict that differs from the posted
/// status. A failed cache read stops the run before any post, and the
/// statuses keep their last values until the next run: a verdict computed
/// without one older PR's cache could clear a real conflict. A failed post
/// is recorded and the run goes on to the next head.
pub fn gate<E: GhExec>(gh: &Gh<E>, args: &PrGateArgs) -> Result<GateReport, EcpError> {
    let open = gh.open_prs()?;
    let mut caches = BTreeMap::new();
    for pr in open.iter().filter(|pr| !pr.cross_repo) {
        if let Some(cache) = gh.read_cache(pr.number)? {
            caches.insert(pr.number, cache);
        }
    }
    let (verdicts, unanalysed) = decide(&open, &caches, &args.queue_label);

    let mut report = GateReport::default();
    for verdict in verdicts {
        match post_if_changed(
            gh,
            &verdict.head,
            verdict.state,
            &verdict.description,
            args.dry_run,
        ) {
            Ok(true) => report.posted.push(verdict),
            Ok(false) => report.unchanged.push(verdict.head),
            Err(e) => report.failures.push(format!("{}: {e}", verdict.head)),
        }
    }

    // An unanalysed head may still carry a `success` from an earlier
    // verdict (e.g. its PR was retargeted); `pending` withdraws it until the
    // analysis lands. One status per head: `error` when any PR at that head
    // has spent its attempts, so a sibling's `pending` cannot hide it.
    let mut spent_by_head: BTreeMap<&str, bool> = BTreeMap::new();
    for pr in unanalysed {
        let action = if args.rerun {
            rerun_unanalysed(gh, pr, args.dry_run, &mut report)
        } else {
            RerunDecision::NotRequested
        };
        *spent_by_head.entry(pr.head.as_str()).or_default() |=
            action == RerunDecision::AttemptsSpent;
        report.unanalysed.push(UnanalysedPr {
            pr: pr.number,
            action,
        });
    }
    for (head, spent) in spent_by_head {
        let (state, description) = if spent {
            (CommitState::Error, ATTEMPTS_SPENT_DESCRIPTION)
        } else {
            (CommitState::Pending, AWAITING_DESCRIPTION)
        };
        if let Err(e) = post_if_changed(gh, head, state, description, args.dry_run) {
            report.failures.push(format!("{head}: {e}"));
        }
    }
    Ok(report)
}

/// Re-run the analysis of `pr` unless its attempts are spent or its run is
/// not re-runnable. Failures land in `report`.
fn rerun_unanalysed<E: GhExec>(
    gh: &Gh<E>,
    pr: &OpenPr,
    dry_run: bool,
    report: &mut GateReport,
) -> RerunDecision {
    let run = match gh.latest_analysis_run(pr) {
        Ok(run) => run,
        Err(e) => {
            report.warnings.push(format!("#{}: {e}", pr.number));
            return RerunDecision::NoRun;
        }
    };
    let decision = rerun_decision(run.as_ref());
    let (RerunDecision::Rerun, Some(run)) = (decision, run) else {
        return decision;
    };
    // Re-running the old head's run would cancel the new head's analysis:
    // both share the PR's concurrency group.
    match gh.head_of(pr.number) {
        Ok(head) if head == pr.head => {}
        Ok(_) => return RerunDecision::HeadMoved,
        Err(e) => {
            report.warnings.push(format!("#{}: {e}", pr.number));
            return decision;
        }
    }
    if !dry_run {
        if let Err(e) = gh.rerun(run.id) {
            report.warnings.push(format!("#{}: {e}", pr.number));
        }
    }
    decision
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    const SHA_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const SHA_B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    const SHA_C: &str = "cccccccccccccccccccccccccccccccccccccccc";

    fn key(file: &str, name: &str) -> SymbolKey {
        SymbolKey::new(file, name)
    }

    fn at(head: &str) -> Analysed<'_> {
        Analysed { base: "main", head }
    }

    fn impact(head: &str, changed: &[SymbolKey], reached: &[SymbolKey]) -> PrImpact {
        PrImpact {
            base: "main".to_string(),
            head: head.to_string(),
            changed: changed.iter().cloned().collect(),
            reached: reached.iter().cloned().collect(),
        }
    }

    fn open_pr(number: u32, head: &str, queued: bool) -> OpenPr {
        OpenPr {
            number,
            base: "main".to_string(),
            branch: format!("branch-{number}"),
            head: head.to_string(),
            cross_repo: false,
            labels: if queued {
                vec![Label {
                    name: "merge-queue".into(),
                }]
            } else {
                Vec::new()
            },
        }
    }

    fn payload(raw: &str) -> BaselinePayload {
        serde_json::from_str(raw).unwrap()
    }

    fn numbers(prs: &[&OpenPr]) -> Vec<u32> {
        prs.iter().map(|pr| pr.number).collect()
    }

    // ── cache format ─────────────────────────────────────────────────────

    #[test]
    fn test_parse_cache_body_roundtrip_keeps_base_head_and_roles() {
        let changed = vec![key("a.rs", "fn_a"), key("a.rs", "名前")];
        let reached = vec![key("b.rs", "caller")];
        let body = cache_comment_body(at(SHA_A), &changed, &reached);
        assert!(body.starts_with(CACHE_MARKER), "marker on first line");
        assert!(body.contains("3 symbols"), "summary names symbol count");
        let parsed = parse_cache_body(&body).unwrap().unwrap();
        assert_eq!(parsed, impact(SHA_A, &changed, &reached));
    }

    /// Truncation keeps a valid-JSON prefix, drops `reached` before
    /// `changed`, and the truncated cache is still read.
    #[test]
    fn test_encode_cache_json_over_cap_drops_reached_first() {
        let changed = vec![key("src/改.rs", "changed_fn")];
        let reached: Vec<SymbolKey> = (0..200)
            .map(|i| key(&format!("src/檔案{i}.rs"), &format!("函式_{i}")))
            .collect();
        let (json, kept) = encode_cache_json(at(SHA_A), &changed, &reached, 1_000);
        assert!(json.len() <= 1_000, "json is {} bytes", json.len());
        assert!(1 < kept && kept < 201, "kept {kept}");
        let parsed = parse_cache_body(&format!("{CACHE_MARKER_TRUNCATED}\n{json}"))
            .unwrap()
            .unwrap();
        assert_eq!(parsed, impact(SHA_A, &changed, &reached[..kept - 1]));
    }

    #[test]
    fn test_cache_comment_body_over_comment_limit_is_marked_truncated() {
        let reached: Vec<SymbolKey> = (0..3_000)
            .map(|i| key(&format!("crates/some/long/path/file_{i}.rs"), "caller"))
            .collect();
        let body = cache_comment_body(at(SHA_A), &[key("a.rs", "f")], &reached);
        assert!(body.len() < 65_535, "body is {} bytes", body.len());
        assert!(body.starts_with(CACHE_MARKER_TRUNCATED));
        assert!(body.contains("of 3001 symbols · truncated"));
        assert!(parse_cache_body(&body).unwrap().is_some());
    }

    #[test]
    fn test_cache_comment_body_empty_keys_keeps_base_and_head() {
        let body = cache_comment_body(at(SHA_A), &[], &[]);
        assert_eq!(
            parse_cache_body(&body).unwrap(),
            Some(impact(SHA_A, &[], &[]))
        );
    }

    /// A V1 comment holds bare names, which match unrelated symbols; it reads
    /// as a miss until the PR's next analysis rewrites it as V2.
    #[test]
    fn test_parse_cache_body_v1_body_returns_none() {
        let v1 = "<!-- ecp-impact-cache:V1 -->\n<details><summary>x</summary>\n\n[\"new\"]\n\n</details>";
        assert!(parse_cache_body(v1).unwrap().is_none());
    }

    #[test]
    fn test_parse_cache_body_empty_returns_none() {
        assert!(parse_cache_body("").unwrap().is_none());
    }

    #[test]
    fn test_parse_cache_body_marker_without_json_is_error() {
        assert!(parse_cache_body(CACHE_MARKER).is_err());
    }

    fn comment(id: u64, login: Option<&str>, body: &str) -> Comment {
        Comment {
            id,
            body: body.to_string(),
            user: login.map(|login| CommentUser {
                login: login.to_string(),
            }),
        }
    }

    /// The repo is public: a comment anyone posts with the marker must not
    /// count as a cache, or it could clear or create a conflict.
    #[test]
    fn test_cache_comment_other_author_is_ignored() {
        let comments = vec![
            comment(1, Some("mallory"), CACHE_MARKER),
            comment(2, None, CACHE_MARKER),
            comment(3, Some(CACHE_AUTHOR), "unrelated"),
            comment(4, Some(CACHE_AUTHOR), CACHE_MARKER),
        ];
        assert_eq!(
            cache_comment(&comments, CACHE_MARKER_PREFIX).map(|c| c.id),
            Some(4)
        );
    }

    // ── keys from an impact payload ──────────────────────────────────────

    #[test]
    fn test_changed_and_reached_keys_fixture_split_by_depth() {
        let parsed = payload(include_str!(
            "../../../tests/fixtures/pr_analyze/sample_impact.json"
        ));
        let impact_rs = "crates/ecp-cli/src/commands/impact.rs";
        assert_eq!(
            parsed.changed_keys(),
            vec![key(impact_rs, "FnA"), key(impact_rs, "MethodB")]
        );
        assert_eq!(
            parsed.reached_keys(),
            vec![
                key("crates/ecp-cli/src/main.rs", "CallerC"),
                key("crates/ecp-cli/src/main.rs", "CallerE"),
                key("crates/ecp-cli/src/lib.rs", "CallerD"),
            ]
        );
    }

    #[test]
    fn test_reached_keys_entry_without_file_path_is_skipped() {
        let parsed = payload(
            r#"{
                "status": "success", "baseline": "HEAD~1", "changed_symbols": [],
                "impact_by_symbol": [{ "symbol": "f", "impact": [
                    { "name": "NoFile", "depth": 1 },
                    { "name": "WithFile", "filePath": "a.rs", "depth": 1 }
                ] }]
            }"#,
        );
        assert_eq!(parsed.reached_keys(), vec![key("a.rs", "WithFile")]);
    }

    /// Anonymous names collide by line-number coincidence; they stay out of
    /// the cache, where they would also crowd named callers out of the cap.
    #[test]
    fn test_changed_and_reached_keys_anonymous_names_are_dropped() {
        let parsed = payload(
            r#"{
                "status": "success", "baseline": "HEAD~1",
                "changed_symbols": [{ "name": "<anonymous:1977:17>", "kind": "Function",
                    "filePath": "b.rs", "line": 1977, "change_type": "modified" }],
                "impact_by_symbol": [{ "symbol": "x", "impact": [
                    { "name": "<anonymous:2003:17>", "filePath": "b.rs", "depth": 1 },
                    { "name": "FnReal", "filePath": "b.rs", "depth": 1 }
                ] }]
            }"#,
        );
        assert!(parsed.changed_keys().is_empty());
        assert_eq!(parsed.reached_keys(), vec![key("b.rs", "FnReal")]);
    }

    // ── conflict rule ────────────────────────────────────────────────────

    /// FU-2026-11-07-7ed78a829c3a: a bare-name match blocked PRs that touch
    /// unrelated `new` functions.
    #[test]
    fn test_overlap_same_name_other_file_returns_empty() {
        let a = impact(SHA_A, &[key("src/parser.rs", "new")], &[]);
        let b = impact(SHA_B, &[key("src/registry.rs", "new")], &[]);
        assert!(overlap(&a, &b).is_empty());
    }

    /// Call chain C -> A -> B. One PR changes A (reaches C), the other
    /// changes B (reaches A, C). They conflict through A, whichever PR is
    /// older; a one-way match of changed against reached misses one order.
    #[test]
    fn test_overlap_caller_and_callee_conflict_both_ways() {
        let changes_a = impact(SHA_A, &[key("x.rs", "A")], &[key("x.rs", "C")]);
        let changes_b = impact(
            SHA_B,
            &[key("x.rs", "B")],
            &[key("x.rs", "A"), key("x.rs", "C")],
        );
        assert_eq!(overlap(&changes_a, &changes_b), vec![key("x.rs", "A")]);
        assert_eq!(overlap(&changes_b, &changes_a), vec![key("x.rs", "A")]);
    }

    #[test]
    fn test_overlap_shared_reached_only_returns_empty() {
        let a = impact(SHA_A, &[key("a.rs", "f")], &[key("c.rs", "caller")]);
        let b = impact(SHA_B, &[key("b.rs", "g")], &[key("c.rs", "caller")]);
        assert!(overlap(&a, &b).is_empty(), "two callees of one caller");
    }

    /// FU-2026-11-07-10a4f36ab21c: two PRs that edit one symbol with no
    /// caller conflict. The keys go through the real payload → cache →
    /// parse path.
    #[test]
    fn test_decide_shared_symbol_without_callers_blocks_newer() {
        let leaf = payload(
            r#"{
                "status": "success", "baseline": "HEAD~1",
                "changed_symbols": [{ "name": "leaf", "kind": "Function",
                    "filePath": "a.rs", "line": 3, "change_type": "modified" }],
                "impact_by_symbol": [{ "symbol": "leaf", "filePath": "a.rs",
                    "impact": [{ "name": "leaf", "filePath": "a.rs", "depth": 0 }] }]
            }"#,
        );
        let cache = |head: &str| {
            let body = cache_comment_body(at(head), &leaf.changed_keys(), &leaf.reached_keys());
            parse_cache_body(&body).unwrap().unwrap()
        };
        let caches = BTreeMap::from([(100, cache(SHA_A)), (101, cache(SHA_B))]);
        let open = [open_pr(100, SHA_A, true), open_pr(101, SHA_B, true)];
        let (verdicts, _) = decide(&open, &caches, "merge-queue");
        assert_eq!(verdicts[1].state, CommitState::Pending, "{verdicts:?}");
    }

    fn states(verdicts: &[Verdict]) -> Vec<(Vec<u32>, CommitState)> {
        verdicts.iter().map(|v| (v.prs.clone(), v.state)).collect()
    }

    /// FU-2026-11-07-9ff9ad76a4cb: only the newer PR of a conflicting pair
    /// waits, so the pair can never block each other.
    #[test]
    fn test_decide_conflicting_pair_blocks_only_newer() {
        let shared = [key("a.rs", "f")];
        let caches = BTreeMap::from([
            (100, impact(SHA_A, &shared, &[])),
            (101, impact(SHA_B, &shared, &[])),
        ]);
        let open = [open_pr(101, SHA_B, true), open_pr(100, SHA_A, true)];
        let (verdicts, unanalysed) = decide(&open, &caches, "merge-queue");
        assert_eq!(
            states(&verdicts),
            vec![
                (vec![100], CommitState::Success),
                (vec![101], CommitState::Pending)
            ]
        );
        assert_eq!(verdicts[1].description, "Conflicts with #100");
        assert!(unanalysed.is_empty());
    }

    #[test]
    fn test_decide_older_without_queue_label_does_not_block() {
        let shared = [key("a.rs", "f")];
        let caches = BTreeMap::from([
            (100, impact(SHA_A, &shared, &[])),
            (101, impact(SHA_B, &shared, &[])),
        ]);
        let open = [open_pr(100, SHA_A, false), open_pr(101, SHA_B, true)];
        let (verdicts, _) = decide(&open, &caches, "merge-queue");
        assert!(verdicts.iter().all(|v| v.state == CommitState::Success));
    }

    /// #100 moved from `release` to `main`; its cache still lists changes
    /// against `release` and must not block #101 on `main`.
    #[test]
    fn test_decide_older_cache_for_previous_base_does_not_block() {
        let shared = [key("a.rs", "f")];
        let mut old_base = impact(SHA_A, &shared, &[]);
        old_base.base = "release".into();
        let caches = BTreeMap::from([(100, old_base), (101, impact(SHA_B, &shared, &[]))]);
        let open = [open_pr(100, SHA_A, true), open_pr(101, SHA_B, true)];
        let (verdicts, unanalysed) = decide(&open, &caches, "merge-queue");
        assert_eq!(states(&verdicts), vec![(vec![101], CommitState::Success)]);
        assert_eq!(numbers(&unanalysed), vec![100]);
    }

    #[test]
    fn test_decide_older_into_other_base_does_not_block() {
        let shared = [key("a.rs", "f")];
        let mut release = impact(SHA_A, &shared, &[]);
        release.base = "release".into();
        let caches = BTreeMap::from([(100, release), (101, impact(SHA_B, &shared, &[]))]);
        let mut older = open_pr(100, SHA_A, true);
        older.base = "release".into();
        let open = [older, open_pr(101, SHA_B, true)];
        let (verdicts, _) = decide(&open, &caches, "merge-queue");
        assert!(verdicts.iter().all(|v| v.state == CommitState::Success));
    }

    /// A cache written for an earlier push says nothing about the current
    /// head: the PR gets no verdict and is listed for re-analysis. As an
    /// older PR, its earlier cache still blocks newer PRs.
    #[test]
    fn test_decide_stale_cache_is_unanalysed_but_still_blocks() {
        let shared = [key("a.rs", "f")];
        let caches = BTreeMap::from([
            (100, impact("0ld", &shared, &[])),
            (101, impact(SHA_B, &shared, &[])),
        ]);
        let open = [open_pr(100, SHA_A, true), open_pr(101, SHA_B, true)];
        let (verdicts, unanalysed) = decide(&open, &caches, "merge-queue");
        assert_eq!(numbers(&unanalysed), vec![100]);
        assert_eq!(states(&verdicts), vec![(vec![101], CommitState::Pending)]);
    }

    /// A PR retargeted to another base keeps its head, but its cache was
    /// computed against the old base.
    #[test]
    fn test_decide_cache_for_other_base_is_unanalysed() {
        let mut cache = impact(SHA_A, &[key("a.rs", "f")], &[]);
        cache.base = "release".into();
        let open = [open_pr(100, SHA_A, true)];
        let (verdicts, unanalysed) = decide(&open, &BTreeMap::from([(100, cache)]), "merge-queue");
        assert!(verdicts.is_empty());
        assert_eq!(numbers(&unanalysed), vec![100]);
    }

    /// A status belongs to a commit: two PRs at one head share one verdict
    /// and never block each other.
    #[test]
    fn test_decide_two_prs_one_head_share_one_verdict() {
        let shared = [key("a.rs", "f")];
        let caches = BTreeMap::from([
            (100, impact(SHA_A, &shared, &[])),
            (101, impact(SHA_A, &shared, &[])),
        ]);
        let open = [open_pr(100, SHA_A, true), open_pr(101, SHA_A, true)];
        let (verdicts, _) = decide(&open, &caches, "merge-queue");
        assert_eq!(
            states(&verdicts),
            vec![(vec![100, 101], CommitState::Success)]
        );
    }

    #[test]
    fn test_decide_shared_head_blocked_through_one_pr_is_pending() {
        let shared = [key("a.rs", "f")];
        let caches = BTreeMap::from([
            (100, impact(SHA_A, &shared, &[])),
            (101, impact(SHA_B, &shared, &[])),
            (102, impact(SHA_B, &shared, &[])),
        ]);
        let open = [
            open_pr(100, SHA_A, true),
            open_pr(101, SHA_B, true),
            open_pr(102, SHA_B, true),
        ];
        let (verdicts, _) = decide(&open, &caches, "merge-queue");
        let blocked = verdicts.iter().find(|v| v.head == SHA_B).unwrap();
        assert_eq!(blocked.state, CommitState::Pending);
        assert_eq!(blocked.description, "Conflicts with #100");
    }

    /// Heads A, B, A for #100, #101, #102, all touching one symbol. Grouped
    /// by head, A (lowest number #100) goes first and B waits for it. A
    /// per-PR order would block A through #102 behind B, and B behind A.
    #[test]
    fn test_decide_shared_head_groups_never_deadlock() {
        let shared = [key("a.rs", "f")];
        let caches = BTreeMap::from([
            (100, impact(SHA_A, &shared, &[])),
            (101, impact(SHA_B, &shared, &[])),
            (102, impact(SHA_A, &shared, &[])),
        ]);
        let open = [
            open_pr(100, SHA_A, true),
            open_pr(101, SHA_B, true),
            open_pr(102, SHA_A, true),
        ];
        let (verdicts, _) = decide(&open, &caches, "merge-queue");
        assert_eq!(
            states(&verdicts),
            vec![
                (vec![100, 102], CommitState::Success),
                (vec![101], CommitState::Pending)
            ]
        );
        assert_eq!(verdicts[1].description, "Conflicts with #100, #102");
    }

    /// One PR at the head has no cache for it (here: retargeted to another
    /// base): the head gets no verdict, so no `success` covers that PR's
    /// unanalysed diff.
    #[test]
    fn test_decide_shared_head_with_unanalysed_member_gets_no_verdict() {
        let caches = BTreeMap::from([(100, impact(SHA_A, &[key("a.rs", "f")], &[]))]);
        let mut retargeted = open_pr(101, SHA_A, true);
        retargeted.base = "release".into();
        let open = [open_pr(100, SHA_A, true), retargeted];
        let (verdicts, unanalysed) = decide(&open, &caches, "merge-queue");
        assert!(verdicts.is_empty(), "{verdicts:?}");
        assert_eq!(numbers(&unanalysed), vec![101]);
    }

    #[test]
    fn test_decide_fork_without_cache_is_not_unanalysed() {
        let mut fork = open_pr(100, SHA_A, true);
        fork.cross_repo = true;
        let open = [fork];
        let (verdicts, unanalysed) = decide(&open, &BTreeMap::new(), "merge-queue");
        assert!(verdicts.is_empty() && unanalysed.is_empty());
    }

    #[test]
    fn test_describe_many_conflicts_fits_status_limit() {
        let conflicts: Vec<CrossPrConflict> = (1000..1040)
            .map(|pr| CrossPrConflict {
                pr,
                overlap_symbols: Vec::new(),
            })
            .collect();
        let (state, description) = describe(&conflicts);
        assert_eq!(state, CommitState::Pending);
        assert!(description.len() <= MAX_DESCRIPTION && description.ends_with("..."));
    }

    fn run_info(status: &str, conclusion: &str, attempt: u32) -> AnalysisRun {
        AnalysisRun {
            id: 9,
            status: status.into(),
            conclusion: conclusion.into(),
            attempt,
        }
    }

    #[test]
    fn test_rerun_decision_each_run_state() {
        let cases = [
            (None, RerunDecision::NoRun),
            (
                Some(run_info("in_progress", "", 1)),
                RerunDecision::RunInProgress,
            ),
            (
                Some(run_info("completed", "action_required", 1)),
                RerunDecision::AwaitingApproval,
            ),
            (
                Some(run_info("completed", "failure", 3)),
                RerunDecision::AttemptsSpent,
            ),
            (
                Some(run_info("completed", "success", 2)),
                RerunDecision::Rerun,
            ),
        ];
        for (run, want) in cases {
            assert_eq!(rerun_decision(run.as_ref()), want, "{run:?}");
        }
    }

    // ── gh calls ─────────────────────────────────────────────────────────

    type Handler = Box<dyn FnMut(&[String]) -> Result<Vec<u8>, EcpError>>;

    /// A scripted `gh`: records every call and answers through `handler`.
    struct FakeGh {
        handler: RefCell<Handler>,
        calls: RefCell<Vec<Vec<String>>>,
    }

    impl FakeGh {
        fn new(handler: impl FnMut(&[String]) -> Result<Vec<u8>, EcpError> + 'static) -> Gh<Self> {
            Gh {
                exec: FakeGh {
                    handler: RefCell::new(Box::new(handler)),
                    calls: RefCell::new(Vec::new()),
                },
                retry_delay: Duration::ZERO,
            }
        }
    }

    impl GhExec for FakeGh {
        fn gh(&self, args: &[&str]) -> Result<Vec<u8>, EcpError> {
            let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
            self.calls.borrow_mut().push(args.clone());
            (self.handler.borrow_mut())(&args)
        }
    }

    fn calls(gh: &Gh<FakeGh>) -> Vec<Vec<String>> {
        gh.exec.calls.borrow().clone()
    }

    fn flake() -> EcpError {
        EcpError::Output("gh api failed: dial tcp: i/o timeout".into())
    }

    fn json(value: Value) -> Result<Vec<u8>, EcpError> {
        Ok(serde_json::to_vec(&value).unwrap())
    }

    /// The value that follows `flag` in a gh argv.
    fn flag<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
        let at = args.iter().position(|a| a == flag)?;
        args.get(at + 1).map(String::as_str)
    }

    /// FU-2026-09-01-bcec305d51c0: one network flake in `gh pr list` used to
    /// fail the analysis and leave the required status unposted.
    #[test]
    fn test_open_prs_transient_failure_retries_and_succeeds() {
        let mut failures = 2;
        let gh = FakeGh::new(move |_| {
            if failures > 0 {
                failures -= 1;
                return Err(flake());
            }
            json(serde_json::json!([{ "number": 5, "baseRefName": "main",
                "headRefName": "b", "headRefOid": SHA_A, "isCrossRepository": false,
                "labels": [] }]))
        });
        let prs = gh.open_prs().unwrap();
        assert_eq!(prs.iter().map(|p| p.number).collect::<Vec<_>>(), vec![5]);
        assert_eq!(calls(&gh).len(), 3);
    }

    /// A cache read that keeps failing is an error, never "no cache": a
    /// missing older cache would clear a real conflict.
    #[test]
    fn test_read_cache_persistent_failure_is_error() {
        let gh = FakeGh::new(|_| Err(flake()));
        assert!(gh.read_cache(5).is_err());
        assert_eq!(calls(&gh).len(), GH_ATTEMPTS as usize);
    }

    #[test]
    fn test_comments_two_pages_returns_both() {
        let gh = FakeGh::new(|_| {
            Ok(
                br#"[{"id":1,"body":"a","user":{"login":"x"}}][{"id":2,"body":"b","user":null}]"#
                    .to_vec(),
            )
        });
        let ids: Vec<u64> = gh.comments(5).unwrap().iter().map(|c| c.id).collect();
        assert_eq!(ids, vec![1, 2]);
    }

    /// The write replaces the PR's V1 comment in place instead of posting a
    /// second cache comment next to it.
    #[test]
    fn test_write_cache_existing_v1_comment_is_patched() {
        let gh = FakeGh::new(|args| match args[0].as_str() {
            "api" if args.iter().any(|a| a == "PATCH") => Ok(Vec::new()),
            "api" => json(serde_json::json!([
                { "id": 41, "body": "<!-- ecp-impact-cache:V1 -->\n[\"x\"]",
                  "user": { "login": CACHE_AUTHOR } }
            ])),
            other => panic!("unexpected gh {other}"),
        });
        gh.write_cache(5, at(SHA_A), &[key("a.rs", "f")], &[])
            .unwrap();
        let patch = calls(&gh).pop().unwrap();
        assert!(patch.contains(&"repos/{owner}/{repo}/issues/comments/41".to_string()));
        let body = flag(&patch, "-f").unwrap();
        assert!(body.starts_with(&format!("body={CACHE_MARKER}")));
    }

    #[test]
    fn test_write_cache_identical_body_writes_nothing() {
        let body = cache_comment_body(at(SHA_A), &[key("a.rs", "f")], &[]);
        let gh = FakeGh::new(move |args| match args[0].as_str() {
            "api" if !args.iter().any(|a| a == "PATCH") => json(serde_json::json!([
                { "id": 41, "body": body, "user": { "login": CACHE_AUTHOR } }
            ])),
            other => panic!("unexpected gh {other} {args:?}"),
        });
        gh.write_cache(5, at(SHA_A), &[key("a.rs", "f")], &[])
            .unwrap();
        assert_eq!(calls(&gh).len(), 1);
    }

    #[test]
    fn test_write_cache_no_comment_posts_new() {
        let gh = FakeGh::new(|args| match args[0].as_str() {
            "api" => json(serde_json::json!([])),
            "pr" => Ok(Vec::new()),
            other => panic!("unexpected gh {other}"),
        });
        gh.write_cache(5, at(SHA_A), &[key("a.rs", "f")], &[])
            .unwrap();
        assert_eq!(calls(&gh).last().unwrap()[..3], ["pr", "comment", "5"]);
    }

    /// When the comment list cannot be read, the write fails instead of
    /// posting a duplicate cache comment.
    #[test]
    fn test_write_cache_comment_list_failure_posts_nothing() {
        let gh = FakeGh::new(|args| match args[0].as_str() {
            "api" => Err(flake()),
            other => panic!("unexpected gh {other}"),
        });
        assert!(gh
            .write_cache(5, at(SHA_A), &[key("a.rs", "f")], &[])
            .is_err());
        assert!(calls(&gh).iter().all(|c| c[0] == "api"));
    }

    // ── gate ─────────────────────────────────────────────────────────────

    fn args(rerun: bool, dry_run: bool) -> PrGateArgs {
        PrGateArgs {
            queue_label: "merge-queue".into(),
            rerun,
            dry_run,
        }
    }

    type PostedStatus = Result<Option<(&'static str, &'static str)>, EcpError>;

    /// The scripted repo the gate tests run against.
    struct Repo {
        /// `(number, head)` of each open queued PR into main.
        open: Vec<(u32, &'static str)>,
        /// PR number → cache comment body.
        caches: BTreeMap<u32, String>,
        /// head SHA → posted `(state, description)`, or an error.
        status: fn(&str) -> PostedStatus,
        run_attempt: u32,
        /// What `gh pr view` reports as the PR's head now.
        current_head: Option<&'static str>,
        rerun_fails: bool,
    }

    /// #100 and #101 conflict through `a.rs::f`; #102 has no cache.
    fn three_prs() -> Repo {
        let shared = [key("a.rs", "f")];
        Repo {
            open: vec![(100, SHA_A), (101, SHA_B), (102, SHA_C)],
            caches: BTreeMap::from([
                (100, cache_comment_body(at(SHA_A), &shared, &[])),
                (101, cache_comment_body(at(SHA_B), &shared, &[])),
            ]),
            status: |_| Ok(None),
            run_attempt: 1,
            current_head: None,
            rerun_fails: false,
        }
    }

    fn scripted(repo: Repo) -> Gh<FakeGh> {
        FakeGh::new(move |args| {
            let a: Vec<&str> = args.iter().map(String::as_str).collect();
            match a.as_slice() {
                ["pr", "list", ..] => {
                    assert_eq!(flag(args, "--state"), Some("open"), "{args:?}");
                    let prs: Vec<Value> = repo
                        .open
                        .iter()
                        .map(|(number, head)| {
                            serde_json::json!({ "number": number, "baseRefName": "main",
                                "headRefName": format!("branch-{number}"), "headRefOid": head,
                                "isCrossRepository": false,
                                "labels": [{ "name": "merge-queue" }] })
                        })
                        .collect();
                    json(Value::Array(prs))
                }
                ["pr", "view", pr, ..] => {
                    let number: u32 = pr.parse().unwrap();
                    let head = repo.open.iter().find(|(n, _)| *n == number).unwrap().1;
                    Ok(repo.current_head.unwrap_or(head).as_bytes().to_vec())
                }
                ["api", "--paginate", endpoint] => {
                    let pr: u32 = endpoint.split('/').nth(4).unwrap().parse().unwrap();
                    let comments = repo.caches.get(&pr).map(|body| {
                        serde_json::json!([{ "id": 1, "body": body,
                            "user": { "login": CACHE_AUTHOR } }])
                    });
                    json(comments.unwrap_or_else(|| serde_json::json!([])))
                }
                ["api", endpoint] if endpoint.ends_with("/status") => {
                    let sha = endpoint.split('/').nth(4).unwrap();
                    let statuses: Vec<Value> = (repo.status)(sha)?
                        .into_iter()
                        .map(|(state, description)| {
                            serde_json::json!({ "context": STATUS_CONTEXT,
                                "state": state, "description": description })
                        })
                        .collect();
                    json(serde_json::json!({ "statuses": statuses }))
                }
                ["api", "-X", "POST", ..] => Ok(Vec::new()),
                ["run", "list", ..] => {
                    assert_eq!(flag(args, "--commit"), Some(SHA_C), "{args:?}");
                    let branch = flag(args, "--branch");
                    assert!(
                        matches!(branch, Some("branch-102" | "branch-103")),
                        "{args:?}"
                    );
                    // Newest first: a title edit's run, whose job was skipped.
                    json(serde_json::json!([
                        { "databaseId": 10, "status": "completed", "conclusion": "skipped",
                          "attempt": 1 },
                        { "databaseId": 9, "status": "completed", "conclusion": "failure",
                          "attempt": repo.run_attempt }
                    ]))
                }
                ["run", "rerun", "9"] if repo.rerun_fails => Err(flake()),
                ["run", "rerun", "9"] => Ok(Vec::new()),
                other => panic!("unexpected gh {other:?}"),
            }
        })
    }

    /// `(endpoint, state=..)` of every status POST, in order.
    fn posts(gh: &Gh<FakeGh>) -> Vec<(String, String)> {
        calls(gh)
            .iter()
            .filter(|c| c.get(2).map(String::as_str) == Some("POST"))
            .map(|c| {
                let state = c.iter().find(|a| a.starts_with("state=")).unwrap();
                (c[3].clone(), state.clone())
            })
            .collect()
    }

    fn status_url(sha: &str) -> String {
        format!("repos/{{owner}}/{{repo}}/statuses/{sha}")
    }

    fn reran(gh: &Gh<FakeGh>) -> bool {
        calls(gh).iter().any(|c| c[..2] == ["run", "rerun"])
    }

    #[test]
    fn test_gate_posts_verdicts_and_reruns_unanalysed() {
        let gh = scripted(three_prs());
        let report = gate(&gh, &args(true, false)).unwrap();
        assert_eq!(
            posts(&gh),
            vec![
                (status_url(SHA_A), "state=success".to_string()),
                (status_url(SHA_B), "state=pending".to_string()),
                (status_url(SHA_C), "state=pending".to_string()),
            ]
        );
        assert_eq!(
            report.unanalysed,
            vec![UnanalysedPr {
                pr: 102,
                action: RerunDecision::Rerun
            }]
        );
        assert!(reran(&gh));
        assert!(report.failures.is_empty() && report.warnings.is_empty());
    }

    /// FU-2026-11-07-9ff9ad76a4cb: once the blocker leaves the open set
    /// (merged or closed), the next gate run clears the newer PR's pending.
    #[test]
    fn test_gate_blocker_left_open_set_posts_success() {
        let mut repo = three_prs();
        repo.open.retain(|(number, _)| *number == 101);
        repo.status = |_| Ok(Some(("pending", "Conflicts with #100")));
        let gh = scripted(repo);
        gate(&gh, &args(false, false)).unwrap();
        assert_eq!(
            posts(&gh),
            vec![(status_url(SHA_B), "state=success".to_string())]
        );
    }

    #[test]
    fn test_gate_matching_status_is_not_reposted() {
        let mut repo = three_prs();
        repo.status = |sha| {
            Ok(Some(match sha {
                SHA_A => ("success", "No semantic conflict with older queued PRs"),
                SHA_B => ("pending", "Conflicts with #100"),
                _ => ("pending", AWAITING_DESCRIPTION),
            }))
        };
        let gh = scripted(repo);
        let report = gate(&gh, &args(false, false)).unwrap();
        assert!(posts(&gh).is_empty(), "{:?}", posts(&gh));
        assert_eq!(report.unchanged, vec![SHA_A.to_string(), SHA_B.to_string()]);
    }

    /// A failed status read must not keep a stale `success`: the gate posts
    /// the verdict anyway.
    #[test]
    fn test_gate_status_read_failure_still_posts() {
        let mut repo = three_prs();
        repo.status = |_| Err(flake());
        let gh = scripted(repo);
        let report = gate(&gh, &args(false, false)).unwrap();
        assert_eq!(posts(&gh).len(), 3);
        assert!(report.failures.is_empty());
    }

    /// An unanalysed head that still shows an earlier `success` (its PR was
    /// retargeted, or the analysis is running) gets `pending` until the
    /// analysis lands.
    #[test]
    fn test_gate_unanalysed_head_success_is_withdrawn() {
        let mut repo = three_prs();
        repo.status = |sha| {
            Ok((sha == SHA_C).then_some(("success", "No semantic conflict with older queued PRs")))
        };
        let gh = scripted(repo);
        gate(&gh, &args(false, false)).unwrap();
        assert!(posts(&gh).contains(&(status_url(SHA_C), "state=pending".to_string())));
    }

    #[test]
    fn test_gate_dry_run_posts_and_reruns_nothing() {
        let gh = scripted(three_prs());
        let report = gate(&gh, &args(true, true)).unwrap();
        assert_eq!(report.posted.len(), 2);
        assert!(posts(&gh).is_empty());
        assert!(!reran(&gh));
    }

    /// After 3 failed attempts the gate stops re-running and says so on the
    /// commit, instead of leaving the required status absent.
    #[test]
    fn test_gate_spent_attempts_posts_error() {
        let mut repo = three_prs();
        repo.run_attempt = 3;
        let gh = scripted(repo);
        let report = gate(&gh, &args(true, false)).unwrap();
        assert_eq!(report.unanalysed[0].action, RerunDecision::AttemptsSpent);
        assert!(!reran(&gh));
        assert!(posts(&gh).contains(&(status_url(SHA_C), "state=error".to_string())));
        assert!(!posts(&gh).contains(&(status_url(SHA_C), "state=pending".to_string())));
    }

    /// #102 has spent its attempts and #103 shares its head: the head gets
    /// one `error`, never a `pending` that hides it.
    #[test]
    fn test_gate_shared_unanalysed_head_spent_posts_only_error() {
        let mut repo = three_prs();
        repo.open.push((103, SHA_C));
        repo.run_attempt = 3;
        let gh = scripted(repo);
        gate(&gh, &args(true, false)).unwrap();
        let on_c: Vec<_> = posts(&gh)
            .into_iter()
            .filter(|(url, _)| *url == status_url(SHA_C))
            .collect();
        assert_eq!(on_c, vec![(status_url(SHA_C), "state=error".to_string())]);
    }

    /// Re-running the old head's run would cancel the new head's analysis.
    #[test]
    fn test_gate_head_moved_does_not_rerun() {
        let mut repo = three_prs();
        repo.current_head = Some("dddddddddddddddddddddddddddddddddddddddd");
        let gh = scripted(repo);
        let report = gate(&gh, &args(true, false)).unwrap();
        assert_eq!(report.unanalysed[0].action, RerunDecision::HeadMoved);
        assert!(!reran(&gh));
    }

    /// GitHub refuses to re-run a run older than 30 days. That is a warning,
    /// not a failure of the hourly job.
    #[test]
    fn test_gate_rerun_refused_is_warning() {
        let mut repo = three_prs();
        repo.rerun_fails = true;
        let gh = scripted(repo);
        let report = gate(&gh, &args(true, false)).unwrap();
        assert_eq!(report.warnings.len(), 1);
        assert!(report.failures.is_empty());
    }

    #[test]
    fn test_retry_success_runs_once() {
        let mut calls = 0;
        let result: Result<(), ()> = retry(3, Duration::ZERO, || {
            calls += 1;
            Ok(())
        });
        assert_eq!((result, calls), (Ok(()), 1));
    }
}

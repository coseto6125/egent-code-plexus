//! `ecp dev pr-analyze` — classify a PR by area / risk, write its impact
//! cache comment, and emit JSON that `.github/workflows/ecp-pr-analyze.yml`
//! turns into labels. `ecp dev pr-gate` turns the caches into the
//! `ecp/cross-pr-conflict` statuses.
//!
//! Black-box wraps `ecp impact --baseline <ref> --format json` (subprocess),
//! so no tight coupling to impact's internal API.

use crate::commands::dev::pr_gate::{Analysed, Gh, GhCli};
use crate::commands::impact::BaselinePayload;
use crate::git::safe_exec;
use crate::output::OutputFormat;
use clap::Args;
use ecp_core::EcpError;
use serde::Serialize;
use serde_json::Value;
use std::path::Path;

#[derive(Serialize, Debug, PartialEq, Eq, Clone, Copy)]
#[serde(rename_all = "kebab-case")]
pub enum Area {
    Parser,
    Cli,
    Test,
    Docs,
}

impl Area {
    /// Wire-format string used for both the `ecp:area-X` GitHub label and
    /// the JSON serialization (matches `#[serde(rename_all = "kebab-case")]`
    /// on the enum).
    pub fn to_kebab(self) -> &'static str {
        match self {
            Area::Parser => "parser",
            Area::Cli => "cli",
            Area::Test => "test",
            Area::Docs => "docs",
        }
    }
}

#[derive(Serialize, Debug, PartialEq, Eq, Clone, Copy)]
#[serde(rename_all = "kebab-case")]
pub enum Risk {
    Low,
    Medium,
    High,
}

impl Risk {
    pub fn to_kebab(self) -> &'static str {
        match self {
            Risk::Low => "low",
            Risk::Medium => "medium",
            Risk::High => "high",
        }
    }
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct PrAnalyzeOutput {
    pub pr_number: u32,
    pub head_sha: String,
    pub baseline_sha: String,
    pub area: Option<Area>,
    pub risk: Risk,
    pub impact_size: usize,
    pub changed_symbols: Vec<String>,
    pub suggested_labels: Vec<String>,
}

// ── impact subprocess derived views ──────────────────────────────────────────
//
// `run_impact_subprocess` shells out to `ecp impact --baseline <ref> --format
// json` (a subprocess whose `ecp` version this binary doesn't control) and
// deserializes the shared `BaselinePayload` (`crate::commands::impact::payload`)
// instead of a hand-synced mirror struct — a renamed field there is now a
// compile error here, not a silent `unwrap_or("?")`.

impl BaselinePayload {
    /// Files that contain at least one *semantically* changed symbol.
    /// Distinct from `changed_paths`: this view skips whitespace-only and
    /// comment-only diffs (those produce zero `changed_symbols`). Kept on
    /// the library surface so LLM consumers can ask "which files actually
    /// had code changes?" without re-deriving from `changed_symbols`.
    /// Mirrors `impact_set_names` / `changed_symbol_names` for derived-view
    /// symmetry on `BaselinePayload`.
    #[allow(dead_code)]
    pub fn changed_files(&self) -> Vec<String> {
        let mut seen: std::collections::HashSet<&str> = std::collections::HashSet::new();
        self.changed_symbols
            .iter()
            .filter(|s| seen.insert(s.file_path.as_str()))
            .map(|s| s.file_path.clone())
            .collect()
    }

    /// All symbol names reachable from changed symbols (depth > 0), deduplicated.
    /// Used to size the impact set for risk classification. `impact` entries
    /// stay untyped `Value` (see `payload.rs`), so `depth`/`name` are read
    /// by key the same way `review::aggregate::impact_findings` does.
    pub fn impact_set_names(&self) -> Vec<String> {
        let mut seen: std::collections::HashSet<&str> = std::collections::HashSet::new();
        self.impact_by_symbol
            .iter()
            .flat_map(|entry| entry.impact.iter())
            .filter_map(|e: &Value| {
                let depth = e.get("depth").and_then(Value::as_u64).unwrap_or(0);
                let name = e.get("name")?.as_str()?;
                (depth > 0 && seen.insert(name)).then(|| name.to_string())
            })
            .collect()
    }

    /// Symbol names that directly changed (for the output `changed_symbols` list).
    pub fn changed_symbol_names(&self) -> Vec<String> {
        self.changed_symbols
            .iter()
            .map(|s| s.name.clone())
            .collect()
    }
}

/// Shells out to `ecp impact --baseline <ref> --exclude-tests --format json`
/// and parses. Test callers stay out of the risk count and the cross-PR
/// symbol overlap, as before `impact` listed them by default.
/// Returns an error if the impact CLI exits non-zero or produces invalid JSON.
fn run_impact_subprocess(baseline: &str) -> Result<BaselinePayload, EcpError> {
    let stdout = crate::subprocess::run_self(&[
        "impact",
        "--baseline",
        baseline,
        "--exclude-tests",
        "--format",
        "json",
    ])?;
    let payload: BaselinePayload = serde_json::from_slice(&stdout)
        .map_err(|e| EcpError::Serialization(format!("parse impact JSON: {e}")))?;
    // A malformed BFS entry must fail here, not shrink the impact set and
    // hand back a lower risk label than the change deserves.
    crate::commands::impact::payload::validate_impact_entries(&payload)
        .map_err(EcpError::Serialization)?;
    Ok(payload)
}

// ────────────────────────────────────────────────────────────────────────────

#[derive(Args, Debug, Clone)]
pub struct PrAnalyzeArgs {
    /// Base ref to diff against (typically `origin/main`).
    #[arg(long)]
    pub baseline: String,

    /// PR head ref (typically `HEAD` inside the PR-checkout workflow).
    #[arg(long = "pr-head")]
    pub pr_head: String,

    /// PR number — names the PR whose cache comment this run writes.
    #[arg(long = "pr-number")]
    pub pr_number: u32,

    /// Target branch of this PR. The cache records it, and `ecp dev pr-gate`
    /// compares a PR only with PRs into the same branch.
    #[arg(long = "base-branch", default_value = "main")]
    pub base_branch: String,

    /// Output format. Workflow consumes JSON.
    #[arg(long, default_value = "json")]
    pub format: OutputFormat,

    /// Do not write or update the PR's cache comment.
    #[arg(long = "dry-run")]
    pub dry_run: bool,
}

pub fn run(args: PrAnalyzeArgs, _cli_graph: &std::path::Path) -> Result<(), EcpError> {
    // 1. Shell out to ecp impact to get changed symbols + impact closure.
    //    `impact.changed_paths` is the un-filtered `git diff --name-only`
    //    list emitted by the subprocess (FU-044) — single source of truth,
    //    no second subprocess. Comment-only / whitespace-only / docs-only
    //    diffs still appear here even though they produce zero
    //    `changed_symbols`, so area classification works for docs PRs.
    let impact = run_impact_subprocess(&args.baseline)?;

    // 2. Classify
    let area = classify_area(&impact.changed_paths);
    let impact_set_names = impact.impact_set_names();
    let risk = classify_risk(impact_set_names.len());

    // 3. The head SHA keys the cache: the gate never applies a cache to a
    //    later push, or to the PR after it is retargeted to another base.
    let head_sha = git_rev_parse(&args.pr_head)?;
    let baseline_sha = git_rev_parse(&args.baseline)?;
    if !args.dry_run {
        let analysed = Analysed {
            base: &args.base_branch,
            head: &head_sha,
        };
        Gh::new(GhCli).write_cache(
            args.pr_number,
            analysed,
            &impact.changed_keys(),
            &impact.reached_keys(),
        )?;
    }

    // 4. Build suggested labels
    let mut suggested_labels = Vec::new();
    if let Some(a) = area {
        suggested_labels.push(format!("ecp:area-{}", a.to_kebab()));
    }
    suggested_labels.push(format!("ecp:risk-{}", risk.to_kebab()));

    // 5. Assemble + emit
    let out = PrAnalyzeOutput {
        pr_number: args.pr_number,
        head_sha,
        baseline_sha,
        area,
        risk,
        impact_size: impact_set_names.len(),
        changed_symbols: impact.changed_symbol_names(),
        suggested_labels,
    };

    match args.format {
        OutputFormat::Json => {
            println!(
                "{}",
                serde_json::to_string_pretty(&out)
                    .map_err(|e| EcpError::Serialization(format!("emit JSON: {e}")))?
            );
        }
        OutputFormat::Llm | OutputFormat::Toon | OutputFormat::Text => {
            return Err(EcpError::InvalidArgument(format!(
                "pr-analyze only supports --format json (got {:?}); the ecp-pr-analyze workflow reads the output with jq",
                args.format
            )));
        }
    }

    Ok(())
}

fn git_rev_parse(reference: &str) -> Result<String, EcpError> {
    safe_exec::reject_option_like_rev(reference)?;
    let out = safe_exec::git()
        .args(["rev-parse", reference])
        .output()
        .map_err(EcpError::Io)?;
    if !out.status.success() {
        return Err(EcpError::GitDiff {
            reason: format!(
                "git rev-parse {reference} failed: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ),
        });
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn path_area(p: &Path) -> Option<Area> {
    let s = ecp_core::registry::os_path_to_slash(p);
    if s.starts_with("crates/ecp-analyzer/src/") && s.ends_with(".rs") {
        return Some(Area::Parser);
    }
    if s.starts_with("crates/ecp-cli/src/commands/") {
        return Some(Area::Cli);
    }
    if s.contains("/tests/") || s.contains("/examples/") {
        return Some(Area::Test);
    }
    if s.starts_with("docs/") || s.ends_with(".md") {
        return Some(Area::Docs);
    }
    None
}

/// Returns `Some(area)` only when ALL changed paths agree on the same area.
/// Mixed-area PRs return `None` and fall to the `default` queue per spec.
pub fn classify_area<P: AsRef<Path>>(paths: &[P]) -> Option<Area> {
    if paths.is_empty() {
        return None;
    }
    let first = path_area(paths[0].as_ref())?;
    for p in &paths[1..] {
        if path_area(p.as_ref())? != first {
            return None;
        }
    }
    Some(first)
}

/// Risk bucket from impact set size. Thresholds 5/30 are dev-machine
/// measurements on this repo; revisit after a month of real usage.
pub fn classify_risk(impact_size: usize) -> Risk {
    match impact_size {
        0..=5 => Risk::Low,
        6..=30 => Risk::Medium,
        _ => Risk::High,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn pb(s: &str) -> PathBuf {
        PathBuf::from(s)
    }

    #[test]
    fn area_pure_parser() {
        let paths = vec![
            pb("crates/ecp-analyzer/src/python/parser.rs"),
            pb("crates/ecp-analyzer/src/python/queries.rs"),
        ];
        assert_eq!(classify_area(&paths), Some(Area::Parser));
    }

    #[test]
    fn area_pure_cli() {
        let paths = vec![pb("crates/ecp-cli/src/commands/impact.rs")];
        assert_eq!(classify_area(&paths), Some(Area::Cli));
    }

    #[test]
    fn area_pure_test() {
        let paths = vec![
            pb("crates/ecp-cli/tests/foo.rs"),
            pb("crates/ecp-cli/examples/bar.rs"),
        ];
        assert_eq!(classify_area(&paths), Some(Area::Test));
    }

    #[test]
    fn area_pure_docs() {
        let paths = vec![pb("docs/specs/abc.md"), pb("README.md")];
        assert_eq!(classify_area(&paths), Some(Area::Docs));
    }

    #[test]
    fn area_mixed_returns_none() {
        let paths = vec![
            pb("crates/ecp-analyzer/src/python/parser.rs"),
            pb("crates/ecp-cli/src/commands/impact.rs"),
        ];
        assert_eq!(classify_area(&paths), None);
    }

    #[test]
    fn area_empty_returns_none() {
        let empty: [std::path::PathBuf; 0] = [];
        assert_eq!(classify_area(&empty), None);
    }

    #[test]
    fn risk_low_boundary() {
        assert_eq!(classify_risk(0), Risk::Low);
        assert_eq!(classify_risk(5), Risk::Low);
    }

    #[test]
    fn risk_medium_boundary() {
        assert_eq!(classify_risk(6), Risk::Medium);
        assert_eq!(classify_risk(30), Risk::Medium);
    }

    #[test]
    fn risk_high_boundary() {
        assert_eq!(classify_risk(31), Risk::High);
        assert_eq!(classify_risk(1000), Risk::High);
    }

    #[test]
    fn parse_impact_json_fixture() {
        let raw = include_str!("../../../tests/fixtures/pr_analyze/sample_impact.json");
        let parsed: BaselinePayload = serde_json::from_str(raw).unwrap();
        // 2 directly changed symbols
        assert_eq!(parsed.changed_symbol_names(), vec!["FnA", "MethodB"]);
        // 3 unique callers at depth > 0: CallerC, CallerD, CallerE
        assert_eq!(parsed.impact_set_names().len(), 3);
        assert_eq!(
            parsed.changed_symbols[0].file_path,
            "crates/ecp-cli/src/commands/impact.rs"
        );
        // FU-044: `changed_paths` carries the un-filtered git-diff list,
        // including docs-only files (README.md) that produce zero
        // `changed_symbols`. `run()` uses this for area classification
        // instead of a second `git diff` subprocess.
        assert_eq!(
            parsed.changed_paths,
            vec![
                "crates/ecp-cli/src/commands/impact.rs".to_string(),
                "README.md".to_string(),
            ]
        );
    }

    #[test]
    fn parse_impact_json_legacy_without_changed_paths() {
        // Older ecp binaries don't emit `changed_paths` — the deserializer
        // must default to an empty Vec so `run()` doesn't panic when run
        // against a pre-FU-044 subprocess. Area classification will simply
        // see no paths and fall back to `None` (default queue).
        let legacy = r#"{
            "status": "success",
            "baseline": "HEAD~1",
            "changed_symbols": [],
            "impact_by_symbol": []
        }"#;
        let parsed: BaselinePayload = serde_json::from_str(legacy).unwrap();
        assert!(parsed.changed_paths.is_empty());
        assert!(parsed.changed_symbols.is_empty());
    }
}

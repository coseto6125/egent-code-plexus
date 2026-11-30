//! `--repo` names which repository the answer is about. When the value names
//! nothing, the honest outcome is an error — never an answer drawn from
//! whatever graph happened to be loaded, because the caller cannot tell the
//! difference between "here are results for the repo you asked about" and
//! "here are results for some other repo".
//!
//! `--graph` already worked this way; these tests hold `--repo` to it. Each
//! asserts on what the caller receives, so a future implementation that
//! rejects the input some other way still passes.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn ecp_bin() -> PathBuf {
    // Cargo 1.100 moved test executables out of target/<profile>/deps,
    // so a path derived from current_exe no longer reaches the binary.
    env!("CARGO_BIN_EXE_ecp").into()
}

fn git(repo: &Path, args: &[&str]) {
    let ok = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(args)
        .status()
        .expect("git available")
        .success();
    assert!(ok, "git {args:?} failed");
}

/// An indexed one-file repo, plus its own cache root so the real `~/.ecp` is
/// never touched and the registry starts empty. See `run` for why HOME alone
/// does not achieve that.
fn indexed_repo(tmp: &Path) -> (PathBuf, PathBuf) {
    let repo = tmp.join("repo");
    let home = tmp.join("home");
    std::fs::create_dir_all(&repo).unwrap();
    std::fs::create_dir_all(&home).unwrap();
    git(&repo, &["init", "-q"]);
    git(&repo, &["config", "user.email", "t@example.invalid"]);
    git(&repo, &["config", "user.name", "t"]);
    std::fs::write(repo.join("lib.rs"), "fn only_here() {}\n").unwrap();
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-qm", "init"]);

    let out = run(&repo, &home, &["admin", "index", "--repo", "."]);
    assert!(
        out.status.success(),
        "indexing the fixture failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    (repo, home)
}

fn run(cwd: &Path, home: &Path, args: &[&str]) -> Output {
    Command::new(ecp_bin())
        .args(args)
        .current_dir(cwd)
        // `resolve_home_ecp` reads ECP_HOME first and only falls back to HOME,
        // so overriding HOME alone leaves a developer who sets ECP_HOME
        // writing fixtures into the real cache — and asserting against their
        // real registry instead of an empty one.
        .env("HOME", home)
        .env_remove("ECP_HOME")
        .output()
        .expect("run ecp")
}

fn combined(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

#[test]
fn impact_rejects_a_repo_that_is_not_a_directory() {
    let tmp = tempfile::tempdir().unwrap();
    let (repo, home) = indexed_repo(tmp.path());

    let out = run(
        &repo,
        &home,
        &[
            "impact",
            "--target",
            "only_here",
            "--direction",
            "upstream",
            "--repo",
            "no-such-directory-here",
        ],
    );
    let text = combined(&out);
    assert!(
        !out.status.success(),
        "answered about the current directory instead of failing: {text}"
    );
    assert!(
        text.contains("--repo"),
        "the error must name the argument at fault: {text}"
    );
}

#[test]
fn inspect_rejects_a_repo_that_is_not_a_directory() {
    let tmp = tempfile::tempdir().unwrap();
    let (repo, home) = indexed_repo(tmp.path());

    let out = run(
        &repo,
        &home,
        &["inspect", "--name", "only_here", "--repo", "no-such-dir"],
    );
    assert!(
        !out.status.success(),
        "answered about the current directory instead of failing: {}",
        combined(&out)
    );
}

#[test]
fn bm25_find_rejects_a_registry_name_that_does_not_exist() {
    let tmp = tempfile::tempdir().unwrap();
    let (repo, home) = indexed_repo(tmp.path());

    let out = run(
        &repo,
        &home,
        &[
            "find",
            "only_here",
            "--mode",
            "bm25",
            "--repo",
            "no-such-registered-repo",
        ],
    );
    let text = combined(&out);
    assert!(
        !out.status.success(),
        "searched the current directory's graph under another repo's name: {text}"
    );
    assert!(
        text.contains("registry"),
        "the error must say the name is not registered: {text}"
    );
}

#[test]
fn a_repo_path_still_answers_about_that_path() {
    let tmp = tempfile::tempdir().unwrap();
    let (repo, home) = indexed_repo(tmp.path());
    let elsewhere = tmp.path().join("elsewhere");
    std::fs::create_dir_all(&elsewhere).unwrap();

    // Run from a directory that is not the repo, and point at it by path.
    let out = run(
        &elsewhere,
        &home,
        &["find", "only_here", "--repo", repo.to_str().unwrap()],
    );
    let text = combined(&out);
    assert!(
        out.status.success(),
        "a --repo path must keep working: {text}"
    );
    assert!(
        text.contains("only_here"),
        "expected the symbol from the named repo: {text}"
    );
}

/// The registry outlives the graphs it points at: `admin gc` prunes commit
/// directories under a retention policy and leaves `registry.json` alone. A
/// name in that state passes the registry check and then produces no target,
/// which the callers read as "no selector given" — the same wrong answer by a
/// different door.
#[test]
fn a_registered_repo_with_no_index_left_is_not_answered_from_the_cwd() {
    let tmp = tempfile::tempdir().unwrap();
    let (repo, home) = indexed_repo(tmp.path());

    // Find the cache directory the fixture registered, then empty its commits
    // the way retention does.
    let ecp = home.join(".ecp");
    let dir_name = std::fs::read_dir(&ecp)
        .expect("cache root")
        .filter_map(|e| e.ok())
        .find(|e| e.path().join("commits").is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .expect("the fixture must have registered one repo");
    std::fs::remove_dir_all(ecp.join(&dir_name).join("commits")).unwrap();
    std::fs::create_dir_all(ecp.join(&dir_name).join("commits")).unwrap();

    let elsewhere = tmp.path().join("elsewhere");
    std::fs::create_dir_all(&elsewhere).unwrap();
    std::fs::write(elsewhere.join("other.rs"), "fn only_here() {}\n").unwrap();

    let out = run(
        &elsewhere,
        &home,
        &["find", "only_here", "--mode", "bm25", "--repo", &dir_name],
    );
    let text = combined(&out);
    assert!(
        !out.status.success(),
        "answered from the current directory for a repo with no index: {text}"
    );
    assert!(
        text.contains(&dir_name),
        "the error must name the repo it could not search: {text}"
    );
    let _ = repo;
}

/// A selector typed at a command that needs a path is a different mistake from
/// a mistyped path, and the two must not read the same. The reader who wrote
/// `--repo @all` wants to know which commands take one, and being told "not a
/// directory" and nothing else sends them looking for a directory.
#[test]
fn a_selector_on_a_path_only_command_says_where_selectors_work() {
    let tmp = tempfile::tempdir().unwrap();
    let (repo, home) = indexed_repo(tmp.path());

    let selector = run(
        &repo,
        &home,
        &[
            "impact",
            "--target",
            "only_here",
            "--direction",
            "upstream",
            "--repo",
            "@all",
        ],
    );
    let selector_text = combined(&selector);
    assert!(!selector.status.success());
    assert!(
        selector_text.contains("bm25"),
        "a selector must be pointed at the commands that accept one: {selector_text}"
    );

    let typo = run(
        &repo,
        &home,
        &[
            "impact",
            "--target",
            "only_here",
            "--direction",
            "upstream",
            "--repo",
            "no-such-directory-here",
        ],
    );
    let typo_text = combined(&typo);
    assert!(!typo.status.success());
    assert!(
        !typo_text.contains("bm25"),
        "a mistyped path must not carry the selector advice: {typo_text}"
    );
}

/// `cypher` accepted a registry name and then ignored it: it resolved the
/// selector, checked that it named exactly one repo, and answered from the
/// current directory's graph regardless of which repo that was. Standing in A
/// and asking for B returned A's symbols under B's name.
///
/// A review read the refusal that replaced it as a lost feature. It was not a
/// feature — the selector was accepted, never honoured. This pins the
/// distinction: the wrong repo's symbols must not come back, whether the
/// command refuses or grows real cross-repo support later.
#[test]
fn cypher_does_not_answer_about_the_current_repo_when_asked_for_another() {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().join("home");
    std::fs::create_dir_all(&home).unwrap();

    let mut names = Vec::new();
    for (dir, sym) in [("a", "sym_in_a"), ("b", "sym_in_b")] {
        let repo = tmp.path().join(dir);
        std::fs::create_dir_all(&repo).unwrap();
        git(&repo, &["init", "-q"]);
        git(&repo, &["config", "user.email", "t@example.invalid"]);
        git(&repo, &["config", "user.name", "t"]);
        std::fs::write(repo.join("lib.py"), format!("def {sym}():\n    return 1\n")).unwrap();
        git(&repo, &["add", "."]);
        git(&repo, &["commit", "-qm", "init"]);
        assert!(run(&repo, &home, &["admin", "index", "--repo", "."])
            .status
            .success());
        names.push(repo);
    }

    let registry = std::fs::read_to_string(home.join(".ecp/registry.json")).unwrap();
    let b_name = registry
        .split('"')
        .find(|k| k.starts_with("b__"))
        .expect("b must be registered")
        .to_string();

    let out = run(
        &names[0],
        &home,
        &[
            "cypher",
            "MATCH (n:Function) RETURN n.name",
            "--repo",
            &b_name,
        ],
    );
    let text = combined(&out);
    assert!(
        !text.contains("sym_in_a"),
        "asked about b, answered about a: {text}"
    );
}

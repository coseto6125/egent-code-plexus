# Changelog

## v0.18.1 - 2026-12-03

### Bug Fixes

- compute cross-pr-conflict from keyed impact caches in a serialized gate (#941)

### Dependencies

- url 2.5.9 fixes RUSTSEC-2026-0592 (#941)
- etoon 0.9.0 (#922), plus routine minor and patch bumps (#920, #924, #925, #927, #940, #945)

## v0.18.0 - 2026-11-07

### Features

- say what a query did not see — unexplained refs, ranked candidates, unverified warm attach, scoped caveats (#917)

### Bug Fixes

- ecp-pr-analyze reads the PR head and base from the event, not swapped merge parents (#916)
- reads split shared declarations like calls; Rust test consts carry the test flag; a macro path segment is no value read (#918)
- a call outside every function gets a holder in 14 languages (#915)
- one receiver core and one admission gate close the 15 graph gaps left after #912 (#913)
- impact finds C/C++ header, Go generic-receiver, Rust mod.rs, field-type, alias, PHP callable and bound-method callers (#912)
- impact finds qualified function values and generic-arg types; hook hides stale hits; one overlay per worktree (#909)

### Performance

- bound and short-circuit MATCH; hook hits read the dirty overlay; registry opens read-only (#908)

## v0.17.3 - 2026-11-04

### Features

- a member's uid hashes its container chain (uid phase 2) (#900)

### Bug Fixes

- report a dependent dropped for a missing mtime or a failed archive as omitted (#907)
- bound MATCH rows so a multiplying query cannot fill memory; end by SIGPIPE instead of aborting (#904)
- bind glob and inline-mod item `use`; skip enum variants in macro tokens; honest skip-rebuild caveat (#902)
- bind inline-mod self/super paths and macro-argument calls; drop dead discriminator (#901)
- one test rule for impact, inspect, coverage and processes; a Rust macro member name is no bare value (#898)
- redefinitions keep their own node; \ is a path separator only on Windows (#897)
- resolve Rust calls with the index's name tiers and pub use rows (#896)
- round-2 resolver rules for C#, Rust, Go and Dart, struct impact, and Rule U for untyped receivers (#893)
- ownerClass prints the stored owner; lexicalParent carries the enclosing chain (#892)
- attribute value-declaration reads, bind dynamic imports, take route paths from their slot (#891)
- tag unverified callers by one rank, count competing kinds, keep cypher function arguments (#890)
- refuse a commitless WSL drive mount or a directory above one (#889)
- print refusals and graph-load failures under their own cause (#888)
- refuse a commitless tree that holds two or more repositories (#887)
- round-1 bug sweep across C, C++, C#, Dart, Java, Rust and bash; delete the unrouted Markdown provider (#886)
- refuse to index a filesystem root or a commitless home tree (#885)

## v0.17.2 - 2026-10-30

### Bug Fixes

- fix the parser defects the shared-driver refactor surfaced, across 13 languages (#881)

### Refactor

- run the 14 mainstream parsers through one shared parse driver (#880)

## v0.17.1 - 2026-10-27

### Bug Fixes

- keep user-edited skills on --fix; install every skill from the copy built into the binary (#877)

## v0.17.0 - 2026-10-27

### Features

- **Breaking:** architecture phase 2 (crate table, l1 dirty events, one uid assignment, one resolution ladder, workspace scopes, stored parse language, incremental overlay with an invalidation closure, remove ecp rename) (#871)
- architecture refactor phase 1 contracts and phase 2 waves 1-2 (routing, read context, one Resolution, payload caveats) (#870)
- architecture refactor phase 0 (parity harness, graph locks, exact Cypher, filter-driver guard) (#869)

### Bug Fixes

- peer watcher delivers a dirty manifest inotify never reported (written inside a just-created `l1/` before its watch existed) through a 1 s stamp sweep, and polls when the native watcher cannot start or watch (#876)
- list breaking `type!:` commits in the changelog
- dry-run reports the ECP.md copy and import only when they would change (#866)

### Dependencies

- tantivy 0.27 from crates.io without zstd and the stemmer; the zstd RustSec ignores are gone. Every tree-sitter grammar moves to its latest release: Dart 0.3, Swift 0.7.4 from crates.io (vendored copy removed), Nim and C++ upstream HEAD. Swift calls behind `!`, a binary operator, `??`, a ternary or a range are named again; Dart arrow-closure callbacks attach to their `<anonymous>` node (#874)

## v0.16.4 - 2026-10-23

### Bug Fixes

- publish a forced rebuild above the generation it replaces (#864)

## v0.16.3 - 2026-10-23

### Features

- constant readers, callback references and chained calls; free-only bare calls; cypher list indexing (#861)

### Bug Fixes

- serve pre-index edits when the head_sha sidecar is lost; read the L1 overlay in inspect (#863)

## v0.16.2 - 2026-10-22

### Bug Fixes

- reject Blade in flow; resolve PHP const-map method dispatch; bind nullsafe calls (#858)

### Performance

- warm the release build cache from main (#857)

## v0.16.1 - 2026-10-22

### Performance

- cache the built overlay view across processes; tokio 1.54.1 (#855)

## v0.16.0 - 2026-10-21

### Bug Fixes

- Laravel handlers/prefixes/middleware, PHP/Python flow, overlay parity, hook cd target (#853)

## v0.15.0 - 2026-10-15

### Bug Fixes

- bind imports through re-exports the same way in index and overlay; graph v13; self-cleaning ~/.ecp (#845)
- no "ECP.md differs" note when it already matches the new release (#834)

## v0.14.8 - 2026-10-08

### Documentation

- ECP.md fires on grepping a symbol name; vendored means deps (#832)

## v0.14.7 - 2026-10-08

### Bug Fixes

- close four OverlayView fidelity gaps (File nodes, dirty imports, aliases, rename caveat) (#830)

## v0.14.6 - 2026-10-06

### Features

- refresh the unmodified ecp skill after a binary update (#826)

## v0.14.5 - 2026-10-05

### Bug Fixes

- relation-recall bundle — closure callers, Python/Java/Kotlin/PHP import tiers, overlay parity, streaming cypher aggregates (#819)

## v0.14.4 - 2026-10-04

### Bug Fixes

- bundle — Rust lib alias, method/module-path misbinds, CallMeta index, ctor readers, super()/namespace/require, impact --ambiguous-callers (#817)
- load_ensured loads the graph a synchronous rebuild published (#814)
- ECP.md asks on any breaking change and names the d=1 hook preview (#815)
- constructor calls emit Calls edges; impact on a class lists its instantiators (#812)
- stop teaching deprecated verbs (rename hint, skill packs); widen session-start hang bound (#810)

## v0.14.3 - 2026-10-03

### Features

- receiver typing P1 — resolve member calls through the receiver's type (#807)

### Bug Fixes

- record nested use-tree imports; module-import qualifiers resolve in the module's file (#808)
- resolve Rust crate:: imports in a crate at the repo root (#806)
- resolve Rust self/super from non-root module files (#802)
- keep equal-length process traces in a stable order (#804)
- list test callers by default; one test classifier and one Tier-3 filter (#796)

### Performance

- skip the cwd graph for a BM25 selector that cannot involve the cwd (#805)
- exact-name lookups read the name index in node order (#803)
- seed single-hop who-calls from the name index; inspect builds its uid map only for overlays (#800)
- resolve the ecp home once per process per environment (#801)
- serve the per-query git status from a private index with the untracked cache (#799)

## v0.14.2 - 2026-09-22

### Dependencies

- Update clap to 4.6.7 and rmcp to 3.4.0, including upstream MCP lifecycle fixes (#784).
- Migrate the MCP handler to `ServerConfig` and require rmcp 3.4 to keep warning-free builds (#784).
- Update toml to 1.1.6, smallvec to 1.16.1, and uuid to 1.26.1 (#780).
- Upgrade the CI disk cleanup action to v2.0.0, including its input-injection fix, and use `preinstalled-runtimes` (#786).
- Refresh CI installation, linting, and CodeQL actions.

## v0.14.1 - 2026-09-12

- (no user-facing changes)

## v0.14.0 - 2026-09-12

### Features

- add `ecp update` and announce the 0.15 end of channel upgrades (#775)
- integrate value flow analysis with MCP, reviews, and edit hooks (#773)

### Bug Fixes

- count skipped sources once and replace overlay accounting (#776)

## v0.13.2 - 2026-09-11

### Features

- Print the full tool contract from `ecp admin mcp tools --format json` (#749).

### Dependencies

- Pin Tantivy to upstream commit `5ca39332002c2c87fb5d2abc707cf527b3319d42` (0.27 development) to use patched lru 0.18.3 and remove RUSTSEC-2026-0253. This is an unreleased upstream snapshot: https://github.com/quickwit-oss/tantivy/pull/3034.
- Update crossbeam-channel, toml, and CI actions since v0.13.1.

## v0.13.1 - 2026-09-05

### Bug Fixes

- an untracked file makes the tree dirty (#761)
- honour overlay suppression in exact and fuzzy lookup (#762)
- report the files the indexer left out instead of dropping them (#758)
- reset the parser after a cancelled parse (#759)
- require a single path component before joining onto a cache root (#755)
- bound the two lock waits that could still hang indexing (#754)
- confine repo-supplied hook reads to the repository (#756)
- stop the no-flock fallback running what a repo path spells (#753)
- retire sessions to a unique dir so a second --force is not fatal (#752)
- enumerate the effective config, not the --local scope (#751)
- seven defects from a read-only audit — repo config running code, and four silent wrong answers (#750)

### Performance

- stream git archive into tar instead of buffering it (#757)

## v0.13.0 - 2026-09-02

### Features

- expand the Rails routing DSL so `resources` reaches the graph (#741)

### Bug Fixes

- count callers and callees over Calls edges only (#740)
- scope a --graph query to the graph it names, and key the HEAD cache on the right worktree (#738)

## v0.12.1 - 2026-09-02

### Bug Fixes

- never publish or trust a tantivy index the writer did not commit (#736)

### Performance

- cut the fixed overhead every query pays, and the per-node waste in impact and find (#735)

## v0.12.0 - 2026-09-01

### Skills

The three bundled skill packs — `docs/skills/ecp` for Claude Code, plus the Codex
and Gemini samples — each carried a hand-maintained copy of the CLI verb list, and
all three had fallen behind. This release brings them level and gates them so they
cannot drift again. A package-manager install reads the copy embedded in the
binary, so this is the release that delivers the fixes.

- **`ecp heuristics` is documented for the first time.** Its three kinds (`saga`,
  `schema-bindings`, `event-mirrors`) reach the skill in the SKILL.md description
  and a new `_shared/cli/heuristics.md` reference card.
- **No skill file names a retired verb any more.** `ecp find-schema-bindings`,
  `ecp find-transaction-patterns` and `ecp find-event-mirrors` still run and still
  print their Deprecated notice, but an agent reading the pack no longer learns a
  retired entry point from it.
- **The Codex and Gemini packs gain `ecp path`, `ecp pattern`, `ecp processes` and
  `ecp heuristics`**; the Gemini pack also gains `ecp diff`. Both lose two entries
  the CLI stopped answering: an `ecp coverage` alias note and
  `ecp admin verify-resolver`.
- **`heuristics.md` drops the "Outbox deferred pending T5-33" claim.** Outbox
  detection shipped; `--saga-only` and `--outbox-only` split the two halves.
- **New `scripts/skill/check-cli-coverage.sh`, wired into CI.** It reads the clap
  command enum rather than a built binary, so it runs on a docs-only PR and knows
  about a verb that PR itself adds. It fails when a pack omits a live verb, names a
  deprecated one, or ships a reference card for a command that no longer exists.
  Replayed against the commits that introduced the drift, it flags each one on the
  very verb that commit added.

No behaviour change in the `ecp` binary.

## v0.11.0 - 2026-09-01

### Features

- ecp path <FROM> <TO> — the route between two symbols, not just the endpoints (#726)

### Bug Fixes

- Phase 05 4b routed scriptable hosts to jq; ONBOARDING.md 119 lines behind its sources (#728)

### Refactor

- two /simplify passes over the ecp path diff (#727)

## v0.10.2 - 2026-08-26

- (no user-facing changes)

## v0.10.1 - 2026-08-26

- (no user-facing changes)

## v0.10.0 - 2026-08-23

### Features

- add `ecp pattern` for statement-shape search (#711)
- five more locales, pt-BR ru hi fr de (#701)
- comparison and integration pages, six locales, 12 URLs to 60 (#700)

### Performance

- parallelize full-repo scans (#713)

## v0.9.3 - 2026-08-10

### Bug Fixes

- recover the file from a pre-upgrade entry instead of blanking it (#695)
## v0.9.2 - 2026-08-10

### Features

- prerender one page per locale and give crawlers something to read (#691)

### Bug Fixes

- stop naming a declaration HARD cannot have observed (#693)
## v0.9.1 - 2026-08-10

### Bug Fixes

- make session liveness mean the agent is still there (#689)
## v0.9.0 - 2026-08-09

### Bug Fixes

- identify a symbol by (file, name), not by name alone (#687)
- make HARD and SOFT concerns actually fire (#686)
- emit the cache hints 2026-07-28 requires on tools/list (#685)
## v0.8.9 - 2026-08-06

Two fixes you can observe, and an internals pass with no behaviour change.

### Changed behaviour

- **`ecp summary --repo <path>` / `ecp contracts --repo <path>` now index a
  path that was never indexed**, instead of failing with
  `path not in registry`. The graph-loading commands (`find`, `impact`,
  `inspect`) already did this through `auto_ensure`; the registry-backed
  readers went down a different code path and did not. A `--repo <name>` or
  `--repo @group` that resolves to nothing still fails — there is no directory
  to build from, and picking one would answer a directed query against the
  wrong repo. (#679)
- **`ecp usage --clear` now clears the MCP log too.** It used to remove
  `cli-calls.jsonl` and print `MCP calls.jsonl kept`, while `ecp usage` reads
  both by default — so clearing left the dashboard reporting the history you
  had just asked it to drop. Retention (`ecp admin gc`) reaches both files as
  well; `calls.jsonl` previously grew unbounded. (#681)

### Fixes

- **CLI telemetry records could interleave on disk.** The writer's own comment
  said a single `O_APPEND` write is atomic and needs no lock — correct, but it
  used `writeln!`, which issues one write for the record and another for the
  newline. A concurrent `ecp` between the two produced `{a}{b}` on one line.
  Measured before the fix: 45 of 1747 lines unparseable locally, 8% in the
  busiest repo. Such lines were skipped by `ecp usage` (undercounting) and kept
  forever by retention (they carry no readable timestamp, so nothing could age
  them out). The newline now travels in the same write, and unreadable lines
  are pruned. (#681)
- Windows absolute paths (`C:\repo`) parsed as registry names rather than
  paths, so `--repo C:\...` could never resolve. (#679)

### Internals

Six deepening refactors from an architecture review of the repo's churn hot
spots — no behaviour change intended, and none observed across 4187 tests:
the cypher pipeline gained per-stage seams (`execute_inner` 231 → 40 lines),
`GraphBuilder::build()` dropped 1106 → 580 lines with passes 1 and 2 extracted,
index-readiness policy moved behind a single `IndexNeed` seam that `main` and
`diff` had been encoding differently, two duplicated `NodeKind` name tables
were deleted in favour of the one `uid::compute` already hashes, `ecp impact`'s
symbol-mode envelope got the typed treatment its `--baseline` twin already had,
and Pass 1's node-ordering and UID-collision invariants became unit-testable.
(#680)

## v0.8.8 - 2026-08-05

A dependency release. The MCP server moves to the 2026-07-28 protocol SDK; no
commands, flags or output formats change.

### Dependencies

- **rmcp 2.2 → 3.1.0.** rmcp 3.0 tracks MCP 2026-07-28, whose one breaking
  change reaching this crate is SEP-2322 MRTR: `ServerHandler::call_tool`
  returns a `CallToolResponse` enum (`Complete` / `InputRequired` / `Task`)
  instead of `CallToolResult`. `ecp admin mcp serve` is spawn-mode only, so
  every call runs its subcommand to completion and resolves as `Complete`.

  **Existing MCP clients need no change.** Checked against a real
  2025-06-18 stdio session: a `tools/call` still comes back as plain
  `{"content":[…]}` with no `resultType` field, byte-identical to rmcp 2.2.
  Three dependabot PRs (#668, #670, #673) stalled on this bump because a
  lockfile-only update cannot carry the source migration. (#676)
- Full `cargo update`, including etoon 0.7.1, whose encoder collapses nested
  field groups and keyed tabular forms, so `--format toon` output gets smaller
  on its own. (#675)

### Refactor

- The two hand-rolled `OnceLock<Regex>` accessors now use `regex!` from
  regex 1.13, which expands to the same `static Lazy<Regex>` shape. Identical
  behaviour, less boilerplate. (#676)

## v0.8.7 - 2026-07-26

An internals release: six refactors that each collapse a rule the codebase was
keeping in several places by hand. No new commands or flags.

### Changed behaviour

- `ecp impact --baseline` output is now deterministic. Two runs of the same
  binary over the same tree used to order `changed_symbols` differently
  (the collection loops iterate hash maps), so diffing two `ecp` outputs was
  unreliable and an agent asking the same question twice got different answers.
  Same content, stable order. (#659)
- The `--prof` timing label `build.csr_assembly` is now `build.graph_assembly`.
  It spans more of the build than it used to, so a number compared against the
  old label would read as a regression that never happened. (#657)

### Refactor

- **Graph assembly** — `out_offsets`, `in_offsets`, `in_edge_idx`,
  `name_index`, `kind_offsets`, `kind_node_idx` and `node_flags` are derived:
  given the nodes and edges there is one correct value for each. That
  derivation lived only inside `GraphBuilder::build()`, so every test fixture
  reimplemented it by hand. `GraphAssembly::finish()` owns it now, and 48
  fixtures across 28 files declare symbols and edges instead of laying out
  index arrays. Fixtures built this way carry the indices a real graph has —
  several were previously exercising fallback paths production never takes,
  including the cypher benchmark. (#657)
- **Overlay traversal** — applying the L1 overlay (uncommitted edits) to a
  traversal was a three-step protocol written out five times across cypher and
  impact; missing a step answered from a graph nobody edited, silently.
  `MergedGraph` performs it once, behind `out_edges` / `in_edges` /
  `all_edges`. (#658, #661)
- **`impact --baseline` payload** — was a `serde_json::Value` that `ecp review`
  and `ecp dev pr-analyze` navigated by string key, the latter through its own
  hand-synced mirror structs. One typed declaration now serves both, so a
  renamed field is a compile error rather than a silent `unwrap_or("?")` in a
  risk calculation. (#659)
- **Language dispatch** — the cold-index path decided which parsers to build
  through a 37-field bool struct plus two match tables kept in sync by comment;
  a provider name with no arm was silently never constructed. Now a set of
  registry names, 141 lines lighter. The resolver's private extension list for
  fetch-shape extraction routes through the canonical table too. (#660)
- **CLI dispatch** — "does this command need a graph" was written three times
  in `main.rs`, and the first copy ended in a catch-all, so a new command that
  forgot an arm silently fell into graph loading. Two exhaustive accessors on
  `Commands` now hold it, and a new variant does not compile until it declares
  itself. (#662)

### Performance

- `MergedEdge::reason` is `#[inline]`: `run_bfs` calls it once per result node
  from the other crate, and only `release-dist` builds with LTO. (#661)
## v0.8.6 - 2026-07-24

### Refactor

- single provider registry — collapse 3 hand-synced dispatch tables (#649)
- single scalar/aggregate dispatch — unify the 3-way evaluator split (#653)
- extract build() passes 1.5-1.8 into named functions (#652)
- split five modes into impact/ submodules + fixture-based unit tests (#648)
## v0.8.5 - 2026-07-18

### Bug Fixes

- invalidate parser caches when framework tree-sitter queries change
- reject query shapes affected by the tree-sitter 0.26.11 sibling-anchor regression

### Performance

- add an end-to-end Cypher short-string projection benchmark for `compact_str` updates

## v0.8.4 - 2026-07-08

- (no user-facing changes)
## v0.8.3 - 2026-07-03

### Bug Fixes

- emit schema as Struct node so schema fields reach graph (#616)
- trust third-party tap before brew install in release smoke (#611)

### Performance

- scope --baseline pipeline to the diff's languages (#618)
## v0.8.2 - 2026-06-30

- (no user-facing changes)
## v0.8.1 - 2026-06-23

- (no user-facing changes)
## v0.8.0 - 2026-06-22

### Performance

- skip redundant rkyv re-validation + tighten contracts BM25 schema (#590)
## v0.7.1 - 2026-06-16

### Grammar

- Swift: re-vendored tree-sitter-swift 0.7.2 → 0.7.3 (#580). New syntax now
  parses cleanly (previously produced ERROR nodes that dropped the enclosing
  symbol): consume/discard operators, typed throws (`do throws(E)` /
  `func f() throws(E)`), `#if` directives inside type bodies,
  `nonisolated(unsafe)`/`nonisolated(nonsending)`, bracket-qualified nested
  type access, and double-optional `Type??` in lambda parameters.

### CI / Internal

- Make the `safe_exec` timeout tests portable to the new `windows-2025-vs2026`
  GitHub runner image (#579).
- Scope Dependabot to the root workspace; stop churn PRs against vendored
  grammar snapshots (#581).
## v0.7.0 - 2026-06-10

### Features

- pre-spawn plan query, lead pairs view, scale-audit fixes (P2-P4) (#562)
- agent_name identity bridge for agent-team peer-sync (#561)

### Bug Fixes

- audit batch — verb consolidation, --batch impact, self-heal gate, output slimming (#563)

### Performance

- L1 freshness gate — skip re-parse of unchanged dirty files (#567)

### Refactor

- simplify pass over the 0.7.0 diff — gate dedupe, Windows keys, heuristic-set lock (#568)
## v0.6.7 - 2026-06-10

### Features

- agent-dispatch tripwire — redirect structural queries to ecp (#559)
## v0.6.6 - 2026-06-10

### Features

- execute against the merged graph (root-cure 3/3) (#557)
- traverse the query-time OverlayView (root-cure 2/3) (#556)
- Fragment v2 + query-time OverlayView foundation (root-cure 1/3) (#555)
- self-flag incomplete caller sets on name-collision targets (#551)

### Bug Fixes

- untracked files enter the L1 overlay dirty set (#554)
- surface behind-HEAD staleness caveat on group verbs (#553)
- unbreak cross-repo selectors + thread staleness caveat through bm25 paths (#552)
## v0.6.5 - 2026-06-09

### Features

- Callable/Type/Data category labels + Calls-absence caveat (#548)
- EXISTS pattern + IS [NOT] NULL predicates, SQL-shape hints, exec_pattern fixes (#543)

### Bug Fixes

- classify unresolvable baseline/PR as user input (#544)

### Performance

- push WHERE prop-equality conjuncts into MATCH node patterns (#547)
- find-first DFS behind EXISTS + WillNeed readahead on graph mmap (#545)
## v0.6.4 - 2026-06-03

### Features

- **Build concurrency cap**: bound machine-wide simultaneous L2 rebuilds (`ECP_MAX_CONCURRENT_BUILDS`, env-aware default) so concurrent builds across repos can't saturate disk I/O and hang the host — most relevant on WSL2's vhdx. Gates only rebuilds; cache hits, warm-attach, and queries never queue.

### Bug Fixes

- usage_cmd aggregation fixtures used a fixed past date that aged out of the telemetry retention window, failing every PR's Test run (#534).

### Docs

- A/B-tuned the embedded `ecp` skill (`docs/skills/ecp/`) for agent usability (#532): question→verb map, anchors for `impact --literal` / `cypher`, no-fabrication rule on `found:false`. Ships via `ecp admin claude install skills`.

## v0.6.3 - 2026-06-01

### Bug Fixes

- strip Windows verbatim \?\ prefix from registry common_dir (#528)
## v0.6.2 - 2026-05-31

### Bug Fixes

- classify multi-assigned instance field as field-reassign, not uid-collision (#525)
- try next-best sibling instead of giving up on the newest (#522)
- close symbol-extraction gaps across 8 languages (#520)
- warn on unknown property name instead of silent 0 rows (#521)

### Refactor

- filter unknown cypher props before sort/dedup (#523)

### Chore

- make `ecp impact --file` the primary flag, keep `--file_path` as alias (#526)

## v0.6.1 - 2026-05-30

### Features

- SQL-in-string → code→table edges (QueriesTable) (#515)
- list-repos as narrowed alias of `ecp summary` (#495)

### Bug Fixes

- drop stale gnx name + trim product skills (#518)
- capture namespace import `import * as ns` as RawImport (#513)
- re-wire --dump-resolver + fix WarmAttach race breaking diff on fresh baselines (#488)

### Performance

- use ReloadPolicy::Manual for cold-open BM25 query (#517)

## v0.6.0 - 2026-05-29

### Features

- raise ecp adoption — reflex-first skill, daily update probe, Windows home, doctor color, slimmer help (#505)
- optional `result` caveat field for unreliable query answers (#504)

### Bug Fixes

- expand Rust crate::/self::/super:: import paths in Tier 2 (#503)
- inline node-property map filters all known properties (#502)
- gate warm-attach on sibling commit distance (#501)
## v0.5.4 - 2026-05-28

### Features

- capture class fields as Property nodes (#499)
- emit C enum constants + Go defined types as graph nodes (#498)
- clean wipe — kill daemons, drop empty shells, warn on stale backups (#494)
- user-input error classification (#493)
- backtick-quoted identifier (Neo4j-compat) (#492)
- diagnosable failures + ephemeral cwd bucket (#491)
- --clear flag to delete CLI telemetry log (#486)
- self-delete binary + rename --host to --agent + README install/uninstall (#485)

### Bug Fixes

- skip index --fix in non-git dirs to prevent OOM (#487)

### Performance

- build tantivy uid→idx map for matched subset only (#497)
## v0.5.3 - 2026-05-27

### Features

- ecp usage — CLI usage dashboard + telemetry instrumentation (#481)
- surface L1 overlay symbols so uncommitted edits are findable (#480)

### Bug Fixes

- bound the registry flock so a dead holder can't freeze the machine (#475)
- cross-repo graph loads skip version check; PathLiteral precision; schema impact_traversal (#473)
- sweep orphan .tmp + prune ghost registry entries (#474)
- npm trusted publishing (OIDC) + README + idempotent re-runs (#472)

### Performance

- parse dirty files once, build only the needed providers (#479)

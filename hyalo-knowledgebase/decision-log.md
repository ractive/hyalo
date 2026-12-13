---
title: Decision Log
type: decisions
date: 2026-03-20
tags:
  - decisions
  - architecture
status: reference
---

# Decision Log

## DEC-331: Named output contracts preserve the existing JSON wire format (2026-09-07)

**Decision:** Every command result is a named serializable struct, or a collection
of named result items. Fixed fields use concrete Rust types; only authored
frontmatter values retain a documented dynamic JSON value. Shared envelope
metadata and ordinary errors have typed contracts, including the singular `hint`
error field. Optional fields distinguish omission from explicit JSON `null`.

`check-typed-output` parses production command modules and rejects `json!` calls,
while excluding actual test-only syntax. The serialization boundary retains
alphabetical object ordering and the existing directory-hoist and file-counter
conventions. The pi manifest gate also compares the canonical, root and embedded
package versions with the Cargo workspace; the Codex plugin version is independent
(amended by DEC-340: the plugin now follows the workspace version).

**Why:** Named contracts make field changes reviewable and prepare iteration 287's
TypeScript API. They do not prove semantic correctness. Iteration 285 compares
original renderer logic against the new structs on integration-suite fixtures,
preserves the existing snapshots, and archives temporary parity shims and their
execution evidence before removing them. See
[[iterations/iteration-285-typed-output-structs]] and
[[research/stability-retrospective-2026-09-06]].

## DEC-327: Codex skills and plugin share one canonical package (2026-09-06)

**Decision:** Ship Codex skills in `plugins/hyalo/skills/` and mirror them inside
the CLI crate for embedding. `check-codex-package` verifies both directions and
metadata; `sync-codex-package` refreshes the mirror. The plugin has its own version
(amended by DEC-340: the plugin now follows the workspace version).

`init --codex` installs project skills and managed `AGENTS.md` guidance.
`init --codex --codex-plugin` uses the separately installed plugin and removes
managed local copies to avoid duplicate discovery. Neither changes global Codex
settings. Deinit removes only managed project artifacts. Runtime integrations
continue to invoke the existing CLI; MCP tools and hooks remain out of scope.

**Why:** Share established workflows across projects without duplicating their
maintenance, retain project-local installation for clients without plugin support,
and keep `cargo package` independent of files outside the crate. Live Codex
installation, update, and discovery verification follow the Pi package precedent.
See [[iterations/iteration-288-codex-integration]].

## DEC-328: A shared concept needs parity and boundary fixtures (2026-09-06)

**Decision:** When fixing behavior exposed through several paths, extend the existing
fixture across the relevant paths and include the nearest valid and invalid input
neighbors. Share the semantic function and inputs where appropriate; preserve separate
syntax-specific rewrite implementations where their byte-preservation needs differ.
An intentional default change records its before/after consumer behavior.

Use the existing four guard families: semantic parity (selectors, disk/index,
reader/rewrite and cross-command counts); mutation round-trip/protected bytes;
output-family contracts (text/JSON facts, single/batch shape and one complete JSON error
stream); literal shipped-recipe execution and safety. Recipe checks must inspect the
actual example, not silently add dry-run and thereby conceal an unsafe example.
This adds no acceptance-criteria framework and no new public flags.

**Why:** [[research/stability-retrospective-2026-09-06]] classifies 232 report observations,
including 138 real-defect observations. Its six-area audit finds 23 direct alternate-path
divergences, but also counterexamples: DEC-293's wrong fence rule was already shared;
the single/batch move results were already typed; an optional emitted target cannot
force missing planning to happen. A passing original reproducer, a shared helper or a
serializable struct therefore establishes less than full semantic correctness.

Typed final output contracts remain useful preparation for iteration 287, with the
compatibility scope of iteration 285 preserved. They do not replace parity tests or
justify claiming that all output/help defects arose from ad-hoc JSON. The retrospective's
release recommendations do not reorder the owner's execution queue or authorize a release.

## DEC-001: CLI Flag Style (2026-03-20)

**Decision:** Use idiomatic `--flag` style with clap subcommands, not Obsidian's `key=value` style.

**Why:** AI agents generate CLI calls — standard flag syntax is universally supported across all agent frameworks and shell environments.

## DEC-002: `--dir` Instead of Vault Concept (2026-03-20)

**Decision:** Accept `--dir <path>` global option (defaults to `.`) to specify the working directory. No vault registry, no vault names.

**Why:** Self-contained tool. No application state, no config files to manage. Just point at a directory.

## DEC-003: ~~`--path` for File Targeting~~ (2026-03-20) — SUPERSEDED by DEC-018

**Decision:** ~~Single `--path` flag for all file targeting.~~ Replaced by `--file` (single file) and `--glob` (pattern). See [[decision-log]].

The following still applies: always relative to `--dir`, always requires `.md` extension, no fuzzy wikilink-style name resolution. Leading `./` is tolerated and normalized. Missing `.md` triggers a helpful error with a hint.

## DEC-004: Output Formats — JSON Default, Text for Humans (2026-03-20)

**Decision:** Global `--format` option on all commands. Two formats: `json` (default) and `text`. No YAML output format.

**Why:** JSON is what AI agents parse. Text is for human debugging. YAML adds complexity with little value — frontmatter is already readable via `text`. Can be added later if needed.

## DEC-005: Structured Error Output (2026-03-20)

**Decision:** Errors go to stderr, with non-zero exit code. Error format matches `--format`:
- JSON (default): `{"error": "...", "path": "...", "hint": "...", "cause": "..."}`
- Text: plain human-readable message

Fields (`path`, `hint`, `cause`) are omitted when not applicable. The `cause` field carries the underlying OS/library error (e.g. "permission denied", "disk full").

**Why:** AI agents need parseable errors to react programmatically. The `hint` field enables self-correction (e.g. suggesting `.md` extension). The `cause` field surfaces the actual system error without the agent needing to guess.

## DEC-006: Frontmatter Rewrite on Mutation (2026-03-20)

**Decision:** Use serde_yaml_ng for both reading and writing frontmatter. Full rewrite of the YAML block on `set`/`remove` — no formatting preservation.

**Why:** serde_yaml_ng cannot preserve formatting (comments, quoting style, blank lines). Obsidian itself rewrites frontmatter on save. The files are machine-managed. Keeps the implementation simple. Can revisit if hand-edited YAML preservation becomes important.

**Superseded by [[decision-log#DEC-080: frontmatter writes splice per-key line spans instead of re-serializing (2026-08-23)]] (iter-214):** "hand-edited YAML preservation"
did become important — a one-key change rewrote 116 of 198 lines on a real
GitHub Docs file. Formatting is now preserved by splicing per-key line spans
in the write path; the parser choice in this decision is unaffected.

## DEC-007: serde_yaml_ng over serde_yaml (2026-03-20)

**Decision:** Use `serde_yaml_ng` 0.10 instead of the deprecated `serde_yaml` 0.9.

**Why:** dtolnay archived `serde_yaml` — no further fixes. `serde_yaml_ng` is the community-endorsed fork with active maintenance and a drop-in API. Avoid `serde_yml` (RUSTSEC-2025-0068: unsound, causes segfaults). `serde_norway` was considered but has less community endorsement.

## DEC-008: Sandbox --dir with Path Traversal Rejection (2026-03-20)

**Decision:** `resolve_file` rejects absolute paths, backslash-prefixed paths, and any path containing `..` segments. Operations are sandboxed to `--dir`.

**Why:** Without this, `property set --path ../../../etc/important.md` could write outside the intended directory. Since `property set`/`remove` are mutation commands, this is a security boundary.

## DEC-009: Unclosed Frontmatter is an Error (2026-03-20)

**Decision:** `Document::parse` returns an error when a file starts with `---` but has no closing `---` delimiter. The streaming `read_frontmatter` reader also enforces a 100-line / 8KB budget.

**Why:** Silently treating unclosed frontmatter as "no frontmatter" would cause `property set` to write a new `---` block on top, leaving the original opening `---` in the body — corrupting the file. Failing early is safer than silent corruption.

## DEC-010: Forward-Slash Path Normalization (2026-03-20)

**Decision:** All relative paths in output and glob matching use forward slashes (`/`), even on Windows.

**Why:** `std::path::Path::to_string_lossy()` uses `\` on Windows, which breaks glob patterns and produces inconsistent JSON output across platforms. Forward slashes work on all OSes.

## DEC-011: Custom Streaming Scanner over pulldown-cmark (2026-03-20)

**Decision:** Implement a custom line-by-line streaming scanner instead of using `pulldown-cmark` or another markdown parser.

**Why:** Streams line by line with only one line buffered at a time. Supports early abort via callback pattern (`ScanAction::Stop`). No full-body buffering. Reusable for links, tags, and tasks across iterations 2-4. We fully control Obsidian-specific syntax handling (`[[wikilinks]]`, `![[embeds]]`, `%%comments%%`). No external dependency.

## DEC-012: Callback-Based Scanner with ScanAction (2026-03-20)

**Decision:** The scanner uses a visitor/callback pattern where the caller provides a closure. The closure returns `ScanAction::Continue` or `ScanAction::Stop` to control flow.

**Why:** Keeps the scanner generic — different extraction tasks (links, tags, tasks) provide different visitors. Early abort is useful for queries like "find the first N matches" without scanning entire files.

## DEC-013: Defer backlinks/orphans/deadends to Indexing (2026-03-20)

**Decision:** `backlinks`, `orphans`, and `deadends` commands are deferred to the indexing iteration, not included in iteration 2.

**Why:** These commands require scanning all files in the vault per invocation. Without an index, they would be O(n²) — each call walks every file. The indexing iteration will provide SQLite-backed lookups that make these queries efficient.

## DEC-014: Simple Direct Link Resolution (2026-03-20)

**Decision:** `[[foo]]` resolves via direct filesystem probes: check `foo` then `foo.md` relative to the vault root. No shortest-path search, no case-insensitive matching. Path-qualified links (`[[sub/foo]]`) use exact match.

**Why:** Keeps resolution simple and predictable for the initial implementation. Full Obsidian-style shortest-path and case-insensitive resolution is deferred to the indexing iteration.

## DEC-015: %%comments%% Deferred as Known Limitation (2026-03-20)

**Decision:** Obsidian `%%comment%%` blocks are not yet handled by the scanner. Links inside comments will be incorrectly extracted.

**Why:** Adding comment tracking is straightforward (similar to fenced code block tracking) but wasn't needed for the initial link implementation. Documented as a known limitation. Can be added to the scanner in a future iteration since we control all the code.

**Update (2026-03-21):** Resolved in iteration 10. Both block (`%%...%%`) and inline (`%%text%%`) comments are now tracked by the scanner.

## DEC-016: Single-File Only for `links` and `unresolved` Commands (2026-03-20)

**Decision:** Both `links` and `unresolved` require exactly one file via `--file`. No vault-wide mode, no glob support.

**Why:** AI agents work on one file at a time. Vault-wide link dumps are expensive (full directory walk + every file read) and produce bulk data that's hard to act on. If the agent needs links from multiple files, it calls the command per file. Bulk graph operations (backlinks, orphans) belong in a future indexed command.

## DEC-017: Minimal Link Object — target, path, label (2026-03-20)

**Decision:** The link output object contains only three fields: `target` (raw text as written), `path` (resolved file path or null), `label` (display text or null).

**Why:** Fields like `style`, `line`, `is_embed`, `heading`, `block_ref` are parser internals. An AI agent needs to know where a link points and what it's called, not how the syntax was written. Start minimal, add fields later only when a concrete use case emerges.

## DEC-018: `--file` and `--glob` as the Two File-Targeting Flags (2026-03-20)

**Decision:** All commands use exactly one of two flags for file targeting:
- `--file` — exactly one file (e.g. `property read --file note.md`, `links --file note.md`)
- `--glob` — a glob pattern matching multiple files (e.g. `properties --glob "research/*.md"`)

The old `--path` flag is retired. Both flags are always relative to `--dir` and require `.md` extension.

**Why:** `--path` was ambiguous — it could mean a single file, a directory, or a glob pattern depending on context. `--file` signals "exactly one file" and `--glob` signals "pattern matching multiple files". This is self-documenting and consistent with conventions in tools like ripgrep and fd. Supersedes the original DEC-003 `--path` convention.

## DEC-019: Link Targets Must Be Resolved Paths (2026-03-20)

**Decision:** The link object includes `path` — the file path relative to `--dir` that the link resolves to, or `null` for broken links. The raw `target` field preserves the original text as written.

**Why:** AI agents work with file paths, not Obsidian note names. `[[My Note]]` is meaningless to an agent — it needs `notes/my-note.md` to open the file. Both fields are needed: `path` for navigation, `target` for display and search/replace in the source file.

## DEC-020: Frontmatter-Only Tags — No Inline `#tag` Support (2026-03-20)

**Decision:** Tag commands only read and write the `tags` property in YAML frontmatter. Inline `#tags` in the markdown body are not extracted, searched, or modified.

**Why:** Frontmatter tags are structured data — a YAML list that can be reliably parsed, added to, and removed from. Inline `#tags` are embedded in prose, making extraction ambiguous (code blocks, URLs, headings with `#`) and modification risky (could corrupt surrounding text). Frontmatter tags are also what Obsidian uses for programmatic tag management. If inline tag extraction is needed later, it can be added as a separate read-only feature.

## DEC-021: Tasks Are File-Scoped Only (2026-03-20) — SUPERSEDED

**Original decision:** All task commands require `--file`. No vault-wide task listing.

**Why (original):** Tasks live in the markdown body, so vault-wide task search requires reading the full content of every file — not just frontmatter. Without an index, this is O(n) full-file reads per invocation.

**Superseded by:** Iteration 9 introduced vault-wide and glob-scoped task support (`--file`, `--glob`, or no scope flag). The multi-visitor scanner ([[decision-log#DEC-028: Multi-Visitor Scanner Architecture (2026-03-21)]]) made this feasible — each file is opened exactly once regardless of how many data dimensions are collected. Vault-wide tasks are now consistent with the tags API and give LLM agents a single-call way to find all open work.

## DEC-022: Tags Support Vault-Wide Operations Without Index (2026-03-20)

**Decision:** Tag commands (`tags`, `tag find`, `tag add`, `tag remove`) support vault-wide and glob-scoped operations without requiring an index. They scan all matching files on each invocation.

**Why:** Tags live in frontmatter, which is at most ~8KB per file and can be read without buffering the body. The existing `read_frontmatter` streaming reader stops at the closing `---`. For a 1000-file vault, this means reading ~8MB of data at most — well within acceptable latency. Pre-filtering optimizations (byte-level `tags:` search before YAML parse) can be explored if benchmarks show need. This is fundamentally different from vault-wide task search (DEC-021), which requires reading entire file contents.

## DEC-023: Split `properties`/`tags` into `summary` + `list` Subcommands (2026-03-21)

**Context:** The `properties` and `tags` commands each produced a single aggregate output (unique names with counts). There was no way to get per-file detail — which file has which properties or tags. Adding `--file`/`--glob` to the top-level commands overloaded a single output shape, making it unclear whether the output was aggregate or per-file.

**Decision:** Split both commands into two subcommands:
- `summary` (default) — aggregate unique names with types/counts, same as the original output
- `list` — per-file detail, each file with its property key/value pairs or tags array

The `summary` subcommand is the default, so `hyalo properties` and `hyalo tags` without a subcommand still produce the same aggregate output as before. The `--file`/`--glob` flags move to the subcommand level.

**Consequences:**
- No breaking change for callers that used `hyalo properties` or `hyalo tags` without flags — they get `summary` by default
- Callers that used `--file`/`--glob` at the top level must now place them after the subcommand name (e.g. `hyalo properties list --glob '*.md'`)
- Consistent CLI model: both `properties` and `tags` follow the same `summary`/`list` pattern
- Shared helpers extracted to avoid duplicating file-discovery logic between the two command groups

## DEC-024: Outline Command — Section-Aware Structural Extraction (2026-03-21)

**Context:** An LLM needs to understand a document's structure without reading it in full. Existing commands answer narrow questions (`properties` → metadata, `tags` → categorization, `links` → flat reference list), but none give the structural skeleton: what sections exist, what each section references, and whether work is complete.

**Decision:** Add an `outline` command that extracts per-section structure:
- **Headings** with level, text, and line number — the document skeleton
- **Frontmatter properties with names, types, and values** — matching the `properties list` shape
- **Tags** — list of tag strings from frontmatter
- **Wikilinks per section** — which section references what (not just "file has links")
- **Task counts per section** — `total`/`done` per section; `tasks` field omitted (not null) when section has no tasks
- **Code block languages per section** — content type hints

Content before the first heading gets a synthetic `level: 0` section (only if non-empty). ATX headings only — no setext.

Supports `--file`, `--glob`, and vault-wide mode (unlike `links` which is single-file per DEC-016) because outline output is lightweight.

**Why:** This gives an LLM a "table of contents with context" — enough to navigate, decide where to edit, and assess completeness without reading the full body. Each piece of enrichment (links, tasks, code blocks) answers a question an LLM would otherwise need a separate command call or full file read for.

**Consequences:**
- Scanner gains heading extraction capability (ATX headings outside code blocks)
- New section-aware accumulator pattern for attributing links/tasks/code blocks to their enclosing section
- Multi-file outline produces an array — consistent with `properties list` and `tags list` output shape

## DEC-025: Typed Structs for JSON Output (2026-03-21)

**Context:** All commands built JSON output dynamically using `serde_json::json!()` macros and manual `serde_json::Map` construction. Shapes were implicit — defined only by the code that constructed them and the tests that parsed them. The outline command needed to reuse the same property and tag shapes as existing commands.

**Decision:** Introduce `crates/hyalo-core/src/types.rs` with `#[derive(Serialize)]` structs for all JSON output shapes. Refactor all existing commands to construct typed structs instead of ad-hoc `json!()` values. Add `format_output<T: Serialize>()` to `output.rs` as the standard serialization path.

**Types introduced:** `PropertyInfo`, `FileProperties`, `PropertySummaryEntry`, `PropertyRemoved`, `PropertyFindResult`, `PropertyMutationResult`, `FileTags`, `TagSummary`, `TagSummaryEntry`, `TagFindResult`, `TagMutationResult`, `LinkInfo`, `FileLinks`, `FileOutline`, `OutlineSection`, `TaskCount`.

**Why:** Typed structs guarantee that the outline command's `properties` and `tags` fields are structurally identical to what `properties list` and `tags list` produce — the compiler enforces it. Also removes the `build_find_json` / `build_list_mutation_json` generic helpers that used dynamic key names, replacing them with specific structs per command.

**Consequences:**
- JSON output is now compiler-verified — shape mismatches are caught at build time
- New commands can reuse existing types instead of guessing the right `json!()` shape
- Removed ~50 lines of generic JSON-building helpers from `commands/mod.rs`

## DEC-026: Glob `*` Must Not Cross Path Separators (2026-03-21)

**Context:** The `globset` crate's `Glob::new()` defaults to letting `*` match across `/` path separators. This means `*.md` matched `sub/nested.md`, which contradicts standard shell glob semantics and surprises users expecting `*` to match within a single directory only.

**Decision:** Use `GlobBuilder::literal_separator(true)` when compiling glob patterns in `match_glob()`. This makes `*` match only within a single directory component. Use `**` for recursive matching across directories.

**Why:** Standard shell behavior — `*.md` should match `note.md` but not `sub/note.md`. Users familiar with any shell, ripgrep, fd, or .gitignore expect this. The previous behavior made `--glob "*.md"` equivalent to `--glob "**/*.md"`, removing the ability to scope to a single directory level.

## DEC-027: jq Filters via `jaq` for Text Output (2026-03-21)

**Context:** All commands support `--format text` but prior to iteration 7, text output was produced by a generic key=value formatter that was unreadable for nested/typed data (e.g. `properties: [{name=title, type=text, value=My Note}]`).

**Decision:** Use the `jaq` crate (pure-Rust jq interpreter) to transform `serde_json::Value` to human-readable text. Each output type gets a `&'static str` jq filter constant. The filter is looked up by sorting the JSON object's top-level keys into a comma-joined "key signature". Unknown shapes fall back to generic key: value formatting.

**Why jaq:**
- jq is purpose-built for JSON→text transformation with string interpolation, conditionals, and array iteration
- Pure Rust — no C deps, no subprocess, fast startup
- Filters are `&'static str` — changing text format = editing one string constant, no Rust recompile of business logic needed
- Standard language — no custom DSL to learn or maintain

**Tradeoffs:**
- Filter re-compilation on every call (acceptable for a CLI tool; no daemon/server use case)
- Raw string delimiter collision: `"#" * .level` in jq requires `r##"..."##` instead of `r#"..."#` in Rust 2024 edition
- Filter strings must be tested carefully — jq syntax errors produce `None` and fall back to generic format silently

**Stable versions used:** `jaq-core = "2.2.1"`, `jaq-json = "1.1.3"` (with `serde_json` feature), `jaq-std = "2.1.2"`.

## DEC-028: Multi-Visitor Scanner Architecture (2026-03-21)

**Context:** The outline command opened each file twice (once for frontmatter, once for body scanning). The summary command would need even more passes per file (frontmatter + task counting + metadata). For a vault with hundreds of files this becomes a bottleneck.

**Decision:** Introduce a `FileVisitor` trait in `scanner.rs` with callbacks for `on_frontmatter`, `on_body_line`, `on_code_fence_open`, and `on_code_fence_close`. A new `scan_file_multi` function drives multiple visitors in a single pass per file, tracking which visitors are still active. Visitors can signal `ScanAction::Stop` to opt out early.

**Key optimization:** If all registered visitors only need frontmatter (i.e. they all return `Stop` from `on_frontmatter` or have `needs_body() == false`), the file body is never read. This makes frontmatter-only queries (like `properties summary`) pay zero cost for body scanning.

**Concrete visitors:**
- `FrontmatterCollector` — captures parsed YAML `BTreeMap<String, Value>`
- `TaskCollector` / `TaskCounter` — collect or count task checkboxes
- `SectionScanner` — builds outline sections with headings, links, tasks, code blocks

**Tradeoffs:**
- Small overhead of `active: Vec<bool>` per scan call — negligible vs I/O
- Visitors receive raw body lines (not inline-code-stripped) — callers that need cleaned text call `strip_inline_code` themselves
- Frontmatter is always parsed with `serde_yaml_ng` even if no visitor needs it — overhead is negligible vs the file open syscall

## DEC-029: Summary Command — Single-Call Vault Overview (2026-03-21)

**Decision:** Add `hyalo summary [--glob G] [--recent N]` that returns a `VaultSummary` aggregating file counts (by directory), property summary, tag summary, status grouping, task counts, and recently modified files — all in one pass per file using the multi-visitor scanner.

**Why:** Agents and users need a quick orientation command before drilling down. A single `summary` call replaces what would otherwise require 4-5 separate commands (`properties summary`, `tags summary`, `tasks`, file listing, outline).

## DEC-030: Glob UX Fix on Bare `properties`/`tags` (2026-03-21)

**Decision:** Add `--file`/`--glob` args to the top-level `Commands::Properties` and `Commands::Tags` enum variants, forwarded to the default summary action. This means `hyalo properties --glob 'backlog/*.md'` works without needing the explicit `hyalo properties summary --glob ...`.

**Why:** In dogfooding, typing `hyalo properties --glob ...` felt natural but previously required `hyalo properties summary --glob ...`. The extra `summary` subcommand was friction for the most common use case.

## DEC-031: Discoverable Drill-Down Hints Architecture (2026-03-22)

**Context:** After building summary, outline, and tags commands, dogfooding revealed that LLM agents (and humans) had no way to discover follow-up commands from output alone. An agent seeing "rust: 7 files" in tags summary had to already know `hyalo tag find --name rust` exists. This is the CLI equivalent of the HATEOAS problem in REST APIs. See [[backlog/done/discoverable-drill-down-commands]] for the original backlog item.

**Decision:** Add a hint system with these architectural choices:

1. **Concrete-only hints (no templates):** Every hint is a fully executable command string. No `<placeholder>` syntax. An LLM agent can execute hints verbatim without interpolation, eliminating hallucination risk from template filling.

2. **Opt-in `--hints` flag:** Hints are off by default. This keeps default output backward-compatible and clean for scripting. Chosen over `--no-hints` (opt-out) because hints add noise for most programmatic consumers.

3. **JSON envelope `{"data": ..., "hints": [...]}`:** When `--hints` is active, the original output is wrapped in an envelope. The `data` field contains the unmodified original output; `hints` is a flat string array of commands. This avoids polluting existing output types with hint fields.

4. **Suppress when `--jq` is active:** If the user passes `--jq`, they are doing custom extraction and the envelope would break their filter. Hints are silently suppressed.

5. **State-aware hint generation:** `generate_hints()` inspects the actual serialized output data — which tags appear, which properties exist, what counts are highest — and produces relevant commands. This is not a static lookup table; hints adapt to the data.

**Why these tradeoffs:**
- Concrete hints are safer than templates for automated agents but cannot cover every possible drill-down (only the most useful ones). Acceptable because the goal is discoverability, not exhaustive API documentation.
- The JSON envelope adds one level of nesting but keeps the `data` field structurally identical to non-hint output. Callers that don't use `--hints` see zero change.
- Flag propagation (`--dir`, `--glob`) in hints ensures suggested commands work in the caller's current context without manual flag copying.

**Consequences:**
- New `crates/hyalo-cli/src/hints.rs` module with `HintSource`, `HintContext`, and `generate_hints()` function
- New `format_with_hints()` in `crates/hyalo-cli/src/output.rs` alongside existing `format_output()`
- 37 unit tests + 14 e2e tests covering hint generation and flag interactions
- Found and fixed tags summary sort bug during dogfooding (hints were showing alphabetically-first tags instead of most-used)

## DEC-032: ~~YAML Parse Errors Are Hard Errors~~ (2026-03-23) — UPDATED iter-35: read-only commands skip malformed files

**Context:** The codebase had two scan paths for reading markdown files: `read_frontmatter_from_reader` (used by `properties`, `tags`, mutation commands) and `scan_reader_multi` (used by `find`, `summary`, task extraction). The former propagated YAML parse errors via `?`; the latter silently swallowed them with `unwrap_or_default()`, returning an empty property map for malformed frontmatter. This inconsistency meant `hyalo find` would silently skip broken files while `hyalo properties` would warn about them.

**Decision:** Both paths now treat malformed YAML frontmatter as a hard error, propagating via `anyhow::Context("failed to parse YAML frontmatter")`. Commands that want graceful degradation (like `properties summary`) catch the error at the command level using `is_parse_error()` and emit a warning — but the scanner itself always surfaces the error.

**Why:** Silent data loss is worse than a noisy error. A user with a broken frontmatter file should learn about it immediately, not wonder why `find --property status=planned` returns fewer results than expected. Commands that aggregate across many files can opt into graceful skip at their own level.

**Consequences:**
- `scan_reader_multi` now returns `Err` on malformed YAML (was `Ok` with empty props)
- `scan_reader` / `scan_file` (closure-based API) now delegates to `scan_reader_multi` via a `ClosureVisitor` wrapper, unifying the two code paths
- The old 80-line `scan_reader` implementation and its dependency on `frontmatter::skip_frontmatter` are removed
- All read-only commands (`find`, `summary`, `properties`, `tags`) gracefully skip files with malformed YAML: emit a warning to stderr and continue (iter-35 extended this from `properties`/`tags` to `find`/`summary`)
- Mutation commands (`set`, `remove`, `append`) still fail hard on malformed YAML — safe, since silent corruption would be worse

## DEC-033: Advanced Filter Syntax for iter-36 (2026-03-25)

**Context:** `hyalo find` supported existence checks (`--property K`) and comparison operators but had no way to express absence, substring/regex matches on property values, or dynamic section headings. `--section` required exact whole-string match, making it brittle for headings with date/counter suffixes (e.g. `## DEC-031: ... (2026-03-22)`).

**Decisions:**

1. **Property absence: `--property '!K'`** — Chosen over a separate `--no-property` flag because it is composable with the existing `--property` repetition and consistent with the `!=` operator. The `!` prefix is unambiguous since property names cannot start with `!` in YAML.

2. **Property value regex: `--property 'K~=pattern'` / `'K~=/pattern/flags'`** — The `~=` operator was chosen to parallel CSS attribute selector and existing tool conventions while being visually distinct from `=` and `!=`. Bare `K~=foo` is unanchored regex (contains semantics). For list properties, matches if any element matches. The `i` flag enables case-insensitive matching, consistent with how `--regexp` works on body content. Substring match was not added as a separate operator since `~=foo` already provides it.

3. **Section substring default** — `--section` changed from exact whole-string to case-insensitive substring (contains) matching. This is backwards-compatible in practice: any query that previously matched will still match (exact match is a subset of substring match). Power users can use `--section '~=/regex/'` for regex. Level pinning (`## Foo`) continues to work with substring.

4. **Glob negation: `!pattern`** — Follows ripgrep convention (`--glob '!pattern'`). Simpler than adding a separate `--exclude` flag; consistent with rg muscle memory.

**Consequences:**
- `PropertyFilter` gained `Absent` and `Regex` variants
- `SectionFilter` gained a `Regex` variant and changed its default match mode from `Exact` to `Contains`
- `match_glob()` checks for `!` prefix and inverts the match result
- Help text and COOKBOOK updated with examples for all four operators

## DEC-034: Subcommand Groups for `properties` and `tags` (2026-03-25)

**Context:** `hyalo properties` and `hyalo tags` were leaf commands that only showed aggregate summaries. Iteration 37 adds bulk rename operations (`properties rename`, `tags rename`). Rather than adding top-level `rename-property` / `rename-tag` commands, the existing commands were restructured as subcommand groups.

**Decisions:**

1. **Explicit `summary` subcommand** — `hyalo properties summary` / `hyalo tags summary` replace the implicit summary behavior. Bare `hyalo properties` / `hyalo tags` now show help text listing available subcommands.

2. **No backward compatibility shim** — Breaking change accepted since hyalo has no external users yet. The `summary` subcommand makes the CLI more discoverable (you can see all available operations under `hyalo properties help`).

3. **Rename uses `--from`/`--to` flags** — `hyalo properties rename --from old --to new` rather than positional arguments. Flags are more explicit and harder to get wrong.

4. **Property rename skips conflicts** — If the target key already exists on a file, the file is skipped and reported in a `conflicts` array. This prevents silent data loss.

5. **Tag rename is atomic per-file** — If the new tag already exists on a file, only the old tag is removed (no duplicate). This ensures idempotent behavior.

**Consequences:**
- All existing `hyalo properties` / `hyalo tags` calls (e2e tests, SKILL.md, CLAUDE.md examples, hint generation) updated to `properties summary` / `tags summary`
- `PropertiesAction` and `TagsAction` subcommand enums added to the CLI
- Rename results include `modified`, `skipped`, and (for properties) `conflicts` arrays

## DEC-035: No LLM Prompt Injection Mitigation in CLI Output (2026-03-27)

**Context:** During the security hardening phase (iter-50), we evaluated whether hyalo's CLI output could be exploited for LLM prompt injection — e.g., an attacker embedding malicious instructions in YAML frontmatter values, markdown body content, filenames, or section headings that Claude would then follow when consuming hyalo's output.

**Decision:** No action taken. This is not a hyalo-specific problem and no hyalo-specific mitigation is warranted.

**Why:**

1. **Not tool-specific.** Every tool that feeds file content into an LLM context has the identical attack surface — `cat`, `grep`, `git diff`, the built-in `Read` tool, etc. Hyalo is no different.

2. **Sanitization would be counterproductive.** Stripping patterns like "ignore previous instructions" from legitimate documentation would degrade the tool's core purpose (making vault content available to the user and their LLM).

3. **Sanitization would be fragile.** Any blocklist approach is an arms race against creative prompt formulations. It provides a false sense of security while breaking valid content.

4. **Hyalo's JSON output is a partial natural defense.** Structured JSON with named fields makes it harder for an LLM to confuse data with instructions compared to raw freeform text output.

5. **The problem belongs to the LLM layer.** Distinguishing instructions from data is the LLM's responsibility, not the tool's. Claude already has system-level instructions and tool-result tagging to help with this.

**Consequences:**
- No output sanitization, escaping, or filtering added to hyalo
- If hyalo ever adds a server mode (MCP server, HTTP API) serving vault content to remote/untrusted clients, this decision should be revisited — trust boundaries change in that scenario

## DEC-036: Orphan vs Dead-End Terminology (2026-03-29)

**Context:** During v0.6.0 dogfood tidy across 3 external repos, the `summary` command's orphan count (25 in vscode-docs) diverged from a `find --fields backlinks` query filtering for zero backlinks (56 files). Investigation revealed `summary` defines orphans as files with **no inbound AND no outbound links** (fully isolated), matching Obsidian Graph View and Foam. The backlinks-based query finds files with **no inbound links** (unreachable), matching the Wikipedia/SEO definition.

Research across tools:
- **Wikipedia/SEO** (older, broader): orphan = no inbound links; dead-end = no outbound links
- **Obsidian Graph View / Foam / Logseq**: orphan = no links in either direction (isolated)

**Decision:** Keep hyalo's orphan definition as-is (no inbound AND no outbound = fully isolated, consistent with Obsidian). Add a new **dead-end** concept: files that have inbound links but no outbound links (orphans are excluded and reported separately).

**Why:** Both definitions are useful. Orphans (isolated files) are clearly disconnected. Dead-ends (inbound links but no outbound links, excluding orphans) flag navigation dead-ends where users arrive but have nowhere to go. Note: many dead-ends are not actionable — top-level files in root or well-known directories (e.g. `/iterations/`) are easily accessible by browsing and don't need outbound links.

**Consequences:**
- `summary` gains a `dead_ends` section alongside `orphans`
- No change to existing orphan behavior
- See [[iterations/done/iteration-67-summary-enhancements]]

## DEC-037: Won't Fix — False-Positive Links from Square Brackets in Body Text (2026-03-29)

**Context:** Dogfood on legalize-es (8,643 files) found 3 broken links that were false positives: markdown reference-style links like `[Opcion][1]` (where `[1]` is a ref label) and math expressions in square brackets like `[0,35 * kms.recorridos]`. This was flagged in v0.5.0 round 2 and again in v0.6.0.

**Decision:** Won't fix.

**Why:**

1. **Negligible rate.** 3 false positives in 8,643 files (0.03%). The other two repos (3,520 and 339 files) had zero false positives of this type.

2. **Reference-style links are real markdown syntax.** `[text][ref]` IS a valid markdown link — the issue is that hyalo doesn't resolve reference-link definitions (`[1]: http://...`). Adding a full reference-link resolver is significant parser work for near-zero practical impact.

3. **Square brackets in prose are ambiguous.** Distinguishing `[math expression]` from `[link text]` in raw markdown is impossible without full rendering context. Any heuristic would be fragile.

**Consequences:**
- No changes to link parsing
- Accept occasional false positives on repos with heavy use of reference-style links or mathematical notation
- If this becomes a real problem for a specific repo, `--quiet` suppresses warnings

## DEC-038: Won't Fix — Template/Liquid Syntax in Links (2026-03-29)

**Context:** Dogfood on docs/content (Hugo, 3,520 files) flagged thousands of "broken" links that contain Liquid template syntax like `{% ifversion ghes %}...{% endif %}`. These links are dynamically expanded at Hugo build time and work correctly on the live site.

**Decision:** Won't fix. Hyalo is a static analysis tool operating on raw markdown files — it cannot and should not evaluate template engines.

**Why:**

1. **Unbounded scope.** Hugo uses Go templates, Jekyll uses Liquid, Docusaurus uses JSX — supporting any template engine means supporting all of them.

2. **Correct behavior.** Reporting these as broken is technically accurate: the raw link target does not resolve to a file. The user knows their build pipeline expands these.

3. **Workaround exists.** Users can filter template-heavy files with `--glob '!**/template-dir/**'` or pipe through `--jq` to exclude links matching template patterns.

**Consequences:**
- No template-aware link resolution
- Documentation/SKILL.md could note this as expected behavior for SSG repos

## DEC-039: Won't Fix — `children` Frontmatter as Implicit Links (2026-03-29)

**Context:** Hugo's docs/content repo uses a `children` frontmatter property (list of page paths) to define navigation hierarchy. Since hyalo only counts `[[wikilinks]]` and `[markdown](links)` in the body as links, 52% of files appeared as orphans despite being reachable via the `children` navigation tree.

**Decision:** Won't fix. Frontmatter properties are data, not links.

**Why:**

1. **Convention-specific.** `children` is a Hugo convention. Other SSGs use `sidebar`, `nav`, `menu`, `weight`, or directory structure. There's no universal standard.

2. **Semantic ambiguity.** A frontmatter list of paths could be references, related content, aliases, or data — hyalo can't infer intent from the key name alone.

3. **Workaround exists.** Users can exclude known navigation-structured directories from orphan analysis, or use `--jq` to subtract files listed in `children` properties from the orphan set.

**Consequences:**
- Orphan counts will be inflated for SSG repos that use frontmatter-based navigation
- This is expected and documented behavior, not a bug

## DEC-040: Context-Aware Hints with Descriptions (2026-03-30)

**Context:** [[iterations/done/iteration-80-smarter-hints]] evolved the hint system introduced in [[backlog/done/discoverable-drill-down-commands]] (DEC-031). Two changes: (1) hints now include a human-readable description alongside the command, and (2) hints are generated for all commands — not just the original four (find, summary, properties summary, tags summary).

**Decision:** Change the hint format from a flat string array to an array of `{"description": "...", "cmd": "..."}` objects. Extend hint generation to all 15 command variants including mutations, read, backlinks, mv, task operations, links fix, create-index, and drop-index.

**Why these tradeoffs:**

1. **Descriptions make hints self-documenting.** An LLM seeing `{"description": "Find files with open tasks", "cmd": "hyalo find --task todo"}` understands intent without parsing the command. Humans scanning text output benefit from the `# description` suffix too.

2. **Breaking JSON change is acceptable.** The `--hints` envelope is a UX feature, not a stable API contract. Consumers using `--jq` never see hints (they are suppressed). The `data` field remains structurally identical.

3. **All-command coverage teaches the full CLI.** Mutation hints suggest verification commands (`hyalo find --file X`), dry-run hints suggest `--apply`, and create-index suggests drop-index. This turns every command into a learning opportunity.

4. **Performance constraint preserved.** All hint generation operates on the already-computed JSON output — no additional file I/O. Hints are O(n) on result count with a hard cap of ~5 hints per command.

**Consequences:**
- JSON envelope: `{"data": ..., "hints": [{"description": "...", "cmd": "..."}]}`
- Text format: `  -> hyalo cmd  # description`
- Updates DEC-031 point 3 (envelope format) — string array → object array
- `HintSource` enum expanded from 4 to 15 variants
- 12 generator functions in `hints.rs` covering all command families

## DEC-041: Markdown Linter — Embed mdbook-lint-core + HYALO Native Rules (2026-05-04)

**Context:** [[iterations/done/iteration-126-markdown-linter]] extends `hyalo lint` from frontmatter-only validation into a full markdown rule engine. Two design framings were considered: (A) hand-roll a small set of HYALO-specific rules only, or (B) embed `mdbook-lint-core` for stock markdownlint coverage (MD001..MD059) and add HYALO native rules on top.

**Decision:** Adopt framing (B). Bundle `mdbook-lint-core` + `mdbook-lint-rulesets` via a new `crates/hyalo-mdlint` crate, and add three HYALO native cross-cutting rules — HYALO001 (bare `[]` checkbox), HYALO002 (frontmatter `title` ↔ first H1 agreement), HYALO003 (`status: completed` requires all task checkboxes ticked). Severity is hyalo-controlled via a static override table; user overrides land last. Curate a default-on set (~14 stock rules) and default-off set (noisy/stylistic). Output is shaped for AI agents — per-rule caps, summary mode, hint chains.

**Why these tradeoffs:**

1. **Stock coverage is a freebie.** Embedding mdbook-lint-core gives ~59 markdownlint rules at the cost of ~3 MB binary growth and ~24 transitive crates. Hand-rolling parity would burn weeks for no incremental UX value.

2. **Cross-cutting rules are the headline.** No other linter has hyalo's parsed model in hand. HYALO001/002/003 enforce invariants that span frontmatter and body — these are rules nobody else can offer, and they justify the crate-organization overhead.

3. **Severity belongs to hyalo.** mdbook-lint-core has no config-level severity override. We post-process violations after collection: a static `HashMap<&str, Severity>` rewrites severity per rule, then user overrides from `[lint.rules]` win. This keeps the user model coherent (one place to tune severity) regardless of upstream defaults.

4. **Curated default-on set is opinionated but recoverable.** v1 ships a guess based on cheap-autofixable-structural heuristics. Worst case: flip 1–2 rules in v0.15.x after dogfooding feedback. Users can always override via `hyalo lint-rules set <ID> --enabled true|false`.

5. **JSON envelope break is acceptable.** The previous flat `violations: [...]` shape becomes `rule_groups: [...]`. Small installed base, and the new shape is what AI agents actually want — grouped, capped, with explicit `truncated` flags.

6. **Per-rule arg pass-through deferred.** mdbook-lint-core uses toml 0.5 while hyalo uses toml 1.x. A translation layer is non-trivial. v1 uses upstream defaults; we revisit if a user actually asks (e.g., MD013 `line_length=120`).

**Consequences:**
- New crate `crates/hyalo-mdlint` owns the engine factory, severity table, and HYALO rule provider
- New `[lint]` and `[lint.rules]` sections in `.hyalo.toml`
- New `hyalo lint-rules` command mirrors `hyalo types` / `hyalo views` shape
- New flags on `hyalo lint`: `--detailed`, `--rule`, `--rule-prefix`, `--max-per-rule`, `--fix-rule`
- Body autofix runs after frontmatter autofix; conflicts deferred and reported
- Snapshot index does not accelerate body lint (body bytes aren't indexed) — documented in `lint --help`

## DEC-042: Remove `unsafe` UTF-8 Shortcuts; Gate Parallelism for Miri (2026-05-23)

**Context:** hyalo had four `unsafe` blocks — three `String::from_utf8_unchecked` / `str::from_utf8_unchecked` in the scanner hot path, and one `libc::kill(pid, 0)` for PID liveness. The UTF-8 unchecks dated from when the scanner was written to maximise throughput on large vaults (MDN-scale, 250 MB). They were safe by inspection (ASCII-only mutations) but fragile across refactors. See [[research/miri-unsafe-audit]] for the full audit.

**Decision:** Remove the three UTF-8 `unsafe` blocks. Keep `libc::kill`. Add Miri as a manual-only gate via `justfile` recipes.

**Why these tradeoffs:**

1. **Perf cost is invisible.** Microbench shows +5 ns per call when backticks/comments are present in a line, +0 ns on the fast path. MDN 250 MB end-to-end: ~1.1 s before and after — change is lost in measurement noise.

2. **Safety burden was real.** Each `unsafe { from_utf8_unchecked }` carried a multi-paragraph SAFETY block establishing an invariant about ASCII byte substitution. Any future refactor that touched the strip logic had to re-prove the invariant or risk UB. Re-validation is one line and obvious.

3. **`scanner/mod.rs` was a free win.** That call site was `is_ok()` + `from_utf8_unchecked` on the same bytes — a redundant validation. Refactored to reuse the original `Result::Ok(s)`. Zero re-validation, zero perf cost.

4. **`libc::kill` stays.** No portable std equivalent for "is PID alive?"; the `sysinfo` crate is a heavy dep for one check. The call is one line with a documented SAFETY block.

5. **Miri is a manual gate.** Consistent with the existing convention that Miri + cargo-fuzz run manually rather than in CI (their interpreter overhead would push CI runtime past acceptable thresholds, and the modules that bring in `regex`/`aho-corasick` are pathologically slow under interpretation).

6. **`rayon::par_iter` doesn't run under Miri.** Gated with `#[cfg(not(miri))]` + serial fallback in `index.rs` and `lint.rs` so the parsing modules can still be exercised. No effect on non-Miri builds.

**Consequences:**
- `unsafe` count: 4 → 1 (only `libc::kill`)
- ~30 lines of SAFETY documentation deleted
- New `justfile` with `miri`, `miri-filter`, `miri-all`, `check`, `fmt` recipes
- Nightly toolchain + miri component required for `just miri`
- Miri pass on `scanner::`, `bm25::`, `links::`, `heading::`, `frontmatter::` — 262 tests, no UB
- Pre-existing brittle test surfaced: `bm25::test_bm25_serde_round_trip` uses `f64::EPSILON` tolerance for summed scores; failing under Miri due to HashMap iteration order. Not UB; widen tolerance when convenient.

## DEC-043: Schema-as-Template; No Templating Engine for `hyalo new` (2026-05-24)

**Context:** Consumer repos (ff-rdp and similar) wanted a way to create new markdown files from schema, without manually copying frontmatter boilerplate. The tempting design would have been a templating mini-DSL (`{var}`, `{date}`, `{{ #if ... }}`). See [[research/ff-rdp-discipline-consumer-notes]] for the full wishlist and design dialogue.

**Decision:** No templating engine. Schema declarations ARE the template. `hyalo new --type <name> --file <path>` synthesises a skeleton file from the type schema: required frontmatter properties with type-appropriate placeholders, required body sections with `TBD` paragraphs. Zero `{var}` substitution. The only "smart default" is `date`-typed properties getting today's ISO date — and that is typed-default behaviour, not templating.

**Why these tradeoffs:**

1. **Schema is already the source of truth.** Adding a separate template file would split the authority for "what does a valid file look like" between the schema and the template. When they drift, the agent gets confused. One source, one place.

2. **Intentionally invalid output drives the lint loop.** `TBD` placeholders fail `hyalo lint`. This is the mechanism. The agent creates a file, runs lint, and reads the violations to know exactly what to fill in. Pre-validated output would defeat this.

3. **No `--force`, no `mkdir -p`.** These are rejected to keep the surface area small and the error messages clear. The agent handles file existence checks and directory creation explicitly, which surfaces intent.

4. **`required-sections` defers hierarchy correctness to markdownlint MD001.** We check presence and level, not level-skipping. One concern at a time.

5. **`dir` field on type schemas rejected.** Agent specifies `--file` explicitly. A `dir` field would add implicit location logic that is hard to explain and easy to misconfigure.

**Consequences:**
- `hyalo new` is stateless: no template files to manage, no migration path needed when schema changes
- Agents using `hyalo new` must handle `lint` output to know what to fill in — the feedback loop is explicit
- Bulk creation (`--batch`) deferred; single-file is the unit for now
- `item_pattern` and `required-sections` schema extensions ship in the same iteration, making the lint pass immediately useful after `hyalo new`

## DEC-044: VCS-Agnostic Scoping via `--files-from` (2026-05-24)

**Context:** Consumer repos (ff-rdp and similar, see [[research/ff-rdp-discipline-consumer-notes]]) wanted to scope `hyalo lint` to only the files touched on a branch — "diff-aware lint in CI". The first instinct was a `--since <git-ref>` flag that would shell out to `git diff --name-only`. See [[research/ff-rdp-discipline-consumer-notes]] for the full discussion.

**Decision:** No git integration. Add `--files-from <PATH>` (or `-` for stdin) instead. The caller supplies the file list via any tool that fits their VCS: `git diff --name-only`, `hg status -n`, `make .changed`, a script. Hyalo accepts a flat newline-separated list and operates on exactly that set.

**Why these tradeoffs:**

1. **VCS-agnostic by design.** A `--since` flag would make hyalo depend on `git` being available, on the vault being a git repository, and on a specific ref format. Callers using Mercurial, Jujutsu, or no VCS at all would be excluded. `--files-from` lets every caller provide the file set via whatever tool fits.

2. **No git coupling in the binary.** Adding `git` as a shell-out dependency is risky: it may not be on `$PATH` in CI containers, the output format varies by version, and error handling is fragile. We reject this complexity.

3. **Silent skip for non-.md and out-of-vault paths.** CI diff output includes build artifacts, source files, deleted files — everything. Requiring callers to pre-filter with `grep -E '\.md$'` and `--diff-filter=AMR` defeats the ergonomic goal. Silent skips with JSON envelope counters (`files_missing`, `files_skipped_non_md`, `files_skipped_outside_vault`) give callers visibility without forcing them to wrap hyalo in a shell pipeline.

4. **`--files-from` is strictly a source of paths**, equivalent to `--glob` and `--file`. All three feed the same downstream path-handling pipeline. Mutual exclusion keeps the source of truth obvious.

5. **`--index` semantics preserved.** When `--index` is given, the snapshot is the source of truth — `--files-from` filters into it, never past it. A path in `--files-from` not present in the index counts as `files_missing`. This matches what `--index` already means and avoids a hidden disk-rescan fallback.

**Rejected alternatives:**
- `--since <git-ref>` with built-in `git` integration — rejected because it ties hyalo to git specifically
- `hyalo diff <revA>..<revB>` as a first-class command — `git diff` + `--files-from` covers the case with no extra command surface
- `--files-from0` (NUL-separated) — deferred; newline covers 99% of cases
- Combining `--files-from` with `--glob` (intersection or union) — rejected as confusing; mutual exclusion is enforced

**Consequences:**
- `git diff --name-only origin/main | hyalo lint --files-from -` works out of the box
- Callers don't need to filter git diff output — non-.md paths are skipped silently
- No git binary required; works in any CI environment with hyalo on PATH
- `--files-from` is available on `find`, `lint`, `mv`, `set`, `remove`, and `append` — the commands that already accept `--glob`

## DEC-045: Wall-Clock Signal for Index-Suggestion Hints (2026-05-25)

**Context:** iter-144 — index-suggestion hint for slow queries and large vaults.

**Decision:** Use wall-clock elapsed time (not CPU time or file count alone) as
the primary signal for the slow-query hint, with a 500 ms threshold. Use file
count (>500 files) as the signal for the large-vault summary hint.

**Rationale:**

- **Wall-clock, not CPU time.** I/O is the dominant cost for hyalo vault scans;
  wall-clock matches what the user perceives as "slow". CPU time would exclude
  I/O wait and underreport the user-visible latency.
- **500 ms slow-query threshold.** Shorter than the human "wait, this is slow"
  threshold (~1 s) with margin; longer than typical scans on small vaults
  (~100 ms). Calibrated from MDN dogfooding where property-only queries on a
  14K-file vault took ~1.5 s without an index vs ~80 ms with one.
- **500 files large-vault threshold.** Vaults above this size show measurable
  benefit from a snapshot index. Below it, disk scan is fast enough not to
  warrant the hint.
- **Global threshold, not per-command.** A single threshold for all eligible
  commands is simpler than per-command tuning. Eligible commands are those that
  scan the vault: `find`, `lint`, `backlinks`, `properties summary`,
  `tags summary`, `summary`, `read`.
- **Suppress on --index / --index-file active.** If the user already requested
  a snapshot, suppress both hints — even if the index load failed and fell back
  to a disk scan. The intent to use an index is the suppression signal, not the
  outcome.
- **Suppress slow-query hint on --quiet.** `--quiet` is the user's explicit
  opt-out from advisory output; it should silence the hint.

**Alternatives rejected:**
- Per-command thresholds: premature tuning, adds complexity without data.
- Auto-index config (`auto_index = true`): hyalo shouldn't manage index
  lifecycle silently. Lint and hints surface the suggestion; the user runs
  `create-index`.
- CPU time: misses I/O wait, doesn't reflect user-perceived latency.

## DEC-046: One Shared Frontmatter Opening-Delimiter Policy (2026-07-03)

**Decision:** A single predicate (`opening_delimiter` in `frontmatter/parse.rs`)
decides whether a line opens a frontmatter block, and every parse path in the
workspace uses it: the streaming reader, `find_body_offset` (write path),
`extract_frontmatter`, `skip_frontmatter` (`read`/`task read`), both scanner
entry points (`find` etc.), and lint's body split. The policy: an optional
single UTF-8 BOM, then a line that is exactly `---` followed by a line
terminator or EOF. Leading whitespace never opens frontmatter. A BOM is
preserved byte-for-byte on rewrite. The frontmatter block is re-emitted with
the file's own line-ending style (CRLF stays CRLF).

**Why:** iter-158's two critical findings were both caused by parse paths
disagreeing on this check — the read path accepted what the write path
rejected (BOM, leading space), so `set`/`remove`/`append` prepended a second
frontmatter block and silently demoted the real one to body (data loss,
reported as success). Two follow-up rounds (dogfooding, then PR review) found
the same drift in the scanner and in `skip_frontmatter`, proving hand-rolled
copies of this check *will* drift. Matching Obsidian/Jekyll (no leading
whitespace) keeps the rule unambiguous.

**Rule for future code:** never hand-roll an opening-`---` check; call the
shared predicate (`is_opening_delimiter` is crate-visible in hyalo-core).

## DEC-047: Per-Rule Column Units for mdlint Fix Conversion (2026-07-03)

**Decision:** `line_col_to_byte` in hyalo-mdlint selects its column unit per
rule via an explicit allowlist (`rule_uses_byte_columns`): rules verified to
emit byte-based columns (MD009, HYALO001) get a byte-length walk; every other
rule gets a char-index walk. MD011 additionally gets a guarded +1 on its end
column (upstream emits the inclusive position of the closing `]`), applied
only when the byte at that offset really is `]`.

**Why:** upstream mdbook-lint rules are inconsistent about what a fix column
means — MD009 computes columns from `line.len()` (bytes) while MD034/MD011
index into a `Vec<char>` (chars). On any line containing multibyte UTF-8 the
two units diverge, and using the wrong one either drops the fix (byte target
unreachable by char walk — the pre-iter-158 bug) or lands on the wrong byte
and corrupts the file (char target overshot by byte walk — the regression the
iter-158 PR review caught). The failure modes are asymmetric, so the default
for unaudited rules is the char walk: its worst case is a dropped fix,
never corruption.

**Rule for future code:** before adding a rule to the byte-column allowlist,
verify its column math in the upstream source and add a multibyte-line
regression test (see `md034_fix_correct_on_line_with_multibyte_prefix`).

## DEC-048: Shared Release Pipeline in ractive/release-workflows (2026-07-10)

**Decision:** hyalo, hoppy, and ff-rdp release via one reusable GitHub
Actions workflow in [ractive/release-workflows](https://github.com/ractive/release-workflows),
pinned by tag (`@v0.1.3`). Each repo keeps only a thin caller
(`.github/workflows/release.yml`) with repo-specific inputs, plus a
`workflow_dispatch` trigger that runs the whole pipeline in dry-run mode.
The shared repo tests itself: actionlint + zizmor on every push, and an
end-to-end selftest that runs the real pipeline against a bundled fixture
crate on four targets.

**Why:** the three pipelines were copy-paste descendants that had already
drifted (only hoppy had deb/rpm and man pages; only ff-rdp had SBOM and
attestations; only hyalo/ff-rdp had winget) and fixes did not propagate.
A reusable workflow converges everyone on the union of features, keeps
battle-tested logic (crates.io retry, per-target cache keys, hermetic
GIT_COMMIT provenance), and gives uniform attestation identity (GitHub's
SLSA-L3-style trusted-builder pattern). GoReleaser was the runner-up but
its cargo-workspace support is weak and all three repos publish 2–3 crates
(see [[research/release-pipeline-unification]]).

**Rule for future changes:** never edit release logic in an app repo —
change release-workflows, let its selftest validate, tag a new version via
`gh release create`, then bump the `@vX.Y.Z` pin in the callers. Before
merging a caller change, run the dry-run dispatch on the branch
(`gh workflow run release.yml --ref <branch>`); it caught five real bugs
during the migration (multi-line pre-package-command flattening, cargo run
--bin ambiguity, linux-packages binary path, hoppy's Windows-only test
stack overflow, hoppy's debug xtask man-page generation overflowing the
Windows stack) that lint and the fixture selftest could not. All three
repos' dry-runs were green on v0.1.3 before merge.

## DEC-049: OKF Conformance as a Lint Profile Overlay, Not an `okf lint` Subcommand (2026-07-17)

**Decision:** Ship OKF §9 conformance validation as `hyalo lint --profile okf` — an
ephemeral overlay that merges the same `profile-okf.toml` fragment `init --profile okf`
materializes (via the shared `profiles::merge_into_config`) and re-parses it — rather than
a dedicated `okf lint` subcommand or a hard-coded ruleset. The profile fragment now also
stamps `[lint] profile = "okf"`, so on an initialized vault a plain `hyalo lint` runs the
same rules; `--profile okf` there is a no-op (idempotent).

**Why:**
- **One code path.** `--profile` composes with the whole existing lint surface (`--fix`,
  `--rule`, `--strict`, `--files-from`) with no forked logic — the overlay only re-derives
  `SchemaConfig`/`LintConfig` before dispatch.
- **Works config-free.** CI and cloned third-party bundles have no `.hyalo.toml`; the
  overlay merges the fragment onto an empty base, so validation Just Works.
- **DRY + idempotent by construction.** Reusing the init fragment-merge means the overlay
  and materialized config can never drift, and re-merging an already-okf config is a no-op.
- **No new noun.** An `okf lint` subcommand would duplicate lint's flags and diverge; the
  profile is data, added by one entry, not a parallel command (mirrors DEC on data-driven
  init profiles).

**Consequences:** OKF advisory rules (`OKF-INDEX-STRUCTURE`, `OKF-LOG-STRUCTURE`,
`OKF-CITATIONS-{PRESENT,WELL-FORMED,RESOLVE}`, `OKF-AUGMENTATION-GUARD`) live in
`crates/hyalo-cli/src/commands/okf_lint.rs`, run only when the profile is active
(gated by a runtime flag, not the mdlint engine), and carry `default_enabled = true` in
the catalog so `lint-rules set OKF-* --enabled false` writes a real override. Per the OKF
permissive-consumption model every OKF rule is **warn** — SPEC §9 errors come only from the
schema pass (missing frontmatter / empty-or-missing `type`); broken links, reserved-file
structure, and citation issues never reject.

## DEC-050: `hyalo lint --format github` for PR Annotations, as a Third Output Format (2026-07-17)

**Decision:** Add `github` to the `--format` value set as a **lint-only** output mode that
emits one GitHub Actions workflow command per violation
(`::error file=<path>,line=<line>,title=<RULE_ID>::<message>`, warnings → `::warning`),
followed by a one-line `N errors, M warnings in K files` summary. Every other subcommand
rejects `--format github` with a clear message listing the valid formats. Annotation paths
are emitted **relative to the repository root** — vault-relative paths are prefixed with the
vault dir's path relative to CWD — so CI must run from the repo root.

**Why:**
- **No polyglot glue.** Native workflow-command output means findings render as inline PR
  annotations without a `jq` transform, which the no-polyglot-tooling rule forbids anyway.
- **Reuses the existing lint payload.** The renderer walks the same
  `files[].rule_groups[].violations[]` shape the text/json formatters consume; only the
  presentation differs. `--strict`, `--rule`/`--rule-prefix`, `--limit`, and `[lint] ignore`
  compose unchanged; exit codes are unchanged.
- **Lint-only keeps the contract honest.** Workflow commands only make sense for
  file/line/message findings. Rejecting `github` elsewhere avoids meaningless output and a
  fake-general format. It is deliberately **not** accepted as a `.hyalo.toml` `format` value.

**Consequences:** Rendering lives in `crates/hyalo-cli/src/commands/lint_github.rs` (escaping
per the workflow-command spec: `%`→`%25`, `\r`→`%0D`, `\n`→`%0A`; properties also `:`→`%3A`,
`,`→`%2C`). `--format github` forces `detailed` and lifts the per-rule/per-file caps in
dispatch so no annotation is silently dropped, and is rejected together with `--count`/`--jq`.
The repo dogfoods this via a `lint-kb` CI job. Frozen historical trees
(`iterations/done/**`, `backlog/done/**`, `dogfood-results/**`, `reviews/**`, `research/**`,
`promotion-plan.md`) are added to `[lint] ignore`, and `HYALO002` is downgraded to **warn**
in this vault because completed iterations legitimately keep a trailing unchecked
housekeeping task — so the gate protects the live knowledgebase without churning history.

## DEC-051: `setup-hyalo` lives in a separate repo with a floating `@v1` tag (2026-07-17)

**Decision:** Ship the install-hyalo GitHub Action as its own repository
`ractive/setup-hyalo` (composite bash action), **not** as a folder inside the
hyalo repo, and give it an independent version line: a full `vMAJOR.MINOR.PATCH`
tag plus a moving `vMAJOR` tag that consumers reference as `ractive/setup-hyalo@v1`.

**Why:** This is the `dtolnay/rust-toolchain` pattern. A separate repo decouples
action versioning from binary versioning (the hyalo binary can release without
retagging the action, and vice versa), keeps the action's marketplace/`@v1`
surface clean, and lets the action be pinned by SHA independently of the
`version:` input that pins the binary. The action stays pure bash + `curl` (no
Node/Python — consistent with the no-polyglot rule); it resolves the runner
platform to a release target, downloads + caches the prebuilt archive, and adds
the binary to `PATH`. hyalo ships **no** `x86_64-apple-darwin` build, so the
action fails fast with a clear message on Intel macOS runners (use `macos-14`+ or
`cargo install`).

**Retag protocol:** cut `vX.Y.Z`, then `git tag -f v1 && git push -f origin v1`;
only move the floating major for backwards-compatible changes, bump to `v2` on a
breaking change. When hyalo cuts a release, run the action's `smoke` workflow
(`workflow_dispatch`, `version:` = new tag) to confirm the new archives install
on all three OSes — automating this into the hyalo release pipeline is deferred
(follow the `ractive/release-workflows` change protocol).

**Blocked (2026-07-17):** the automated iteration run could not `gh repo create`
the public `ractive/setup-hyalo` repo — creating a new public repository requires
human authorization in the web UI and was denied by the environment's safety
classifier. The full, platform-verified action tree (`action.yml`, matrix `smoke`
workflow, fixture vault, MIT `LICENSE`, README) is built and its install logic was
validated end-to-end on macOS bash 3.2 (latest + pinned + warm-cache + input
validation). It awaits a human to create the repo and push the tree, after which
hyalo's own `lint-kb` CI job switches from build-from-source to
`uses: ractive/setup-hyalo@v1` (deliberately **not** switched now — pointing live
CI at a not-yet-published action would break every PR check).

## DEC-052: Fix-wave design decisions for profile composition & generators (2026-07-17)

**Context:** the 7-agent pre-v0.18.0 dogfood
([[dogfood-results/dogfood-v0180-okf-profiles-pre-release]]) found five
release blockers. Four design decisions were taken with the user to shape the
fix wave (iterations 172–175):

1. **Smart merge, not layered fragments.** Profile composition is fixed
   inside the materialized `.hyalo.toml`: array keys union, `[lint]`
   gains a `profiles` list, scalar overwrites print `conflict:` lines, and
   comments/order are preserved (`toml_edit`). The cleaner layered-fragments
   model (config names active profiles, fragments composed at load) is
   deliberately deferred as a possible future major-version redesign — it
   solves refresh/uninstall exactly but changes the config model.
2. **`okf index --apply` auto-adopts marker-less files, preserving all
   content.** The managed region is appended to the existing body; dry-run
   announces adoption; destructive overwrite requires an explicit
   `--replace`.
3. **Dot-directory reach is a general walker include-list**
   (`[scan] include` globs, `.git` hard-excluded), shipped by the skills
   profile as `.claude/skills/**` — not a hard-coded special case.
4. **Full 4-iteration cut before release** (blockers + mediums), with the
   feature-gap items (config-editing commands, `set` for string-lists,
   `okf log` style matching, body-section append) deferred to a separate
   design pass.

Supporting calls baked into the plans: `[[schema.bind]]` satisfies the
`type` requirement (bind = typing); root changelogs are addressed via
`[changelog] path` resolved from the config dir; the OKF profile ships
vendor-neutral (no BigQuery example types); case handling for reserved files
reuses the `[links] case_insensitive` auto-detection approach.

## DEC-053: OKF lint rules do not honor `[okf] ignore` globs (2026-07-18)

**Decision:** The `okf` conformance lint rules (`OKF-*`) do **not** exempt files
matching an `[okf] ignore` generation glob (e.g. `_template/**`). This is
deferred, not planned for iter-176.

**Why:** `[okf] ignore` is a *generation* filter consumed only by `okf index`;
it is not threaded into the lint pipeline (`lint_files_extended` → per-file
loop). Wiring the ignore globset + vault-relative path through the whole lint
machinery is a cross-cutting change disproportionate to the iter-176
data-safety scope. The OKF advisory rules are warn-only (never fail CI), so a
`_template/**` file being both generation-excluded and lint-flagged is cosmetic,
not a gate. Users who want template files fully silent can add them to
`[lint] ignore` / `[schema] exempt`. Tracked for a future lint-scoping
iteration. See [[iterations/iteration-176-okf-generator-hardening]].

## DEC-054: No lint rule for extra frontmatter on reserved OKF files (2026-07-18)

**Decision:** hyalo does **not** add an `OKF-*` lint rule that flags extra
frontmatter keys on the bundle-root `index.md` (SPEC allows a lone `okf_version`
key "and nothing else") or *any* frontmatter on nested reserved `index.md` /
`log.md` files. The generator stays permissive: `okf index` preserves the
bundle-root `okf_version` key and never *adds* frontmatter to reserved files,
but it does not reject a reserved file an author hand-decorated with extra keys.
The README and the bundled `okf` skill describe these as SPEC requirements
("MAY carry … and nothing else", "frontmatter-free by design") rather than as
hyalo-enforced guarantees, so their wording already matches the permissive
implementation — no doc change was needed beyond confirming this.

**Why:** Reserved files are already `[schema] exempt`, so they are outside the
schema/undeclared-property machinery a new rule would have to re-plumb. OKF
advisory rules are warn-only (never fail CI), so the incremental value of
flagging a decorative extra key on a reserved file is low, while the cost —
threading a reserved-file frontmatter check into the lint pipeline — is a
cross-cutting change out of scope for a docs-truth iteration. Authors who want
strictness can hand-declare a schema binding for those paths. Revisit if a real
OKF consumer starts rejecting bundles over reserved-file frontmatter drift. See
[[iterations/iteration-177-okf-docs-truth]].

## DEC-055: Backslash escaping of links follows CommonMark odd-backslash rule (2026-07-18)

**Decision:** A link opener that is preceded by an **odd** number of backslashes
is treated as literal text and is not extracted (L-16). `\[[x]]` → literal;
`\\[[x]]` → a real link (the `\\` renders as one literal backslash, leaving the
`[` unescaped); `\\\[[x]]` → literal again. The escape is evaluated at the
*opener byte* the parser is about to consume: for a markdown link and a plain
`[[wikilink]]` that is the `[`; for an embed `![[…]]` the `!` and the `[[` are
independent — `\![[x]]` escapes only the `!` and still yields a normal
(non-embed) `[[x]]` wikilink, whereas `!\[[x]]` escapes the `[[` and suppresses
the whole embed. Implemented as `links::is_escaped(bytes, pos)` counting
preceding `\` bytes and applied in both `extract_links_from_text_with_original`
and `extract_link_spans_with_original`, so extraction and rewriting share one
rule and rewriters never touch an escaped link.

**Why:** Matches CommonMark's backslash-escape semantics (odd count escapes,
even count is a literal-backslash run) and Obsidian's behavior for `\[[…]]`.
Doing it at the shared span extractor means every consumer — `find
--broken-links`, `mv`, `links fix`, `auto`, and any future lint rule — inherits
the same escape handling for free, with no per-command special-casing. See
[[iterations/iteration-185-link-semantics]].

## DEC-056: Batch `mv` reports (does not roll back) completed link rewrites on mid-batch write failure (2026-07-19)

**Decision:** When batch `mv --apply` fails partway through writing inbound
link-rewrite plans, the completed `atomic_write`s are **kept and reported**, not
rolled back. The physical file *renames* are still rolled back (they are
cheaply reversible), but link-rewrite content changes are left on disk and the
error message names exactly which files were durably rewritten before the abort
plus which plan failed and why. Implemented by routing the batch through the new
`link_rewrite::execute_plans_partial` (L-11) instead of the all-or-nothing
`execute_plans`; `execute_batch_mv` inspects the `PartialExecuteReport` and, on
any failure, rolls back renames and returns an error enumerating the durably
rewritten files and the failures.

**Why:** A faithful content rollback would require capturing per-file pre-images
of every rewritten file before the batch and restoring them on failure — extra
memory, extra I/O, and its own partial-failure surface (a rollback write can
itself fail). The renames are trivially reversible (`fs::rename` back), so those
are undone to keep the directory layout consistent; the content writes are made
*honest* instead of *atomic*. This matches the L-11 principle applied to `links
fix`/`links auto`: never silently keep a write the caller can't see. Callers who
need all-or-nothing semantics still have `execute_plans`. Revisit if a user
reports a half-rewritten vault after a batch mv failure is materially harder to
recover than a clear report of which files changed. See
[[iterations/iteration-187-link-writer-unification]].

**Amendment (2026-07-19, PR #221 review):** The "keep and report" rationale
above only holds when a kept plan's `path` is untouched by the rename set —
i.e. a genuinely external linker file. It does not hold for "self-rewrite"
plans, whose `path` **is** one of the batch's own rename destinations (the
moved file's own inbound and/or outbound link rewrites, built by
`plan_batch_mv`). For those, content and location are coupled: rolling back
the rename while keeping the rewritten content strands the file at its old
path with content written for the new (post-rename) layout — a dangling link
that is strictly worse than doing nothing, and the original error message
compounded this by claiming such a file was "durably rewritten... and NOT
rolled back" while it was in fact physically back at its old path.

`RewritePlan` now carries an `original_content: Option<String>` field,
populated only for self-rewrite plans (`plan.path` equals a rename
destination). `execute_batch_mv` builds a map of rename destination → source
path from the batch's own `renames` list; on a mid-batch failure, after
`rollback_renames`, every successfully-applied plan whose `path` is a key in
that map has `original_content` written back (via `atomic_write`) to the
file's now-restored old path — undoing both the rename and the content
change together. Plans on files outside the rename set are still kept and
reported per the original decision. The error message now reports three
distinct buckets: failed writes, self-rewrites restored (rolled back with
their rename), and external files kept. See
[[iterations/iteration-187-link-writer-unification]] and
`.claude/agent-memory/rust-developer/pitfall_batch_mv_rename_rollback_dangling_link.md`
for the confirmed repro that motivated this amendment.

## DEC-057: Percent-decoding scope and malformed-escape policy for link resolution (2026-07-19)

**Decision:** `discovery::resolve_target` and the link graph
(`insert_file_links`) percent-decode the **path portion** of a link target
after the existing fragment/query strip, so `[x](my%20dest.md)` resolves to the
on-disk file `my dest.md`. Decoding is applied uniformly (resolve_target is
kind-agnostic; in practice only markdown destinations carry `%`-escapes —
wikilinks never do). A malformed escape (`%` not followed by two hex digits, e.g.
`%2`, `%zz`, or a stray `%` in `100%done.md`) or an escape sequence that decodes
to non-UTF-8 bytes (`%FF`) **preserves the literal input** — the decoder returns
`None` ("nothing safely decodable") rather than corrupt the path. Encoding is
kept as-written on rewrite (an `mv` of `my dest.md` preserves the `%20` form),
parity with the angle-bracket handling from PR #220.

**Why:** A tiny hand-rolled decoder (no new dependency, all-Rust per project
policy) covers the real case — CommonMark/Obsidian-emitted `%20` spaced
destinations — without pulling `percent-encoding`. Preserving the literal on any
malformed/non-UTF-8 escape means a filename that genuinely contains a `%` still
resolves as written, so decoding can never introduce a *new* broken link. See
[[iterations/iteration-188-link-semantics-completion]].

## DEC-058: HYALO006 broken-link rule — CLI-side, warn-by-default, error-under-strict; anchor validation deferred (2026-07-19)

**Decision:** The broken-link lint rule is **HYALO006** (`HYALO004`/`HYALO005`
are taken — datetime-format / frontmatter-parse-error). Its catalog entry
(severity/default-on/description) lives in `hyalo-mdlint`, but the resolution
logic lives **CLI-side** in `commands/link_lint.rs` because it needs vault-wide
context (the set of files that exist), which the stateless mdlint engine does
not have. The rule is **enabled + `warn` by default** and promoted to **error
under `--strict`** (mirroring the strict-promotion pattern of the other HYALO
rules), unless the user pins an explicit `[lint.rules.HYALO006] severity`. The
vault resolution context (`LinkLintContext`: canonical dir + site_prefix +
case/stem index) is built **once per invocation** in the lint dispatch arm —
from the `--index` snapshot when active, else a single vault walk — and shared
by reference across the rayon workers, so the rule never rebuilds the graph per
file. Broken **anchors** are NOT included in HYALO006 this iteration: anchor
validation (L-21) is deferred because it requires the `Link` index wire-shape
bump (a new `fragment` field) plus an anchor-heading matcher, which must land
together with an index-rebuild note rather than as a half-done shape change.

**Why:** Keeping the catalog entry in mdlint (so `lint-rules list/show`,
`--rule`/`--rule-prefix`, and `[lint.rules.HYALO006]` overrides all work
uniformly) while putting the vault-aware logic in the CLI matches the existing
HYALO005 split and avoids giving `hyalo-mdlint` a link-graph dependency.
Warn-by-default keeps a broken link from breaking every existing green vault on
upgrade, while `--strict` (or an explicit `severity = "error"`) lets CI gate on
it deliberately. Building the context once is essential: a per-file graph
rebuild would make lint O(files²). See
[[iterations/iteration-188-link-semantics-completion]].

## DEC-059: `.md` normalization stays split between construction and resolution, not a new as-written Link field (2026-07-19)

**Decision:** For L-19, `.md`-suffix handling is centralized in the two places
that already own it rather than by adding an as-written field to the serialized
`Link` type. Wikilink targets are normalized to the extension-less canonical
form at construction (`strip_wikilink_md_suffix` in `parse_wikilink`); markdown
targets keep their `.md` (required by the syntax) and the single `.md`-toggle in
`resolve_target` reconciles both kinds at lookup time. The originally-proposed
extra `Link` field (preserving the exact user-typed suffix) is **not** added:
the rewrite side already reconstructs the written form via `WrittenForm` /
`LinkWriter`, so a second as-written field would be redundant and would force the
`Link` index wire-shape bump (with old-snapshot fallback handling) for no
observable benefit.

**Why:** Avoiding the `Link` shape change keeps `.hyalo-index` snapshots
forward-compatible and sidesteps the whole-codebase update of every `Link {…}`
literal. The two existing normalization points (`strip_wikilink_md_suffix` at
construction, the `.md` toggle in `resolve_target`) already give a single,
audited canonical comparison across link kinds — which is the actual L-19 goal.
The anchor `fragment` field that L-21 would need is the only thing that truly
requires the shape bump, so it is deferred as one unit (see DEC-058). See
[[iterations/iteration-188-link-semantics-completion]].

## DEC-060: Anchor-match convention, fragment percent-decoding, and the backward-compatible `Link.fragment` shape (2026-07-19)

**Decision (anchor match — L-21):** A link `#fragment` matches a target
heading iff the **trimmed** heading text equals the **percent-decoded, trimmed**
fragment under an **ASCII case-insensitive** comparison. This mirrors Obsidian,
which resolves `[[Foo#tasks]]` against a `## Tasks` heading. Markdown fragments
may be percent-encoded (`foo.md#my%20heading`); the encoded form is preserved in
the written link (the rewrite span never covers the fragment) and decoded only
for matching. `^block-id` fragments are **skipped** — never reported broken —
because hyalo does not index block ids. Sections with `heading: None`
(pre-heading outline entries) never match a non-empty fragment; an empty or
whitespace-only fragment (`[[note#]]`) is treated as no anchor. The matcher
lives in `hyalo-core/src/anchor.rs`, deliberately **separate** from
`heading::SectionFilter` (the `--section` substring selector) — validation needs
exact existence, not substring selection.

**Decision (wire shape — deviation from the plan's premise):** `Link` gains an
additive `fragment: Option<String>` with `#[serde(default,
skip_serializing_if = "Option::is_none")]`. The iteration plan assumed this
would be a *hard* schema break (old `.hyalo-index` snapshots falling to the
disk-scan `Err` arm). **Empirically it is not:** the index serializes with
`rmp_serde::to_vec_named` (map framing, not array framing), so an old snapshot
decodes cleanly into the new `Link` with `fragment: None` — verified with a
probe against both named and array encodings. This is **still fail-safe**: stale
entries carry no fragment, so no false broken-anchor reports; anchor data is
picked up after a `hyalo create-index` rebuild. We therefore ship the
backward-compatible field (matching the precedent set by `IndexEntry.bm25_tokens`
in the same file) rather than deliberately engineering a hard break, which would
needlessly invalidate every user's index on upgrade for a purely additive field.

**Why:** Case-insensitive exact match is the least-surprising, Obsidian-aligned
convention; percent-decoding only for comparison keeps the written link
byte-stable through `mv` / `links fix`. Graceful snapshot degradation is
strictly better than a forced disk-scan fallback here — same safety, no
upgrade-day index churn. See
[[iterations/iteration-190-link-anchors]].

## DEC-061: `HYALO006` stays target-only; anchors surface in `find --broken-links` for one release first (2026-07-19)

**Decision:** Broken heading anchors are **not** added to the `HYALO006`
broken-link lint rule this iteration. `HYALO006` continues to flag broken
*targets* only. Broken *anchors* surface exclusively through `find
--broken-links` (as a distinct `broken_anchor` category). Whether to fold
anchors into HYALO006 — as a sub-severity of the same rule or as its own new
rule id — is an explicit follow-up decision, deferred so anchor semantics can
soak one release behind `find` before any `lint`/CI gate consumes them.

**Why:** Mirrors DEC-058's warn-first caution for HYALO006 itself: let a new
link-semantics feature prove itself in an opt-in query surface before it can
fail a CI gate. The HYALO006 rule description and the README lint section state
that anchors are not checked by the rule. See
[[iterations/iteration-190-link-anchors]].

## DEC-062: `atomic_write` follows intra-vault symlinks and writes the target (2026-08-06)

**Decision:** When the destination of a mutating write is a symlink,
`fs_util::atomic_write` **follows** the link and replaces the *target* file,
leaving the symlink itself intact. It does not refuse, and it no longer
replaces the link with a regular file. Resolution is a bounded `read_link`
loop (max 32 hops) rather than `fs::canonicalize`, because the destination of
a write may legitimately not exist yet — `canonicalize` fails on a
not-yet-created file, and it would also normalize away a dangling final
component. The temporary file is created in the *resolved* target's parent
directory so the `persist` rename stays on the same filesystem.

A companion `fs_util::atomic_write_within(vault_root, …)` re-applies the vault
boundary check to the resolved destination and is used by every CLI mutation
site that has the vault dir in scope (`lint --fix`, `okf`, `changelog`,
`links auto`/`mv` link rewrites, managed regions). A symlink whose target
escapes the vault is refused, so "follow" never becomes an escape hatch. The
boundary check runs only when resolution actually changed the path, so the
common non-symlink write pays no extra syscalls. The `Option`-free
`atomic_write` remains for core-internal callers (`tasks`, frontmatter write)
whose paths have already passed `discovery::resolve_file`'s canonicalizing
boundary check.

**Why:** *Follow*, not *refuse*. Vaults legitimately alias notes through
symlinks and Obsidian follows them; refusing would break those vaults for
every mutating command at once. Before this change every mutation path —
`set`, `remove`, `append`, `task`, `lint --fix`, `mv`, `okf`, `changelog` —
silently replaced the symlink with a regular file holding the new content,
which is *silent data loss*: the aliasing relationship disappeared and the
real target kept the stale content. See
[[iterations/iteration-191-write-path-integrity]].

## DEC-063: `atomic_write` fsyncs the temp file and the parent directory (2026-08-06)

**Decision:** `atomic_write` calls `sync_all()` on the temp file before
`persist`, and on Unix opens the destination's parent directory and `sync_all`s
it after the rename. The parent-directory fsync is **best-effort**: an error is
ignored rather than propagated, because some filesystems reject `fsync` on a
directory handle and failing the whole write there would be a regression.

**Why:** Without the pre-`persist` fsync the "atomic" guarantee in the doc
comment was false. A crash between rename and writeback could leave the new
directory entry pointing at a file whose data blocks were never flushed —
i.e. a zero-length or partially-written note *replacing* good content. Unlike
the snapshot index (`index.rs`), which detects a torn read via
`rmp_serde::from_slice` and falls back to a disk scan, user markdown has no
recovery path. The snapshot index therefore deliberately keeps its unsynced
write. See [[iterations/iteration-191-write-path-integrity]].

## DEC-064: `mv`'s dual default is kept, and made loud (2026-08-17)

**Decision:** `hyalo mv` keeps its asymmetric default — single-file mode writes
immediately, batch mode (`--glob`/`--property`/`--tag`/`--type`) defaults to
dry-run and requires `--apply` — but single-file mode now **rejects** `--apply`
with `single-file mv applies by default; use --dry-run to preview` instead of
accepting it as a silent no-op.

**Why:** The two defaults are each right for their mode. A single-file `mv` is
the same gesture as `mv(1)` and blocking it behind a flag would be gratuitous
ceremony; a batch `mv` can rewrite hundreds of files from one glob, where the
cost of an unintended run is high enough that preview-by-default earns its
keystroke. Collapsing them either way makes one of the two modes worse.

What could not stay was the *silence*. `--apply` in single-file mode did
nothing and reported nothing, so a user who learned the batch form first had no
way to tell whether the flag was doing the work or the default was — and would
carry that wrong model into the batch case, where it matters. An explicit
rejection converts an invisible asymmetry into a one-line lesson at the moment
the wrong mental model shows up. See
[[iterations/iteration-192-cli-surface-truth]].

## DEC-065: `links fix` and `links auto` keep their names; no alias (2026-08-17)

**Decision:** The `hyalo links` subcommand pair keeps the verb/adjective mix —
`links fix` (repair broken links) and `links auto` (auto-link unlinked
mentions). No `visible_alias` is added in either direction. The inconsistency
is documented here and nowhere else, because both `--help` texts already state
what each subcommand does in its first line.

**Why:** The Opus 5 review flagged the pair as grammatically inconsistent: one
name is an imperative verb, the other an adjective. That is true, and it is also
the smaller problem. An alias (`links autolink`, or `links fix` gaining
`links repair`) does not remove the inconsistency — it adds a second spelling
that must be kept in `--help`, the COMMAND REFERENCE, the feature matrix and
the completion scripts, while leaving the original name in place forever. Both
names are already short, unambiguous within `links`, and load-bearing in
existing scripts and skill files. Renaming would break them for a purely
cosmetic gain, so the choice is between "inconsistent" and "inconsistent plus
redundant". See [[iterations/iteration-195-review-drain-cleanups]].

## DEC-066: the `resolve_target` bare-stem guard tests only `/` (2026-08-17)

**Decision:** The bare-stem resolution guard in
`crates/hyalo-core/src/discovery.rs` stays `!target.contains('/')` and is NOT
extended to also test `'\\'`, unlike its three sibling separator checks in the
same file. A comment at the guard records why, and
`resolve_target_backslash_targets_are_normalized_before_stem_resolution` pins
the behaviour.

**Why:** The review reported this as a Windows-only correctness gap: a target
like `note.md\` would, on Windows, be seen by `Path` as having an `.md`
extension, get truncated to the mangled stem `note.`, and resolve to the wrong
file. Verification shows the scenario is unreachable. `resolve_target` begins
with an unconditional `target.replace('\\', "/")`, and everything between that
and the guard only truncates or trims the string — so `target` provably cannot
contain a backslash by the time the guard runs. `note.md\` has already become
`note.md` and resolves as the ordinary bare name. The three sibling guards do
need both separators because they inspect *raw* link targets that never pass
through that normalization. Adding `&& !target.contains('\\')` would have been
a permanently-false condition that reads like a real defence, so the finding is
dispositioned as won't-fix-with-evidence rather than landed as code. See
[[iterations/iteration-195-review-drain-cleanups]].

## DEC-067: `links fix --ignore-target` keeps its name; only `links auto` gains persistence (2026-08-18)

**Decision:** `links fix --ignore-target <substring>` is **not** given an
`--exclude-target-glob`-style alias and is **not** added to `[links.auto]`. It
stays a per-invocation flag with its current name, documented as-is in the
repository's `docs/configuration.md`. The `[links.auto]` section added by
[[iterations/iteration-195a-auto-link-config-exclusions]] persists exactly three
keys — `exclude_titles`, `exclude_target_globs`, `first_only` — all of them
`links auto` flags.

**Why:** The naming similarity is superficial. `--ignore-target` matches a
*substring of the link target as written* (`--ignore-target draft` drops
`[[drafts/x]]` and `[[x-draft]]` alike); `--exclude-target-glob` matches a
*vault-relative path glob against candidate target pages*. They take different
pattern languages and operate on different inputs, so an alias would promise
interchangeability that does not exist, and a shared config key would be worse
still. Adding `ignore_target` to a `[links.fix]` table is also not justified by
evidence: the external-user report behind this iteration was entirely about
`links auto` noise on a title-heavy vault, with no equivalent complaint about
`links fix`. Non-breaking was a hard requirement, and the cheapest non-breaking
option that adds no permanent second spelling is documentation — the
configuration reference now states plainly that the two filters are different
things and why `--ignore-target` is absent from `[links.auto]`.

**Also considered and deferred:** a `--no-first-only` counter-flag, so a vault
with `first_only = true` could get an all-mentions run without editing
`.hyalo.toml`. Out of scope here (the iteration's non-goals fix the surface at
three keys and no new flags), and the workaround — `hyalo links auto` on a
narrower `--file`/`--glob` scope, or a temporary config edit — is adequate.
File a backlog item if a real user hits it.

## DEC-068: `links auto --no-first-only` ships as a conflicting counter-flag (2026-08-18)

**Decision:** `hyalo links auto` gains `--no-first-only`. It forces
first-mention-only **off** for a single run, overriding
`[links.auto] first_only = true`, and clap rejects it alongside `--first-only`
(`conflicts_with`). `AutoFilters::effective_first_only` becomes
`if cli_no_first_only { false } else { cli_first_only || config_first_only }`.
No other `[links.auto]` key gets a counter-flag.

**Why:** [[iterations/iteration-195a-auto-link-config-exclusions]] made
`first_only` persistable, and [[decision-log#DEC-067: `links fix --ignore-target` keeps its name; only `links auto` gains persistence (2026-08-18)]] deferred the counter-flag
"pending a real user hitting it". The re-evaluation this iteration opened with
found no external report — but it did find an internal inconsistency that is
evidence enough on its own: `warn_common_titles`, the other boolean key in the
section, already has `--no-warn-common-titles`. `first_only` was the only
`[links.auto]` setting a run could not opt out of, and the documented
workarounds are both bad — narrowing `--file`/`--glob` changes *what is
scanned*, not *how it is linked* (a different result, not the same result on a
smaller set), and editing `.hyalo.toml` for one run is a mutation of shared
vault state that a killed process leaves behind. The implementation is ~10
lines of merge logic on an existing flag surface, so the cost side of "defer
pending demand" was near zero.

**Why conflict rather than precedence:** `--first-only --no-first-only` on one
command line has no defensible meaning. Silently letting one win makes a typo
in a scripted invocation produce a quietly different vault; a clap error makes
it a build failure. `effective_first_only` still tie-breaks to *off* if the
pair somehow reaches it, so no non-CLI caller can get a surprise first-only
run.

**Not done:** counter-flags for `exclude_titles` / `exclude_target_globs`. They
are unioned lists, so "ignore the config's list for this run" is a different
and larger question (partial vs. total override) with no demand behind it.

## DEC-069: `--dir` selects a vault, not a config (2026-08-22)

**Decision:** `--dir <path>` names the *vault* to operate on and never decides,
on its own, which `.hyalo.toml` applies. Resolution is now a single function,
`config::resolve_effective`, used by every command including `hyalo config`:

1. **No `--dir`** — the CWD's `.hyalo.toml` applies; the vault is its `dir`.
2. **`--dir` canonicalizing to the vault that config already resolves to** — the
   CWD config *still applies*. The existing `note: --dir is redundant` stays,
   because the flag genuinely adds nothing.
3. **`--dir` naming a different directory** — that directory's own
   `.hyalo.toml` applies if present, else built-in defaults. Either way hyalo
   writes a `note:` on stderr naming the file that took over, because this is
   the case where the user's config really does stop applying.

`hyalo config --dir X` reports exactly this, so `config_path` is never `null`
while a config was read.

**Why:** [[dogfood-results/dogfood-v0210-pre-release-iters-191-198]] H-4. Case 2
is the overwhelmingly common layout — config at the repo root with
`dir = "hyalo-knowledgebase"` — and hyalo's behaviour there was to reload
`.hyalo.toml` from *inside* the vault, find nothing, and run on built-in
defaults: no schema, no views, no `[lint] ignore`, no severity overrides, no
`site_prefix`, no changelog path. Measured on this repo, `lint --dir
hyalo-knowledgebase --strict` reported 125 files/694 warnings against the
config-honoring run's 4 warnings — a CI gate written with the flag was
inspecting a different rule set than the one the project maintains, and hyalo's
own hint output emitted `--dir`-bearing commands that walked users into it. The
"redundant" note made it worse by asserting the two forms were equivalent.

**Why not "always load the target dir's config":** that is what the code did,
and it is only coherent if `--dir` is understood as "switch projects". But
`--dir` is documented as "root directory for resolving all file and --glob
paths" and is what `hyalo config`'s own hints emit — it reads as a path
argument, not a project switch. Making case 2 a no-op restores the property the
flag's name implies.

**Why not walk ancestors for a config in case 3:** hyalo has never merged or
inherited configs, and an ancestor walk would make `--dir /tmp/scratch` silently
pick up whatever config sits above `/tmp`. Case 3 keeps the existing rule (own
file or defaults) and only adds the stderr note.

**Consequence:** breaking for anyone who used `--dir <configured-vault>` as a
way to *ignore* the local config. Called out in the changelog with the
migration (point `--dir` outside the configured vault instead).

## DEC-070: unusable `.hyalo.toml` is fatal for writers, advisory for readers (2026-08-22)

**Amended in iteration 318 (with DEC-370/DEC-371):** a preview is no longer exempt.
`Commands::previews_write()` — an explicit `--dry-run` of a writer, or an
`--apply`-style command run without `--apply` (`links fix`/`links auto`, bare
`links`, `okf`, `madr`, `changelog`) — refuses under a malformed `.hyalo.toml`
exactly like the write it predicts (exit 1). `writes()` itself still excludes
previews; the refusal checks both.

**Decision:** A `.hyalo.toml` that exists but does not parse sets
`ResolvedDefaults::malformed`. Commands that would actually write — per
`Commands::writes()`, which excludes `--dry-run` and preview-only forms — exit 1
with the parse diagnostic and touch nothing. Read-only commands continue on
built-in defaults, except that `dir` is salvaged from the file when a lenient
re-read can still find it. The diagnostic is emitted through
`warn::warn_always`, which `--quiet` cannot suppress. `init`/`deinit` are never
blocked.

**Why:** dogfood M-2. One unknown key anywhere in the file discarded everything
including `dir`, so `hyalo links auto --apply -q` could rewrite a tree the
config never pointed at, with no output at all. The asymmetry is deliberate: a
read on the wrong defaults produces a confusing answer the user can discard; a
write produces edits they have to find and undo. Salvaging `dir` narrows even
the read case to "wrong rules" rather than "wrong tree".

**Why `-q` does not apply:** `--quiet` exists to suppress per-file chatter in
scripts. A config that stopped applying is not chatter — it changes which vault
and which rules the command used, which is precisely the thing a script author
must not miss.

## DEC-071: hints carry a `writes` flag, derived not declared (2026-08-22)

**Decision:** `Hint` gains a `writes: bool`, computed inside `Hint::new` from
the command string by `mutation::command_line_writes` rather than passed in by
each hint builder. Text output renders writing hints with a `=>` arrow and a
trailing `[writes]` tag; the JSON envelope always includes `"writes"`. An e2e
gate harvests every hint the CLI emits, runs the ones marked read-only, and
fails on any byte-level change to the vault or `.hyalo.toml`.

**Why:** dogfood M-7. `hyalo find` with two or more filters suggests
`hyalo views set …`, which rewrites `.hyalo.toml`, in the same `-> hyalo …`
list as read-only drill-downs. "Follow the hints" is standing instruction in
this repo's `CLAUDE.md`, so an unmarked mutation is a trap for exactly the
audience hints are written for.

**Why derived rather than declared:** a `Hint::writing(…)` constructor is one
that a future hint site can forget to use, and the failure mode is silent. A
classifier in `Hint::new` cannot be bypassed. Its risk — misclassification —
is covered two ways: `mutation::tests` runs a command corpus through both the
string classifier and the typed `Commands::writes()` and asserts they agree, and
the e2e gate independently proves the read-only marker by executing the hints.

## DEC-072: `links` text puts the fuzzy listing last, and caps every bucket at 20 (2026-08-23)

**Decision:** The `links fix` text report is ordered: counts (now including a
`Fuzzy matches` line), then the fixes that would be — or were — written, then
the actionable buckets (unfixable, out-of-vault, case mismatches, ambiguous,
templated), and *finally* the fuzzy proposals. Each bucket listing is capped at
20 entries with an `… and N more (use --format json for the full list)` footer.
JSON is never capped.

**Why:** dogfood UX-3/UX-4 against GitHub Docs. Fuzzy is the largest listing by
an order of magnitude — thousands of low-confidence guesses that plain `--apply`
will not even write — and it sat directly above the buckets that actually need a
human. The two lists have opposite value density: unfixable and out-of-vault are
short and require judgement, fuzzy is long and is skimmed at most. Ordering by
"how likely is the reader to act on this" puts the short lists where a terminal
still shows them.

**Why a cap rather than a `--verbose` split:** the counts are what make the
report honest, and they are never capped. Capping only the *listings* keeps a
single default output that both reconciles arithmetically and fits on a screen,
without adding a flag whose absence produces a misleading report. A script that
wants everything already has `--format json`, which this iteration also made
worth using (per-fix detail is pinned by e2e).

## DEC-073: `links auto` reports `col` in Unicode scalars, decided by release status (2026-08-23)

**Decision:** `links auto` JSON `col` counts Unicode scalar values, 1-based —
the same convention as `lint`'s `column`. The byte offset the rewriter needs is
retained as a non-serialized `byte_col` field on `AutoLinkMatch`.

**Why now rather than "document the bytes":** iteration 210's plan made this
conditional on release status — switch if the iteration lands before v0.21.0 is
cut, document byte semantics if after. The workspace was still at 0.20.0 with
v0.21.0 on hold for this integrity wave, so the switch rides along with
iter-204's already-documented breaking change instead of costing a second one.
A byte column that is silently *called* a column is the kind of output-truth
defect this whole iteration exists to remove; documenting it would have locked
the wrong semantics in for a release cycle.

## DEC-074: repeated `--index-file` hint paths are shortened, never elided (2026-08-23)

**Decision:** A snapshot-index path in a hint renders in its
working-directory-relative form when that is shorter than the absolute path, and
absolute otherwise. The flag is *not* factored out of the repeated hints into a
one-line preamble.

**Why:** dogfood UX-5 asked for de-duplication of a path repeated four or five
times in one hint block. Every derived `find` hint must carry `--index-file` or
it silently rescans the vault and answers a different question, so eliding it
from the repeats would produce hints that run but lie — the exact failure class
iteration 210 is closing, and a direct violation of its own acceptance criterion
that every emitted hint execute correctly verbatim. Shortening removes most of
the bulk (an index almost always lives inside the project it indexes) while
keeping each line independently copy-pasteable.

## DEC-075: anchors match the rendered GitHub slug as well as the raw heading text (2026-08-23)

**Decision:** A link fragment resolves against a target file's headings when
*either* DEC-060's raw-text rule holds (trimmed, percent-decoded,
ASCII-case-insensitive equality) *or* the GitHub-style slug of the fragment
equals the GitHub slug of a heading. Slugs are lowercased Unicode-aware, keep
alphanumerics plus `-` and `_`, drop all other punctuation, map each whitespace
character to `-`, and carry the renderer's `-1`, `-2`, … duplicate suffixes in
document order. Both sides are slugified, which makes the comparison idempotent.

**Why:** DEC-060 alone accepted only the spelling *no renderer ever emits*.
Every mainstream markdown renderer turns `### Sub Section` into `#sub-section`,
so `[c](t.md#sub-section)` — the form authors actually write — was reported
broken while `#Sub Section` passed. Measured on the GitHub Docs corpus
(`~/devel/docs/content`, 3,710 files): **947 of 2,071 checkable anchors matched
only through the slug rule**, i.e. were false positives before this change. The
remaining 1,048 are genuinely absent from the source markdown (generated REST
reference anchors and Liquid-templated headings), and are still caught — the
check did not become a rubber stamp.

**Why the union rather than a replacement:** Obsidian resolves `[[Foo#tasks]]`
against `## Tasks`, and hyalo's own knowledgebase is an Obsidian vault. Keeping
both conventions costs one extra comparison and serves both audiences; the check
exists to catch dead anchors, and a false positive costs a user far more than a
missed exotic spelling.

**Also decided:** same-file fragments (`[b](#nope)`, `[[#nope]]`) are validated
against the containing file's own headings. They carry no target path, so they
were dropped at parse time and never checked at all. They are collected into a
separate `IndexEntry.self_anchors` list rather than being forced into the link
list — they are not graph edges, and making them edges would silently change
every `--orphan` / `--dead-end` verdict. Only the *broken* ones surface in
`find --broken-links` output.

## DEC-076: a basename-only rescue is gated on whether the author wrote a directory (2026-08-23)

**Decision:** When a broken link matches a vault file by its last path segment
alone, the verdict depends on what the author wrote, not on the leading
character:

- **No directory component** (`[[actions]]`, `[x](actions.md)`) → the target
  asserts no location, so resolving it by stem is the documented Obsidian
  short-form rule. Strategy `ShortestPath`, confidence 0.95, written by plain
  `--apply`.
- **Any directory component** (`[x](guides/actions)`, `[x](/guides/actions)`,
  `[[sub/actions]]`) → the author asserted a location and matching by basename
  discards it. Strategy `BasenameFallback`, reduced confidence, written only
  under `--apply-fuzzy` / `--min-confidence`.

**Why:** iter-200 gated only the *site-absolute* spelling, so
`[x](guides/actions)` was rewritten to `reference/actions.md` by a plain
`--apply` while the byte-identical `/guides/actions` required an opt-in. Same
guess, two gates, and no way to explain the difference to a user — the
2026-08-23 dogfood called it indefensible. A leading `/` is a *syntax* fact; the
presence of a directory is the *semantic* one, and it is the only thing that
distinguishes a location claim from a bare name.

**Cost, measured:** on GitHub Docs `links fix` now reports `fixable: 0,
fuzzy: 4659` where the path-asserting half of those 4,659 used to be written by
a plain `--apply`. That is the same corruption class iter-200's M-1 finding was
about, applied consistently.

**Also decided:** the read-side stem rescue is labelled honestly. A link whose
exact path fails but whose bare stem resolves elsewhere used to be reported as
`link-case-mismatch` with `confidence: 1.0` — a *relocation* dressed as a casing
fix, printed next to an old and new target differing by a whole directory. It is
now `LinkResolution::StemRelocation` → `FixStrategy::ShortestPath` at 0.95, and
`links fix` text output prints each fix's own rule code instead of a hard-coded
`[link-case-mismatch]`.

## DEC-077: a trailing slash prefers the directory index but still falls back to the file (2026-08-23)

**Decision:** `foo/` resolves to `foo/index.md` when that exists and to `foo.md`
otherwise — the permissive rule already implemented in
`discovery::resolve_target`. Iteration 203's plan text ("`foo/` is unambiguously
a directory reference", implying no `.md` fallback) is superseded: the trailing
slash changes the *precedence*, not the candidate set. `foo` prefers `foo.md`
then `foo/index.md`; `foo/` prefers `foo/index.md` then `foo.md`.

**Why permissive rather than strict:** every pretty-URL static site generator
(Jekyll, Hugo, Docusaurus, Next.js) serves the page authored in `baz.md` at the
URL `/baz/`. Making `/baz/` broken whenever `baz/index.md` is absent would
manufacture false positives on exactly the corpora the directory-index work of
iteration 203 exists to support, for no integrity gain — the fallback can only
ever resolve to a file that exists.

**What actually had to change** was not the rule but its *uniform application*.
Three surfaces disagreed:

1. `normalize_link_target` ran relative targets through
   `normalize_path_components`, which drops a trailing slash — so `[a](foo/)`
   resolved to `foo.md` while `[b](/foo/)`, which skips normalization, resolved
   to `foo/index.md`. The slash is now re-attached after normalization.
2. The link graph keyed `/baz/` under the literal key `baz/`, which
   `backlinks baz.md` (which probes `baz.md` and `baz`) can never hit. Trailing
   slashes are now stripped from graph keys after the spelling has been recorded.
3. The graph registered **both** the written key and the resolved key for one
   occurrence, so a single `[b](foo/)` was a backlink of `foo.md` *and*
   `foo/index.md` while `links` reported `ambiguous: 0`. One occurrence now
   produces exactly one key — the resolved one when resolution succeeded, the
   written one otherwise. This generalizes the narrower L-1 rule it replaces.

`find --broken-links`, `backlinks`, `links fix` and HYALO006 now agree on all
eight dogfood spellings, verified corpus-wide against GitHub Docs.

## DEC-078: fix confidence is basename-dominant, and `--apply-fuzzy` has a floor (2026-08-23)

**Decision:** the confidence attached to a `links fix` proposal is
`0.7 · basename_similarity + 0.3 · directory_similarity`, and `--apply-fuzzy`
writes only proposals at or above **0.8** unless the user says otherwise
(`--min-confidence`, or `[links] fuzzy_min_confidence` in `.hyalo.toml`).

**Why the old score had to go:** it was `strsim::jaro_winkler` over the two
filename stems. Jaro-Winkler adds a bonus for a shared prefix, which is exactly
the wrong bias for documentation slugs, and it has no view of the directory at
all. Meanwhile `BasenameFallback` — the strategy that fires when the basename
matches *exactly* — reported a flat constant of 0.6. The result on GitHub Docs
was an inverted ordering:

| proposal | old | new |
| --- | --- | --- |
| `/actions/reference/actions-limits` → `graphql/reference/actions.md` (wrong) | 0.9 | 0.504 |
| `/billing/reference/actions-minute-multipliers` → `…/actions-built-in-queries.md` (wrong) | 0.889 | 0.533 |
| `…/scan-code-for-vulnerabilities/configuring-larger-runners-for-default-setup` → `…/find-and-fix-code-vulnerabilities/…` (correct) | 0.6 | 0.87 |

**The model** (`hyalo-core/src/link_score.rs`):

- *Basename* — a soft token F1 over the slug tokens. Each token is paired with
  its best partner in the other slug, but the pairing only counts above a
  Jaro-Winkler floor of 0.85. Without that floor every unrelated English word
  pair contributes 0.5–0.65 of partial credit and long slugs score high against
  short ones; with it, `actions-limits` vs `actions` drops to 0.667 while the
  typo `configuraton` vs `configuration` stays at 0.96.
- *Directory* — three quarters shared **leading** components, one quarter
  unordered token overlap. Pure membership was tried first and failed: generic
  levels (`how-tos`, `reference`, `guides`) are shared by thousands of
  unrelated pages, so `actions/how-tos/x` scored 0.67 against `billing/how-tos/y`
  and every cross-product substitution cleared the floor.
- *No location claim, no directory term.* A target written with no separator
  (`[[targt]]`) asserts nothing about where the file lives (DEC-076), so
  scoring it against the candidate's directory would penalise it for a claim it
  never made. Site-absolute targets are the opposite case: `/actions` strips to
  a bare `actions` but still claims the site root, so the claim is passed in
  explicitly rather than inferred from the stripped text.
- Relative targets are resolved against the source directory before scoring —
  `../c/target.md` in `a/b/page.md` is a claim about `a/c/`, not about a
  directory named `..`.

**Why 0.8:** measured on the GitHub Docs corpus (3,710 files, 6,099 broken
links), classifying every proposal against the `redirect_from:` frontmatter
GitHub maintains as ground truth (9,467 redirects indexed):

| floor | applied | wrong | unknown | correct (of known) |
| --- | --- | --- | --- | --- |
| none (v0.20.0 behaviour) | 4,659 | 804 | 144 | 82.2% |
| 0.75 | 3,111 | 39 | 17 | 98.7% |
| **0.8 (chosen)** | **2,253** | **15** | **3** | **99.3%** |
| 0.85 | 596 | 11 | 0 | 98.2% |
| 0.9 | 312 | 0 | 0 | 100% |

Accuracy is monotone in the score across the whole range (bands below 0.45 are
under 30% correct, bands above 0.8 are over 99%), which is the real result: the
number is now a usable signal rather than decoration. 0.8 was chosen over 0.75
because it is the same number as the existing `--threshold` default — one fewer
magic constant to explain — and because the iteration's purpose is trust, which
argues for the precision-favouring end of a range where both options clear the
≥90% target. Users who want the extra 858 fixes pass `--min-confidence 0.75`.

**Kept separate:** `--threshold` still means "minimum Jaro-Winkler stem score
for a file to be a fuzzy *candidate* at all". It admits candidates; the
confidence floor decides which admitted candidates get written. Reusing the
stem gate also keeps the composite scorer off the ~99% of the vault that could
never win, so scoring stayed free (13.6s on 3,710 files, unchanged).

**Side effect, accepted:** ranking by the composite instead of the raw stem
score breaks ties the old code declined. Two same-stem candidates in different
directories used to score identically and be rejected as ambiguous; now the
directory-nearer one wins. Fuzzy proposals rose 4,659 → 5,506 and `unfixable`
fell 1,377 → 530, but applied rewrites fell 4,659 → 2,253 because the floor
does the real filtering. Reporting more candidates while writing fewer is the
intended shape.

## DEC-079: `.hyalo.toml` is discovered from ancestors, not just the working directory (2026-08-23)

**Decision:** when the working directory has no `.hyalo.toml`, hyalo walks up to
the **nearest** ancestor that has one and adopts it — but only when that
config's resolved vault contains the working directory. A nearer config that
points somewhere else is not adopted, and the walk does not continue past it.

**Why:** the config was read from CWD and nowhere else, so `cd
hyalo-knowledgebase && hyalo lint` re-rooted on built-in defaults: no schema, no
`[lint] ignore`, no views, no `site_prefix`, `dir = "."`. Nothing was printed.
The `--dir` spelling of the same mistake has warned loudly since iter-201
(DEC-070), and the `cd` spelling is the one people actually make — it is what an
agent does the moment it wants a shorter path. Adoption is the fix rather than a
warning, because the invocation is not wrong: the user is standing inside the
vault their config describes, and every file path they can name is still
vault-relative.

**Nearest wins, containment gates:** walking past a non-matching config to a
further ancestor would make "which file applies" depend on the contents of files
in between — two vaults side by side under one repo could each capture the
other's subdirectories. Stopping at the first `.hyalo.toml` and requiring
containment keeps the answer decidable from the directory chain alone. An
ancestor config that cannot be parsed is still adopted (its vault is taken to be
its own directory), because the alternative is to skip it silently — which is
the failure mode this decision exists to remove.

**Announced only when it widens scope:** in the common case (`cd <vault>`) the
adopted vault *is* the working directory, so nothing about the run changes
except that the settings apply, and hyalo says nothing. From a deeper
subdirectory the vault is genuinely wider than where the user is standing, so a
stderr note names the config and points at `--dir .`.

**Retired:** the "hyalo is configured with dir = X — do not cd into X" warning
(iter-128). It taught users to avoid a workflow that now works. The
absolute-`--file` half of that warning stays: passing `/abs/path/to/note.md`
still resolves, still warns, and is still worth discouraging.

**Side effect, accepted:** `views set`, `types set` and `lint-rules set` run
from inside the vault now write to the ancestor `.hyalo.toml` instead of
creating a new one in the working directory. That is the desired outcome —
nested configs are shadowed and already warned about — but it does mean a run
that previously created a config file now edits one.

## DEC-080: frontmatter writes splice per-key line spans instead of re-serializing (2026-08-23)

**Decision:** every frontmatter mutation re-emits the **original bytes** of every
top-level key whose value did not change, and serializes only the keys that were
added, changed, or reordered. The raw YAML block is segmented into one line span
per top-level key; unchanged spans are copied verbatim, changed spans are
replaced with freshly serialized YAML for that key alone, removed spans (and the
comment block directly above them) are dropped.

**Why:** the writer parsed the whole block into `serde_yaml`/`serde_saphyr`
values and re-serialized everything, so a one-key change rewrote every line the
serializer chose to format differently. On a real GitHub Docs `index.md` that
was **116 of 198 frontmatter lines** for a single added property — long list
items refolded into `>-` block scalars, `'` quote style flipped to `"`. The
round trip was semantically lossless, so nothing was *lost*; but a 116-line diff
for a one-key change is unreviewable, and it makes hyalo unusable in any repo
where frontmatter is under code review. Diff churn is an adoption blocker
independent of correctness.

**Supersedes DEC-006**, which accepted full-block rewrites because the YAML
library could not preserve formatting. The fix does not need the library to:
the unchanged text is never handed to the serializer at all.

**Splice, not a format-preserving YAML crate:** the alternative was to swap the
parser for a CST-preserving YAML library (the `toml_edit` equivalent, which
hyalo already uses for `.hyalo.toml` — that path never churned). No maintained
Rust YAML crate offers `toml_edit`'s fidelity, and swapping the parser would put
every read path, the hardened `Budget`, strict-boolean handling, and duplicate-key
policy back on the table for a formatting problem. Line-span splicing is
confined to the write path and leaves the read model untouched.

**Comments belong to the key below them:** a contiguous run of blank/comment
lines immediately above a key travels with that key — including into oblivion
when the key is removed. Trivia before the *first* key is document-level and
stays at the top; trivia after the last key is a footer and stays at the bottom.
This is a convention, not a YAML rule, but it matches how frontmatter comments
are actually written (`# explains the field below`).

**Verified, not trusted:** span mapping is a heuristic, so the spliced text is
re-parsed and compared against the exact property map the caller asked to write
— same keys, same order, same values — before it is returned. Verification uses
budgets scaled to the frontmatter size limit rather than the tighter read-path
defaults, because a caller is allowed to *write* a value larger than the
read-path scalar budget (the size-budget pre-flight is what rejects those) and
verification must not mistake that for a splicing failure.

## DEC-081: the full-rewrite fallback stays, but is never silent (2026-08-23)

**Decision:** when a frontmatter block cannot be span-mapped, hyalo still
performs the write — by re-serializing the whole block — and emits a
`warning:` on stderr naming the file and the reason. It does **not** refuse.

**Why not refuse:** the fallback triggers on YAML hyalo can read but this
splicer deliberately does not model. Refusing would turn a *cosmetic*
limitation into a hard failure on files that `set` has always handled
correctly, and would leave the user with no in-tool way to change a
property. The prior behavior (full rewrite) is still correct; it is only noisy.

**Corrected fallback-trigger list (iter-219):** the real set that reaches
this fallback is explicit `? key` syntax, top-level flow mappings/sequences,
invalid UTF-8, and mixed line endings (DEC-087). The original list above
also named "directives" and, implicitly, anchors/aliases — both are wrong:
a `%directive` or `&anchor`/`*alias` inside the frontmatter block either
fails the *baseline* parse outright (`Unparseable`, same family as any other
malformed YAML) or — for anchors/aliases specifically — is rejected before
splicing is ever reached, by the parser's own `max_anchors: 0` /
`max_aliases: 0` budget (see DEC-088). Neither reaches this graceful,
whole-block-reserialize fallback; both hard-error, and `set`/`remove`/
`append` skip the file as unparseable rather than silently reformatting it.

**Why not silent:** the entire point of DEC-080 is that unexplained diff churn
destroys trust in the tool. A user who sees 116 changed lines must be able to
tell "hyalo could not do better here, and said so" from "hyalo has a bug".
The warning carries the reason string, so the fallback class is identifiable
from the message alone.

**Not warned:** creating frontmatter on a file that had none, and writing into
an empty `---\n---` block. Neither has any formatting to preserve, so neither is
churn.

## DEC-082: `links auto` emits an alias, not a silent prose rewrite, when matched text differs from the target (2026-08-23)

**Decision:** `links auto --apply` writes `[[link_target|matched_text]]`
whenever the matched surface text is not byte-identical to the emitted
target — including a bare case difference (`Pulls` vs `pulls`) — and only
writes the plain `[[link_target]]` form when the two are identical. The
comparison is exact string equality; there is no separate case-insensitive
carve-out; any difference at all routes through the alias branch.

**Why:** before this decision, `--apply` always substituted the target stem
for the matched text, so `pull requests` became `[[pulls]]` and `PULLS`
became `[[pulls]]` — silently changing what the page renders. On a GitHub
Docs dogfood corpus, 22.2% of proposed insertions (7,968 of 35,860) altered
rendered prose this way; 5,178 of those were pure case differences. No prior
decision documented prose substitution as intended, and the read side
already supported the alias form — `AutoLinkMatch` carried `matched_text`
and `link_target` as two separate fields specifically so the write side
could tell them apart. The fix is confined to the replacement-text
construction (`wikilink_replacement_text` in `auto_link.rs`); the scan and
match logic are unchanged.

**Why exact equality, not case-insensitive-equal-then-plain:** a title
mention that differs only by case is still a case difference the author
chose to write, and `[[target]]` alone would flip it to whatever case the
target's stem happens to use. Preserving the exact surface form via an
alias is strictly safer than guessing which case differences are "close
enough" to normalize away.

**Text-format dry-run output mirrors this:** the `links auto` text renderer
shows `"<matched_text>" → [[target|matched_text]]` (or plain `[[target]]`
when they match) so a dry-run preview shows exactly what `--apply` will
write, not a simplified approximation of it.

## DEC-083: `links auto` ambiguity is checked in the emitted namespace, not just the title namespace (2026-08-23)

**Decision:** a candidate title is excluded from the auto-link inventory
when **either** of two conditions holds: two different source files produce
the identical (lowercased) title-map key (the pre-existing check), **or**
two different source files would each emit the same `link_target` — the
filename stem actually written into `[[…]]` — even though their title-map
keys differ. Both conditions add every implicated title to
`ambiguous_titles`.

**Why the second condition is necessary:** ambiguity has to be checked
against what gets **written**, not against the human-readable title used to
find the candidate. `graphql/reference/pulls.md` (title "Pull requests")
and `rest/pulls/pulls.md` (title "REST API endpoints for pull requests")
have distinct titles — so a title-only ambiguity check sees no conflict —
but both files are literally named `pulls.md`, so both resolve to the same
emitted stem `pulls`. Checking titles alone let `links auto --apply` write
`[[pulls]]` for either mention, a link hyalo's own resolver then reports as
ambiguous (`links` on a real GitHub Docs corpus: `ambiguous` count 0 → 1,492
after such a run).

**Implementation is a second pass over `entries`, not over the survivors of
the first:** a second pass builds `target_sources` — `stem → {source
files}` — directly from the raw index `entries` (minus `--exclude-target-glob`
matches, mirroring the first pass's own exclusion), and removes any
`title_map` entry whose target has more than one distinct source, adding the
target to `ambiguous_titles` if not already present.

The first implementation tried instead grouped `title_map.values()` — the
entries that *survived* the identical-key pass — and passed the
`graphql/reference/pulls.md` / `rest/pulls/pulls.md` synthetic test built to
verify it. It failed on the real GitHub Docs corpus: `rest/pulls/pulls.md`
and `rest/pulls/index.md` happen to share the exact title "REST API
endpoints for pull requests", an *unrelated* first-pass key collision that
removed `rest/pulls/pulls.md`'s own title-map entry before the
target-collision pass ever ran. With that file's contribution gone from
`title_map`, the survivors-only pass saw only `graphql/reference/pulls.md`'s
"Pull requests" entry targeting `pulls` — a lone source, not ambiguous — and
`links auto --apply` wrote `[[pulls]]` 1,429 times before this was caught by
running the fix against real data rather than a 2-file unit test. The lesson
generalizes: an ambiguity check must be computed from ground truth (every
file's own stem, from `entries`), never from a structure that a different,
unrelated collision can have already thinned out. Regression coverage:
`same_stem_different_dirs_and_titles_is_ambiguous`,
`stem_collision_survives_even_when_one_side_title_collides_elsewhere`, and
`same_stem_different_dirs_ambiguity_blocks_actual_writes` in `auto_link.rs`
— the middle test is the real-corpus shape and is the one that would have
failed under the survivors-only implementation.

**AC:** `hyalo links` (the independent resolver) reports the same
`ambiguous` count before and after `links auto --apply` on any corpus —
nothing written by `--apply` may ever appear in that count afterward.
Verified on live GitHub Docs and vscode-docs scratch copies, not only unit
tests, precisely because the unit-test-only version of this fix shipped a
real gap.

## DEC-084: any well-formed `[...]` bracket span is inert, not only ones that resolve to a real link or reference (2026-08-23)

**Decision:** `links auto`'s zone scan treats **every** syntactically
well-formed `[...]` span — an unescaped `[` matched by a later unescaped
`]` within the same paragraph block — as inert, regardless of what is
inside it. This subsumes CommonMark reference-link usages (`[label][ref]`,
`[ref][]`, shortcut `[ref]`, `![ref][ref]`) as a special case, but is not
conditioned on a matching `[ref]: url` definition existing anywhere in the
document.

**Supersedes the iter-217 plan as written.** The iteration's own task list
said: "Shortcut-form detection must not blanket-ban all bracketed text:
only labels that match a definition in the same document are reference
links" — i.e. `[Gamma]` should stay a linkable candidate when no
`[Gamma]: url` definition exists, since otherwise it is just prose in
square brackets. A first implementation did exactly that (gated shortcut
zoning on a document-wide `definitions: HashSet<String>`), passed every
unit test built against that premise, and still corrupted real corpora.

**Why the premise was wrong:** GitHub Docs and vscode-docs both use plain,
*undefined* `[...]` bracket conventions for things that were never links —
GitHub's style guide writes permission-statement placeholders as
`[ACCOUNT ROLE]`; vscode's release notes prefix each entry with a PR area
tag like `[typescript-language-features]`. Neither has a corresponding
`[ref]: url` definition; under the definition-gated design both were
correctly judged "not a reference link" and left open to auto-linking.
Auto-linking "ACCOUNT" or "typescript" inside them spliced `[[…]]` markup
directly against the pre-existing bracket, producing
`[[[account|ACCOUNT]] ROLE]` and `[[[typescript]]-language-features]` —
syntactically valid nowhere, and specifically misread by hyalo's own
wikilink parser as a link with a mangled target (`"[account"`,
`"[typescript"`). Verification against live corpora (not just the 2-3-file
unit tests the definition-gated version passed) caught this: GH Docs
`broken` count rose 6,099 → 6,107, vscode-docs 330 → 371, even after NEW-1
(defined reference links), NEW-2 (wrapped links), NEW-4 (emitted-namespace
ambiguity) were all independently fixed and verified.

**Why blanket-inert is the right trade, not a workaround:** the codebase's
standing zone-scan philosophy — stated for Liquid/HTML in iter-207 and
reused throughout `inert_link_zones` — is "an unterminated marker makes
the rest of the line inert… a missed auto-link candidate costs nothing, a
corrupted file does." A bracket span that isn't a real link is exactly
this shape: ambiguous intent, cheap to skip, expensive to guess wrong on.
Treating every bracket span uniformly (rather than trying to distinguish
"this bracket looks decorative" from "this bracket might resolve someday")
also keeps the rule simple: one fallback arm in `inert_link_zones`'s
existing `[` handling, no new state, no interaction with the definition
collector. The recall this costs — a title mention that happens to sit
inside unrelated brackets never gets linked — was already the accepted
trade-off for every other zone in this scanner.

**What still needs the definition collector:** a `[ref]: url "title"`
*definition line itself*. The `[ref]` part is already covered by the
generic bracket rule, but the destination and title after the colon sit
outside any bracket and would otherwise be ordinary, linkable prose —
`parse_reference_definition_label` and the per-line `is_definition` flag in
`auto_link.rs`'s block builder exist specifically to blank the whole line.

**Regression coverage:** `bracketed_mention_without_a_reference_definition_stays_inert`
and `placeholder_style_bracket_text_is_never_corrupted` in `auto_link.rs`
lock in the corrected behavior; the former replaced a same-named-in-spirit
test that asserted the opposite under the superseded design.

## DEC-085: `lint --fix` JSON renames `errors`/`warnings` to `remaining_errors`/`remaining_warnings` (2026-08-23)

**Decision:** rename, don't unify. Plain `lint`'s `errors`/`warnings` keep
meaning whole-run severity counts, unchanged. `lint --fix`'s JSON — which
used to carry the same key names for a different quantity (violations left
after fixing) — now carries `remaining_errors`/`remaining_warnings`
instead. `dispatch.rs`'s `inject_ext_file_result` (which patches injected
`views`-sourced violations into either shape) now bumps whichever key pair
the payload it is patching actually carries.

**Why not unify the meaning instead:** the two numbers answer genuinely
different questions and both are needed. A CI gate wants "did anything I
couldn't autofix stay broken" (remaining, fix-mode's meaning); an audit
wants "how much is wrong with this vault, before any fix" (whole-run,
plain lint's meaning). Making fix-mode also report whole-run counts would
have made the exit code (already driven by the remaining-after-fix count,
correctly — a fully-autofixed vault should exit 0) disagree with the
`errors`/`warnings` in the same payload it drives. Making plain `lint`
report a "remaining" count makes no sense — nothing was fixed. There was
no single meaning that served both callers; only a key name pretended
there was.

**Why this is worth a breaking JSON-shape change instead of leaving it**:
dogfood NEW-6b — a script reading `.errors` off both `lint` and
`lint --fix` output got answers to two different questions under one key
name, with no signal in the JSON that the meaning had shifted. That is
exactly the class of output-truth defect iter-210/iter-218 exist to
remove elsewhere in this same command's counters (see NEW-6 above, and
BUG-6 in iter-210). Landing it in the same iteration as NEW-6 means one
CHANGELOG entry and one migration note instead of two.

**Blast radius checked:** the other producers/consumers of the old
`errors`/`warnings` keys on the fix-mode shape were `dispatch.rs`'s view-
violation injection path and `run.rs`'s `empty_result_for_command` (the
`--files-from`-resolves-to-zero-files shortcut, which hand-built the
fix-mode JSON shape rather than reusing `ExtLintFixOutput` — review finding
#5 on the first review round switched it to serializing
`ExtLintFixOutput::default()` so this rename, and any future one, cannot
drift out of sync there again). The text renderer
(`format_lint_fix_output_text`) never read those keys at all (the footer is
built entirely from `total_fixed`/`total_remaining`/`total_conflicts`), so
no text-output change was needed.

## DEC-086: the splice engine extends inside a key's own span — one appended or removed list item is a line-level edit, not a whole-value re-serialize (2026-08-23)

**Decision:** when a top-level key's *value* changes, and both the old and
new values are arrays of plain scalars differing by exactly one item
(append at the end, or removal of one item anywhere), `splice_frontmatter`
edits only that item's line(s) instead of re-serializing the whole list.
Block-style lists (`key:\n  - a\n  - b\n`, indented or compact-flush) get
one inserted or deleted dash line; flow-style lists (`key: [a, b]`) stay
flow, rebuilding just the bracket interior. Anything else about the change
— replacement, reorder, multiple items, a non-scalar item anywhere in the
list — falls through to the existing whole-key re-serialize from DEC-080;
this is strictly additive to that path, not a replacement for it.

**Why:** DEC-080 fixed cross-key diff churn (`set` on one key no longer
rewrites every other key), but `append`/`remove <key>=<value>` — which only
ever change a list by exactly one item — still fell into the *within-key*
"Changed" branch and re-serialized the whole list's value. On a real
GitHub Docs corpus, one appended `redirect_from` entry churned more than
one line in 361 of 406 files (worst case 118 lines, `admin/index.md`) —
DEC-080's own bar ("touch only what changed") applies just as much inside a
key's span as across keys, and this was the same defect relocated rather
than fixed.

**Detected structurally, not by caller intent:** `splice_frontmatter` has no
way to know whether a value change came from `append`, `remove`, or a
`set --property tags=[...]` full replacement — all three funnel through the
same parse → mutate → write cycle and hand the splicer only the before/after
property maps. So the append-one/remove-one shape is classified purely from
comparing the two array values (`classify_list_delta`): this is what makes
the fix apply uniformly to `append`, `remove --property k=v`, and
`remove --tag t` without any CLI-layer changes — all three already produce
exactly this "array shrinks/grows by one scalar" shape in memory.

**Verification gate covers this too:** like every other heuristic in this
module, a list splice that doesn't match reality (wrong line count, tabs,
an item that turns out to be multi-line) is caught by re-parsing the
spliced output and comparing it against the requested property map before
returning `Spliced`; anything that doesn't verify was never at risk of
reaching disk wrong, only of missing the minimal-diff optimization.

**A list that "looks like" flow or block but doesn't fit the model still
falls back, and still warns — for both append and remove:** the first
implementation checked whether the *new item* could be inlined before
checking whether the body even *was* a flow list, so a non-inlineable item
appended to a flow list took the `NotApplicable` path and silently
re-serialized flow to block with no warning — precisely the DEC-081
violation this decision exists to prevent (caught in PR #250 review, M1).
The fix reorders the checks: `is_single_line_flow(body)` is evaluated
first, so once a body is recognized as flow-shaped, *any* reason splicing
fails inside it — an unrenderable new item, or (M2/M3) the existing list
itself having a trailing `#`-comment the tokenizer can't represent —
routes to the explicit `FlowListNotModellable` fallback, symmetrically for
`ListDelta::Append` and `ListDelta::Remove`. The same logic applies to
block lists: a `#`-comment interleaved between item lines used to silently
fall through to a whole-key re-serialize that discarded the comment with
no explanation (M6); `is_unmodellable_block_list` now detects "this is
block-sequence-shaped but doesn't split cleanly" and routes it to a
dedicated `BlockListNotModellable` fallback instead. Both are a wider
hammer than strictly necessary for a one-key problem, but reuse DEC-081's
existing "full rewrite, always announced" machinery rather than inventing
a narrower warning channel for shapes expected to be rare in practice
(short redirect/alias/tag strings without comments, not multi-paragraph
values or heavily annotated lists).

## DEC-087: mixed line endings get an honest full-rewrite fallback, not a silent per-line-preserving splice (2026-08-23)

**Decision:** when a frontmatter block's lines don't all share the same
line-ending style as its opening `---` line, the write path treats this the
same as any other DEC-081 fallback trigger: skip the minimal-diff splice
entirely, re-serialize the whole block, and warn on stderr that the
frontmatter mixed line endings. The block (and thus the file) still ends up
on one consistent style afterward — that part doesn't change — but it is no
longer silent.

**The bug this replaces:** `find_body_offset` recorded only the *opening*
delimiter's line-ending style; the write path re-expanded every line to
that one style unconditionally. A file with `\r\n` on some lines and `\n`
on others round-tripped through `set` with those `\r`s dropped (if the
opening line was `\n`-terminated) or spuriously added to originally-`\n`
lines (if the opening line was `\r\n`-terminated) — with an empty stderr.
`splice_frontmatter`'s own mixed-endings guard didn't catch this either: it
only rejects a *lone* `\r` not paired with `\n` (embedded literal `\r`
inside a value), which is a different, narrower concern from *which* lines
use which paired terminator.

**Why the honest-warning option, not per-line preservation:** the
alternative — tracking each line's original terminator through the splice
and re-emitting it verbatim — would mean every span boundary, every
`serialize_one` call, and the whole-document fallback's own re-serialize
step would all need to carry and restore individual line endings, not just
one block-wide style. That is real engineering weight for a shape hyalo has
never claimed to preserve losslessly (mixed EOL within one file is already
unusual enough that Git itself normally flags it). DEC-081 already has a
"fall back and say so" contract for exactly this kind of edge case;
reusing it is far cheaper than building a second preservation mechanism,
and satisfies the actual complaint (no *silent* churn) without it.

**Detection is free:** `find_body_offset` already reads every line of the
block to find the closing delimiter; checking each line's terminator
against the opening line's while it does so costs nothing extra. Only a
newline-terminated line can mismatch — the file's very last line, if it
lacks a terminator entirely (see DEC-089), is not treated as a mismatch;
that is NEW-16a's concern, not this one's.

## DEC-088: the frontmatter parser's scalar-content budget matches the documented 64 KiB limit, and its errors don't leak internals (2026-08-23)

**Decision:** `hyalo_options()`'s `Budget.max_total_scalar_bytes` is set to
`MAX_FRONTMATTER_BYTES` (64 KiB) instead of the prior 8192. Every
`serde_saphyr` parse error that reaches a user (four call sites: the two
production frontmatter-parse paths plus the two scanner fast-paths) is now
passed through `friendly_parse_error`, which intercepts the two variants
whose `Display` renders Rust struct/Debug syntax — a budget breach
(`budget breached: ScalarBytes { total_scalar_bytes: 8205 }`) and a
duplicate key (`..., set DuplicateKeyPolicy in Options if acceptable`, a
hint about hyalo's own internal `Options` type) — and replaces them with
plain, actionable text naming what happened. Every other `serde_saphyr`
error variant's own `Display` is already clean and passes through
unmodified.

**Why the budget was wrong:** `MAX_FRONTMATTER_BYTES` (the documented "64
KiB / 2000 lines" limit in `set`/`remove`/`append --help`, and the
pre-flight check every write already enforces) is a limit on the *whole
frontmatter block*. The parser's own internal `max_total_scalar_bytes`
budget — meant as defense-in-depth against pathological inputs, not a
user-facing limit at all — was independently set to 8192 bytes, a fraction
of the documented ceiling. A real GitHub Docs `admin/index.md` at 7,961
bytes of frontmatter was about 40 redirect entries from becoming unreadable
by hyalo, well inside its own documented budget. Scalar content is a
subset of total block bytes, which every caller already caps at
`MAX_FRONTMATTER_BYTES` before the parser budget is even consulted, so
raising this to match can never make the *effective* ceiling looser than
what was already documented and enforced elsewhere.

**Why interception, not a new error type:** `serde_saphyr::Error` is
`#[non_exhaustive]` and its message formatting is a library concern hyalo
doesn't control. Rather than growing a parallel error hierarchy,
`friendly_parse_error` *matches on* `unwrap_snippet(err)` — walking past
`Error::WithSnippet` wrappers only to reach the two offending shapes
(`Error::Budget`, `Error::DuplicateMappingKey`) for pattern-matching, not
by string-matching the rendered message, which would be fragile against
upstream wording changes.

**Every other variant returns the original, still-wrapped error (PR #250
review, M4):** the first implementation's catch-all arm called
`.to_string()` on the *unwrapped* inner error returned by
`unwrap_snippet`, which discards `Error::WithSnippet`'s source-context
caret/window — for the common cases this function was never meant to
rewrite (bad indentation, an unexpected token), this made error quality
strictly worse than before the fix, the opposite of the goal. The catch-all
now returns `err.to_string()` — the original, outer error — so `unwrap_snippet`
is used only to decide *which* branch to take, never to build the returned
message for anything but the two variants actually being rewritten.

**Location is preserved, not dropped, on the rewritten variants:** both
`Error::Budget` and `Error::DuplicateMappingKey` carry a `location` field;
the first cut of the rewrite discarded it, which broke an existing CLI-side
test (`terse_root_cause_strips_duplicate_key_policy_advice`) that depended
on line/column surviving into the terse message. `friendly_parse_error`
now appends `" at line X, column Y"` — the exact phrasing
`serde_saphyr`'s own localizer uses elsewhere, matched deliberately rather
than invented — and omits it entirely when the location is
`serde_saphyr::Location::UNKNOWN`, rather than printing "at line 0, column 0".

**The scalar-byte limit named in the `ScalarBytes` message is passed in,
not hardcoded (L13):** `splice_frontmatter`'s own verification pass parses
with a 2x budget (`MAX_FRONTMATTER_BYTES * 2` — see DEC-086's
verification-gate note), specifically so a caller-supplied value larger
than the read-path budget isn't mistaken for a splicing failure. That path
doesn't currently route its errors through `friendly_parse_error` (they're
discarded and turned into a generic `VerificationFailed` fallback instead),
but `describe_budget_breach` takes `scalar_byte_limit` as an explicit
parameter rather than reading the `MAX_FRONTMATTER_BYTES` constant
directly, so a future caller wiring that path through here cannot silently
get a message naming the wrong limit.

## DEC-089: NEW-16 write-path residue — no invented trailing newline, a narrow dotted-key guard, and a retype advisory (2026-08-23)

**No invented trailing newline (NEW-16a):** a file whose last three bytes
are literally `---` — no body, no trailing newline anywhere after the
closing delimiter — must round-trip that way. `find_body_offset` now
records whether the closing `---` line itself was newline-terminated; the
write path only appends the delimiter's line-ending after the closing
`---` when there is a body to separate from, or the original already had
one there. Creating brand-new frontmatter (no prior close to inspect)
always gets the separator, matching existing behavior for that case.

**Dotted-key collision guard, not path syntax (NEW-16b):** `hyalo` has
never supported dotted paths in `--property`; `set --property a.b=x`
always writes (or overwrites) a literal top-level key named `"a.b"`. That
is silently wrong specifically when `a` already exists as a mapping — the
GitHub Docs repro is `--property versions.fpt=X` against a file with an
existing `versions:` map, which used to create a `versions.fpt` key
sitting right next to the map it looked like it should have nested into.
`set`/`append` now reject that one collision with an error naming the
file and the colliding key — and the error's hint spells out what to do
instead (edit the file directly to change a value inside the map, or
choose a non-colliding key name) rather than only explaining what's
unsupported. A dotted key with no colliding map is unchanged — still a
literal flat key — because adding real nested-path support is explicitly
out of scope for this iteration; only the confusing collision is guarded
against, not the general case. `remove` is not guarded: removing a
nonexistent literal dotted key is already a harmless no-op (reported as
skipped), not a data-corruption risk.

**Runs as a whole-batch pre-pass, not a mid-loop check (PR #250 review,
M5):** the first implementation checked for the collision *inside* the
per-file read-modify-write loop and `return`ed immediately on a hit. On a
50-file batch, hitting the collision on file 7 left files 1-6 already
written to disk, and skipped the end-of-loop `save_index_if_dirty` call
entirely — a partial write plus a stale on-disk snapshot index, exactly
the kind of half-applied batch mutation the rest of this codebase goes out
of its way to avoid (see the existing BUG-D pre-validation pass in both
`set` and `append`, which this guard now sits next to). The fix moves the
check into its own read-only pass over every filtered file, run before any
mutation and before the (also pre-existing) `--validate` pass — reject the
whole batch, or don't touch anything.

**Retype advisory reuses the existing advisory mechanism, scoped to avoid
noise (NEW-16c):** `set`'s CLI argument is always a bare string, so type
inference has no way to know a property was deliberately quoted to stay
text — `code: '42'` (string) silently becoming `code: 42` (number) via
`set --property code=42` is inherent to how the CLI parses values, not a
bug to fix. What was missing was visibility: `advisory_note` (which already
carries the BUG-B date advisory and the iter-181 enum/pattern advisory)
gained a third branch that fires when the *first mutated file's*
pre-existing value for that property was a string and the newly inferred
value is a number or boolean — a third branch in the same function, not a
new mechanism. Scoped to "was previously a string, now isn't" rather than
"is a number/boolean at all" specifically to avoid noise on properties
that are numeric by design (`priority=3` on a file where `priority` never
existed, or was already numeric, does not fire this advisory) — the
surprising case is specifically the type *changing* under an existing
value, mirroring how the date advisory only fires when a date-typed
property's *new* value fails to look like a date, not on every write to
that property.

**Wording hedges the batch-vs-sample gap (PR #250 review, L11):** the
sampled value comes from exactly one representative file — the same
"first mutated file" sampling `batch_type_from_file` already uses for
schema resolution — not from every file the batch touches. The first cut
of the message ("was previously stored as a string") stated this as fact
about the whole batch; it now reads "at least one matched file previously
stored this property as a string ... (other matched files may differ)" so
the advisory doesn't imply a guarantee about files it never actually
inspected.

## DEC-090: CI gate for broken anchors is `find --strict`, not a new lint rule (2026-08-23)

**Decision:** UX-2's CI-gate finding ("a vault whose only defect is a dead
heading anchor exits 0") is closed with a general `--strict` flag on `find`
— exit 1 when the query returns any results, 0 when empty — rather than a
new HYALO00N lint rule alongside HYALO006 (broken-link, target only).
`find --broken-links --strict` is the anchor-gating command; the flag also
composes with any other `find` filter (`find --property status=draft
--strict`, `find --orphan --strict`, ...), so the same primitive covers
every "fail CI if this query finds anything" use case, not just anchors.

**Why not a new lint rule:** HYALO006's vault-wide context
(`LinkLintContext`, built once per `hyalo lint` invocation) tracks only a
case/stem index for target *existence* — it has no per-file heading data at
all. Anchor checking needs the target file's headings, which `find`
already has for free (`IndexEntry.sections`, populated for every file by
the same scan that builds the index) but `hyalo lint`'s vault-wide context
does not. Adding it would mean either a second full disk scan inside
`hyalo lint` just for this one rule, or threading a shared sections cache
through the lint dispatch/rayon-worker plumbing HYALO006 was carefully
built around (see the `LinkLintContext` doc comments) — real, but
disproportionate infrastructure work for a small-batch item, when `find`
already does the exact check for `--broken-links`/`--fields links` and
only needed an exit-code path bolted on.

**`links fix` gets a narrower, budget-conscious version instead of the same
machinery:** `links` (dogfood NEW-15) still needed *some* anchor signal —
"Broken links: 0" was misleading a reader into trusting a vault that
actually had dead anchors. `hyalo_core::link_fix::count_broken_anchors`
mirrors `find`'s own anchor check (`resolve_link_from_source` +
`anchor::fragment_matches_headings`) but is gated to run only when
`broken.is_empty()` — the note it feeds ("N broken anchors — see `find
--broken-links`") is only meaningful when targets are otherwise clean, and
gating on that condition means the extra resolution pass never runs on a
vault that already has broken targets, the common case on a large,
imperfect corpus (GH Docs, MDN) where the perf cost would have mattered
most. `summary`'s own `broken_anchors` figure (NEW-15) is NOT gated the
same way — `summary` is a deliberate full vault-health report, not a
fix-loop's advisory note, so it always pays the cost for an accurate
number.

**Numbers are not expected to match 1:1 across commands:** `summary`'s
`broken_anchors` counts *links*; `find --broken-links`'s `total` counts
*files*. A file with two dead anchors contributes 1 to the file count and
2 to the link count. This mirrors how `broken`/`out_of_vault` already
differ in unit from `find`'s own counts — the fix for NEW-15 is that
neither figure may claim *zero* while the other reports something, not
that the two numbers must be numerically identical.

## DEC-091: `--dir` ancestor-config discovery extends config trust to a second entry point, boundary deferred to iteration 221 (2026-08-24)

**Decision:** NEW-17's iter-220 fix (`load_config_for_dir`) gives `--dir
<foreign-tree>` the same ancestor-discovery fallback `cd <foreign-tree> &&
hyalo …` already had since iter-213 (UX-1): when `<foreign-tree>` has no
`.hyalo.toml` of its own, hyalo walks up looking for the nearest ancestor
`.hyalo.toml` whose configured vault contains `<foreign-tree>`, and — if
found — that file's `[lint]`, `[scan]`, `site_prefix`, and rule settings
govern the run. This is a deliberate widening of *where* an ancestor config
can be discovered from (a second entry point, `--dir`, not just the real
process CWD), not a new trust *rule* — the discovery logic itself
(`discover_ancestor_config`) is unchanged and iter-213's own containment
check (the ancestor's configured vault must actually contain the target
directory) still applies identically on both paths.

**Why this matters and why it is not fixed here (PR #251 review L10):** the
practical effect is that a `.hyalo.toml` living in *any* ancestor of a
`--dir` target — not just an ancestor of the real CWD — can now govern a
run. On a shared machine or a checkout with an untrusted or unexpected
ancestor directory (e.g. a `/tmp/.hyalo.toml` left by another process or
user), `--dir /tmp/some/deep/path` could silently inherit `[lint] ignore`,
`[scan]`, `site_prefix`, or rule overrides from a file the invoking user
never asked for and may not even know exists. This is the same class of
concern the `cd`-based path already had since iter-213 — NEW-17 did not
introduce the *risk*, only a second code path that reaches it — and drawing
a trust boundary around config discovery (e.g. refusing to adopt an
ancestor config outside some allowed root, or requiring an explicit opt-in)
is real design work with its own trade-offs against the discoverability
`cd <vault> && hyalo …` depends on. That is exactly the subject of
[[iterations/iteration-221-config-dir-boundary]], already planned before
this review; iter-220 does not attempt it. This DEC exists so the extension
is documented and traceable to where the boundary is meant to land, not
silently widened and forgotten.

## DEC-092: a project-local `dir` outside its own config directory is a hard refusal, not a clamp (2026-08-24)

**Decision:** [[iterations/iteration-221-config-dir-boundary]] closes H-1
(re-confirmed as F-6 in the deep-analysis-2 review): a project-local
`.hyalo.toml`'s `dir` — absolute, or netting above the config directory
after resolving `..` — now refuses the run outright rather than being
honored or silently clamped. `load_config_from` validates `dir` immediately
after a successful TOML parse, before any other field is even looked at; a
violation short-circuits to `ResolvedDefaults::dir_out_of_bounds_for`, which
leaves `dir` at the hardcoded `"."` default (never the offending value) and
records a diagnostic in a new `dir_out_of_bounds: Option<String>` field,
kept deliberately distinct from `malformed` (the TOML parsed fine; this is a
policy refusal, not a parse failure). The diagnostic names both the
offending `.hyalo.toml` and the exact `dir = "…"` value, and points at
`--dir` as the escape hatch. It is emitted through `warn::warn_always`
(survives `-q`, same as `malformed`), and every command that can touch the
filesystem refuses to run while it is set — **reads included, not just
writers** — since the whole point is that even a read must not operate
against a boundary the config was never entitled to set for itself. The one
exception is `hyalo config` itself, which reports `dir_out_of_bounds: true`
plus the reason in both JSON and text and keeps working, because surfacing
exactly this is its job.

The gate only fires when no `--dir` was given
(`crates/hyalo-cli/src/run.rs`, gated on `!dir_from_cli`): `--dir` is the
user's own explicit choice, and `EffectiveConfig::dir` is always the literal
`--dir` value in every branch of `resolve_effective` — never a discovered
config's own `dir` field — so a run with `--dir` given is safe regardless of
what an ancestor `.hyalo.toml` (adopted via DEC-091's second discovery
entry point) wrote. A `dir` that stays at-or-below the config directory,
including a bounded round-trip like `sub/../kb`, is unaffected and is now
lexically normalized (`lexically_normalize_relative`) so the round-trip
behaves like writing `kb` directly rather than requiring the phantom `sub/`
to exist on disk. Symlinks are checked too: when the resolved path already
exists, both sides are canonicalized and compared for real containment, so
a `dir` that is lexically bounded but physically escapes through a symlink
is still refused.

**Why refuse instead of clamp:** hyalo is agent-driven — CLAUDE.md instructs
agents to run its hints verbatim — so a hostile cloned repo whose
`.hyalo.toml` widens `dir` is a plausible write-scope-escape primitive
against exactly the audience most likely to run it unattended. Silently
clamping to the config directory would fix the escape but would still let
the config decide, unannounced, that the user's intended scope was wrong;
DEC-070 already establishes that a config-integrity problem this large must
be loud, not quietly worked around. Refusing everything (not just writers,
unlike DEC-070's malformed-config split) is the stricter twin of that
stance: DEC-070's read/write split exists because a *read* on a wrong-but-
bounded default vault is merely confusing, while a read that followed an
attacker-chosen `dir` could itself be the information disclosure — the
asymmetry that justifies leniency for readers there does not hold here.

**Relationship to DEC-069/070/071 (iter-201) and DEC-091 (iter-220):**
DEC-069/070/071's throughline is "no silent config discard" — a config that
stops applying, or applies with missing pieces, must say so loudly rather
than let a command run quietly degraded. DEC-092 is the same stance applied
to the opposite direction: a config that tries to *apply more than it
should* must refuse loudly rather than be silently honored or silently
narrowed. DEC-091 documented that ancestor-config discovery (DEC-069's case
1, extended by iter-220 to a second entry point) had no boundary check on
what an adopted config's `dir` could say, and named this iteration as where
that boundary would land — DEC-092 is that boundary, and it protects both
discovery entry points identically since the gate lives in
`load_config_from` itself, not in either caller.

**Non-goals, deferred to [[iterations/iteration-222-security-robustness-batch]]:**
alternate data streams are a known gap (M-2), not addressed here. Windows
drive-relative paths (`C:foo` without a root, distinct from the also-rejected
`C:\foo`) turned out to be in scope, not out of it: `Path::is_absolute()`
returns `false` for `C:foo` on Windows, so it is not caught by the
absolute-path check, but `validate_project_local_dir`'s component walk still
refuses it — a `C:foo` value lexes to a single `Prefix` component, which the
walk's catch-all arm treats as an escape (PR #253 review, finding 3). The
broader Windows/ADS hardening iteration 222 was scoped for remains open;
this DEC only corrects an inaccurate claim that `C:foo` specifically passed
through unrefused. Sandboxing hyalo against a fully hostile repo beyond the
write-scope root remains out of scope for a local single-user CLI.

## DEC-093: `--jq` is bounded by a worker-thread wall-clock deadline, not a cooperative step check, because jaq exposes no interruption hook (2026-08-24)

**Decision:** [[iterations/iteration-222-security-robustness-batch]] closes
F3-1: `apply_jq_filter_result` (`crates/hyalo-cli/src/output.rs`) now
compiles and executes a user-supplied `--jq` filter on its own thread and
waits on `JQ_TIME_LIMIT` (3 seconds) via `mpsc::Receiver::recv_timeout`.
Only `filter_code: String`, `value: serde_json::Value`, and the final
`Result<String, String>` cross the thread boundary — a compiled
`jaq_core::compile::Filter` and `jaq_json::Val` both hold `Rc` internally
(`Val::Arr(Rc<Vec<Val>>)`, `Val::Obj(Rc<Map<..>>)`, plus `Rc` inside
jaq-core's own list types) and so are not `Send`; compiling *inside* the
worker thread instead of passing a pre-compiled filter across the channel
avoids ever needing them to be. On timeout the function returns an error
without joining the worker: both call sites (`output_pipeline.rs`, `run.rs`'s
`hyalo config --jq`) format that error and return almost immediately, so the
whole process — worker thread included — is torn down by the OS shortly
after, which is what actually bounds the abandoned thread's resource use,
not anything inside the thread itself. A second, cheap, in-loop guard —
`JQ_MAX_OUTPUT_VALUES` (1,000,000) — caps total emitted *value count*
alongside the pre-existing `JQ_OUTPUT_CAP` (10 MiB emitted *bytes*), so a
filter producing millions of tiny values can't outlast the byte cap.

**Why a thread instead of a step counter:** the two reviewed repros
(`hyalo find --jq 'def f: f; f'` — infinite recursion, never emits a value,
~1.6 MB RSS, pure CPU spin; `hyalo find --jq '[range(3e8)] | length'` —
verified 8.7s / 4.8 GB peak RSS to print one number) both do their unbounded
work *inside a single opaque jaq evaluation step* — `[range(3e8)]` builds
the whole 300M-element array before the interpreter ever yields a value back
to Rust, and `def f: f; f` never yields at all. jaq-core 3.0.0's public API
(checked: no `fuel`/`budget`/`step_limit` type or method in the crate)
offers no way to interrupt mid-step, so a "check the clock between values
pulled from the output iterator" approach — which would be cheaper and finer
grained — cannot catch either repro: the for-loop body in
[`execute_jq_filter`] never runs even once for the first case, and only runs
after the full 8.7s block for the second. A wall-clock deadline on a
separate thread, relying on process teardown to reclaim whatever the
abandoned thread had allocated, was the only mechanism available without
forking jaq or wiring a non-portable OS memory rlimit. Verified empirically
(release build, `[range(3e8)] | length`): unmitigated the query alone costs
8.7s/4.8 GB; with the fix, `hyalo find --jq '[range(3e8)] | length'` returns
a clean error at ~3s with peak RSS around 1.7–2.3 GB (bounded by the
deadline window, not the full computation).

**Deadline choice:** 3 seconds. Measured against real corpora (GitHub Docs,
3,710 files; MDN, 14,394 files) a realistic heavy filter (`map`/`select`/
`sort_by`/`group_by` over every result) added well under half a second of
jq-only time on top of the disk-scan/envelope-build baseline — comfortable
headroom under the deadline. `--jq --help` documents all three limits (time,
value count, byte size) so an agent hitting one gets an actionable message
rather than rediscovering the ceiling by trial and error.

**Non-goals:** the internal, hyalo-authored filter templates used for
`--format text` rendering (`FILE_OBJECT_FILTER` and friends, dispatched via
`lookup_filter`/`build_file_object_filter`) are trusted, reviewed strings —
not attacker/user input — and are called once per rendered item, so they
were deliberately left on the existing cached, unthreaded path
(`apply_jq_filter`/`run_jq_filter_cached`); wrapping every one of those in a
thread spawn would be a real per-item perf cost for no security benefit.

**Follow-up from the PR #254 review round (2026-08-24):** two gaps in the
first cut, now closed or documented:

- A single pathological *value* — `"x" * 2000000000`, ~4.0 GB peak RSS in
  ~1.5s — finished well inside the 3s deadline while defeating both output
  caps, because `execute_jq_filter` only measured a value's size *after*
  `.to_owned()`/`from_utf8_lossy()` had already duplicated it into a second
  multi-GB buffer. Fixed by checking a `Val::TStr`/`Val::BStr`'s raw byte
  length against `JQ_OUTPUT_CAP` before any copy — the value still borrows
  from the interpreter's own `Val` at that point, so the check is free.
  Measured: peak RSS for the same repro dropped from ~4.0 GB to ~2.0 GB
  (jaq's own internal string-repeat allocation is the residual cost; nothing
  on our side can intercept construction *inside* a single interpreter
  step, per the reasoning above). No equivalent pre-check exists for a
  large *non-string* value (`Display`'s `to_string()` gives no length
  preview before building the whole formatted string) — that residual case
  is bounded only by `JQ_TIME_LIMIT`, documented as such rather than
  silently claimed to be covered.
- **Known, accepted, unfixed gap:** `def f: [f]; f` overflows the native
  thread stack and hits Rust's abort-on-stack-overflow guard (`exit 134`),
  killing the whole process before the deadline (or anything else) ever
  gets a chance to run. This is not a regression introduced by running the
  filter on a separate thread — the identical filter overflows any thread's
  stack, worker or main, since jaq's recursive evaluation has no depth
  limit either — and there is no user-space hook that intercepts a stack
  overflow before the OS/runtime aborts the process. Documented on
  `JQ_TIME_LIMIT`'s doc comment rather than left as a silent gap; no fix is
  planned (would require jaq upstream to add its own recursion-depth guard,
  or evaluating on a growable/guarded stack, both out of scope here).

## DEC-094: `task toggle --section` refuses an ambiguous multi-heading match instead of silently applying to all of them (2026-08-24)

**Decision:** [[iterations/iteration-223-query-output-correctness]] closes
F-1: `resolve_task_lines` (`crates/hyalo-cli/src/commands/tasks.rs`) now
scans the target file's outline via `SectionScanner` +
`hyalo_core::heading::build_section_scope` *before* resolving `--section` to
task lines. When the filter matches more than one distinct heading instance
(e.g. two `## Tasks` headings under different ADRs), the command bails with
an error naming every matched heading's line number and suggesting `--line`,
rather than toggling every task under every match. A single matching
heading — even one with several tasks under it — is unaffected. This
applies to all three `--section` consumers that share `resolve_task_lines`
(`task read`, `task toggle`, `task set`), so the read path also refuses an
ambiguous selector rather than silently reading from an arbitrary one of the
matches.

**Why refuse rather than an opt-in flag:** the review offered two options —
refuse by default, or require an explicit `--all-sections`/`--nth` flag. The
`links` command already establishes the vault's precedent for a selector
matching more than one thing: it reports `ambiguous: N` rather than picking
one silently. `task toggle` writes immediately with no dry-run gate by
default, so an over-broad `--section` match is not just a wrong *read* but
an actual mutation of tasks the user never intended to touch — the same
asymmetry DEC-092 used to justify a stricter stance for writers than
readers. An opt-in `--all-sections` flag would still require the same
detection logic to decide when to suggest it, so refusing by default is not
meaningfully more expensive to implement, and it fails safe: a vault that
happens to reuse a heading name never has its tasks silently over-toggled,
even before its owner learns the flag exists.

**Why detect via `build_section_scope` instead of comparing task-section
text:** the naive fix — count distinct `t.section` strings among matched
tasks — cannot distinguish two *different* headings that happen to share
text (the exact case this fix targets) from one heading with many tasks
under it, since both produce one distinct string. Reusing
`build_section_scope` (already the mechanism `find --section` uses to turn a
filter into heading-anchored line ranges) counts *heading occurrences*
directly — one `SectionRange` per matching heading in the outline,
regardless of how many or how few tasks sit under each — which is the
correct unit of ambiguity here.

**Asymmetry with `find --section` (review round, 2026-08-24):** `find
--section` uses the same `build_section_scope` primitive as this fix but
does the opposite thing on an ambiguous multi-heading match: it unions every
matched heading's scope within a file, rather than refusing. This is
deliberate, not an oversight. `find` is a vault-wide, read-only query —
different files legitimately have different heading structures, and there
is no single "the" match to disambiguate against the way there is for a
selector scoped to one file's mutation. Refusing per-file would mean one
file with a duplicate heading silently drops out of a `find --section`
result set entirely (or, worse, aborts a vault-wide query over one
unrelated file), which is a worse failure mode for a search command than
the union it already produced correctly before this iteration. The
asymmetry is intentional: mutation commands (`task toggle`/`read`/`set`)
refuse because an over-broad match risks writing to (or reading from) the
wrong place with no dry-run gate; `find` unions because there is no "wrong
place" for a read spanning the whole vault, only a broader result. A
one-line stderr summary ("`--section` matched more than one heading in N
file(s)") was added so the union isn't silent, without a per-file note that
would spam a large result set. See `find --help` (`FindFilters::sections`
doc comment and the `FILTERS` section of `find`'s `long_about`) for the
user-facing statement of this asymmetry.

## DEC-095: BM25 CJK tokenization uses overlapping character bigrams, with a per-index `tokenizer_version` so a stale persisted index falls back to live re-tokenization instead of serving unmatchable results (2026-08-24)

**Decision:** [[iterations/iteration-223-query-output-correctness]] closes
F-2: `bm25::tokenize` (`crates/hyalo-core/src/bm25.rs`) now detects
scriptio-continua runs — CJK ideographs (including compatibility/extension
blocks), Hiragana, Katakana, Hangul syllables, by codepoint range — and
tokenizes them as overlapping character bigrams instead of one whole-run
token. Previously `text.split(|c| !c.is_alphanumeric())` treated an entire
whitespace-free CJK run as a single token, so `hyalo find 日本語` returned
zero hits on a file containing the query verbatim: the module claimed
"Unicode-aware" tokenization but was Unicode-*safe*, not CJK-*aware*. The
same `tokenize()` function tokenizes both documents and queries, so the fix
is symmetric with no separate query-side change needed; a plain (unquoted)
multi-bigram CJK query becomes several `Must` clauses ANDed together
(bag-of-bigrams, not phrase-adjacent), which is looser than true
segmentation but sufficient to make substring queries match — the
documented, accepted tradeoff (see Non-goals below).

**Tokenizer versioning:** `bm25::TOKENIZER_VERSION` (currently 2) is a new
constant bumped whenever `tokenize()`'s output for the same input changes.
Both `IndexEntry.bm25_tokenizer_version` (per-file pre-tokenized data,
`crates/hyalo-core/src/index.rs`) and `Bm25InvertedIndex`'s own
`tokenizer_version` field (the persisted, pre-built inverted index) carry
this version, defaulted via `#[serde(default)]` so a MessagePack snapshot
written before either field existed deserializes as version `0` — which
never equals the current version. `find`'s corpus-building code
(`crates/hyalo-cli/src/commands/find/mod.rs`) checks both: the "fastest
path" (`index.bm25_index()`) is only used when its `tokenizer_version()`
matches current, and the per-entry pre-tokenized fast path is only used
when `entry.bm25_tokenizer_version` matches current — both gates mirror the
pre-existing language-mismatch gate that already falls through to a live
disk read + fresh `tokenize()` call. A snapshot built by a pre-F-2 hyalo
binary therefore does not need to be manually rebuilt for correctness: BM25
search transparently degrades to live-scan speed on that snapshot (until
the next `create-index`), rather than silently continuing to serve results
computed by a tokenizer that can never match a CJK query. No hard version
check or forced rebuild was added — the existing snapshot-tolerance
philosophy (structural fields use `#[serde(default)]`, never a hard load
failure) extends naturally to a *semantic* version mismatch the same way.

**Why bigrams over the alternatives:** the review's fix ladder was (a)
bigram indexing, (b) substring fallback when BM25 returns nothing for a CJK
query, (c) documentation only. Bigram indexing was chosen as the "cheapest
sufficient" option per the plan: it fixes the index itself rather than
papering over empty results with a second search pass, needs no additional
runtime cost on the query path (same `tokenize()` call), and needs no new
dependency (no CJK segmentation library). Full morphological segmentation
(MeCab/Jieba-class tooling) was explicitly out of scope (see Non-goals).

**Performance:** the ASCII fast path (`text.is_ascii()` short-circuit,
checked before any per-run CJK classification) is byte-identical to the
pre-fix pipeline — verified both by a dedicated unit test
(`test_tokenize_ascii_fast_path_unaffected_by_cjk_handling`) and by an A/B
timing run of `hyalo find` against the GitHub Docs corpus (3,710 English
`.md` files, live body scan, 3 runs each): baseline (pre-fix, via `git
stash`) 0.94–1.43s real / ~1.0–1.06s user; post-fix 0.99–1.45s real /
~1.02–1.06s user — within noise, no regression. This matters because
`bm25_tokenize` was previously a scan-perf hotspot (iter-158's H-8 fix); F-2
does not reopen that regression for the common (ASCII) case.

**Non-goals (explicit, matching the iteration plan):** full CJK
morphological segmentation is out of scope — bigrams are an approximation
that can over-match (two bigrams from unrelated parts of a longer run can
both appear in an unrelated document) but never under-match a real
substring query, which is the correct direction to err for a search tool.
BM25 ranking-math correctness beyond tokenization (IDF/length normalization)
is unchanged and out of scope, per `deep-analysis-2`'s own scope note that
the ranking math was separately verified sound. A single-character CJK
query (e.g. searching for one kanji) cannot match a longer run: bigram
indexing has no unigram entries except for a run that is itself exactly one
character, so a one-character query tokenizes to a unigram that was never
indexed for any longer run containing it. This is a pre-existing limitation
of bigram-only indexing (not introduced or worsened by this fix — the
pre-F-2 whole-run-token approach couldn't match single-character queries
either, just for a different reason) and a real gap since single-kanji
search is a common query shape in practice; accepted for this iteration,
not fixed (would require unigram indexing alongside bigrams, which roughly
doubles the CJK posting-list size for a query shape that's a minority of
real CJK searches).

**Segmentation-boundary rule and mixed-script fix (review round,
2026-08-24):** the first cut of this fix classified an entire alphanumeric
*run* as bigram-mode or word-mode by "does the run contain any
scriptio-continua character" — checked once per run, not per character.
That broke on a no-separator mixed run, the ordinary shape of real CJK
technical writing (`日本語Docker入門ガイドです`, Japanese prose with an
inline Latin product name and no space around it): the whole run, Latin
substring included, was forced into character bigrams, fragmenting `Docker`
into unmatchable pieces (`語D`, `ck`, `er入`) — worse than before the CJK
fix, which at least kept the whole run as one exact (if CJK-unmatchable)
token, so `Docker` was findable pre-fix and unfindable immediately after
it. Fixed by segmenting each run at every scriptio-continua /
non-scriptio-continua character boundary *before* choosing a tokenization
strategy, then applying bigrams or the word pipeline to each segment
independently (`tokenize_run` in `bm25.rs`). The segmentation rule is
narrow and deliberate: a boundary is drawn only between a scriptio-continua
character and a non-scriptio-continua one — never between two different
scriptio-continua scripts (Han vs. Hiragana vs. Katakana vs. Hangul). A
Kanji run immediately followed by Hiragana (`日本語です`, the ordinary
shape of a Japanese sentence, since Japanese freely interleaves Kanji and
Hiragana within one semantic word-run with no internal separator) stays in
one bigram segment, producing a bigram that straddles the Han/Hiragana
boundary (`語で`) rather than artificially cutting the segment there. Both
directions are now tested: `Docker` and `日本語` are each independently
searchable in the mixed run, and a Han/Hiragana-straddling bigram is
asserted directly.

## DEC-096: schema `RawPropertyConstraint` denies unknown TOML keys AND implements `minimum`/`maximum` — both, not either/or (BREAKING) (2026-08-24)

**Decision:** [[iterations/iteration-223-query-output-correctness]] closes
F3-3: `RawPropertyConstraint` (`crates/hyalo-core/src/schema.rs`) now carries
`#[serde(deny_unknown_fields)]`, and gains `minimum: Option<f64>` /
`maximum: Option<f64>` fields, restricted to `type = "number"` properties
(the same rejection pattern already used for `min-length`/`max-length` on
`string`). `PropertyConstraint::Number` changed from a unit variant to
`Number { minimum: Option<f64>, maximum: Option<f64> }`; `hyalo lint`'s
`validate_constraint` enforces both bounds (inclusive) when configured.
Previously `type = "number"` with `minimum = 1` / `maximum = 5` in
`.hyalo.toml` silently validated a `priority: 99` file as clean — the keys
were parsed into nothing, since `RawPropertyConstraint` only captured the
six fields it happened to define and dropped everything else via ordinary
serde struct deserialization.

**Why both fixes, not one:** the review offered "implement minimum/maximum"
OR "deny unknown fields" as alternatives, preferring both. Implementing only
`minimum`/`maximum` would still silently drop the *next* plausible-but-
unsupported key (a typo like `patterns` for `pattern`, or `default` inside a
constraint block instead of the type-level `[schema.types.*.defaults]`).
Denying unknown fields without implementing `minimum`/`maximum` would turn
today's silent no-op into a loud error, which is strictly better, but would
leave the two JSON-Schema-shaped names a config author reaches for first
still unimplemented — the module's own doc comment already states the
opposite philosophy ("misconfigured TOML surfaces as an error rather than
silently discarding the configured values"), so an unenforceable but
accepted key would be exactly the failure mode being fixed. Doing both
closes the hole from two directions: real constraints work, and anything
still unrecognized is a hard error instead of a silent drop.

**Breaking-change handling:** `deny_unknown_fields` rejects any
`.hyalo.toml` that happened to carry an unused key in a
`[schema.types.*.properties.*]` block — intentional or accidental. This is
not a hard failure at the CLI level: `parse_schema_from_toml`
(`crates/hyalo-cli/src/config.rs`) already treats any `[schema]`
deserialization error as "malformed config" — it emits a `warn::warn` and
falls back to an empty `SchemaConfig` (no validation for that run) rather
than aborting the command, consistent with the existing malformed-schema
handling for every other kind of TOML mistake in this block (DEC-070's "no
silent config discard" stance: loud warning, graceful degradation, never a
silent no-op and never a hard abort for a single misconfigured block). A
vault carrying a stray key therefore loses schema *validation* on upgrade,
with a warning naming the problem, rather than losing the command entirely
— but that is still a real behavior change worth flagging as BREAKING in
the changelog, since a vault that depended on schema enforcement silently
loses it until the key is fixed.

**Follow-up: `lint` must surface a malformed schema as a lint-level
problem, not just a stderr warning (review round, 2026-08-24, finding 2):**
the graceful-degradation stance above (loud warning, empty `SchemaConfig`,
command proceeds) had a real gap on `hyalo lint` specifically: the warning
is `-q`-suppressible, and — worse — `lint --strict` printed a clean "no
issues" and exited 0 on a file carrying a genuine schema violation the
(silently disabled) schema would have caught, because *every* type's
schema is disabled by one bad key anywhere in the `[schema]` block. A CI
gate relying on `lint --strict` would pass while validation was silently
off. Fixed by extracting the parse-or-diagnose logic into
`config::try_parse_schema_from_toml` (returns `Result` instead of
warning-and-defaulting) and adding `lint::validate_schema_config`, which
calls it independently and — mirroring the existing `validate_views`
pattern of representing a config-level problem as a violation on a
`.hyalo.toml` pseudo-file — turns a parse failure into a visible SCHEMA
violation in the lint results: `Warn` severity by default (so `--format
json` shows it in `results` without failing plain `lint`), promoted to
`Error` directly (not via the later strict-promotion pass the per-file
`schema/*` violation kinds use) so `lint --strict` exits non-zero and
names the bad key. This is the review's option (a), the stated minimum
bar. Option (b) — scoping the degradation to only the offending
type/property block, so *unaffected* types keep validating — was not
implemented: the current `RawSchemaConfig`/`TryFrom` architecture
deserializes and validates the whole `[schema]` block as one atomic step
(a single `val.clone().try_into::<RawSchemaConfig>()` covering every
nested type/property), so isolating one bad block would need restructuring
that deserialization to catch errors per `[schema.types.*]` entry
independently and keep the successfully-parsed ones — a moderate
refactor, not the "cheap, do in addition" case the review allowed for.
Left as a documented follow-up, not attempted here.

## DEC-097: the lexical no-`..` rejection gets an honest, distinct message and error variant instead of reusing "outside vault boundary" (2026-08-24)

**Decision:** [[iterations/iteration-223-query-output-correctness]] closes
F3-4: `resolve_file_ci` (`crates/hyalo-core/src/discovery.rs`) now checks
`has_parent_traversal` *separately* from the other lexical escape checks
(absolute path, `is_absolute()`, Windows drive-relative / NTFS-ADS colon),
and reports it via a new `FileResolveError::ParentTraversal` variant instead
of folding it into `OutsideVault`. Previously, from a vault subdirectory,
`hyalo read ../broken.md` — naming a file squarely *inside* the vault —
returned "file resolves outside vault boundary", which is false: the path
was never resolved before being rejected, so the claim about where it
"resolves" to was never checked. `ParentTraversal`'s `Display` says
"paths must be vault-relative without '..' components", and
`resolve_error_to_outcome` (`crates/hyalo-cli/src/commands/mod.rs`) attaches
a matching hint. The other three lexical conditions, and the genuine
symlink-escape case (`ensure_within_vault` returning `false` after actually
canonicalizing), keep `OutsideVault` — those really are "the path resolves
(or is) outside the vault," an accurate claim in every one of those cases.

**Why a new variant instead of resolve-then-check:** the review offered two
options — accept in-vault `..` paths by resolving before checking
(`fs_util::escaping_write_target`-style canonicalize-then-compare), or keep
the lexical rule and fix the wording. Resolve-then-check was rejected: the
lexical no-`..` gate is a foundational assumption several rounds of prior
security hardening were built on top of (iter-202's write-boundary unifier,
iter-221's ancestor-config `dir` boundary, iter-222's Windows drive-relative
/ NTFS-ADS closes) — auditing every one of those call sites to confirm none
of them implicitly depend on "a `..`-bearing path is *always* rejected
before any resolution happens" was out of scope for a LOW-severity message-
wording bug, and getting that audit wrong would trade a cosmetic false
positive for a real boundary weakening. The plan's own guidance named this
exact tradeoff and preferred the rewording unless resolve-then-check could
be shown airtight everywhere `resolve_file` is used — it wasn't attempted,
so rewording is the fix. The *policy* is unchanged: `..` is still never
accepted, in-vault destination or not; only the explanation of *why* is now
accurate.

## DEC-098: scale regression gate is an on-demand `xtask bench-scale`, not a per-PR CI check (2026-08-24)

**Decision:** [[iterations/iteration-224-test-quality-hardening]] T-6 adds
`cargo run -p xtask -- bench-scale` (`crates/xtask/src/bench_scale.rs`): it
generates a deterministic ~14,000-file synthetic vault (every file's content
is a pure function of its index — no RNG seed to manage, byte-identical
across runs) and times `hyalo find --format json` and `hyalo links fix
--format json` against it, three repetitions each, comparing the median to a
fixed wall-time budget. `find`: 3s budget (measured baseline ~0.44s on Apple
Silicon, ~7x headroom). `links fix`: 15s budget (measured baseline ~3.45s,
~4x headroom — lower multiple because `links fix` does real cross-file
resolution work that scales with corpus size, so its baseline itself already
reflects the thing being gated, unlike `find`'s largely I/O-bound walk).
This is deliberately **not** wired into `ci.yml`: it runs on demand only.

**Why on-demand, not CI:** two costs, neither of which buys much given what
the gate can and can't catch. Runtime cost — generating and linting a
14k-file vault adds real wall-clock (~15-20s total) to every PR for a class
of regression (gross O(n²) blowups, a dropped index fast-path) that's rare
between PRs and easy to catch in a manual pass before a release. Flake
risk — shared CI runners have enough single-core variance that a budget
tight enough to catch a real regression would also intermittently fail on
runner noise, and a budget loose enough to never flake would be too loose to
catch anything but a catastrophic (10x+) regression anyway — at which point
an on-demand run before cutting a release catches it just as well without
spending everyone's PR-cycle budget on it. `bench-e2e.sh` (hyperfine-based,
needs an external `HYALO_BENCH_VAULT`) already established the project's
existing convention of keeping detailed perf work manual; this follows it.

**What this gate does not cover** (documented in `bench_scale.rs`'s own
module doc so it isn't mistaken for full perf coverage): the fuzzy-candidate
matching perf debt tracked separately in
[[iterations/iteration-206-links-perf-profiling]]; sub-command timing
breakdowns or memory usage; anything below an order-of-magnitude regression,
by design (the headroom that keeps this flake-free on a slow runner also
means it can't catch a 2x slowdown). `bench-e2e.sh` remains the tool for
detailed A/B comparisons against a real-world vault.

## DEC-099: a templated heading makes every anchor into that file unknowable, not broken (2026-08-24)

**Decision:** [[iterations/iteration-215-anchor-and-broken-links-followups]]
extends `anchor::fragment_matches_headings` with a final escape hatch: when
neither DEC-060 (raw heading text) nor DEC-075 (rendered GitHub slug) matches
a fragment, and *either* side of the comparison carries a template marker
(`{%`, `{{`, `${`), the fragment is treated as matching rather than reported
as a dead anchor. "Either side" means the fragment itself
(`[x](f.md#{{anchor}})`) **or any heading in the target file**. The marker
test is `anchor::is_templated_heading`, a delegating wrapper over iter-207's
`link_fix::is_templated_target`, so the heading-side and destination-side
rules cannot drift apart.

**Why:** a Liquid heading — `## {% data variables.product.prodname_pro %}` —
renders to `## GitHub Pro` and anchors as `#github-pro`. hyalo only ever sees
the pre-render source, so `github_slug` produces `-data-variables…`: a slug no
author ever writes and no fragment can ever match. Every *correct* anchor into
such a heading was therefore reported broken. iter-211 fixed the same class of
false positive for slug spellings (DEC-075) and recorded this remainder as a
known limitation; on the GitHub Docs corpus it is the residual noise that
survived DEC-075.

**Why file-wide, not per-heading:** a templated heading's rendered slug is
unknowable, so *any* templated heading in the target file could be the one a
given fragment names — there is no way to pair a specific fragment with a
specific templated heading. Scoping the skip to the file is the only sound
option short of rendering Liquid, which hyalo will not do. The cost is a
missed dead anchor in files that use templating; the alternative cost is every
anchor into such a file reported broken, which is what made hyalo unusable on
templated corpora. This follows the module's stated bias, unchanged since
DEC-060: a false positive costs a user far more than a missed exotic spelling.
A file with no templated heading is completely unaffected.

**Blast radius:** every caller routes through the one matcher, so
`find --broken-links`, `summary`'s `links.broken_anchors`
(`link_fix::count_broken_anchors`) and the `links fix` broken-anchor note move
together — the NEW-15/UX-2 agreement between those numbers is preserved by
construction.

## DEC-100: `LinkInfo` carries `line`, and links are emitted in document order (2026-08-24)

**Decision:** [[iterations/iteration-215-anchor-and-broken-links-followups]]
adds an always-present `line: usize` (1-based) to `LinkInfo`, the shape behind
`find --fields links` and `find --broken-links`. The field is named `line` —
the same name and the same meaning every other line-bearing shape in
`.results` already uses (`BacklinkInfo`, `OutlineSection`, `ContentMatch`,
`TaskInfo`): a 1-based source line, never an index or a byte offset. The
per-file link list is sorted by line, so same-file anchors (chained from
`IndexEntry::self_anchors`, previously always appended last) now interleave in
document order.

**Why:** dogfood UX-6 — `find --broken-links` listed every link of a matching
file with no location, so locating the one that was actually broken meant
grepping the file. `hyalo lint` (HYALO006) and `backlinks` already reported a
line for the same links; `find` was the outlier. The value is taken from
`IndexEntry::links` / `::self_anchors`, which already stored it, so there is
no extra file read and the `--index` and disk paths agree by construction.

**Why not a new name (`source_line`, `at`):** the plan explicitly required not
silently reusing a name already used differently elsewhere in `.results` —
`line` is used identically everywhere it appears, so reuse is the consistent
choice rather than the risky one.

**Shape impact:** this is an additive JSON change on a field that is always
present, which shifts `LinkInfo`'s key signature and therefore its text-output
filter dispatch in `output.rs`. Both the pre- and post-215 signatures are
listed there, and the filters fall back to `line 0` (no real line is 0), so a
`LinkInfo` deserialized from an older snapshot still renders instead of
dropping to generic key/value formatting. Text output gained a `line N:`
prefix on each link.

## DEC-101: pi integration distributed as a git-installable pi package, template copy eliminated (2026-08-25)

**Decision:** the pi extension and skills live in a top-level `pi-package/`
directory that is a valid pi package — `pi install git:github.com/ractive/hyalo`
— and simultaneously the single source of truth for the hyalo binary: the
`include_str!` constants in `init.rs` point directly at the `pi-package/`
files. The duplicate copies under `crates/hyalo-cli/templates/` were removed.

**Why:** the 2026-08-24 dogfood showed the failure mode of the old model —
users of a broken extension stayed broken until they upgraded hyalo *and*
re-ran `hyalo init --pi`. A git package source lets `pi update --extensions`
deliver extension fixes independently of hyalo releases. Keeping two copies
(template + package) would invite drift, so the binary embeds the package
files directly; drift is impossible by construction.

**Vendored fallback:** `hyalo init --pi` still writes the embedded copies
into `.pi/` for users who don't want a git dependency, and now prints a
one-time hint recommending the package install. It writes byte-identical
content because it is the same file at compile time.

**Versioning policy:** the package carries its own `version` in
`pi-package/package.json` (0.1.0), bumped with a CHANGELOG entry on every
extension/skill change. Git refs are pinned by pi at install time; moving to
a new ref is an explicit `pi install git:...@new-ref` (verified against the
installed pi docs — `pi update` reconciles but never moves pinned refs).
Main-branch HEAD is acceptable as the ref for now; a tag strategy is a
carry-over. Minimum-hyalo-version requirements are documented in
`pi-package/README.md` (typed tools need ≥ 0.21).

**Correction + tag strategy (resolved 2026-08-27, iter-239):** the original
premise "a top-level `pi-package/` directory … is a valid pi package" was
half right: pi only reads the **clone root** for a `package.json` manifest
or convention directories, so the manifest at `pi-package/package.json` was
invisible to `pi install git:…` — the package registered but loaded zero
extensions/skills. Fixed with a root `package.json` manifest pointing into
`pi-package/` (single source of truth unchanged, verified live: all five
tools + skills load from the global git install, and a pushed change was
delivered by `pi update --extensions`).

**DEC-101 carry-over decision — tag pinning:** releases are tagged with the
hyalo release tags (`vX.Y.Z`), and the README recommends installing with a
tag ref (`pi install git:github.com/ractive/hyalo@v0.20.0`) over main HEAD.
Rationale: the extension is a thin CLI wrapper whose expected output shapes
track the binary, so pairing the package ref with the installed hyalo
version avoids extension/binary drift; main HEAD remains the living-edge
option. Because `pi update` reconciles but never moves pinned refs, moving
to a new release is an explicit `pi install git:…@vX.Y.Z` — that pins to
the release that matches the binary the user has, by design.

## DEC-102: `--filenames0` emits NUL-terminated bytes via a `RawBytes` outcome; `--iteration` extends the shared input resolver (2026-08-25)

**Decision:** two iter-238 ergonomics follow-ups:

1. **`find --filenames0` writes NUL-terminated paths byte-exactly.** The
   projection produces a new [`CommandOutcome::RawBytes`] variant that
   bypasses both the JSON pipeline and the control-character sanitizer
   (`sanitize_control_chars` would strip NUL, defeating the whole flag), and
   the output pipeline writes it verbatim with no appended newline — GNU
   `find -print0` precedent. Only hyalo-generated content (vault-relative
   paths) may use `RawBytes`; raw file *body* text stays on `RawOutput`,
   which keeps its ANSI-stripping sanitization. Each path is terminated
   (not just separated) so the last entry is complete for `xargs -0`.

2. **`--iteration <ID>` joins `InputSelection`, resolved at dispatch time**
   via `iteration::selection_with_iteration_resolved`, which rewrites the
   selection to carry the matched file as an ordinary `--file` value after
   enforcing the exactly-one-match contract (same errors as
   `set --iteration`). Every single-file command built on the shared input
   resolver gets natural-key addressing in one place — `read`, `backlinks`,
   and all three `task` actions — instead of five hand-rolled copies.

**Why:** the ralph-loop workflow reads iteration plans and ticks their tasks
every run, so natural-key addressing belongs on `read`/`task`, not only on
`find`/`set`. Centralizing resolution in one helper means the next command
that adopts `InputSelection` inherits `--iteration` for free rather than
re-implementing (or forgetting) the exactly-one-match error contract.

**Alternatives rejected:** plumbing the schema into `resolve_inputs`
(signature churn across ~20 test call sites for no behavioral gain) and
keeping NUL output inside `RawOutput` with an exemption carved into
`sanitize_control_chars` (would let NUL through every text-mode consumer,
including `read` of files whose bodies contain NULs).

## DEC-225: thin dispatch, argv-based `HintBuilder`, hyalo-core façade (2026-08-25)

**Decision:** three architecture cleanups from
[[reviews/deep-analysis-2-2026-08-23]], all pure structure — no behavior change
(the e2e suite, 1737 tests, is the guard):

1. **ARCH-1 — one handler per command.** Every `dispatch.rs` match arm with
   business logic now delegates to `commands::<cmd>::run(ctx, args)` in the
   command's own module (`find::run`, `lint::run`, `task::run`, `views::run`,
   `mv::run`, `set::run`, plus read/properties/tags/summary/backlinks/
   remove/append/links/changelog/okf/madr/types/lint-rules). `dispatch.rs`
   shrank from **3024 to 876 lines**; the `dispatch` match itself only
   destructures clap variants and forwards. Shared helpers (`resolve_index`,
   `maybe_case_index`, `patch_index_for_modified_files`, …) stay in
   `dispatch.rs` as `pub(crate)` and are re-exported to handlers. The win is
   testability: e.g. `find`'s `--strict` exit-code policy is now the pure
   function `find::run::strict_exit_code`, unit-tested in-process
   (`strict_exit_code_policy`) where it previously required an e2e process
   spawn to observe.

2. **ARCH-4 — hints are argv, not strings.** New
   `hints::HintBuilder::cmd("task toggle").flag_value("--status", "?")` builds
   the command as an argv vector serialized through the existing
   `shell_quote`, with `argv()` exposing the vector so tests can feed it to
   the real clap parser (`hint_builder_commands_parse`). All `build_command_*`
   family members, the config hints, and `profile_lint_hint` now route
   through it. A drift guard, `no_raw_hyalo_command_literals`, fails the
   suite when a new hand-written `"hyalo …"` string literal appears in
   non-test source — the `tags --limit 0` class of bug (a hint that reads
   fine but doesn't run) can no longer be introduced.

3. **ARCH-5 — hyalo-core is a curated façade.** Plumbing modules (`util`,
   `common_words`, `case_index`, `fs_util`; `warn` already was) are now
   `pub(crate)`, with the specific items the CLI/mdlint consume re-exported
   at the crate root (`CaseInsensitiveIndex`, `atomic_write_within`,
   `is_common_word`, `levenshtein`, …). Internal refactors of those modules
   are no longer semver-relevant; the supported surface is documented in the
   crate root doc. Call sites were rewritten from
   `hyalo_core::case_index::X` to `hyalo_core::X`.

**Where a new command goes now:** add the clap variant in
`cli/args.rs`, then implement `commands/<cmd>.rs::run(ctx, args) -> Result<CommandOutcome>`
and make the `dispatch.rs` arm a one-line forward. Hint commands are built
with `HintBuilder`, never `format!("hyalo …")`.

## DEC-226: lint subsystem lives in hyalo-mdlint; index maintenance goes through one MutationJournal (2026-08-25)

Two structural decisions from the 2026-08-23 deep analysis
([[reviews/deep-analysis-2-2026-08-23]]), implemented in
[[iterations/iteration-226-arch-lint-crate-index-journal]]:

**ARCH-2 — lint crate boundary.** The hidden lint subsystem that lived in
`hyalo-cli/src/commands/` moved into `hyalo-mdlint`:

- the five profile linters (`changelog_lint.rs`/`madr_lint.rs`/`okf_lint.rs`/
  `skills_lint.rs`/`lint_github.rs`) are now
  `hyalo_mdlint::profiles::{changelog, madr, okf, skills, github}`;
- their shared engines (`heading_grammar.rs`, `link_lint.rs` =
  HYALO006's context, `section_scanner.rs`) moved with them;
- the schema-validation core of the 5,100-line `commands/lint.rs` (types,
  violation kinds, `lint_file`/`lint_file_with_fix`, auto-fix computation,
  the `validate_constraint` family) is now `hyalo_mdlint::schema`, exposing
  an **in-process API** (`lint_file`, `lint_counts_only`,
  `validate_constraint_simple`, …) that library consumers and the test suite
  can drive without spawning a CLI process. `commands::lint` re-exports the
  items so existing call sites are unchanged, and CLI output stays
  byte-identical. The CLI keeps flag parsing, profile selection and output
  formatting only.

**ARCH-3 — index refresh is a property of the write path.** The three
coexisting index-refresh mechanisms (`mutation::save_index_if_dirty` with 8
call sites, `tasks.rs`'s local `patch_index`, and
`patch_index_for_modified_files`) are gone, folded into one
`commands::journal::MutationJournal`. It borrows the command context's
snapshot index for the duration of a mutating command, tracks dirtiness
itself, always refreshes the entry *and* the persisted link graph, and is
flushed exactly once at the end. Every mutating command
(`set`/`remove`/`append`/`new`/`mv`/`task toggle|set`/`properties rename`/
`tags rename`/`links fix|auto --apply`/`lint --fix`) goes through it. Two
bonus fixes of the stale-graph bug class fell out:
`properties rename` and `tags rename` previously patched only entries,
never the link graph — frontmatter link properties (`related`,
`depends-on`) renamed under `--index` used to leave the persisted graph
stale.

**Guard:** the `xtask check-mutation-journal` gate fails CI when (a) a
pre-journal persistence token reappears outside the sanctioned files, or
(b) a mutating command module stops referencing `MutationJournal`. The
stale-link-graph regression (`index.rs:439`'s recorded bug class) is pinned
by e2e tests in `tests/e2e/index_journal.rs` that mutate via each path and
assert the persisted graph is current.

## DEC-240: MutationJournal upserts unknown files; JSON `applied` keeps its "apply mode" meaning (2026-08-27)

Two follow-ups from the independent review of iter-225/226 recorded in
[[iterations/iteration-240-review-followups-bugfixes]] (code: PR #275).

**Journal refresh is an upsert, not a patch.** DEC-226 made every mutating
command go through `MutationJournal`, but its `update_entry`/`update_task`/
`rescan_modified` still guarded on "entry already present" — a file created
after `create-index` (or by anything other than `hyalo new --index`) was
written to disk and then silently dropped from the persisted index, so
`find --file <it> --index` returned nothing. The `--index` help promises the
index is "patched in-place, keeping it current"; a write path that can leave
the index missing the file it just wrote violates that. Decision: when the
mutated file is not in the index, the journal inserts it from a fresh disk
scan **and** registers its outbound edges in the persisted link graph
(`SnapshotIndex::insert_or_replace_entry_with_links`). The older
`insert_or_replace_entry` deliberately leaves the graph alone (it serves
`hyalo new`, whose body has no links yet) and stays as-is. Body text still
enters the BM25 index only on the next full `create-index`, unchanged from
DEC-226.

Rejected alternative: refusing the mutation with "file not indexed, run
create-index" — safe but hostile; the journal already has everything it needs
to do the right thing in one scan.

**`applied` in `links fix` JSON stays "apply mode was used".** The dogfood
session read `applied: true` with `fixes: 0` as a false success. The iter-216
D-4 contract defines `applied` as the mode flag, and consumers key off the
`fixes`/`applied_fixes` counts for "did anything land". Changing the boolean's
meaning would break that contract for no information gain; instead the *text*
summary — the only place the two were indistinguishable — now prints
`Applied: yes (N fixes)`. **Still open:** the journal trusts the loaded index
as ground truth, so `links fix --apply --index` on a vault edited externally
since `create-index` reports `broken: 0` without warning. Detection (mtime
comparison vs. warning vs. refuse) is a separate decision, carried over in
iteration 240's out-of-scope list.

## DEC-241: stale-index detection for `links fix`/`links auto` is a per-entry mtime check + rescan, not a refusal (2026-08-27)

BUG-2's detection half from
[[dogfood-results/dogfood-v0200-arch-refactors-and-agent-cli-followups]],
implemented in [[iterations/iteration-241-stale-index-detection-and-ux-fixes]].

**The problem.** The load-time staleness probe
(`newest_shallow_dir_mtime`, M-6) only sees directory mtimes, which move on
file create/rename/delete — an *in-place edit* of an indexed note leaves
every directory mtime untouched, so a `links fix --apply --index` run could
report `broken: 0` for a link added seconds earlier and exit 0 with no
warning. DEC-240 closed the same bug's `applied`-semantics half; this is
the detection half.

**The decision.** Before `links fix`/`links auto` run their discovery pass
against a loaded snapshot, compare every indexed entry's stored `modified`
(ISO 8601, written at scan time) with the file's current disk mtime — one
`stat` per entry, no content read, with the same 1-second tolerance as the
shallow probe. Drifted files are refreshed from disk through the existing
`MutationJournal::rescan_modified` (entry + link graph, DEC-226's path),
then discovery sees current bodies. A warning names the drift ("index is
stale: N file(s) changed on disk since create-index"). The refresh is
persisted under `--apply` (the run already writes) and in-memory only for a
dry run, so a preview never mutates the snapshot file.

**Why not refuse.** Refusing with "re-run create-index" is safe but hostile
to the agent-CLI use case — the journal already has everything needed to
do the correct thing in one per-file scan, and the run remains correct
without a full rebuild. A warning-only alternative (no rescan) was rejected
because it leaves the actual failure intact: `broken: 0` with a warning is
still the wrong answer.

**Scope.** Only the `links` discovery pass gets the mtime check — it is the
one read path whose *results* are computed from indexed link data. Files
created or deleted after `create-index` remain the shallow probe's job
(warn at load); a full-walk reconciliation is `create-index`. Other
mutating commands (`set`/`append`/…) write the file they mutate, so their
journal refresh already sees current disk state — no check needed there.

## DEC-242: `--iteration <ID>` natural-key addressing is removed, not extended (2026-08-27)

Implemented in [[iterations/iteration-242-remove-iteration-flag]], reversing
iter-235 (and its iter-238/iter-241 widenings).

**Why.** The owner's verdict on reviewing iter-241's UX-2 widening: the flag
was featureitis. It was a third file-addressing mechanism alongside
`--file`/`--glob`, and its matching rules — verbatim ID, zero-padding
fallback, letter-suffix separation, `**/` recursive fallback for archived
files — had grown to four interacting rules that are harder to predict than
the one glob the user could have written themselves. An agent CLI's surface
should be small and predictable; a convenience alias that requires a mental
model to use correctly is a net cost. The glob replacement is one sentence of
documentation: `find --glob '**/iteration-02-*.md'` reaches padded and
archived files alike.

**What stays.** The `{n}` filename_template feature itself (used by `new`,
type inference, and schema lint), `--filenames-only`/`--filenames0`, and the
iteration-*schema* ergonomics. Only the addressing flag is removed, along
with `hyalo-core::iteration_id` and the `FilenameTemplate` ID-glob helpers
that existed solely to serve it.

**Lesson recorded for future flag proposals:** when the motivating complaint
is "the agent doesn't know the vault layout", the fix is teaching (help text,
skills), not a new selector. Convenience flags for agents are a bad trade —
the agent doesn't mind typing 40 characters; it minds not being able to
predict behavior.

## DEC-243: dot-path property filters descend sequences by auto-descent, with numeric segments as an index (2026-08-28)

Implemented in [[iterations/iteration-245-deferral-carryovers]], closing the
UX-3 follow-up carried out of [[iterations/iteration-244-index-remaining-deferrals]].

**Decision.** `--property 'contacts.email=v'` traverses a frontmatter
*sequence* as well as a mapping. Both forms the plan offered are supported,
and they compose:

- a **numeric** segment indexes one element — `contacts.0.email`;
- **any other** segment auto-descends into *every* element and collects the
  hits into a sequence — `contacts.email` over
  `contacts: [{email: a}, {email: b}]` resolves to `[a, b]`.

**Why both.** Auto-descent alone cannot express "the first contact"; an
index alone forces the caller to know the list's shape, which is exactly
what a vault-wide query does not know. The precedence rule keeps them
unambiguous: a segment is only read as an index when the value at hand is a
sequence *and* the segment parses as an in-range `usize`. A mapping keyed
`"0"` is still a key lookup, and an out-of-range index falls through to
auto-descent (which then finds nothing, rather than silently matching a
neighbour).

**Why collect into a sequence.** Returning the hits as a list means the
established list semantics apply with no new operator rules to learn or
document: `=`/`~=` match when any element matches, `!=` when none does, a
bare key exists when at least one element yielded a value, and `!K` passes
when none did. A single hit is returned bare so the ordering operators
(`>`, `<`, …), which cannot compare a sequence, keep working. Nested
sequences flatten, so `groups.members.name` reaches leaves through two
levels.

**Cost.** `resolve_prop` now returns `Cow<'_, Value>`: the flat-key and
mapping paths stay borrowed, and only auto-descent through a sequence
allocates — a per-file cost paid solely by queries that actually use the
form. The literal-dotted-key-wins rule from iter-244 is unchanged.

## DEC-244: v0.21.0 is deferred; the release stays parked pending an explicit owner decision (2026-08-28)

Recorded in [[iterations/iteration-245-deferral-carryovers]] against that
plan's second task ("cut v0.21.0 … or record the owner's explicit decision
to stay on 0.20.x; owner call, do not tag without it").

**Decision.** No tag is cut. Releases are on hold by standing owner
decision, and the loop that implemented iteration 245 was explicitly barred
from tagging, running `/release`, or invoking `gh release create`. The
release question is therefore closed *as recorded*, not as executed: the
`Unreleased` section of the changelog keeps accumulating, and the workspace
stays on 0.20.0.

**What is queued for whenever the release is unparked.** The `Unreleased`
section already justifies a minor bump under DEC-101 version discipline —
BUG-4 post-mutation BM25 parity, UX-3 nested dot-path filters and this
iteration's sequence follow-up, UX-6 case-insensitive link resolution, and
the `new` link-graph upsert. None of it is a breaking change, so 0.21.0
remains the right number when the owner says go.

**How to unpark.** The owner runs `/release` (the `release` skill) and
picks the version; nothing in this decision constrains that choice beyond
recording that the accumulated work is minor-bump-shaped.

## DEC-245: stale snapshots stay warn-but-serve by default; `--strict-index` is the opt-in fallback (2026-08-28)

> **Superseded (implementation only) by [[decision-log#DEC-249: `--strict-index` is removed, not kept as a documented opt-in (2026-08-28)|DEC-249]]
> (2026-08-28):** `--strict-index` itself was removed the same day, as an
> owner call unrelated to this decision's reasoning. The warn-but-serve
> default recorded below is still current and unaffected.

Closes the second task of [[iterations/iteration-247-carry-over-sweep]], which
carried finding S-2 of [[reviews/deep-review-2026-08-27]] forward from
[[iterations/iteration-246-help-coherence-review-followups]].

**Decision.** Both halves of the review's suggestion are taken, in the order
it framed them. The default is unchanged and now explicitly permanent: a
snapshot the staleness probe flags as older than the vault is still served,
the run still warns, and it still exits 0 (DEC-241). On top of that a global
`--strict-index` flag inverts the outcome for callers who ask for it — the
same detection then drops the snapshot and the query rescans disk.

**Why not make strictness the default.** The probe is a heuristic: it compares
shallow directory mtimes with one second of tolerance, so it cannot see an
in-place edit of an existing note, cannot see a change more than one level
deep, and can fire on a vault that only looks touched. Promoting a heuristic
to a hard refusal would make every indexed query hostage to filesystem mtime
granularity, and on a coarse-mtime filesystem it would silently un-index a
vault that was never stale. Warn-but-serve keeps the fast path honest about
its own limits instead of pretending to a precision it does not have.

**Why an opt-in is still worth having.** The review's real complaint is that
an agent that mutated files *without* `--index` and then queried *with* it
gets an answer contradicting disk, at exit 0, with only a warning to go on.
`--strict-index` gives that caller a way to say "I would rather pay for a
rescan than risk that", and the failure mode is benign in both directions: a
false positive costs a disk scan that was not needed, a false negative leaves
today's behaviour. It can never produce a wrong answer that the default would
have got right.

**Shape.** Global flag (it applies to every command that can load a snapshot),
inert when no index is in use, and irrelevant to a snapshot that fails the
vault/site-prefix check — that already falls back to disk. The fallback
warning names the flag and the remedy; `-q` suppresses it like any other
warning. `links fix` / `links auto` are unaffected: they already mtime-check
every entry and rescan what changed (DEC-241).

## DEC-246: no `find --changed-since <ref>`; hyalo stays VCS-agnostic and spawns nothing (2026-08-28)

Closes the fifth task of [[iterations/iteration-247-carry-over-sweep]] — the
minor feature request in [[reviews/deep-review-2026-08-27]]'s dogfood notes,
which asked whether the `--files-from <(git diff …)` cookbook pattern deserved
a friendlier built-in.

**Decision.** Rejected. `--files-from -` stays the supported way to scope a
run to changed files. The flag's `--help` now carries the recipe next to the
flag itself rather than only in `find`'s examples block, which is where the
discoverability gap actually was.

**Why.** hyalo executes no subprocess anywhere in the codebase today — grep
for `process::Command` and the workspace is empty. `--changed-since` cannot be
implemented without breaking that: either hyalo shells out to whatever `git`
is first on `PATH` (a new external runtime dependency, a new failure mode on
machines without git, and a new argument-injection surface, since a ref is
user input and refs may begin with `-`), or it takes a git library dependency
— `gix` and its tree, for a convenience flag — which is a large build-time and
audit-surface cost for sugar over one pipe. CLAUDE.md's "all code stays in
Rust, no polyglot tooling" points the same way.

**What is lost, honestly.** One pipe of typing, and the ability to write the
recipe as a single flag in a config file. **What is kept.** `--files-from -`
works with any producer: `git diff`, `jj diff`, `hg status`, `find -newer`,
`fd`, `rg -l`, a CI job's changed-files list, or a hand-written file. A
`--changed-since` flag would serve one of those and quietly privilege git as
*the* version control system, which is not a claim this tool needs to make.

## DEC-247: `summary --format text` announces the vault dir on stderr, not stdout (2026-08-28)

Closes the fourth task of [[iterations/iteration-247-carry-over-sweep]].

**Decision.** The `kb dir: <path>` line that led `hyalo summary`'s text report
moves to stderr as `note: kb dir: <path>`. Text stdout now starts at `Files:`,
`-q` suppresses the note, and the JSON envelope still carries `dir` unchanged.

**Why.** It was the only command that prefixed its stdout with resolution
context, and the content is cwd-dependent: the same vault prints a different
first line depending on where the command was run from, so every text-mode
script had to know to drop line one. stderr is already this CLI's channel for
"which vault/config did this run resolve" — a `--dir` that switches away from
the configured tree is announced there, and so is a `.hyalo.toml` that would
not parse — so the note is not a new convention, it is the existing one
applied consistently.

**Why not a flag.** A flag would have to default one way or the other and
would add a third thing to remember. `-q` already means "no stderr chatter",
which is exactly the control a script wants here, so the flag would have been
a synonym for something the CLI can already express.

**Where it lives.** Commands run with `effective_format = Json` internally and
the user's format is only known in the output pipeline, so the note is emitted
in `run.rs` after a successful dispatch rather than inside `commands::summary`
— documented at both ends so the split is not a surprise.

## DEC-248: `reviews/` is a live directory: it lints, and `review` is a declared type (2026-08-28)

Closes the third task of [[iterations/iteration-247-carry-over-sweep]].

**Decision.** `reviews/**` is removed from `[lint] ignore`, and a `review`
type is declared in `[schema.types.review]` (required `title`, `type`, `date`,
`status`; `status` an enum of active/resolved/completed/superseded/archived;
`date` typed; `tags` and `related` lists). The two files under `reviews/` that
still said `type: research` are migrated to `type: review`, and the body
warnings the directory had been hiding are fixed. `hyalo lint --strict` is
clean vault-wide.

**Why.** The ignore list exists for *frozen* records — completed iterations,
done backlog items, dogfood logs — whose old formatting is not worth
rewriting. Review notes are not frozen: iterations 246 and 247 are both
drawing their task lists straight out of `reviews/deep-review-2026-08-27.md`.
Excluding a directory that live work reads from meant a schema drift sat there
undetected: `type: review` was used by eight files and declared by none, and
`hyalo types show review` failed while nothing in CI noticed.

**Why declare rather than migrate to an existing type.** `review` is a real
kind in this vault with its own lifecycle (`resolved` — every finding
addressed — is a state `research` has no use for). Folding the files into
`research` would have made the type list lie about what the vault contains,
which is the same failure in the other direction.

## DEC-249: `--strict-index` is removed, not kept as a documented opt-in (2026-08-28)

Supersedes the implementation half of [[decision-log#DEC-245: stale snapshots stay warn-but-serve by default; `--strict-index` is the opt-in fallback (2026-08-28)|DEC-245]] (the
warn-but-serve default it recorded as permanent is untouched). Closes
[[iterations/iteration-248-remove-strict-index]].

**Decision.** The global `--strict-index` flag added under DEC-245 /
[[iterations/iteration-247-carry-over-sweep]] is removed outright: the clap
field, its plumbing in `run.rs`, the `--help` line, the long-form
`create-index` help paragraph, the xtask `GLOBAL_FLAGS` command-reference
registration, and the four e2e tests that existed solely to exercise it. The
stale-index warning keeps firing exactly as before — `index older than
vault; results may be stale — re-run create-index` — just without the
`(or pass --strict-index to rescan disk instead)` suffix, since there is no
longer a flag to name.

**Why.** Owner call, made the same day the flag shipped, on three grounds:
the flag was redundant (a caller who wants a guaranteed disk scan already
gets one by not passing `--index` at all — that is not a new capability,
it is the pre-existing no-index path with an extra name on it); the name was
a misnomer ("strict" reads as "fails loudly," but the flag only ever
degrades to a slower, correct path, never refuses a run; DEC-245 itself
had to spend a paragraph explaining that the failure mode is benign in
both directions, which is a sign the name was fighting the behaviour it
named); and it grew the CLI's global-flag surface (one more line in every
`--help`, one more entry in `GLOBAL_FLAGS`, one more thing every future
flag audit has to reason about) for a need nobody had actually hit in
practice — DEC-245's own justification was a hypothetical caller, not a
reported bug.

**What stays.** Warn-but-serve as the sole behaviour on a stale snapshot is
unchanged and still governed by DEC-241/DEC-245: the run warns and exits 0.
A caller who wants disk truth over snapshot speed still has that lever —
omit `--index`/`--index-file` — it was just never a new one.

## DEC-250: pi-package stays canonical at the repo root; the crate embeds a vendored, gate-enforced copy (2026-08-29)

**Problem.** `crates/hyalo-cli/src/commands/init.rs` embedded the four pi
integration files (`hyalo`/`hyalo-tidy` `SKILL.md`, `hyalo.ts`, `package.json`)
via `include_str!("../../../../pi-package/...")` — reaching four directories
up, outside `crates/hyalo-cli/`. DEC-237 called this a "single source of
truth" with "drift impossible by construction." That held for a normal build,
but `cargo package`/`cargo publish` builds the verify tarball with only the
crate directory on disk, so the `include_str!` paths resolved to nothing and
the `hyalo-cli` 0.21.0 crates.io publish failed at the tarball verify step
(`hyalo-core` and `hyalo-mdlint` 0.21.0 had already published). `cargo
package -p hyalo-cli` reproduces the same failure locally.

**Decision.** Vendor byte-identical copies of the four files under
`crates/hyalo-cli/templates/pi/` (mirroring `pi-package/`'s own
`skills/<name>/SKILL.md` and `extensions/<name>.ts` layout) and point the
`include_str!`s there instead. The top-level `pi-package/` directory remains
canonical and unchanged — it is the exact layout `pi install
git:github.com/ractive/hyalo` consumes, and moving or symlinking it was ruled
out (symlinks don't survive a Windows checkout). A new `check-pi-package-sync`
xtask gate, wired into the `quality-gates` CI job alongside
`check-bundled-skills`, fails the build if any vendored file differs
byte-for-byte from its `pi-package/` counterpart, or if `pi-package/` gains a
skill/extension/`package.json` with no vendored counterpart. `just
sync-pi-package` copies `pi-package/` onto the vendored tree to fix drift.

**Alternatives considered.**
- *Publish `pi-package/` as its own crate/package and depend on it.* Rejected:
  `pi-package/` isn't Rust — it's a `pi` extension (TypeScript) plus
  Markdown skills consumed by `pi install`, not something Cargo can depend on
  without inventing a packaging format nobody else needs.
- *Move `pi-package/` inside `crates/hyalo-cli/` and symlink (or generate) the
  root-level path `pi install` expects.* Rejected on the same grounds
  DEC-237 already reflects in the README/justfile/e2e-script constraints
  this task inherited: `pi install git:...` needs `pi-package/` at the repo
  root, and symlinks are unusable in Windows checkouts.
- *Keep the single-source `include_str!` and special-case `cargo publish`
  (e.g. a build script that copies files in before packaging).* Rejected:
  `cargo package`'s verify step runs from the extracted tarball in a temp
  directory with no access to the original working tree, so a build script
  can't reach back out to `pi-package/` either — the constraint that broke
  `include_str!` breaks this too.

**Why a gate instead of trusting reviewers to keep both copies in sync.**
Manual sync is exactly the failure mode DEC-237 was trying to avoid by having
one source in the first place; a gate makes drift a CI failure instead of a
silent divergence that only surfaces (as this bug did) at publish time.

## DEC-251: axi.md agent-CLI principles — what hyalo adopts and what it rejects (2026-08-29)

**Context.** The owner asked what [axi.md](https://axi.md/) (AXI, "Agent
eXperience Interface" — a design spec for agent-facing CLIs with a
conformance catalog and LLM-judged benchmarks, not a knowledgebase tool)
teaches. A research pass compared its ten principles against
`target/release/hyalo` 0.21.0 on the own KB.

**Already at or above the bar.** Structured `hints[]` with a `writes`
flag (stricter than AXI's free-text `help[]`); `summary` as a pre-computed
aggregate; idempotent no-op mutations (`0/1 modified`, exit 0); structured
errors on stderr with exit codes.

**Measured gaps → adopted.**
- Concise per-command help: `hyalo -h` 7.7 KB, `find -h` 12.3 KB
  (`--help` 29 / 24 KB) because flag docs have no short/long split and the
  global-options block repeats on all 27 subcommands →
  [[iterations/iteration-251-agent-discoverability-help]].
- Definitive empty states: bare `No results`, `hints: []` on zero results →
  iteration 251.
- Minimal default list schema: `find --tag iteration --limit 20
  --format json` = 73 KB vs 8 KB with `--fields properties` →
  [[iterations/iteration-252-find-result-shape]] (breaking; minor bump).
- Size hints before reading: no `size`/`lines` on results → iteration 252.

**Rejected.**
- TOON as a third output format: breaks `--jq` and the envelope contract;
  the savings come from the default field set instead.
- Errors on stdout: stderr + exit code is the Unix contract CI relies on.
- Content-first bare invocation (`hyalo` alone printing live data): a KB
  has no single "most relevant" view; surprises humans and `hyalo | less`.
- `SessionStart` hook / ambient context: `summary` is one call away.
- npx/`skills add` distribution: hyalo has real packaging; no polyglot
  tooling.
- Benchmarks as marketing: a before/after token count of `find` on ten
  tasks is enough evidence for a solo tool.

**Constraint carried into both iterations.** No new CLI flags
([[decision-log#DEC-249: `--strict-index` is removed, not kept as a documented opt-in (2026-08-28)]] discipline): every adoption is a default, a
layout, a hint, or metadata on existing output.

## DEC-252: `title` is promoted out of `properties`, and `--fields all` is hinted only where it is affordable (2026-08-30)

**Decision (a):** `find` promotes `title` to a top-level field in the default
result shape and stops repeating it inside the `properties` map. The removal
happens *after* sorting and filtering, so `--sort property:title` and
`--property title=…` compare exactly what they compared before; only the
serialized payload changes. `--fields properties` without `title` still
carries the raw `title` property, so no request can lose the value.

**Why:** `tags` has been promoted this way since the first `find`, so the rule
already existed — `title` joining the default field set (iteration 252) simply
made the duplicate visible: the same string, twice, in every result item. It
is also what closed the last kilobyte of the iteration's byte budget: the
20-file own-KB listing lands at 11.9 KB against a 12 KB acceptance criterion,
where keeping the duplicate put it at 13.3 KB. Callers reading
`.results[].properties.title` must read `.results[].title` — recorded as a
breaking change in the 0.22.0 changelog, and swept out of the bundled skills,
the knowledgebase rule file and the tests in the same PR.

**Decision (b):** the `--fields all` hint fires only for an untruncated result
set of five or fewer items, not on every `find` as
[[iterations/iteration-252-find-result-shape]] proposed.

**Why:** `--fields all` is roughly a 10x payload — precisely the cost this
iteration removed. Suggesting it under a 50-file listing would hand an agent
the bill it was just spared, and with `MAX_HINTS = 5` it would displace the
narrowing hints (`--limit`, narrow-by-tag) that actually help at that size.
Where the whole result set is a handful of files, expanding it is cheap and
the hint is the fastest way to the full shape. The general statement lives
where it costs nothing instead: the `--format text` `fields:` summary line
names what the payload carries and what `--fields all` would add, and
`find --help` says the same.

## DEC-253: `read` derives `lines` from the body pass it already makes; only `--frontmatter` still scans (2026-08-30)

**Decision:** `read` computes the whole-file `lines` it reports (DEC-252)
from the single body pass it already performs, not from a second
`scanner::count_file_lines` scan. `read_body_lines` now returns
`(Vec<String>, usize)` — the body lines plus the frontmatter's line count,
which `frontmatter::skip_frontmatter` already computed and simply was not
propagating — and `commands/read.rs::run` captures `fm_lines +
body_lines.len()` *before* `--section`/`--lines` narrow the vector.
`count_file_lines` survives for exactly one caller: the
`--frontmatter`-only path (`need_body == false`), which deliberately never
touches the body and so has nothing to derive from.

**Why:** DEC-252 made `lines` unconditional, which made the scan
unconditional too — every `read` that returned body content read the file's
bytes twice, once streamed through `read_line_capped` and once through
`memchr`. That doubles disk I/O for precisely the large-file case the
feature exists to help with, and it contradicts the scanner's standing
"frontmatter-only queries pay zero cost for body scanning" principle by
being the one path forced to eat a second full read *after* the body was
already in hand. Output is byte-identical; this is a pure how-computed
change, which is why it was not a blocker on PR #293 and landed as its own
iteration.

**The invariant it rests on:** `scanner::read_line_capped` consumes exactly
one logical line per call — an over-quota or invalid-UTF-8 line is drained
to the next `\n` and still occupies exactly one slot in the returned vector
(as a placeholder), and EOF after an unterminated final line yields that
line and then `n == 0`. That is the same rule `count_lines` applies (one
line per `\n`, plus a final unterminated one, zero for an empty file), so
`fm_lines + body.len()` is not an approximation of the scan — it is the same
count by construction. `skip_frontmatter` counts the opening and closing
`---` and everything between them, and bails with an error on unclosed or
oversized frontmatter, so there is no path where it under-reports a block it
actually consumed. Both halves are pinned by
`derived_line_count_matches_a_whole_file_scan` (unit, `read.rs`) and
`read_lines_match_disk_for_every_read_mode` (e2e, `find_result_shape.rs`),
which compare against an independent naive counter across CRLF, no-EOL,
multi-byte UTF-8, invalid-UTF-8 and over-cap-line inputs in every read mode.

**Not done:** removing the `--frontmatter`-only scan. Reporting `lines` there
requires reading the file's bytes no matter what — the DEC-252 contract says
every `read` result carries the whole file's `lines` — so that path reads
the file once, which is already the floor. Making `lines` conditional again
to avoid it would undo DEC-252, not improve it.

## DEC-254: an explicit `--fields` is an exact projection; only `file` survives it (2026-08-30)

**Decision:** `file` is the only unconditional key in a `find` result item —
it names the result, so no projection may drop it. `modified`, `size` and
`lines` stop being structural and become ordinary members of the *default*
field set: present when no `--fields` is given, absent when an explicit
`--fields` does not name them. So `--fields title` → `{file, title}`,
`--fields size,lines` → `{file, size, lines}`, `--fields file` → `{file}`,
`--fields all` unchanged. Filter auto-includes (`--section`→sections,
`--task`→tasks, `--broken-links`→links, `--orphan`/`--dead-end`→links +
backlinks, count sorts→the ranked field) still add to whatever set is in
force. A view's pinned `fields` behaves exactly like an explicit `--fields`,
and a CLI `--fields` **replaces** the pin rather than extending it.

**Why the three stay in the default set:** they are cheap — `modified` and
`size` come from the `stat` the walk already does, `lines` from the scan
already made — and they are precisely the inputs an agent uses to choose its
*next* call: `size`/`lines` to decide between `read` and `read --lines A:B`,
`modified` to decide what is worth looking at. Making them opt-in would mean
the common path has to name them, which is the cost DEC-252 set out to
remove.

**Why an explicit `--fields` drops them anyway:** `--fields` is the flag a
caller reaches for when it knows exactly what it wants, and before this it
could not express that — `--fields title` still paid for four keys, so the
narrowest possible request on this project's own knowledgebase was 8.6 KB for
50 items when the caller wanted 3.5 KB of paths and titles. "Exactly the
fields you named, plus the one that names the row" is also the only rule that
needs no list of exceptions, which matters more for a flag an agent composes
than saving anyone a keystroke. `--fields file` falls out of the rule for free
and means "just the paths" without a special case; it also makes a printed
field list round-trip back into `--fields`.

**Why CLI `--fields` replaces a view's pin:** the old `extend` meant a view
could only ever be widened. `hyalo find --view titles --fields tags` returned
`{file, tags, title}` — more than either the view or the flag asked for — and
there was no way to narrow a saved view at all. Replacement makes `--view`
plus `--fields` mean the same thing as `--fields` alone, which is what "the
CLI overrides the view" means for every other single-valued flag.

**Where it is implemented:** in the one projection point that already builds
the item — `Fields` in `hyalo-core::filter::fields` gained `modified`/`size`/
`lines` members, and `commands/find.rs` sets each key with
`fields.<name>.then(...)`. Not as a post-filter over the JSON: a post-filter
would have had to be repeated for the text renderer, the `fields:` summary
line and every future consumer. `--sort modified` under a projection that
drops `modified` follows the existing `--sort property:K`/`--sort title`
precedent: computed internally, stripped after sorting.

**One consequence worth naming:** the text renderer could no longer recognise
a `FileObject` by "has `file` and `modified`" — `--fields backlinks` yields
`{file, backlinks}`, byte-identical to a `backlinks` command result, and
rendered as one. Detection is now "has `file` and no key outside the
`FileObject` vocabulary", and a `find` listing renders its items directly
rather than dispatching each through the key-signature table.

## DEC-255: every scalar `title` promotes, stringified as written (2026-08-30) — amends DEC-252

**Decision:** the promoted `title` field takes any scalar frontmatter
`title`, stringified as it was written in the file: `title: 42` → `"42"`,
`title: 1.0` → `"1.0"`, `title: 2026-08-30` → `"2026-08-30"`, `title: true` →
`"true"`. The typed value stays available under `--fields properties-typed`.
`--property title=42`, `--title 42` and `--sort title` compare that string
like every other key. Null, empty and whitespace-only titles count as absent:
H1 fallback, and they stay in `properties` because nothing consumed them. A
collection — `title: [a, b]`, `title: {k: v}` — has no honest string form, so
it does not promote: `title` falls back to the H1, the raw value is **kept**
in `properties.title` (the promotion strips the property only when it actually
consumed a scalar), and the new default-on rule `HYALO007`
(`title-not-scalar`, warn; error under `--strict`) reports it.

**Why:** DEC-252 promoted `title` only when the YAML value was a string, and
stripped `properties.title` whenever `title` and `properties` were both
requested. Together those two rules made a non-string title *unreachable*:
`find --fields title` showed the H1, and `properties` no longer carried the
authored value either. YAML's type inference is an accident of the syntax —
someone who writes `title: 42` means the text `42`, and someone who writes
`title: 2026-08-30` means that date's text, not a date object. Stringifying
is what the author meant; keeping the typed value in `properties-typed` means
nothing is lost.

**Why a collection is different:** there is no string a reader would agree
`[a, b]` "means". Guessing one (`"a, b"`? `"[a, b]"`?) would put a fabricated
title into the field callers sort and filter on. In practice it is a quoting
typo — `title: [Draft] Notes` parses as a one-element list — which is why it
earns a lint rule rather than a silent coercion.

**Not done: a filename fallback.** The plan sketched "H1 fallback, then
filename". `title: null` stays the honest answer for a file with neither a
title nor an H1: `FileObject.title` is documented as `null` when the field was
requested and nothing was found, `--format text` marks it `(none)`, and
substituting a filename would make "this file has no title" unrepresentable
in either format — including for the lint and tidy recipes that look for
exactly that.

## DEC-256: `read --format text` prints the body and nothing else (2026-08-30)

**Decision:** `read`'s text output stays exactly the body bytes. The iteration
252 plan's note that "text mode shows size in the header line" is dropped, not
implemented. `size`/`lines` appear in `--format json`, in the over-8 KiB hint
(`Read only the first 80 of N lines (K KB file)`), and on the `find` item that
sent the caller here.

**Why:** `read` is the one command that deliberately defaults to plain text
rather than JSON, because its output is meant to be *the file* —
`hyalo read x.md > x.txt`, `hyalo read x.md | grep …`, a body pasted into a
prompt. A header line corrupts every one of those, and there is no flag-free
way for a consumer to strip it. The information is not lost: the number that
matters (this file is big, read less of it) is already delivered by the hint,
at exactly the moment it is actionable.

## DEC-257: `dry_run` is universal on object-shaped mutation results; `skipped_count` is bulk-family-only (2026-08-31)

**Decision:** the envelope claim "every mutating command reports `dry_run` and
`skipped_count`" was false for 18 of 23 mutating commands. Resolve it by
making the first half true and correcting the second, rather than by softening
both.

- `dry_run` is now emitted by every mutating command whose `results` is an
  object. Added in iteration 256 to batch `mv`, `new`, `types remove`,
  `madr toc`, `okf index`, `okf log`, `changelog add` and `changelog release`.
- `apply` (the generators) and `applied` (batch `mv`) are retained and are
  always the exact inverse of `dry_run`. They predate the convention and are
  load-bearing for the text formatters; a rename would be a breaking change
  bought for nothing.
- `skipped_count` stays with the bulk-mutation family only — `set`, `remove`,
  `append`, `properties rename`, `tags rename`.
- `task toggle` / `task set` are the documented exception: their `results` is
  an *array* of per-task records (collapsing to a bare object at length one),
  so there is no top-level object to carry the flag. `old_status` is present
  on dry-run records and absent on applied ones; that key is the
  discriminator.
- `init` / `deinit` and `create-index` / `drop-index` are outside the
  contract: they write config and index files, not notes.

**Why not add `skipped_count` everywhere:** a single-target command has no
scanned-but-unchanged set. A hard-coded `0` reads like a measurement and is
none — worse than an absent key, which at least makes the caller look.

**Why not just soften the sentence:** the `dry_run` half is the one a script
actually branches on ("did this write?"), and before this iteration answering
it needed per-command knowledge of four different spellings. That is exactly
the drift the results-shape inventory exists to prevent.

**Enforcement:** `crates/hyalo-cli/tests/e2e/results_shape.rs` walks both
families and asserts the flag's presence, its type, and its agreement with
`apply`/`applied`; a second test pins the `task` exception's discriminator.
Contract text updated in `cli/args.rs` (RESULTS CONVENTIONS),
`templates/rule-knowledgebase.md` and `templates/skill-hyalo.md`.

## DEC-258: `hyalo help <cmd>` forwards to the short `-h` page (2026-08-31)

**Decision:** `hyalo help <cmd>` renders the same page as `hyalo <cmd> -h`,
byte for byte. Measured on v0.22.0: `hyalo help find` was 28 701 bytes against
`hyalo find -h`'s 2 992 — a 9.6x tax on the phrasing agents reach for first.

**How, and why clap does not block it:** the iteration plan asked to confirm
clap-derive can intercept `Subcommand::Help` before committing. It can.
`disable_help_subcommand = true` on the root suppresses clap's generated
subcommand, and a `Commands::Help { command: Vec<String> }` variant reserves
the name (so it appears in shell completions and the COMMAND REFERENCE). The
forward itself is an argv rewrite in `run_inner`: `hyalo [globals] help
<path>...` becomes `hyalo <path>... -h` before clap parses.

**Why rewrite argv rather than render a page from the `Help` arm:** rendering
our own would produce a *similar* page, not the same one. The short page is
assembled at parse time — globals collapsed to a one-line pointer, `find`'s
composed examples, the `--help` footer — and all of that is inherited free by
rewriting. Two bonuses fall out: root globals are irrelevant to a help page so
dropping them costs nothing, and an unknown name now hits clap's ordinary
unknown-subcommand path, which restores the did-you-mean the generated `help`
subcommand never had (`hyalo help fnd` → "a similar subcommand exists:
'find'"). That closes HELP-13.

**Escape hatch:** every short page ends with a pointer at its long form, so
`hyalo find --help` is one line away from where the reader already is. Nested
group help (`hyalo task help toggle`) still uses clap's generated subcommand
and still renders the long page; that is a per-group `disable_help_subcommand`
with no replacement, which would remove the name rather than improve it.

## DEC-259: FIND-8's 20% was a quadratic stem dedupe, not lazy-field materialisation (2026-08-31)

**Decision:** fixed, not documented as inherent. The hypothesis on file — that
`--fields all` materialises heavy per-entry fields before `--limit` is applied
— was wrong, and the fix is in `hyalo-core`, not in `find`'s projection.

**Measurement** (release build, MDN vault, 14 399 files, 123 MB snapshot
index, best of 7):

| invocation | before | after |
| --- | --- | --- |
| `find --index --limit 1` | 0.371 s | 0.371 s |
| `find --index --limit 1 --fields all` | 0.448 s (+20.4%) | 0.368 s |
| `find --index --limit 1 --fields links` | 0.447 s | 0.381 s |
| `find --index --limit 1 --fields backlinks` | 0.380 s | 0.380 s |

Per-field timing localised the entire delta to `links`; `sections`, `tasks`,
`backlinks` and `properties-typed` were free. Instrumenting `maybe_case_index`
put 62.4 ms of the ~76 ms delta in one call: `build_case_index_from_snapshot`.

**Root cause:** `CaseInsensitiveIndex::insert` deduped by linear-scanning the
*stem* bucket. MDN names every page `index.md`, so all 14 399 paths shared one
bucket and the build was O(n²) — ~104 million string comparisons. Deduping
against the `map` bucket instead (which holds only the case-variants of one
path, and is written in the same call, so membership in one implies membership
in the other) makes it O(1) amortised: 62.4 ms → 4.2 ms, a 15x improvement.

**Why the cost could never have been fixed by limit-awareness:** resolving a
single file's outbound links needs a vault-wide stem map, because a link in
any one file can point at any file. `--limit 1` cannot shrink it. The
lazy-projection idea DEC-254 made available would have bought nothing here;
the win was an algorithmic bug that the `--fields all` measurement happened to
surface.

**Scope of the fix:** `build_case_index_from_dir` shares `insert`, so
unindexed vaults with a repeated basename — `index.md`, `README.md` — get the
same improvement across `links fix`, `--broken-links`, `--orphan` and
`--dead-end`. Three unit tests in `case_index.rs` pin what the removed scan
was there for: re-inserting a path is still a no-op in both maps, many paths
sharing one stem are all recorded and the stem stays ambiguous, and two paths
differing only in case stay separate candidates.

## DEC-260: the root `-h` grouping and examples stand; one label was factually wrong (2026-08-31)

**Decision:** iteration 254 deferred "revisit the top-level `-h` COMMANDS
grouping and the five EXAMPLES lines against a fresh dogfood pass". Revisited;
no reshuffle. The three-way read / write / setup split and the five composed
examples still read correctly, and the plan's own instruction was not to force
a change for its own sake.

One thing was not cosmetic and was fixed: the third group was labelled
`COMMANDS — config and scaffolds (write .hyalo.toml)`, but `create-index` and
`drop-index` write a snapshot index and `completions` writes nothing. The
label now reads `COMMANDS — setup (writes config/index, not your notes)`,
which is both accurate and the distinction that actually matters to a caller
deciding whether a command can touch their markdown.

`help` earns no COMMANDS row: the footer names it directly
(`hyalo <cmd> -h (== hyalo help <cmd>)`), and a row would cost a line of a
page held to a 2 560-byte ceiling to say what the footer already says.

## DEC-261: `init`/`deinit` follow `--dir`; a vault outside CWD moves the root (2026-08-31)

**Decision:** `--dir` names the *vault*, and the vault decides the *root* — the
directory that holds `.hyalo.toml` and the `.claude`/`.pi` integration files.
One rule, shared by both commands:

- vault at or below CWD (`--dir docs`, `--dir /repo/docs` run from `/repo`, no
  `--dir` at all) → root stays CWD; `init` records `dir` **relative** to it,
  `deinit` cleans CWD;
- vault outside CWD (`--dir /elsewhere/vault`, `--dir ../sibling`) → the root
  moves into that tree: `init` writes `.hyalo.toml` *there* with `dir = "."`,
  `deinit` removes *that* tree's files and never CWD's.

A run whose root is not CWD leads its summary with `target   <path>`.

**What was broken.** Both bugs were hit live during iteration 256's own
dogfooding pass, from inside this repo, and had to be repaired by hand
(commits `78fc09b5`, `0c96ec77`):

- `init --dir <other-tree>` wrote `.hyalo.toml` into **CWD** with `dir =
  "<absolute path>"`. A project-local config may not set an absolute `dir`
  (iter-221 H-1, tightened in iter-243/244), so the very next hyalo run refused
  the file it had just written — an `init` that produces a config `config`
  rejects.
- `deinit` ignored `--dir` outright and always targeted CWD, so
  `hyalo --dir <temp-vault> deinit` deleted this repo's `.hyalo.toml`,
  `.claude/CLAUDE.md` and three `.claude` symlinks while its summary looked, at
  a glance, like a no-op (a dozen `skipped … (not found)` lines around the real
  removals).

**Why this rule and not the alternatives.** Three were on the table for
`init`: write `dir` relative to the config file, write the config into the
other tree, or refuse the combination. Relative-to-config only works while the
target is *inside* the config's directory — `../..`-style values are refused by
the same boundary rule, so it fixes `--dir /repo/docs` and nothing else. It is
therefore kept, but only as the in-bounds half of the rule. Refusal was
rejected because `hyalo --dir /elsewhere/vault init` has an obvious intent and
no other spelling; making the user `cd` first is a worse CLI. Moving the root
is what the user asked for in every reading of the flag.

For `deinit` the choice was honour-or-refuse. Honouring wins for the same
reason, and it is strictly safer than the status quo either way: the failure
mode being fixed is *deleting the tree the user did not name*.

**Implementation note.** Containment is decided on canonicalized paths — the
deepest existing ancestor is canonicalized and the not-yet-created remainder
re-appended — so an absolute spelling of a subdirectory, a `sub/../kb`
round-trip, and macOS's `/tmp` → `/private/tmp` symlink all resolve to
"inside", while a symlink that genuinely leaves the tree resolves to "outside".
This mirrors what `validate_project_local_dir` already does for reads, so
`init` cannot write a `dir` that the reader would then refuse.

**Non-goal:** the rest of `init`/`deinit`'s UX. The interleaved
`skipped … (not found)` noise in `deinit`'s summary is unchanged apart from the
`target` header; it is now structured in JSON (DEC-262), which is the fix that
matters for agents.

## DEC-262: `init`/`deinit` answer `--format json`, but stay text when merely piped (2026-08-31)

**Decision:** both commands emit a minimal envelope on an explicit
`--format json` (or `--jq`, which implies it), and the text summary in every
other case — including when stdout is a pipe. `--format github` is refused with
the same message every non-lint command gives.

```json
{
  "results": {
    "command": "init",
    "root": "/abs/path/to/project",
    "actions": [
      {"action": "created", "target": ".hyalo.toml", "detail": "dir = \"docs\""},
      {"action": "skipped", "target": ".claude/CLAUDE.md", "detail": "not found"}
    ],
    "notes": ["…pi install hint…"]
  },
  "hints": [],
  "dir": "docs"
}
```

`action` is one of `created`, `updated`, `unchanged`, `removed`, `skipped`,
`warning`; `detail` is present only when the verb alone is ambiguous; `dir` is
hoisted to the top level by the shared envelope builder and is absent for
`deinit`, which has no vault value to report.

**Why not the full mutation-envelope contract.** DEC-257 put `init`/`deinit`
outside it: they write config and integration files, not notes, so
`dry_run`/`skipped_count`/per-file records have nothing to describe. That
stands. What did not stand was answering `--format json` with unparseable text.

**Why text still wins a bare pipe.** Every list/mutation command flips to JSON
when stdout is not a terminal, and `init`/`deinit` deliberately do not. Their
output is a progress report a human reads while setting a project up — the same
argument that keeps `read`'s results raw text under a pipe (DEC-256) — and
`hyalo init | tee setup.log` should not start emitting JSON. An agent that
wants structure asks for it, which is one flag, and the flag is now documented
in both help pages.

**Implementation note.** The summary is no longer built as a string. Both
commands accumulate a `Report { command, root, dir, actions, notes }`; the text
rendering is one line per action and the JSON body is `serde_json::to_value` of
the same struct, so the two can never drift. Text lines are now uniformly
`verb  target  (detail)` — previously some details were separated by one space
and some by two.

## DEC-263: a zero-result property-regex query probes the body before hinting (2026-08-31)

**Decision:** When a `find` returns nothing and carried a `--property K~=RE`
filter, hyalo probes whether the same regex matches body prose and — only if it
does — leads the zero-result hints with `hyalo find -e '<RE>'`. The probe is
bounded at 512 files / 8 MiB with a first-match early exit, runs on the
zero-result path only, and never on a query that already searched bodies
(`PATTERN` / `-e`). No new flag, no new config key.

**Why:** Iteration 256's dogfooding hit `hyalo find --property 'title~=/DEC-25/'`
against this decision log, whose `DEC-NNN` identifiers are `##` body headings.
The query is correct, the empty answer is correct, and the useful command
(`hyalo find -e 'DEC-25'`) is one flag away — but nothing on the zero-result
path said so. That is precisely the gap iteration 251's hint machinery exists to
close, so this is an addition to it, not a special case bolted on beside it.

**Why a probe rather than unconditional advice:** an unconditional "try body
search" line costs nothing but is wrong about as often as it is right, and a
hint that is sometimes wrong is a hint agents learn to skip (see
[[iterations/iteration-180-hint-trust]]). Confirming the match first makes the
hint a statement of fact: the command it prints is known to return something.
The probe compiles `(?i)<RE>` — exactly what `find -e` compiles — and matches
body and fenced-code lines, so the hint and the command it suggests cannot
disagree. For the same reason the probe ignores `--file`/`--glob` scoping and
every other filter, and the suggested command drops them: promising results
inside a narrower scope than was checked would be the lie this design is
avoiding.

**Why the budget is affordable:** the probe reads bodies, which a
frontmatter-only query otherwise never does — so it is bounded rather than
trusted to be small. Measured on this vault (437 files, 4 MB, release build) the
worst case, a regex that matches nothing anywhere, added ~10 ms to a ~20 ms
query; a match short-circuits far earlier. It fires only when a query already
returned zero *and* filtered on a property regex, so no query that found
anything pays for it. A vault above the ceiling simply does not get the hint,
which is the right trade against turning every empty query into a full body
scan.

**Rejected:** a `--search-bodies` / `--also-body` flag, and a config key for the
probe budget. Both grow the CLI surface under dogfood pressure, which
`feedback_no_cli_surface_growth` rules out; the hint text is the whole feature.

## DEC-264: the snapshot floor is BM25 traversal, and it is worth fixing (2026-09-01)

**Decision:** The ~0.37 s snapshot-load floor 256 flagged is **not** inherent.
76 % of a 116 MiB `.hyalo-index` is the BM25 inverted index, and a `find` with
no text query spends ~230 ms of its ~360 ms on that section without ever
reading it. The fix — stop the MessagePack parse at the `bm25_index` key and
decode it only on demand — is wire-compatible and measured at 240 ms → 61.5 ms
for the decode. It is scoped to
[[iterations/iteration-260-lazy-bm25-snapshot-load]] rather than landed in 259,
because making it *safe* is a design problem, not a patch. Full numbers:
[[research/snapshot-load-floor-2026-09-01]].

**Why the floor is not I/O:** reading the whole 116 MiB is 19 ms warm
(6.0 GiB/s) and 59 ms cold with `F_NOCACHE` (1.9 GiB/s) — 5–17 % of the
command. Every "read fewer bytes / stream the read / mmap it" idea is aimed at
the smallest term in the sum. mmap was already rejected on macOS in
[[research/performance-parallelization]]; nothing here reopens that.

**Why the floor is not the entries either:** the plan's stated suspects —
allocation shape and post-decode reconstruction — do not survive measurement.
All 14 375 `IndexEntry` values materialize from their own 19 MiB buffer in
41 ms. The re-sort, `path_index` rebuild and `rebuild_lower_index` together
cost 2 ms. DEC-259 already removed the one genuinely quadratic piece.

**Why `IgnoredAny` is not the answer:** the obvious lazy-field trick — mark
`bm25_index` as `IgnoredAny` — saves 35 ms of 240 ms. Decoding the whole
document while materializing *nothing at all* still costs 179 ms. Three
quarters of the decode is serde token-walking 87 MiB of `Posting` maps and
`positions: Vec<u32>` arrays; skipping construction while still walking the
bytes buys almost nothing. This is the finding that redirects the work: the
target is traversal, not materialization.

**Why early-stop rather than a format change:** `rmp_serde::to_vec_named`
writes the snapshot as a map with string keys and emits `bm25_index` last, so a
hand-written `Deserialize` that `break`s on that key skips all 87 MiB without
reading them, and `from_slice` accepts the unconsumed tail. The bytes on disk
do not change, every existing index stays readable, and the iteration's own
non-goal against uncovered wire-format changes is respected. An opaque
length-prefixed BM25 blob would be the more robust shape, but it breaks every
index in the field to buy the same 180 ms — so it stays on the shelf unless
early-stop proves unworkable.

**Why 260 and not 259:** the load-side change is small; the blast radius is
not. `write_snapshot` re-serializes `self.bm25_index`, so a snapshot loaded
lazily and then saved by `set` / `remove` / `append` / `task toggle` / `mv` /
`lint --fix --index` would silently drop the search index. SEC-3
(`total_postings`) and MED-1 (`validate_doc_ids`) currently run before the
index is exposed and reject the *whole* snapshot on failure — a contract that
does not compose with a section that fails at first use mid-query. And
early-stop is load-bearing on `bm25_index` being the last derive-emitted field,
an invariant no test pins today. Those are three decisions and a regression
test, which is an iteration, not a patch.

**Also recorded:** teardown is a real 59 ms of every indexed command — 43 ms of
it freeing the BM25 index's millions of small `Vec<u32>` allocations at process
exit. It is invisible to any measurement that stops when the command prints,
and it disappears for free alongside the decode saving.

**Rejected:** recording the floor as inherent and closing 259 with a "not worth
chasing" DEC. That was the plan's other permitted outcome and it would have
been wrong — a 2.4× win on the most common indexed command, at zero format
cost, is not noise.

## DEC-265: the deferred BM25 section keeps the snapshot bytes, and refuses at use (2026-09-01)

**Decision:** [[iterations/iteration-260-lazy-bm25-snapshot-load]] implements
DEC-264's early stop with three sub-decisions, recorded here because each had a
viable alternative the plan left open.

**1. Deferred, not `load_with(bm25: bool)`.** The plan offered a call-site
decision — every load site declares whether it will search text — or a lazy
re-read keyed off the index path. Both were rejected in favour of a third
shape: `SnapshotIndex` keeps the snapshot buffer it already read, plus the
offset of the `bm25_index` value, and decodes on first `bm25_index()` behind a
`OnceLock`. A `load_with` flag is the fastest possible answer but it is a new
correctness obligation at ~20 call sites, silently wrong when someone adds a
text path to a command that loads with `false`, and it leaks a storage detail
into every caller. The lazy re-read is worse still: it needs the index path
threaded through `SnapshotIndex`, and it re-opens a file that may have been
replaced since the load — a mutating command in another process rewrites it
atomically — so the section could disagree with the entries it was loaded
beside. Keeping the buffer costs the file's size in RSS until first use, which
is *less* than the decoded structure it stands in for, and the buffer is taken
and dropped by the decode, so a text query's steady state is unchanged.
Measured: the non-text path goes 396 ms → 151 ms and the text path 399 ms →
402 ms, i.e. deferring costs the text query nothing measurable.

**2. The save hazard is closed by forcing, not by carrying raw bytes.**
`save_to` calls `self.bm25.get()`, so a mutating command that never searched
text still decodes the section before re-serializing it. Splicing the raw
undecoded bytes into the new envelope would be faster and was the plan's other
option, but it means hand-assembling MessagePack around a `rmp_serde`-produced
document and keeping that splice correct against every future envelope change —
real risk of writing a subtly malformed index, for a saving on commands that
are already doing file I/O and a full re-scan. Mutating commands therefore pay
exactly what they paid before this change; nothing regresses, and the section
can never be silently dropped. Pinned by
`save_to_preserves_an_untouched_deferred_bm25_section` and by the e2e
`bm25_section_survives_a_mutating_command`.

**3. SEC-3 / MED-1 refuse the section, not the snapshot.** They used to run
before the index was exposed, and `load_inner` rejected the *whole* snapshot on
failure, falling back to a disk scan. A deferred section fails at first use,
mid-query, where that fallback no longer composes — the entries are already in
hand and the caller is inside `find`. The new contract: a section that fails
`validate_bm25` is dropped and the index reports "no BM25 section", which is a
state every caller already handles by live scanning. The crafted postings still
never reach `score()`, which is what SEC-3 and MED-1 exist to guarantee; only
the blast radius shrinks from "reject everything" to "reject the bad section".
The `load_inner_rejects_bm25_*` tests were adapted to the new control flow, not
weakened — they still assert the refusal, and additionally that it stays
refused on a second access rather than being retried.

**Also pinned:** `bm25_index_is_the_last_envelope_key` fails loudly if a future
field reorder moves the key, and the visitor itself degrades safely — it only
takes the early stop once `header`, `entries` and `graph` are all in hand, and
otherwise decodes the value in place (`envelope_with_bm25_not_last_falls_back_to_eager_decode`).
Slower, never wrong.

**Rejected:** the opaque length-prefixed BM25 blob, again — DEC-264 parked it
and early-stop worked, so it stays parked.

## DEC-266: an explicit non-`.md` extension is an attachment reference, and nothing crosses it (2026-09-03)

**Decision:** [[iterations/iteration-261-link-resolution-obsidian-compat]]
makes a link target that carries an explicit non-`.md` extension
(`img.png`, `Books.base`, `report.pdf`) a reference to a *vault file* rather
than to a note. Two halves:

**1. It resolves against every vault file, not just the notes.** The
case/stem index is now seeded with the vault's attachments as well as its
`.md` files, so `![[img.png]]` resolves by unique basename anywhere in the
vault, `![[sub/img.png]]` also resolves against the source folder, and
`[[Templates/Bases/Books.base]]` resolves by path — the same set of spellings
Obsidian's "shortest path when possible" setting accepts. A resolved one is
reported with `kind: "attachment"`: never broken, never in
`find --broken-links` / `summary.links.broken` / HYALO006, and never a graph
edge for `--orphan` / `--dead-end`. On kepano-obsidian 53 of 66 "broken" links
were `.base` embeds; on Obsidian Hub 83 were `.png` / `.gif` / `.jpg`.

Only files that *have* an extension are indexed as attachments. An
extension-less `LICENSE` would key on the same basename as `LICENSE.md` and
turn a link that resolves today into an ambiguous one; that trade is not worth
the handful of extension-less files a vault holds.

**2. `links fix` never matches across an explicit extension.** A broken
`Companies.base` may only be matched against a `*.base` file, and the fix
candidate set is the vault's notes, so it has no candidate at all and stays
honestly `unfixable`. Before this, `links fix` offered
`Companies.base → Templates/Company Template.md` (0.45) and
`Posts.base → Categories/Posts.md` (0.60), which
`--apply-fuzzy --min-confidence 0.5` would have written — turning a Bases embed
into a note link.

The same rule takes `[[beta.markdown]] → beta.md` off the table, which one
`index_journal` e2e relied on. That is the intended consequence, not
collateral: `.markdown` is not `.md`, Obsidian would look for a file literally
named `beta.markdown`, and the sanctioned extension repair (`foo` ↔ `foo.md`)
is a separate strategy that still runs.

**Also:** a fuzzy candidate whose composite confidence is `0.0` is no longer
reported at all. `[[lithou]]` was being listed against `lighthousedino.md` at
confidence 0.0 — a suggestion nobody would ever apply, and pure noise in the
report.

**Rejected:** a `[links] attachments = false` opt-out. Resolving an attachment
is what Obsidian does; a vault that wants its images reported as broken links
is not a vault hyalo needs to serve, and the project rule is no new surface
from dogfood pressure.

## DEC-267: link resolution folds case on every platform (2026-09-03)

**Decision:** case-insensitive *link resolution* is the default everywhere —
`find --broken-links`, `summary`, HYALO006, `backlinks`, `--orphan`,
`--dead-end`, `mv` — regardless of what the filesystem does. Opt out with
`[links] case_insensitive = "false"`. Exact-case still wins when both spellings
exist, because the literal path is tried before the folded lookup.

**Why not the filesystem probe.** `mode_enabled(Auto, dir)` asks "does this
filesystem distinguish `Foo.md` from `foo.md`?", which is the right question
for a `--file` argument naming a real path and the wrong one for a wikilink.
Obsidian resolves `[[AidenLx]]` to `People/aidenlx.md` on every platform, so
the same vault reported those 48 links as case-mismatched on macOS and as
broken on Linux. The probe still governs `--file` resolution and schema
exemption matching; only the link resolver was moved off it, via
`links_case_insensitive(mode)`.

**What `links fix --case-insensitive` now means.** It is *not* a no-op, and it
is not deprecated. Since resolution folds case, a case-only mismatch is never
broken and never counted under `broken`, so the flag no longer changes what
resolves — but it still suppresses the cosmetic `link-case-mismatch` rewrite
plans, which is a real thing to want on a vault (MDN's `en-US` / `en-us`) that
does not intend to normalise its link spellings. `case_mismatches` keeps
reporting them so an author who *does* want to normalise still can.

**Rejected:** removing the flag, and making it a warning-only no-op — the
plan's tentative proposal. Both throw away a control that still does something
useful; the narrower reading costs nothing and keeps `links fix --dry-run`
usable on a case-folded checkout.

## DEC-268: a dead anchor gets a suggestion, never a silent prefix match (2026-09-03)

**Decision:** when a link's `#fragment` names no heading in the target file but
is the **prefix of exactly one** heading there, the link carries
`suggested_fragment` with that heading's full text.
`[[decision-log#DEC-068]]` → `DEC-068: Snapshot index format`. Two or more
matching headings suggest nothing; so do zero. `find --broken-links` renders
it as `— did you mean "#DEC-068: Snapshot index format"?`, and the link stays
`broken_anchor: true` throughout.

This is option (a) from the plan — a suggestion — and it is deliberately a
*report*, not a rewrite. The own knowledgebase's 25 such anchors across 10
files are correctly broken per Obsidian, and the author is the one who knows
whether `#DEC-068` meant that heading or a heading that no longer exists.

**Rejected: (b), an opt-in `[links] anchor_prefix_match = true` that makes a
unique prefix *resolve*.** A silent prefix match hides typos — `#Task` would
quietly resolve against `## Tasks and open questions` — and it would make
`find --broken-links` answer differently for the same vault depending on a
config key, which is exactly the inconsistency DEC-267 just removed for case.

**Rejected: auto-applying the suggestion in `links fix`.** Same objection one
step further: an automatic rewrite of a fragment the author never wrote is a
guess written to disk, and the fix belongs behind human eyes. The suggestion
being visible in the report the `links fix` anchor note already points at
("N broken anchor(s) — see `find --broken-links`") is the whole affordance
needed.

## DEC-269: every frontmatter value is a link source, with a config opt-out (2026-09-04)

**Decision:** a `[[wikilink]]` written in **any** YAML frontmatter value is a
graph edge — a scalar (`type: "[[Author]]"`), a list item
(`categories: ["[[Books]]"]`), a value nested in a map, quoted or bare, at any
depth. It counts for `backlinks`, `find --orphan`/`--dead-end`/`--broken-links`,
`summary.links`, HYALO006 and the `--sort links_count|backlinks_count` keys,
`mv` rewrites it, and it is reported alongside body links under `--fields links`
with `kind: "frontmatter"`, the originating `property`, and the frontmatter line
it sits on. `related` is no longer special-cased.

`[links] frontmatter = false` in `.hyalo.toml` narrows the scan back to the four
legacy properties (`related`, `depends-on`, `supersedes`, `superseded-by`);
`[links] frontmatter_properties = [...]` names an explicit list and wins over
both. `hyalo config` reports the effective values under `links.frontmatter` and
`links.frontmatter_properties`.

**Why:** this is what Obsidian does, and the old four-property allow-list made
hyalo disagree with the vault in front of it. On kepano-obsidian,
`backlinks Categories/Books.md` was empty while `categories:` pointed at it from
two notes, `summary` reported 25 orphans that were all linked through
`categories:`/`type:`/`status:`, and `mv Categories/Books.md` reported
`total_links_updated: 0` while breaking those same links. The opt-out exists
because a vault may legitimately treat some frontmatter as metadata rather than
references; it degrades to the old behaviour rather than to *no* frontmatter
links, so no vault loses its `related:` graph by turning the new default off.

**Implementation note — the scan reads the raw frontmatter block, not the parsed
map.** Two things the parsed values cannot give: the source line every consumer
reports, and an unquoted `related: [[Books]]`, which YAML parses as a sequence
containing a sequence, brackets gone. So `frontmatter_links` walks the raw block
line by line with the same bracket scan `mv` and `links fix` already use to
*rewrite* frontmatter wikilinks — which is what keeps "hyalo counted this link"
and "hyalo rewrote this link" the same set — inferring the key path from
indentation and skipping `#` comments.

**Rejected: making it opt-in.** The default would then still disagree with
Obsidian, and the finding that motivated this was a silent `mv` corrupting
links hyalo itself had just counted.

## DEC-270: `set` on a list property writes the scalar and says so (2026-09-04)

**Decision:** `hyalo set K=<scalar>` on a property that currently holds a YAML
list replaces it with the scalar — option (a) from the plan. The files where the
type changed are listed under `list_collapsed` in JSON and named in a stderr
note that points at `hyalo append`. With `--validate` (or `validate_on_write`),
a schema declaring `K: list` rejects the scalar before anything is written, so
the enforcement path is unchanged.

**Why:** `set` means replace; that is the whole contract that separates it from
`append`, and silently preserving list shape would make `set` mean two different
things depending on what happened to be on disk. What was actually wrong was the
silence: Obsidian shows a property-type conflict across the vault afterwards, and
nothing in hyalo's output said the type had changed. Reporting it costs one
stderr line and one optional JSON key.

**Rejected: (b), preserving the list shape and writing a one-element list.** It
makes `set` behave differently on two files that differ only in prior state, and
it gives no way to *deliberately* turn a list into a scalar.

**Rejected: a `--keep-list` flag.** The project rule is no new CLI flags from
dogfood pressure, and `hyalo append` is already the command that keeps a list a
list.

## DEC-271: MD018 defers to Obsidian tag grammar, with a capitalization tiebreak (2026-09-04)

**Decision:** MD018 (`no-missing-space-atx`) does not fire on a line whose
single leading `#` is followed by a valid Obsidian tag token — letters, digits,
`_`, `-`, `/` or non-ASCII word characters, with at least one non-digit
character. Two or more hashes (`##todo`), a purely numeric token (`#1`,
`#2024`) and a punctuation token (`#!bang`) are not tags and keep firing.

Where the two grammars genuinely collide — `#Word more prose`, which is both a
tag followed by text and exactly what a heading missing its space looks like —
the tiebreak is capitalization: a **plain capitalized ASCII word** (initial
upper-case letter, then letters only: no digit, `-`, `_`, `/`, nothing
non-ASCII) followed by more text on the line stays flagged as a heading typo.
`#todo call the vet`, `#Project/alpha notes` and a bare `#Someday` are tags.

**Why:** the two errors are not symmetric. A missed heading typo leaves the file
byte-identical and costs a warning; a mis-"fixed" tag silently rewrites the
author's content and, on the Obsidian Hub vault, would have done so 162 times in
one `--fix` run. So the rule is biased toward exemption, and the one heuristic
that keeps the rule useful at all is the one that only affects the ambiguous
shape.

**Rejected: exempting only whole-line tags (`#todo` alone).** `#todo call the
vet` is the commonest daily-note shape in the corpus and is corrupted just as
badly.

**Rejected: dropping MD018 entirely, or default-disabling it.** It catches a
real typo class in prose-first vaults, and turning it off vault-wide is already
available as `hyalo lint-rules set MD018 --enabled false`.

**Where:** `crates/hyalo-mdlint/src/rules/obsidian.rs`
(`is_obsidian_tag_token` / `is_obsidian_tag_line`), applied as a post-filter in
`lint_body` next to the MD011 regex suppression. The token predicate is public
so a future tag rule reuses one definition of the grammar.

## DEC-272: MD001 is reported, never autofixed (2026-09-04)

**Decision:** MD001 (`heading-increment`) keeps warning about a skipped heading
level but carries no `fix`, so `lint --fix` never rewrites one. `hyalo
lint-rules list` reports `autofixable: false` for it, and the per-vault opt-out
for the warning itself stays `hyalo lint-rules set MD001 --enabled false`.
Implemented as a `NON_AUTOFIXABLE` table in `hyalo-mdlint`'s engine — a general
mechanism, not an MD001 special case — that both strips the fix and answers the
catalog.

**Why:** the fix renumbers a heading. On the Obsidian Hub vault it proposed 17
rewrites of deliberate `###### Caption` lines on CSS-snippet notes, turning them
into `##`. Correct per markdownlint, wrong for the author, and unlike a trailing
space there is no way to tell the two apart from the text. A skipped level is
still worth a warning, and the manual correction is a one-character edit.

**Rejected: default-disabling MD001 (option (b) in the plan).** That loses the
warning too, and the warning is the useful half.

**Rejected: a `--no-fix-rule` flag or an autofix allowlist in config.** No new
CLI surface from dogfood pressure; `--fix-rule` already restricts a run to named
rules, which covers the opposite need.

## DEC-273: one sort direction for every `find --sort` key (2026-09-04)

**Decision:** every `--sort` key orders **ascending** and `--reverse` inverts
it. `backlinks_count` and `links_count`, which used to sort descending, now
follow the rule, so `--sort backlinks_count --reverse` means "most linked
first" exactly as `--sort modified --reverse` means "newest first". `score` is
the one documented exception: it ranks best-match-first (descending relevance),
because "best first" is the only useful default for a relevance ranking, and
`--reverse score` is allowed and documented as "weakest match first".
`--reverse` is applied inside the comparator rather than by reversing the
sorted vector, so the `file` tiebreak stays ascending in both directions.

**Why:** `--reverse` meant the opposite thing depending on the key, with
nothing in `-h` or `--help` saying so. On the Obsidian Hub vault
`--sort backlinks_count --reverse --limit 3` returned 1-backlink files (and a
text-mode result whose `backlinks:` field was empty, because a file with no
backlinks prints none) while the bare sort returned the 2190-backlink hub — the
inverse of every other key. The two descending keys were almost certainly
copied from `score`'s comparator.

**Behaviour change.** A script that relied on `--sort backlinks_count` or
`--sort links_count` returning the most-linked file first must add `--reverse`;
one that passed `--reverse` to those keys must drop it. Flagged in the
changelog under Changed.

**Where:** `crates/hyalo-cli/src/commands/find/sort.rs` (`apply_sort` gained a
`reverse` parameter; `presort_index_entries` matches its ascending order), and
the `results.reverse()` call in `commands/find/mod.rs` is gone.

## DEC-274: null, empty-list and typed comparisons in `--property` (2026-09-04)

**Decision:** four value shapes and one comparison rule, all on the existing
`--property` flag (no new CLI surface):

- `K=null` matches a property **present** with a YAML null (`~`, `null`, or an
  empty value); `K!=null` matches present and non-null. A list *containing* a
  null (`aliases: [null]`) matches neither — the value's own type is tested, so
  `K=null` and `--fields properties-typed` (`type: "null"`) always agree.
- `K=[]` matches a present, empty list; `K!=[]` a present, non-empty one.
- The existing bare `K` / `!K` keep meaning present / absent.
- `<`, `<=`, `>`, `>=` classify both sides independently and compare only when
  the kinds agree: numeric when both parse as finite numbers (so `rating>=6`
  matches `rating: "7"`), by ISO date prefix when both parse as dates, textual
  only when both are plain strings. A value of any other kind (bool, null,
  list, map, or a string of the wrong kind) never matches.
- `--sort property:K` puts missing and null values last regardless of
  `--reverse`.

**Why:** `hyalo properties` reported `aliases: 2 null` on the Obsidian Hub
vault with no filter able to name those two files. And the old comparison fell
back to a lexicographic string compare across types, so `last>=2023-09-01`
matched the string `"[[2022-04]]"` and any date-shaped filter silently returned
wikilinks. Comparing text against a date is never what the caller meant, so the
right answer is "no match", not "an arbitrary total order".

**Rejected: a `--null` / `--empty` flag pair.** No new CLI flags from dogfood
pressure; the value slot of `--property` already reads as a value language.

**Where:** `crates/hyalo-core/src/filter/parse.rs` (four new `FilterOp`
variants), `filter/match_props.rs` (`CmpKind` classification in `yaml_cmp`),
`crates/hyalo-cli/src/commands/find/sort.rs` (`compare_nulls_last`).

## DEC-275: the typed-properties JSON key stays `properties_typed` (2026-09-04)

**Decision:** keep the snake_case JSON key `properties_typed` — every other
envelope key is snake_case — and accept **both** `--fields properties-typed`
and `--fields properties_typed` on the flag, so a printed field list round-trips
back into `--fields`. The mapping is stated in `find --help`'s RESULT SHAPE
section and in the `--fields` help.

**Why:** the flag value and the JSON key disagreed, so
`--jq '.results[0]["properties-typed"]'` returned null with no diagnostic.
Renaming the key would break every existing consumer and make one envelope key
kebab-case; accepting the second spelling costs one match arm.

**Where:** `crates/hyalo-core/src/filter/fields.rs`.

## DEC-276: `=~` is not an operator; empty patterns and empty `--fields` are errors (2026-09-04)

**Decision:** three rejections, all exit 1 (the exit code every other bad
argument in this CLI uses; exit 2 stays reserved for internal/system errors):

- `--property 'K=~/pat/'` → `unknown operator '=~' … use '~=' for a regex match
  (e.g. 'K~=/pat/')`. `=~` was never implemented as an operator; it "worked"
  only because `=` split first and `~/pat/` was then compared as a literal
  value — which is also why `--property 'aliases=~'` matched 5623 files on the
  Obsidian Hub vault: `~` is YAML null. When both spellings appear, whichever
  comes first wins, so `K~=a=~b` is still a regex whose pattern contains `=~`,
  and `K!=~foo` still compares against the literal `~foo`.
- `--property 'K~=//'`, `'K~=//i'` and `'K~='` → `empty regex in property
  filter …`. An empty pattern matches every value; bare `K` is the way to test
  presence.
- `--fields ''` and `--fields ,` → the same message the unknown-field path
  produces, listing the valid values. Silently yielding a `{file}`-only
  projection was a result nobody asked for.

The same parser backs `--where-property` on `set`/`remove`/`append` and
`--property` on `mv`, so all four get the identical errors.

**Breaking.** Anyone who relied on the `=~` accident must switch to `~=`, which
the help has always called the right spelling — and whose COMMON MISTAKES entry
contradicted the parser until now.

**Deviation from the iteration plan:** the plan's acceptance criteria asked for
exit code 2. Exit 2 is this CLI's internal-error code (iter-181); every
invalid-argument rejection — unknown field, unknown sort key, empty filter name
— exits 1, and these three belong to that class. Following the established
contract beats matching the number written in the plan.

**Where:** `crates/hyalo-core/src/filter/parse.rs`,
`crates/hyalo-core/src/filter/fields.rs`.

## DEC-277: `[scan] exclude` is the one vault-wide exclusion knob (2026-09-04)

**Decision:** a new `exclude` key in the existing `[scan]` section of
`.hyalo.toml` holds vault-relative globs whose files are dropped **at file
discovery**, which makes them invisible to every command without threading a
list through each one: `find`, `summary`, `tags`, `properties`, `lint`,
`links *`, `mv`'s link graph, `backlinks`, `create-index`, `views`, `types`,
`okf` and `madr`. It is hyalo's analogue of Obsidian's "Excluded files"; the
dogfood run on kepano-obsidian had no way to say "ignore `Templates/`" once
and be done, because the only knobs were per-feature (`[lint] ignore`,
`[okf] ignore`, `[schema] exempt`).

**Precedence.** Exclusion is the widest knob and runs first: a file it drops is
never seen, so the narrower per-feature lists only ever refine what survived.
They are kept, not folded in — `[lint] ignore` legitimately means "still part
of the vault, just not linted", which is a different claim.

**An explicitly named excluded file is refused, not skipped.** `--file
Templates/x.md` exits 1 with the matching glob quoted, rather than exiting 0
with an empty result. A script that asked for one specific file and got a
clean exit would read "excluded" as "nothing wrong here" — the same reasoning
iteration 204 used for `L-2` (naming one unparsable file is an error, not a
warning). Rejected: silently dropping it, and a `--force`-style override (the
project rule bars new CLI flags grown from dogfood pressure; editing the glob
is the intended escape).

**The exclusion also applies to `--index` reads**, filtered when the snapshot
loads rather than when it is built. Turning the knob therefore takes effect
immediately, with no `create-index` rebuild, and an index built by an older
version stays correct. Excluded sources are also dropped from the loaded link
graph, so a note only an excluded template linked to is still an orphan.

**Where:** `crates/hyalo-core/src/discovery.rs` (`set_scan_exclude`, applied in
the walker and in `resolve_file_ci`), `crates/hyalo-core/src/index.rs`
(`load_inner`), `crates/hyalo-cli/src/config.rs`, `crates/hyalo-cli/src/run.rs`.

## DEC-278: per-file skip diagnostics are collected, not streamed (2026-09-04)

**Decision:** a file a scan cannot use is recorded in a process-global
collector (`hyalo_core::warn::record_skip`) instead of being printed where it
was found. At the end of the run, stderr carries one line —
`warning: skipped N files with unparsable frontmatter (run hyalo lint --rule
HYALO005 for details)` — plus a second line of the same shape for files that
were unreadable for other reasons (invalid UTF-8, I/O). `-q` silences both.

The trigger: on kepano-obsidian, 28 Templater templates with `{{date}}` in
their frontmatter made `summary`, `find`, `tags`, `properties`, `lint`, `mv`
and `views` each print **251 stderr lines** of multi-line `serde_yaml`
excerpts. Nothing was wrong with any individual message; there were simply 28
of them, on every command, ahead of the answer the user actually ran.

**The detail is relocated, not removed.** `[scan] verbose_skips = true` in
`.hyalo.toml`, or `RUST_LOG=hyalo=debug` for one run, restores the per-file
excerpts verbatim. Rejected: a `--verbose` flag (project rule: no new CLI
surface from dogfood pressure — the existing `-q`, `RUST_LOG` and a config key
already cover the three audiences).

**`lint` keeps reporting each file individually** as `HYALO005`. Listing bad
frontmatter is what `lint` is for; the summary line is what points at it.

**Where:** `crates/hyalo-core/src/warn.rs`, `crates/hyalo-cli/src/warn.rs`
(`flush_skipped_files`, called from the existing `flush_summary`), and the
former `eprintln!`/`warn` call sites in `find`, `properties`, `tags`,
`link_rewrite`, `create_index`, `journal` and `commands::mod`.

## DEC-279: a malformed `.hyalo.toml` fails a gate, not just a write (2026-09-04)

**Decision:** the config-trust refusal from iteration 201 (DEC: a `.hyalo.toml`
that does not parse blocks mutating commands, reads continue on defaults with a
`-q`-proof warning) is widened to commands whose **exit code is a gate**:
`lint` in any form, `find --strict`, and `views run`. Those exit 1 with the
parse diagnostic. Every other read keeps warn-and-continue.

The reasoning is the same one that justified blocking writes, applied to a
different kind of damage. A broken config silently drops `[lint] ignore`, the
schemas and the saved views; `hyalo lint` then checked files the vault excluded,
validated against schemas it no longer had, and still exited 0. That is a green
CI build whose verdict was computed from rules nobody wrote — worse than a red
one, because nothing surfaces it. A command that answers *yes or no* has no way
to caveat its answer; a command that returns *data* does, and its warning is
already unsuppressible.

**"Gate" is defined by the exit code, not by read-vs-write.** `find` without
`--strict` is a report and keeps answering; `find --broken-links --strict` is
the documented CI gate and refuses. Rejected: making every read fail (it would
make a broken config unrecoverable without `--dir`), and leaving `lint` alone
with a louder warning (CI does not read stderr).

**Where:** `crates/hyalo-cli/src/mutation.rs` (`Commands::gates`),
`crates/hyalo-cli/src/run.rs`.

## DEC-280: `--index` refreshes what it was asked for, and warns only otherwise (2026-09-04)

**Decision:** one policy for stale-index handling, replacing three. A `--index`
run that **names** its files (`--file`, or a positional path, without `--glob`)
stat-refreshes exactly those entries — one `stat` each, re-scanning only when
mtime or size moved — and stays silent. A run that names nothing keeps the
existing whole-vault mtime heuristic and its
`index older than vault; results may be stale` warning.

Before this, `find --index` warned from a directory-mtime probe, `links auto
--index` did a per-file refresh, and `set --index` warned about staleness it
then fixed itself. The gap that mattered: `find --index --file just-appended.md`
answered from the snapshot, reporting the file's pre-append size and line count
while merely *warning* that something might be stale — a silently wrong answer
about a file the user had named.

**Rejected: an implicit full-vault refresh on every `--index` read.** That is
exactly the cost iteration 260 removed (396 ms → 151 ms on MDN), and it would
be paid by every query to fix a case that only arises for named targets.
Per-file stat is O(targets), not O(vault).

**Warn-but-serve stays the default** for unnamed runs: the directory-mtime probe
is a heuristic, and turning a heuristic into a refusal would make every indexed
query hostage to filesystem mtime granularity (iteration 247, S-2).

**Where:** `crates/hyalo-core/src/index.rs` (`refresh_if_changed_on_disk`),
`crates/hyalo-cli/src/mutation.rs` (`Commands::explicit_file_targets`),
`crates/hyalo-cli/src/run.rs`.

## DEC-281: a `type:` may be a string, a `[[Wikilink]]`, or a one-element list of either (2026-09-04)

**Decision:** schema type binding normalises the frontmatter `type:` value
before looking up `[schema.types.*]`. Three shapes bind:

- a plain string — `type: Author`
- a `[[Wikilink]]`, bare or quoted — `type: "[[Author]]"` → `Author`; an alias
  (`[[Author|writer]]`), an anchor and a directory prefix (`[[People/Author]]`)
  all resolve to the note name, the way a wikilink itself resolves
- a **one-element** list of either — `type: ["[[Author]]"]`, the shape
  Obsidian's own property editor writes for a link-typed property

A multi-element list, a map, a number or a bool names no type: it binds
nothing and `lint` reports it, now with a message that names the shapes that
work rather than the bare `expected string, got […]`.

The dogfood run on kepano-obsidian is the whole case. 15 of its notes write
`type: ["[[Authors]]"]`. `hyalo types set Authors --required categories`
reported success, wrote the schema, and then applied to nothing — `lint`
validated every one of those files against the default schema, and
`set --property rating=high --validate` accepted a value the schema forbade.
The command said yes and the vault behaved as if it had said no, which is worse
than refusing outright.

**Rejected: a `--match` flag or a per-type `match` config key.** The value
already names the type; needing a second declaration to say "and I mean it"
is CLI surface bought to work around a parser. If per-type *path* matching is
ever wanted, that is `[schema.types.X] match`, a config key, not a flag
(project rule: no new CLI flags from dogfood pressure).

**Rejected: binding a multi-element list to its first element.** `type: [a, b]`
is a genuine ambiguity — silently picking `a` would validate a file against a
schema its author did not choose. Reporting it is the honest answer.

**`types set '[[Authors]]'` is still an invalid type name.** Normalisation is a
*read* rule for what a vault already contains, not licence to write link syntax
into `.hyalo.toml`.

**Also decided: `types set --required K` infers the property type it
auto-declares.** `types set` has always auto-added a constraint for a required
field that has none, hardcoded to `type = "string"`. On a vault where `K` holds
lists that constraint is violated by every file the moment it is written — the
command creates the errors it then reports. The type is now inferred from the
values the vault already holds for `K` on files of this type (most common
inferred type wins; `string` when the vault has none), which is the same
information `hyalo properties` already surfaces.

**Where:** `crates/hyalo-core/src/schema.rs` (`normalize_type_value`),
`crates/hyalo-mdlint/src/schema.rs`, `crates/hyalo-cli/src/commands/types.rs`
(`infer_property_type_from_vault`), `set.rs`, `append.rs`, `lint/file.rs`.

## DEC-282: renaming a parent tag renames its whole subtree (2026-09-04)

**Decision:** `hyalo tags rename --from music --to audio` renames the tag
`music` **and** every nested `music/…` tag, matching Obsidian's own rename.
The match must land on a `/` boundary, so `music` never matches `musical`. The
parent need not itself occur: a vault holding only `music/genres` is renamed
rather than reported as `modified: (empty)`. JSON reports every tag actually
renamed under `renamed_tags: [{from, to, files}]` and the text output lists
them, so the expansion is never invisible.

Before this, the rename compared whole tags for equality. On kepano-obsidian
`tags rename --from music --to audio` printed `0 modified` while `music/genres`
sat in the vault — a no-op that looked like a successful run, and the shape a
user hits first, because a bare parent tag is precisely the tag one wants to
rename.

**Rejected: renaming only the exact tag and leaving children behind.** That
splits a hierarchy in half (`audio` beside `music/genres`) and is what Obsidian
users would call a bug in either direction; there is no reading of "rename the
`music` tag" that means "and orphan its children".

**Collision handling extends the existing per-file rule.** If a renamed tag
would duplicate one the file already carries, the duplicate is dropped rather
than written twice — the same "if the new tag already exists, only the old one
is removed" behaviour, now applied per renamed tag instead of once per file.
Only a duplicate the rename itself created is collapsed; a pre-existing
duplicate pair is left alone.

**Scope: frontmatter `tags:` only.** hyalo does not rewrite inline `#music`
body tags today, and this iteration does not add that — the rename is exactly
as wide as the data hyalo already owns.

**Where:** `crates/hyalo-cli/src/commands/tags.rs` (`tags_rename`,
`rename_nested_tag`), `crates/hyalo-cli/src/output/filters.rs`
(`TAG_RENAME_FILTER`).

## DEC-283: a title with no property and no H1 is the filename stem (2026-09-04)

**Decision:** the promoted `title` resolves in three steps, not two — a scalar
frontmatter `title`, else the first H1, else **the filename with `.md`
stripped**. JSON reports which step answered under `title_source`
(`"property" | "h1" | "filename"`), present exactly when `title` is.
`--title`, `--property 'title~=…'` and `--sort title` all read the promoted
value, so the three agree by construction. `HYALO007` (a `title` that cannot
promote) is unaffected: it is about the property, not about the fallback.

This supersedes DEC-255's "the honest answer is null, not a filename". The
honesty argument was right about one file and wrong about a vault: on the
Obsidian Hub, where notes carry neither a `title` property nor an H1,
`find --format text` printed `title: (none)` for every result and
`--sort title` collected the whole vault into one indistinguishable null
bucket (UX-5). Obsidian itself shows the stem in its file list and sidebar, so
the stem is not a fabrication — it is the name the author is already looking
at. What DEC-255 actually protected against was a consumer mistaking a derived
title for an authored one, and `title_source` answers that directly, which is
why the fallback is safe now and was not before.

**Rejected: a `--title-fallback` flag.** No new CLI surface from dogfood
pressure (standing project rule), and a per-run switch is the wrong shape for
a vault-wide property of how titles are read.

**Rejected: emitting `title_source` only under `--fields`.** It is meaningless
without `title` and would let an exact projection carry a provenance for a
value it dropped. It rides along with `title` and is never selectable alone —
so it is a companion key, absent from the `fields:` footer.

The stem strips a trailing `.md` and nothing else: `v0.22.0.md` promotes to
`v0.22.0`, not `v0.22` — `Path::file_stem` splits on the last dot and is
wrong here. A path with nothing left after stripping (`sub/.md`) keeps the
null.

**Where:** `crates/hyalo-cli/src/commands/find/build.rs`
(`extract_title_with_source`, `filename_stem`), `crates/hyalo-core/src/types.rs`
(`FileObject::title_source`), `crates/hyalo-cli/src/output.rs`
(`FIND_COMPANION_KEYS`), `crates/hyalo-cli/src/output/text.rs`
(`is_file_object_key`).

## DEC-284: naming a file overrides `[lint] ignore` (2026-09-04)

**Decision:** a path named explicitly — positionally, with `--file`, or through
`--files-from` — is linted even when `[lint] ignore` matches it. `--glob` and
the bare vault sweep keep honouring the list, and a `--glob` whose matches are
*entirely* ignored still explains itself on stderr.

Naming a file is a stronger, more recent and more specific signal than a glob
written once in `.hyalo.toml`. The previous behaviour — drop the file, then
warn that it was dropped — left no way to lint an ignored file at all, so the
answer to "why does this file have findings I cannot see?" was "edit the
config, run, edit it back".

**CI implication, and the reason this is the right default:**
`git diff --name-only | hyalo lint --files-from -` now lints changed files the
ignore list covers. For a diff gate that is the desired behaviour — the point
of a diff gate is that what you touched gets checked. A caller who wants the
ignore list applied to a set of paths selects them with `--glob` instead of
naming them; that is the documented opt-out.

**Rejected: a `--force` / `--no-ignore` flag.** This is a policy about what
naming a file *means*, not a new mode, and the project rule stands against
growing the flag surface from dogfood findings.

**Where:** `crates/hyalo-cli/src/commands/lint/run.rs` (target resolution),
`crates/hyalo-cli/src/cli/args.rs` (`lint --help`).

## DEC-285: `new` gains `--dry-run`, and un-fillable placeholders stay empty (2026-09-04)

**Decision, two halves.**

`hyalo new --dry-run` prints the scaffold and writes nothing — not the file,
not its parent directory — reporting `dry_run: true`, `created: false` and the
`content` it would have written. This is **parity, not new surface**: DEC-257
already makes `dry_run` a universal key on object-shaped mutation results, and
every other writing command has the flag. `new` was the only writer whose
preview you obtained by creating the file and deleting it again (UX-17).

Second half: a required `number`, `date`, `datetime` or `boolean` with no
schema `default` scaffolds as an **empty value** (`rating:`) rather than `0`,
today's date or `false`. Those three are values a reader takes at face value
and `lint` accepts — a scaffold that looks complete and is not. An empty value
is a schema error (`required property "rating" must not be empty`), so lint
names exactly the fields the scaffold could not know, which is what drives the
fill-in loop. A required `string` keeps `TBD` (it is visibly a placeholder and
already fails lint), an `enum` keeps its first declared value (schema-valid and
the only guess available), a list keeps `[]`, and a `default` declared in the
schema — including `$today` — is still emitted verbatim.

**Rejected: `TBD` for numbers and dates.** It violates the property's own
constraint, which iteration 181 already established is worse than omitting the
key.

**Rejected: omitting the key entirely** (the existing treatment for a
pattern-constrained string whose placeholder would be invalid). An empty key is
strictly more informative: the reader sees which fields are theirs to fill
without consulting the schema.

**Where:** `crates/hyalo-cli/src/commands/new.rs` (`create_new`,
`synthesise_content`, `PropValue::Null`), `crates/hyalo-cli/src/output/filters.rs`
(`NEW_RESULT_FILTER`).

## DEC-286: `links auto` holds back common-title candidates by default (2026-09-04)

**Decision:** the heuristic that has powered the noisy-title *warning* since
iteration 197 now powers an *exclusion*. Titles that are ordinary English
words, generic doc filenames or one of four platform/format names (`github`,
`gitlab`, `markdown`, `wiki`), plus any title that dominates the run (at least
25 proposed links and at least 2.5% of it), are held back. The report always
carries `default_excluded_titles` (the lowercased titles) and
`default_excluded_mentions`, and one stderr note names them with their counts
and the `--exclude-title` flags that reproduce the choice explicitly.

Warning about a list you have already handed over is the wrong shape. On the
Obsidian Hub a bare `links auto --dry-run` proposed 18,510 links, most of them
prose mentions of `github`, `links` and `Markdown`, and then advised excluding
them (UX-9) — a proposal nobody could review, plus homework. Holding them back
gives 7,014 reviewable proposals and a two-line account of what was left out.

**Two opt-outs, both existing config:** setting `[links.auto] exclude_titles`
hands the decision to your own list and the built-in stop-list steps aside
entirely (your judgment replaces it, it does not compose with it);
`warn_common_titles = false` / `--no-warn-common-titles` switches off both the
exclusion and the note, restoring the pre-iteration-267 all-candidates report.
No new flag.

**The word list stays narrow.** Product and domain nouns a vault genuinely
links to (`Obsidian`, `Dataview`, `Canvas`) and words that are plausible page
titles in their own right (`config`, `setup`, `template`) are deliberately
absent: the frequency trigger already catches the ones that actually flood a
run, and a false exclusion is invisible in a way a false proposal is not.

**Cost:** when the stop-list is active, a preview pass runs before the pass
that counts, because in `--apply` mode the pass that counts also writes and
must not write the held-back mentions. A run with nothing held back and no
write reuses the preview, so the common case stays at one pass.

**Supersedes** iteration 197's non-goal that "a vault that has not opted into
anything must see a byte-identical report". It does not: the report changes,
structurally and visibly, and the advisory prose still never reaches stdout.

**Where:** `crates/hyalo-cli/src/commands/links.rs` (`links_auto`,
`common_title_offenders`, `render_common_title_note`, `NoteMode`),
`crates/hyalo-core/src/common_words.rs`,
`crates/hyalo-cli/src/output/filters.rs` (`LINKS_AUTO_FILTER`).

## DEC-287: `object-list` is a flat, config-only schema type (2026-09-04)

**Decision:** the schema language gains an `object-list` property type for lists
whose items are maps, configured with three flat keys — `required-keys`
(present in every item), `allowed-keys` (the complete key set; omit it to allow
extras) and a `key-patterns` table mapping a key to a regex applied to that
key's scalar value. `list` and `string-list` could describe neither shape nor
per-key content, so a `sources:` list migrated from plain strings to
`- ref: … / commit: …` records had its contract living in a TOML comment.

Numbered 287, not the 286 the iteration-268 plan reserved: iteration 267 landed
first and took 286.

**The string item is the reason this exists.** `resolve_path` returns `None` for
a scalar with a remaining path, so a leftover plain-string entry in an otherwise
object-shaped list silently drops out of every `find --property sources.ref=…`
query — invisible, not merely wrong. Lint is now the thing that reports it, and
its message carries the fix-it text `- ref: <value>` so the repair is
mechanical. `dot_path_array_skips_scalar_items` pins the skip behaviour that
makes the pairing necessary; the skip itself is unchanged.

**Semantics.** Every item must be a map: a plain string is an error *with* the
fix-it hint, a number/bool/null/nested list an error without it. Keys in
`key-patterns` are optional unless also in `required-keys`; a non-scalar value
under a pattern key is an error, while numbers, bools and dates are matched
against their YAML text. Items are validated independently and **every**
violation is reported (no first-error cut-off, consistent with `item_pattern`),
each message naming the property, the 0-based item index and — where applicable
— the key. An empty list is vacuously valid; a non-list value is one error.

**Deliberately flat — this is not JSON Schema.** No nested maps or lists under a
key, no per-key types (`date`, `enum`), no cross-item uniqueness. *Rejected:
importing JSON Schema* — a whole second constraint language, its error messages
in someone else's vocabulary, for a need that is one level deep. *Rejected:
`list` plus per-key `pattern` sugar* — it reads as if the pattern applied to the
list, and gives nowhere to hang `required-keys`. *Rejected: nested types* —
every vault shape seen so far is flat records; nesting can be added later
without changing what is decided here.

**Config-only, no new CLI surface.** `types set --property-type` still rejects
`object-list`, exactly as it rejects `string-list` today, and gains no
`--required-keys` / `--allowed-keys` / `--key-pattern` flags; `types set --help`
says why. Authoring object *items* with `hyalo set` / `hyalo append` stays
unsupported and is an editor concern until a `set --property 'sources[]=ref=…'`
syntax is designed on its own merits (no backlog item filed). Write-time
*validation* falls out of the shared validator, so `--validate` already refuses
a scalar or string-item value for an `object-list` property.

**Regex compile-time asymmetry, accepted knowingly.** Every `key-patterns` regex
is compiled while `.hyalo.toml` is parsed, so an invalid one fails the schema
(`schema/malformed`, naming `property 'sources'`, `key-patterns.commit` and the
regex error) instead of being reported once per linted file. `item_pattern`
still surfaces an invalid regex per file at lint time and is **left as is**: the
load-time check is the better behaviour, but changing `item_pattern` now would
move an existing error from a per-file violation to a vault-wide config failure
for vaults that have one.

**Known gap, deliberately not closed here.** An invalid `key-patterns` regex
fails `SchemaConfig::try_from`, which `lint` reports as `schema/malformed` (an
error under `--strict`) — but a *write* does not gate on it: `set --validate`
prints the `-q`-proof `invalid [schema] in .hyalo.toml: …` warning, loads an
empty schema and writes anyway, so `--validate` is silently vacuous against a
broken schema. DEC-279 (iteration 265) scoped the broken-config gate to `lint`,
`find --strict` and `views run`, and writes are deliberately outside it; note
that this is about a `[schema]` that fails `TryFrom`, not a `.hyalo.toml` that
fails to parse at all, which does block every mutation. Making `--validate`
exit 1 on an unloadable schema would change behaviour for every schema error,
not just this one, so it belongs to its own decision. Pinned as-is by
`lint_reports_schema_malformed_for_an_invalid_key_pattern_regex`; the
iteration-268 plan's acceptance criterion asserting a refusal was mistaken
about today's behaviour.

**Fixed in passing: `autofixable` told the truth.** The SCHEMA group reported
`autofixable: true` for every violation except `missing-required-no-default`,
including `pattern` and `item_pattern` mismatches that `--fix` has no fixer for.
A new kind, `schema/constraint-violation`, now carries all three
(`pattern`, `item_pattern`, `object-list`) so their group reports
`autofixable: false`. No fixer is added: repairing a shape violation needs a
human decision about what the value should be.

**Note on key order.** `key-patterns` is stored in an `IndexMap`, but the config
passes through `toml::Value`, whose tables are sorted, so the keys arrive — and
`types show` renders them — alphabetically, not in file order.

**Where:** `crates/hyalo-core/src/schema.rs`
(`PropertyConstraint::ObjectList`, `RawPropertyConstraint`, `TryFrom`),
`crates/hyalo-mdlint/src/schema.rs` (`validate_object_list`,
`VIOLATION_KIND_CONSTRAINT_VIOLATION`),
`crates/hyalo-cli/src/commands/lint/file.rs` (the `autofixable` fix),
`crates/hyalo-cli/src/commands/types.rs` (`constraint_to_json`),
`crates/hyalo-cli/src/output/text_types.rs` (nested-map block),
`crates/hyalo-cli/src/commands/new.rs` (scaffolds as `[]`).

## DEC-288: `mv` looks past the backlinks graph, but only in single-file mode (2026-09-04)

**Decision:** `plan_mv` no longer scans only the files the backlinks graph
pointed at. Two shapes of reference are invisible to that graph and were
therefore silently missed, and both are now found by widening what `mv` looks
at rather than by widening what counts as a graph edge.

**A split frontmatter wikilink is not a backlink, and must not become one.**
`extract_frontmatter_links` deliberately refuses to emit a graph edge for a
`[[…]]` whose brackets straddle a line break (iteration 262, FM-1) — reading a
folded block scalar as a link would make `backlinks` / `summary` / `--orphan`
depend on YAML wrapping. That scope is unchanged here and is pinned by an e2e
test. What changed is that `mv`'s FM-2 *warning* used to inherit the same
blind spot: it only fired for a file the graph had already flagged for some
*other* link, so a file whose only reference to the moved target was the folded
link got neither a rewrite nor a warning — the exact silent-dangling-reference
case FM-2 exists to close.

**Mechanism: option (b), a marker on the build result — chosen on measurement,
not taste.** Option (a), the plan's simpler "sweep every file `plan_mv` has not
already opened and read just its frontmatter block", was implemented first and
measured on the Obsidian Hub vault (6,520 files, no split links present):
**0.25 s → 0.36 s** median of five, both directions, interleaved. That is a 44%
regression on a command whose whole cost is one graph build, and the sweep is
pure waste on the overwhelmingly common vault where no file has a split link at
all — 6,520 extra opens to find nothing.

So the flag rides along with the scan that already happened. `LinkGraphVisitor`
already receives each file's raw frontmatter text (`on_frontmatter_text`,
iter-262), and now records whether any line of it opens a `[[` that does not
close on that line — the exact opening test `split_frontmatter_wikilink` uses,
so a file the marker says no to provably cannot produce a report.
`LinkGraphBuild` carries the resulting paths as `split_frontmatter_candidates`
and `plan_mv` re-reads only those, which on a clean vault is none.

The coupling objection stands but lands softer than expected: the marker is on
`LinkGraphBuild`, the **build result**, not on `LinkGraph`. Nothing is
serialized into a snapshot, no query answers differently, `from_file_links`
(the `summary` path) leaves it empty, and the fact recorded — "this
frontmatter opens a bracket it does not close on the same line" — is a property
of the file, not of `mv`.

**NEW-3 folded into the same widening, one line lower.** An ambiguous bare
`[[b]]` cannot be resolved during the graph build, so it is indexed under the
*written* key `b` — a key `backlinks_ci("one/b.md")` never probes. The result
was that the ambiguity report only fired when one of the same-stemmed candidates
happened to sit at the vault root (whose `old_stem` *is* the bare stem), making
`mv`'s warning depend on which of two identically-named files was moved. `plan_mv`
now also probes the moved file's basename stem when it is nested. Every link that
extra key contributes is one the graph could not resolve — a resolvable stem was
already found under `old_rel` — so it reaches the unchanged ambiguity probe in
`plan_inbound_rewrites` and nothing new is rewritten by default.

**Batch `mv` is deliberately excluded.** `plan_batch_mv` returns bare
`RewritePlan`s and has never had a channel for `frontmatter_links_skipped` at
all, so giving it the sweep means changing its return type and the CLI's batch
output shape — a larger change than the three carry-over fixes this iteration
bundles, and one with no reported failure behind it. `mv --help` now states the
asymmetry instead of leaving it to be discovered.

**Where:** `crates/hyalo-core/src/link_graph.rs`
(`LinkGraphBuild::split_frontmatter_candidates`,
`frontmatter_opens_an_unclosed_wikilink`, the `LinkGraphVisitor` flag),
`crates/hyalo-core/src/link_rewrite.rs` (`plan_mv` steps 2/3b,
`scan_split_frontmatter_links`), `crates/hyalo-cli/src/cli/args.rs` (`mv` help).

## DEC-289: two lint rules narrowed at their boundaries, not suppressed (2026-09-04)

**Decision:** MD034 and MD047 each keep reporting; only the extent of what they
claim is corrected.

**MD034 stops the autolink at a `<`.** Upstream's end-of-URL scan does not treat
`<` as a boundary, so `https://…/Retroma<br>` (three occurrences on the Obsidian
Hub vault) fixed to `<https://…/Retroma<br>>` — the tag pulled inside the
autolink and the markup corrupted. hyalo narrows the fix's range and re-emitted
text instead of dropping the diagnostic: the URL really is bare and really
should be wrapped, just not that far. *Trimming at any `<` rather than only at a
tag-shaped `</?[A-Za-z]…` run:* RFC 3986 excludes `<` from the URI character set
outright, so a `<` inside a span claiming to be a bare URL is always adjacent
markup. *Rejected: suppressing the fix for this shape* (iteration 263's
under-fix bias) — the correct boundary is computable, so under-fixing would
leave a real finding unfixable for no gain. A URL followed by a bare `>` is
over-measured the same way but wraps to `<https://a.example/>>`, which still
renders as the autolink plus a literal `>`, so it is left alone and pinned by a
test.

**MD047 has nothing to check on an empty body.** A frontmatter-only file hands
the lint engine a zero-byte body and MD047 read "no bytes" as "no trailing
newline", reporting a file that plainly ends in one — a pre-existing bug, not
something iteration 267's `new --dry-run` work introduced. The rule is skipped
for a 0-byte body rather than given a fabricated diagnosis, extending the same
reasoning as the existing single-line-body guard one shape further down. A
non-empty body genuinely missing its terminator still fires and still fixes.

**Where:** `crates/hyalo-mdlint/src/rules/obsidian.rs`
(`bare_url_len_before_html`), `crates/hyalo-mdlint/src/engine.rs`
(`narrow_md034_autolink_fix`, the MD047 empty-body guard, `DESCRIPTION_SUFFIX`),
`hyalo-knowledgebase/docs/schema-and-lint.md` (Obsidian-grammar table).

## DEC-290: `--validate` refuses when the schema it names cannot be loaded (2026-09-04)

**Decision:** `set --validate` / `append --validate` — and a bare `set`/`append`
under `[schema] validate_on_write = true` — exit 1 and write nothing when a
`[schema]` section exists but fails `SchemaConfig::try_from`. `--dry-run` under
`--validate` refuses too. Every other command is unchanged: a `set`/`append`
*without* `--validate` still writes with the `-q`-proof
`invalid [schema] in .hyalo.toml: …` warning, and `mv`, `remove`,
`task toggle`, `links auto --apply` and all reads keep working on the empty
fallback schema.

This resolves DEC-287's "belongs to its own decision" note.

**The gate is scoped by the promise, not by the command.** DEC-279 defined its
gate by exit code — a command whose answer is *yes or no* cannot caveat that
answer, so `lint`, `find --strict` and `views run` refuse on a config that does
not parse. The same reasoning applied one level down picks out `--validate`
rather than "every write": the flag's entire content is "reject a value the
schema forbids before writing it". When `try_from` fails the run falls back to
an **empty** schema, which forbids nothing, so `--validate` returned 0 having
checked precisely nothing — the same vacuous-green failure DEC-279 was written
to stop, in the one place a user reaches for when they specifically do not
trust the value they are writing. A plain `set` makes no such claim and is not
lying when it writes.

**Rejected: gating every write on a broken `[schema]`.** That was the plan's
option 1 read literally, and it is materially different from the DEC-279 case
it looks like. A `.hyalo.toml` that does not parse loses `dir` itself — the
mutation would touch a tree the user never configured, which is why *every*
mutation refuses there. A rejected `[schema]` loses only the schema: `dir`,
`[lint] ignore` and the views are all intact, so `hyalo mv` still moves the
right file and `task toggle` still ticks the right box. Refusing those would
make a vault unusable for unrelated work while its schema is half-edited, and
`hyalo set` is one of the tools used to *do* that editing.

**Rejected: the plan's option 2 (keep writing, surface `schema_invalid: true`
in the result JSON).** It fixes detectability for a scripted caller while
leaving the default — a human at a terminal typing `--validate` — exactly as
wrong as before, and it asks every caller to add a check to get the guarantee
the flag already advertised. A result field is the right shape for information
the command *chose* not to act on; here there is a correct action available.

**Blast radius, checked rather than assumed.** Every `SchemaConfig::try_from`
rejection is a *config authoring* error, not a data error: mutually exclusive
`pattern`/`item_pattern`, `values` off an `enum`, `min-length`/`max-length` off
a `string` (or inverted), `minimum`/`maximum` off a `number`, the
`required-keys`/`allowed-keys`/`key-patterns` trio off an `object-list`, an
`allowed-keys` list that omits a name used elsewhere, an empty key name, an
uncompilable `pattern`/`item_pattern`/`key-patterns` regex, and an unknown type
name. None of them can be reached by editing a *note*: the vault always gets
into this state by editing `.hyalo.toml`, and gets out the same way. The
recovery paths are all short and none of them require a flag that does not
exist: fix the section, drop `--validate` for the one write, or `--dir` a vault
whose config is sound.

**`hyalo new` needed nothing.** It is the other command that reads the schema to
produce a write, and it already refuses: with the schema empty, `new --type X`
exits 1 with `type 'X' not found`. The message is indirect but the outcome is
right — no file is scaffolded from a schema that is not the vault's — so it is
left alone rather than given a second refusal path.

**No new CLI surface.** The behaviour rides entirely on the existing
`--validate` flag and the existing `validate_on_write` key; nothing is added to
the CLI.

**Where:** `crates/hyalo-cli/src/config.rs` (`parse_schema_from_toml` now
returns the diagnostic alongside the fallback schema;
`ResolvedDefaults::schema_invalid`), `crates/hyalo-cli/src/run.rs`,
`crates/hyalo-cli/src/dispatch.rs` (`CommandContext::schema_invalid`),
`crates/hyalo-cli/src/commands/mod.rs`
(`reject_write_with_unloadable_schema`), `crates/hyalo-cli/src/commands/set.rs`,
`crates/hyalo-cli/src/commands/append.rs`,
`crates/hyalo-cli/tests/e2e/config_trust.rs`,
`crates/hyalo-cli/tests/e2e/lint.rs`
(`lint_reports_schema_malformed_for_an_invalid_key_pattern_regex` re-pinned from
the vacuous write to the refusal).

## DEC-291: authoring `object-list` items stays an editor concern (2026-09-04)

**Decision:** `hyalo set` / `hyalo append` gain **no** syntax for writing a map
item into an `object-list` property. DEC-287's sketch
(`set --property 'sources[]=ref=…'`) is closed as won't-do, not deferred; no
backlog item is filed. Validation of object-list values on write is unchanged
and already works through the shared validator.

**No demand was found.** The plan made this conditional on evidence, and the
search came up empty: `object-list` appears in zero `.hyalo.toml` files across
this repo's own vault and both dogfooding testbeds (`../obsidian-hub`,
`../kepano-obsidian`), and no object-list property has been hand-edited in a
dogfooded vault since iteration 268 landed. The one real user — the
mapl-memory `sources:` migration that motivated the type — did the migration in
an editor and said so in its own request: *"`hyalo set --property` support for
appending object items is a separate concern; the type only needs lint +
`types show` output."* The feature request that produced `object-list` explicitly
did not ask for this.

**The symmetry argument fails on inspection.** The plan asked whether `find`'s
dot-path reads (`--property sources.ref=…`) could be reused for writes. They
cannot, and the reason is already settled in the code: `--property` on the write
side sets a *literal top-level key*, and `reject_dotted_property_collision`
exists precisely to refuse `set --property a.b=v` when `a` is a mapping, with a
hint saying hyalo does not support dotted paths for nested writes. Reads and
writes are not symmetric here because a read *addresses an existing value* while
a write must also say **which item** — the third one, the one whose `ref`
matches, or a new one — and that selector has no expression in the read syntax.
Reusing the syntax would either contradict an existing documented refusal or
silently pick an item for the user.

**The bespoke syntax is worse than the editor it replaces.** A flat
`sources[]=ref=…,commit=…` packs a second key/value mini-language into the value
half of a `K=V` argument that already infers types from `V`, and inherits its
own quoting problem: `key-patterns` regexes in the motivating example match
values containing `:`, `/` and `-`, and any item value containing a `,` or `=`
needs escaping rules that `set` has never had. That is a real parser and a real
error-message surface, added against the standing no-new-CLI-surface bar
(DEC-287, and the rule that already killed `--iteration` and `--strict-index`),
for a shape one `$EDITOR` invocation writes correctly the first time.

**What the user is left with is the half that catches mistakes.** `hyalo new`
scaffolds the property as `[]`, the editor writes the items, and `hyalo lint`
plus `set/append --validate` enforce `required-keys` / `allowed-keys` /
`key-patterns` afterwards — including the plain-string item that would otherwise
vanish from every `sources.ref=` query. Authoring was never the risky step;
drift was, and drift is covered. If a vault later shows repeated scripted
authoring of object items, this can be revisited with that evidence in hand —
which is exactly what it lacked here.

**Where:** no code. `hyalo-knowledgebase/docs/schema-and-lint.md` states the
outcome where it previously said "not supported" without saying why.

## DEC-292: concurrent writers to one file are not serialised — won't fix (2026-09-05)

**Decision:** hyalo does not serialise two of its own processes mutating the same
file at the same instant, and will not gain a lock to do so. Closed won't-fix by
the repo owner on the dogfood finding
[[dogfood-results/dogfood-v0220-post-batch-261-270]] BUG-1.

**The behaviour.** Every mutation is read → modify → write-temp → rename, guarded
by an `(mtime, size)` fingerprint taken at read time and re-checked before the
rename. Twenty parallel `hyalo set p.md --property kN=vN` processes all read the
same fingerprint before any renames, all pass the check, and the last rename
wins: 2–3 keys survive while 16–19 processes exit 0. A content hash would not
fix it — the window between check and rename stays open — only a lock would.

**Why won't-fix.** The race needs two hyalo processes writing *the same file* in
the same tens of milliseconds. None of the ways hyalo is actually used produce
that: a person on a PC in a repo runs one command at a time; a GitHub workflow
runs one job's steps sequentially; the iteration loop's agents never share a
file. Reaching it takes deliberate parallelism (`xargs -P`, `&` in a loop, two
agents pointed at one vault), and a caller who does that is outside the
contract. A lock would buy correctness for a case nobody has, at the cost of a
new failure mode everybody has: a stale lock after a crash, or a platform
dependency for the kernel-cleaned variant.

**Declined alternative, recorded so it is not re-proposed blind:** an
exclusive-create sidecar (`File::create_new` of `.<file>.hyalo-lock` around the
read-modify-rename) would turn the silent loss into a hard error for the losing
writer in ~20 lines with no global state, but needs a stale-lock rule of its own.
The `fd-lock` crate (`flock` / `LockFileEx`) avoids stale locks at the price of a
dependency. Either is the fix if a real workflow ever needs concurrent writers;
neither is worth carrying for a hypothetical one.

**Where:** no code. `hyalo --help` and the skill file may state "run mutations
sequentially; concurrent writers to one file are not serialised" if the
question comes up again; not added pre-emptively.

## DEC-293: the frontmatter closing fence is strict column-0, and hyalo never emits a block scalar that trips a lenient one (2026-09-05)

**Decision:** A frontmatter block closes on a line that is exactly `---` at
**column 0**, with trailing whitespace (a `\r`, spaces, tabs) allowed and
leading whitespace disqualifying — the same policy the opening delimiter has
always had. An indented `  ---` is content, not a delimiter.

**Amended 2026-09-05 (iter-276, BUG-33/BUG-34).** "The same policy the opening
delimiter has always had" was not true of trailing whitespace: `is_closing_
delimiter` trimmed it and `opening_delimiter` did not, so a file whose line 1
was `--- ` read as having **no frontmatter at all** and `set` prepended a second
block above the one already there. The opener now tolerates trailing ASCII
whitespace, matching the closer and matching YAML (`--- ` is a valid
directives-end marker). Both fences' trailing bytes are also captured and
re-emitted verbatim, so a rewrite touches only the lines the caller addressed —
`--- ` no longer silently becomes `---`. Because `--- ` is now a valid opener,
HYALO005 has no separate shape to name (UX-14 is moot).

Additionally, the frontmatter emitter never writes a **block scalar** whose
content carries a line that trims to `---` or `...`: such a value is written as
a double-quoted scalar (`k: "a\n---\nb"`) instead. The choice is made per
serialized value, so a document with no such string is emitted byte-identically
to before.

**Why the leniency existed.** iter-183 L-4 consolidated five parse paths
(`read_frontmatter_from_reader`, `find_body_offset`, `skip_frontmatter`, the
multi-visitor scanner, the body-scan loops) that had each independently closed
on `line.trim() == "---"`. Unifying them on one helper was right; keeping the
lenient predicate was the path of least resistance and was documented as
deliberate.

**Why it loses.** YAML and Obsidian both close only at column 0, so the
leniency was hyalo disagreeing with every other reader of the same bytes — and
disagreeing *destructively*. Given

```yaml
---
title: Ind
k: |-
  a
  ---
  b
after: 1
---
REALBODY
```

`read --frontmatter` returned `{"k": "a", "title": "Ind"}` — `after` gone — and
the next `set`/`append` spliced its new key over the block scalar's own text,
destroying the body. hyalo **produced this shape itself**: `set --property
"k=$(printf 'a\n---\nb')"` emitted exactly that block scalar, so the next
mutation corrupted a file hyalo had just written. `lint` reported nothing.

**Census (the cost of strictness).** Over five testbeds — the hyalo
knowledgebase (459 files with frontmatter), `obsidian-hub` (6509),
`kepano-obsidian` (98), `mdn/files/en-us` (14375) and `docs/content` (3707),
25148 files in total — the number of files whose frontmatter parses differently
under the lenient and the strict rule is **zero**. The leniency never rescued a
real file; it only mis-parsed the ones it broke. A file that closes only under
the lenient rule is malformed and now surfaces as "unclosed frontmatter" /
`HYALO005`, which is the honest verdict.

**Where:** `frontmatter::is_closing_delimiter` (the single canonical
predicate every path routes through), `hyalo_serializer_options_for` +
`has_document_marker_line` for the emitter guard. See
[[iterations/iteration-271-write-and-rewrite-safety]].

## DEC-294: `<!-- markdownlint-disable … -->` comments are honoured (2026-09-05)

**Decision:** `lint` and `lint --fix` honour markdownlint's own suppression
comments: `markdownlint-disable`, `-enable`, `-disable-line`,
`-disable-next-line`, `-disable-file` and `-enable-file`, each optionally
followed by whitespace- or comma-separated rule **ids** (`MD010`) or **aliases**
(`no-hard-tabs`), matched case-insensitively; with no ids the directive covers
every rule. It applies to the HYALO rules as well as the stock MD ones. A
directive inside a code fence is a sample, not a directive.

`markdownlint-capture` / `-restore` are **not** supported — they exist to save
and restore a configuration stack that hyalo does not model, and no corpus in
the testbeds uses them. MDN's `-nolint` info-string suffix
(```` ```html-nolint ````) is **not** supported either: it is an MDN build-system
convention, not markdownlint syntax, and reading fence info strings as lint
directives would silently change behaviour for every corpus that happens to use
a hyphenated language tag.

**Why.** MDN's whitespace guide wraps a deliberately tab-laden fence in
`<!-- markdownlint-disable no-hard-tabs -->`; hyalo recognised neither form and
`lint --fix` replaced the tabs in a page whose subject is tabs. Every markdown
corpus large enough to be worth linting has some region that is deliberately
"wrong", and the standard, portable way to say so is the comment markdownlint
itself defines. Inventing a hyalo-specific mechanism would have been a second
dialect for the same need.

It is cheap because iteration 271 Part D already computes HTML-comment spans
per line for the code-block exemption; the directive parser rides along on that
pass.

**Where:** `hyalo-mdlint`'s `rules::spans::BodySpans` (parsing and per-line
resolution) and the final `retain` in `HyaloLintEngine::lint_body`. See
[[iterations/iteration-271-write-and-rewrite-safety]].

## DEC-295: `links fix` does not report a case mismatch for a link that resolved through `site_prefix` (2026-09-05) — amends DEC-267

**Decision:** A `link-case-mismatch` plan is **not** produced for a link whose
target is site-absolute and carries the configured `site_prefix`
(`/en-US/docs/Web/CSS/Guides/Anchor_positioning` under
`site_prefix = "en-US/docs/Web/CSS"`). Such a link is correct *for the site*
and is left exactly as written. This is option (b) of the two the iteration
weighed; (a), "keep producing the plans with a corrected rewrite", is not taken.

Separately, and for every remaining strategy: **a rewrite keeps the incoming
form.** A directory link stays a directory link (trailing slash included), an
authored `.md` stays `.md`, and neither `/index` nor `.md` is ever appended to a
form that did not have it. The round-trip guard accepts the directory form of a
directory-index target, which is what lets the emitter keep it.

**Why.** DEC-267 folded case on every platform and called the resulting
`link-case-mismatch` rule cosmetic. On a copy of `mdn/files/en-us/web/css` the
cosmetic rule proposed **5096 rewrites across 1049 files** — a corpus whose URL
convention is deliberately Title-case over lowercase folders, so every one of
those "mismatches" was the site's own spelling. Worse, the written URL came out
as `/en-US/docs/Web/CSS/guides/anchor_positioning/index`: the directory-index
fallback's `/index` leaked into a published URL. A rule that is cosmetic by its
own description does not get to rewrite five thousand links, and a rewrite that
changes the *form* of a link is not a casing fix at all.

Option (a) was rejected because even a correctly-formed case rewrite of a
site-absolute link asserts that the on-disk folder casing is authoritative over
the site's URL convention. For a static-site corpus that is simply false, and
hyalo has no way to know which of the two the author meant. Doing nothing is
the only answer that cannot be wrong. Vaults that *do* want their site-absolute
links case-normalised can rename the files; `links fix` still fixes genuinely
broken ones.

**Where:** `link_fix::resolved_through_site_prefix` (the skip),
`emit_markdown_fix_target` + `raw_target_names_index` / `strip_directory_index`
(form preservation), `markdown_fix_round_trips` (the guard that accepts it). See
[[iterations/iteration-271-write-and-rewrite-safety]].

## DEC-296: a frontmatter `aliases:` value resolves a `[[wikilink]]` (2026-09-05)

**Decision:** `[[Leah]]` resolves to the note whose frontmatter declares
`aliases: [Leah]`. The rules:

- The property is **`aliases`** and nothing else — Obsidian's own spelling.
  Both shapes its property editor writes are accepted: a list, and a bare
  string (`aliases: Leah`). Non-string list items and blank entries are
  ignored. `alias:` (singular) and `title:` are **not** alias sources.
- **A filename or path match always beats an alias.** The alias map is
  consulted only after every path, `.md`-suffix, directory-index and bare-stem
  attempt has failed, so no vault can have an existing link repointed by
  someone else's frontmatter.
- **An alias claimed by two notes is ambiguous**, reported exactly like a
  colliding bare stem, never resolved to whichever note was scanned first.
- Matching **folds case**, like every other link lookup (DEC-267).
- `[[alias#Heading]]` and `[[alias|label]]` work: the fragment and the label
  are split off before resolution, as for any other target.
- The reported `kind` stays `wikilink` — an alias changes *what the target
  names*, not the syntax it was written in. The resolution is reported as
  `via: "alias"` on the link entry (absent for every other link, so an
  alias-free vault's output is unchanged byte for byte).
- An alias-resolved link is a **real graph edge**: `backlinks`, `--orphan`,
  `--dead-end`, `summary.links` and HYALO006 all agree with
  `find --fields links`.
- `links fix` never proposes a rewrite for a target that resolves through an
  alias, and never fuzzy-matches one.
- `mv` does not touch aliases and does not rewrite alias-written links: the
  alias travels with the note, so the link keeps resolving at the new path.
- **`[links] aliases = false`** turns the whole rule off and restores
  filename-only resolution. Default **on**, like DEC-267 case folding.
  `hyalo config --jq '.results.links.aliases'` reports the effective value.

**Index:** the alias map is built **at load, from the frontmatter the index
already carries** — no snapshot format change, so an index written by an older
hyalo resolves aliases identically. The disk path builds it with a
frontmatter-only scan (the visitor stops before the body), and the link-graph
build reads aliases in the pass that already enumerates every file.

**Why.** On the Obsidian Hub vault 7 of the 47 genuinely-broken targets (9
occurrences) are declared aliases of notes that exist, and the vault declares
5489 distinct aliases. Worse than the false "broken" verdict was what
`links fix --apply-fuzzy` did with them: `Leah → Lewuathe.md` at 0.87,
`Cat → CatMuse.md`, `jamesb → jamesgreenblue.md` — three confident rewrites of
links that were already correct. A resolver that does not know about aliases is
not merely incomplete on an Obsidian vault, it is dangerous on one.

**Where:** `case_index::CaseInsensitiveIndex::{insert_aliases, lookup_alias,
lookup_alias_all}`, `discovery::{resolve_target, resolves_via_alias,
populate_aliases_from_dir, read_aliases, set_link_aliases}`,
`discovery::classify_short_form_wikilink`, `link_graph::insert_file_links`,
`filter::extract_aliases`. See
[[iterations/iteration-272-resolution-completeness]].

## DEC-297: `![alt](img.png)` is inventoried as an embed (2026-09-05)

**Decision:** The markdown *image* form is extracted like every other markdown
link and flagged `embed`, so it is reported as `attachment` when it resolves to
a vault file and stays visible when it resolves to nothing. It is still never a
graph edge, never fuzzy-matched and never rewritten by a plain `links fix`.

**Why.** `![[img.png]]` and `[alt](img.png)` were both inventoried while
`![alt](img.png)` — the form every static-site corpus writes — was dropped at
extraction. MDN's whole-vault histogram therefore reported `attachment: 2`
against thousands of images, and a missing image surfaced nowhere: not in
`find --fields links`, not in `--broken-links`, not in `summary`.

**Where:** `links::extract_links_and_anchors`. See
[[iterations/iteration-272-resolution-completeness]].

## DEC-298: the `suggested_fragment` prefix test folds `-`, `_` and space (2026-09-05) — amends DEC-268

**Decision:** When deciding whether a dead fragment is the unique prefix of one
heading, `-`, `_` and a space are one character class. **Only the suggestion is
affected.** DEC-268's rule that a prefix match never silently *resolves* an
anchor is untouched: the suggestion is still printed, never applied, and still
requires a unique match.

**Why.** MDN slugs its headings with underscores (`#Browser_compatibility`)
while the heading itself is written with spaces, so a strict comparison found
no prefix for **1242 of the 1254** broken anchors on an MDN CSS copy — every
one of them a heading the reader could see two lines away. DEC-268 forbids
silent matching, not helpful suggesting.

**Where:** `anchor::{unique_heading_by_prefix, prefix_matches_fragment}`. See
[[iterations/iteration-272-resolution-completeness]].

## DEC-299: block-reference and slug anchors stay unchecked — backlog (2026-09-05)

**Decision:** `[[Target#^block-id]]` is **not** reported as a broken anchor,
and neither is a slug-shaped fragment that matches no heading beyond what
DEC-075 already accepts. Backlogged, not rejected.

**Why.** Obsidian does break `#^nope`, so hyalo is genuinely incomplete here —
but checking it needs a block-id scan (`^id` markers at the end of a block),
which is a new indexed field, a snapshot format addition and a new class of
false positive on every corpus that writes `^` for other reasons. That is its
own iteration, not a line in this one. Reporting them broken *without* the scan
would be strictly worse than saying nothing: every block reference in every
Obsidian vault would be a false positive.

**Where:** `anchor::is_block_ref` (the current skip, unchanged). See
[[iterations/iteration-272-resolution-completeness]] and the carry-over item
[[backlog/link-resolution-block-reference-and-slug-anchors]]. DEC-410
(iteration 337) closes that item: block references stay unchecked.

## DEC-300: no `[links] redirect_property` — backlog (2026-09-05)

**Decision:** A config key that reads a `redirect_from:` list as extra
resolution targets is **not** added in this iteration.

**Why.** It looked like a few lines on top of DEC-296's alias map, and it is
not: the alias map is keyed by *bare note name* and is consulted only for
targets with no path separator, because that is the only shape an Obsidian
alias can take. GitHub Docs' `redirect_from:` values are **site-absolute URL
paths** (`/actions/reference/workflow-syntax`), which resolve through
`strip_site_prefix` and the path lookup, never through the name map. Supporting
them means a second, path-keyed alias map with its own precedence against the
directory-index rule — a different feature wearing the same word. The 1569
"broken" GitHub Docs files stay reported; a vault that wants them resolved can
set `site_prefix` or fix the links.

**Where:** carried over as [[backlog/done/link-resolution-redirect-property]].

**Where:** nothing implemented; recorded so the option is not re-litigated. See
[[iterations/iteration-272-resolution-completeness]].

## DEC-301: a path the caller names is a promise, not a filter (2026-09-05) — amends DEC-278, DEC-280, DEC-284

**Amended by DEC-371 (iteration 318):** the promise holds under `--index` too. A named path is resolved on disk exactly as a disk scan resolves it before the snapshot answers, so a file deleted since `create-index` is "file not found" (exit 1) — not a stale entry (exit 0) or a snippet failure (exit 2). `--files-from` keeps its lenient contract and counts it under `files_missing`.

**Decision:** For `find`, a path supplied as `--file` or positionally is
answered *about that path*, never quietly dropped:

- **Unparsable frontmatter is an error** (exit 1, the YAML diagnostic in
  `cause`, a `lint --rule HYALO005` hint), matching what `set`/`remove`/`append`
  have done since iteration 204's L-2. `--files-from` keeps DEC-284's batch
  semantics: the same file is counted as a skip and the run exits 0.
- **`--index` reads it from disk when the snapshot has never seen it.** One
  `is_file` plus one parse per named path, upserted into the in-memory snapshot
  (never written back), announced with a `note:`. A path in neither the
  snapshot nor the vault keeps `find`'s existing L-7 refusal (`file not found`,
  exit 1) rather than being downgraded to a `files_missing` counter — the
  refusal is strictly stronger and matches the non-`--index` path.
- **The broken-anchor verdict does not depend on how the file was selected.**
  `--file` / `--glob` narrow the scan, so the *target* of an anchored link was
  usually absent from the index and `broken_anchor` silently defaulted to
  `false`. The verdict now falls back to one memoized read of the target file's
  headings, so `--file`, `--glob`, positional and the vault sweep return
  identical link JSON, `suggested_fragment` included.
- **`lint --rule X` reports rule X.** A frontmatter parse error is HYALO005's
  finding; under a filter that does not name HYALO005 the file becomes a counted
  skip (DEC-278's one-line summary) instead of inflating `--count` for an
  unrelated rule.

**Why.** All four were the same failure: exit 0 with a clean-looking answer to a
question about a file the caller had named by hand. A script cannot tell that
from "the file matched no filter", which is exactly the ambiguity DEC-278's
skip-summary was allowed to create for *batch* scans and was never meant to
create for a named one. Batch and named are different contracts; the code had
lost the distinction because `--files-from` is flattened into the same `file`
list before dispatch (now tracked by `CommandContext::file_list_from_files_from`).

**Where:** `commands::NamedFilePolicy` + `build_scanned_index_named`,
`find::run::refresh_named_files_into_snapshot`, `find::anchor_verdict` +
`hyalo_core::index::scan_file_sections`, `lint::file`'s parse-error branch.
See [[iterations/iteration-273-index-and-named-file-honesty]].

## DEC-302: the stale-index probe falls through to per-file mtimes (2026-09-05) — amends DEC-280

**Decision:** When the DEC-280 directory-mtime probe finds nothing, a second
pass compares each indexed file's recorded mtime against disk and stops at the
first drift, naming that file in the `index older than vault` warning. It runs
only when the cheap probe was clean and the run did not already refresh every
file it named.

**Why.** DEC-280's probe watches directory mtimes, which move when an entry is
created, renamed or removed — and *not* when an existing file is overwritten in
place. On APFS, `printf … > n2.md` over an indexed note left the whole vault
looking untouched, so `find --index` served the pre-edit snapshot with no
warning and exit 0. Since the index already stores every file's mtime, the
detection is a comparison, not a scan.

**Cost.** One `stat` per indexed file in the worst case (a clean vault, where
the pass runs to completion). Measured on MDN's 14,375 files: `find --index
--limit 1` went from 0.12 s to 0.15 s — about 0.03 s, inside the 0.1 s budget,
and paid only by runs the cheap probe already declared clean. A dirty vault
short-circuits at the first drifted file.

**Residual blind spot.** Up to **about two seconds**: mtimes are compared in
whole seconds (losing up to one) *and* a one-second tolerance is applied on top
(`STALENESS_TOLERANCE_SECS`), unchanged from DEC-280.

**Amended 2026-09-05 (iter-276, BUG-30).** The line above originally read "an
edit landing in the same whole second as the snapshot", which understates the
window by half — the truncation and the tolerance stack. `--index --help` and
`STALENESS_TOLERANCE_SECS`'s own doc comment now say ~2 s too.

**Where:** `hyalo_core::index::first_file_modified_since_snapshot`, called from
`run.rs`'s snapshot-load path. See
[[iterations/iteration-273-index-and-named-file-honesty]].

## DEC-303: the snapshot records what `[scan] exclude` dropped (2026-09-05) — amends DEC-277

**Decision:** `SnapshotHeader` carries `scan_excluded` (the count of files
`[scan] exclude` dropped while the index was built) and `scan_exclude` (the
patterns that dropped them). On load, the stored count seeds
`summary`'s `excluded` figure **only** when the configured patterns still match
the recorded ones. Both fields default and are skipped when empty, so older
snapshots load unchanged and an unexcluded vault's bytes are identical.

**Why.** DEC-277 applies exclusions at snapshot *load* as well as on the disk
walk, which correctly handles a snapshot built before the exclusion existed. It
cannot handle the ordinary case: `create-index` run *with* the exclusion in
force never puts those files in the snapshot, so nothing remains at load to
count and `summary --index` reported `excluded: 0` where the disk scan reported
52. The build-time figure is the only witness, and it is one integer.

**Where:** `hyalo_core::index::SnapshotHeader`, `write_snapshot`,
`SnapshotIndex::load`, `discovery::scan_exclude_patterns`. See
[[iterations/iteration-273-index-and-named-file-honesty]].

## DEC-304: `mv` resolves the destination exactly like the source (2026-09-05)

**Decision:** Every `mv` destination — positional `DEST`, `--to <file>`,
`--to <dir>/`, and batch — goes through the same CWD-relative → vault-relative
normalisation `resolve_file` applies to the source, in one place in the dispatch
arm. A trailing slash survives the strip, because single-file mode reads it as
"this is a directory".

**Why.** With `dir = "kb"` in `.hyalo.toml`, `hyalo mv kb/a.md kb/sub/a.md` run
from the project root resolved the source to `a.md` and the destination to the
literal `kb/sub/a.md` — itself vault-relative — and created `kb/kb/sub/a.md`.
All four forms had it, because all four bypassed the normalisation the source
goes through. Normalising once, at the single point where the destination is
decided, is what stops the four drifting apart again.

**Also:** `--to dir/` naming a directory that does not exist used to be answered
with `did you mean dir/.md?`, a path nothing can name. It now reports the
missing directory and offers the explicit file destination.

**Where:** `commands::mv::strip_vault_prefix_from_destination`,
`validate_target_single`. Closes
[[backlog/done/mv-destination-path-resolved-vault-relative]]. See
[[iterations/iteration-273-index-and-named-file-honesty]].

## DEC-305: `--on-conflict` is a validated choice honoured in both `mv` modes (2026-09-05)

**Decision:** `mv --on-conflict` is a clap value enum (`error` | `skip`);
anything else is a usage error listing the real values. Single-file mode honours
`skip`: the source stays where it is, the destination is untouched, the path is
reported under `skipped`, and the run exits 0. The batch collision error
distinguishes "two sources map to one destination" from "a file already exists
at the destination" (and says so when a batch hits both).

**Why.** As a `String`, `--on-conflict overwrite` parsed cleanly and then behaved
as `error` — the worst possible answer from a flag whose only job is to say what
happens to your files. And `skip` was accepted in single-file mode and ignored,
so the run failed with `target file already exists`: the exact outcome the flag
exists to avoid. The two collision kinds have different fixes (rename a source
vs deal with the file already there), so one sentence could not serve both.

**Where:** `cli::args::ConflictPolicy`, `commands::mv::validate_target_single`,
`build_rename_map`. See
[[iterations/iteration-273-index-and-named-file-honesty]].

## DEC-306: batch `mv` sweeps for split frontmatter links, once per batch (2026-09-05) — amends DEC-296's scope note

**Decision:** Batch `mv` runs the same split-frontmatter-link sweep single-file
`mv` has run since iteration 269 (SCAN-1), reusing the candidate list the one
link-graph build already produces. Each candidate's frontmatter block is read
**once** and tested against every rename, so the sweep costs the same for one
move as for two hundred. Each move reports its own findings under
`moves[].frontmatter_links_skipped`.

**Why.** A frontmatter `[[…]]` that straddles a line break is not a graph edge,
so the file holding it is not a backlink source and the batch never opened it —
`mv --glob` could leave a dangling reference behind with nothing on stderr,
while `mv <file>` on the same target reported it. A guarantee that depends on
which spelling of the command you used is not a guarantee.

**Where:** `link_rewrite::scan_split_frontmatter_links_batch`,
`plan_batch_mv` → `BatchMvPlanResult`. Closes
[[backlog/done/mv-batch-frontmatter-link-scan-gap]]. See
[[iterations/iteration-273-index-and-named-file-honesty]].

## DEC-307: the exit-code taxonomy is 0 / 1 / 2, and every hyalo-own user error is 1 (2026-09-05) — amends DEC-276

**Decision:** hyalo has exactly three exit codes, and each means one thing:

- **0** — the command answered. A dry run has answered; so has a query that
  matched nothing. Drift, findings and "there is work to do" are reported in
  the payload, never in the exit code, unless a `--strict`-style gate flag was
  passed explicitly.
- **1** — a *hyalo-own user error*: the invocation was understood but wrong.
  A bad `--sort` key, an unparseable `--glob`, an unreadable `--files-from`
  list, an unknown `init --profile`, a `create-index --output` into a directory
  that does not exist, `find a b` (hyalo's own did-you-mean-quotes error),
  `deinit --dir <nonexistent>`, a broken `.hyalo.toml` under a gate command.
  Every one of these renders through the standard error envelope, so
  `--format json` stays parseable.
- **2** — clap usage errors (an unknown flag, a missing required argument) and
  internal errors (a panic-equivalent I/O or serialization failure).

**Why.** The line that matters to a caller is 1 vs 2: "I typed it wrong" versus
"hyalo broke". Several user errors reached the top of the process as plain
`anyhow` values and were therefore reported as internal — bare text on stderr
and exit 2 *even under `--format json`* — so a script could neither parse the
message nor tell a typo from a crash. Two commands went the other way and
signalled a *finding* through the exit code: `okf index`'s dry run exited 1 on
drift, which made the safe habit of previewing first look like a failure to
every wrapper that checks `$?`.

**Where:** `hyalo_core::user_error` / `user_error_with` build the
`UserFacingError` marker; it survives `?` and added `.context(...)`, and the
handlers in `run::run` and `output_pipeline` re-render it through
`format_error` at the effective `--format` and exit 1. `okf index --dry-run`
now exits 0 and reports drift as `results.changed` (amending the
iteration-176 choice). See
[[iterations/iteration-274-hints-help-and-contract-polish]].

## DEC-308: a bare `[[alias]]` is broken, and the alias map's job is to fix it (2026-09-05) — amends DEC-296

**Decision:** `[links] aliases` defaults to **false**. A hand-typed `[[Leah]]`
naming a note's frontmatter `aliases:` is reported **broken** — the way Obsidian
renders it — and counts in `summary.links.broken`, `find --broken-links` and
HYALO006. The alias map is still built in both modes, and does two other jobs:

- `links fix` plans the rewrite Obsidian's own link suggester writes —
  `[[Leah]]` → `[[Leah Ferguson|Leah]]` — in its own `alias_fixes` /
  `alias_fix_plans` bucket, strategy `Alias`, confidence 1.0, applied by plain
  `--apply` and **never** routed through the fuzzy matcher. An existing label
  survives (`[[Leah|boss]]` → `[[Leah Ferguson|boss]]`); an embed or a markdown
  destination rewrites the target only. The emitted target is the note's
  vault-relative path, exactly as every other wikilink fix emits it.
- `find` labels such a link `via: "alias"` whether or not it resolved, so text
  mode prints `(unresolved) (via alias)` — the marker `find --help` has
  promised since iteration 272 and never delivered (BUG-32).

`[links] aliases = true` restores iteration 272's behaviour verbatim, for vaults
running the Alias Linker community plugin.

**Why.** DEC-296's premise was wrong. Obsidian does **not** resolve a bare
`[[alias]]`, by design: aliases feed the link *suggester*, which inserts
`[[Artificial Intelligence|AI]]`, and a hand-typed `[[AI]]` is an unresolved
link whose click creates a new note. Verified against the Obsidian help page on
aliases and the forum thread *"Wikilink resolution does not honor frontmatter
aliases (1.12.7)"*, where a moderator states "This is not a bug … it's an
intentional design decision"; the community plugin **Alias Linker** exists
precisely to patch it in. On the Obsidian Hub, 51 links carried `via: "alias"`
and were excluded from every broken-link report although Obsidian shows them
dead — and `links fix` could not propose the one rewrite that is right for
them. Reporting a link as fine because *hyalo* can resolve it, when the editor
the vault is written for cannot, is the opposite of what a linter is for.

**Where:** `discovery::link_aliases_enabled` (default `false`),
`discovery::resolve_target`'s alias fallback, `stem_classification`,
`link_fix::alias_fix_target` + `FixStrategy::Alias`,
`commands::find`'s `via` label, `config::LinksConfig::aliases`. See
[[iterations/iteration-275-alias-semantics-and-mv-guards]].

### DEC-296 addendum

DEC-296 is **superseded in part by DEC-308**. Its mechanics stand — unique
alias, filename beats alias, shared alias ambiguous, case-folded matching, the
scalar form, `[[alias#h]]` / `[[alias|label]]`, frontmatter links with their
`property`, index parity, `mv` leaving alias links alone — and are exactly what
`[links] aliases = true` still does. Only its premise ("Obsidian resolves a bare
alias") was wrong, and with it the default. DEC-308 adds one rule DEC-296 got
wrong in *both* modes: an **ambiguous filename match is still a filename
match**, so an alias never breaks the tie (`[[avatar]]` with `Plugins/avatar.md`
aliased `Avatar` and `Themes/Avatar.md` present is `path: null` in `find`,
`backlinks`, `summary` and `mv` alike — previously `find` claimed the plugin
while `mv` called it ambiguous, so a rename silently repointed the links).

## DEC-309: `-`, `_` and a space are one word separator when *resolving* an anchor (2026-09-05) — amends DEC-268 and DEC-298

**Decision:** Anchor resolution folds the three interchangeable word separators,
not just the anchor *suggestion* DEC-298 folded them for. `#Browser_compatibility`
resolves to `## Browser compatibility` outright. The fold is applied to the
GitHub slug of both sides, so punctuation is still dropped the way DEC-075
drops it, and the duplicate-slug suffixes (`-1`, `-2`) still disambiguate.
`anchor::unique_heading_by_prefix` also stops excluding an *equal-length*
match (`<`, not `<=`), so the most useful suggestion there is — the whole
heading — is finally offered.

**Why.** MDN slugs its headings with underscores while writing the heading text
with spaces, so the two conventions disagree on exactly one byte. hyalo reported
**10 929** dead anchors on an MDN checkout with only 251 suggestions; every one
of the unsuggested ones named a heading the reader could see two lines away.
DEC-268 forbids *guessing* a heading, and this is not a guess: no two headings
in the wild differ only in which separator joins their words, and a renderer
that emits one form is read by an author writing the other. DEC-298's own
motivating example (`#Browser_compatibility`) was exactly this shape and still
did not resolve.

**Where:** `anchor::fold_separators`, `anchor::fragment_matches_headings`,
`anchor::unique_heading_by_prefix`. See
[[iterations/iteration-275-alias-semantics-and-mv-guards]].

## DEC-310: a wikilink target is trimmed before resolution, and `.` segments are dropped (2026-09-05)

**Decision:** `resolve_target` trims its input and drops `.` path segments, so
`[[ a ]]`, `[[a ]]`, `[[a #Heading]]` and `[[./a]]` all resolve to `a.md` and
report `path: "a.md"`. The link's `target` still carries the text the author
wrote — the trim is a resolution rule, not a rewrite — and `mv` rewrites the
trimmed form.

**Why.** Obsidian trims, so `[[ Leah Ferguson ]]` opens the note and hyalo
called it broken; HYALO006 fired on a link that works. `[[./a]]` was the mirror
image: it resolved, but reported `path: "./a.md"`, a spelling no other command
answers with, so `backlinks`, `find --broken-links` and any `--jq` grouping by
path saw two different files.

**Where:** `discovery::resolve_target`, `discovery::stem_classification`,
`discovery::resolves_via_alias`. See
[[iterations/iteration-275-alias-semantics-and-mv-guards]].

**Known exception (DEC-368, iteration 317; settled by DEC-411).** A wikilink's trailing `.md`
is stripped at parse time, so `[[sub/note.md]]` reports
`target: "sub/note"`. DEC-411 (iteration 337) makes that the rule instead of
an open item: `target` drops an authored `.md`, and `links fix` writes the
suffix-less form. The audit of the reporting sites is in
[[backlog/wikilink-target-does-not-preserve-the-authored-md-suffix]].

## DEC-311: `[[note#Heading One#Sub Two]]` is a heading *path*, resolved by walking the outline (2026-09-05) — sits beside DEC-299

**Decision:** A fragment containing an inner `#` is read as Obsidian's heading
path: each segment must match a heading nested inside the one before it, within
that heading's own subtree. `[[t#Heading One#Sub Two]]` resolves when `Sub Two`
sits under `Heading One`; `[[t#Heading One#Elsewhere]]` is a broken anchor even
though both headings exist, because `Elsewhere` is under `Other`. Separator
folding (DEC-309) applies per segment. A heading that genuinely contains a `#`
still matches through the ordinary literal checks, which run afterwards.

**Why.** Implemented rather than deferred because it is a resolver-only change:
`OutlineSection` already carries `level` and document order, which is everything
a nesting check needs. The alternative was to keep reporting a correct Obsidian
link as a dead anchor, and the fragment text (`Heading One#Sub Two`) made the
report unreadable as well as wrong.

**Where:** `anchor::heading_path_matches`, `anchor::segment_matches_heading`.
See [[iterations/iteration-275-alias-semantics-and-mv-guards]].

## DEC-312: `required` means present and non-empty, never a type (2026-09-05) — amends DEC-094

**Decision:** A property listed in a type's `required = [...]` with no
`[schema.types.<t>.properties.<k>]` block of its own carries **no type
constraint**. `title: 2024` and `title: 2026-09-05` pass `lint`, `lint
--strict` and `set --validate` under `required = ["title"]`. `type = "string"`
is the explicit opt-in. The undeclared-property warning still skips required
properties by name, so dropping the synthetic constraint does not make them
look undeclared.

**Why.** `merged_schema_for_type` auto-added `PropertyConstraint::String` for
every required property without one, so `required` silently meant "required
*and* a string" — a constraint the vault owner never wrote and could not see in
`types show`. A vault whose `title` is a year got `property "title" expected
string, got 2024` from a schema that says nothing about types (BUG-42, dogfood
v0.22.0). "Must be there" and "must be a string" are two decisions; a config
that states one must not imply the other. The `type` discriminator keeps its
own DEC-281 shape checks, which never depended on this.

**Where:** `hyalo_core::schema::SchemaConfig::merged_schema_for_type`. See
[[iterations/iteration-276-autofix-config-and-index-honesty]].

## DEC-313: `--jq` computes no hints (2026-09-05)

**Decision:** Hint generation is skipped entirely when `--jq` is given, so
`.hints` under a filter is always `[]`. Documented in `--jq`'s help and in the
shipped skill; the recipe that read `.hints[]` through `--jq` is replaced with
one that reads plain `--format json`.

**Why.** `--jq` is the machine path and hints are a second pass over the
results, computed for a human to read. Paying for them so a filter can discard
them costs every scripted call. The bug was that the skill *shipped* a
`--jq '[.hints[] | …]'` recipe that could only ever return `[]` (UX-4, dogfood
v0.22.0) — a documentation defect, not a missing feature. Keeping hints under
`--jq` was the alternative; it was rejected because it makes every filtered
call pay for output no filter in the shipped set reads.

**Where:** `run::hint_ctx` (`hints_flag && jq_filter.is_none()`),
`cli::args::Cli::jq`. See
[[iterations/iteration-276-autofix-config-and-index-honesty]].

## DEC-314: `set` has no form that writes a YAML null (2026-09-05)

**Decision:** Won't do. `--property K=null` and `--property K=~` write the
four-character and one-character *strings*; `--property K=` writes the empty
string. To make a key absent, use `hyalo remove --property K`. `set --help`
now carries the whole coercion table (integer → float → boolean → wikilink →
bracket list → string, with the YAML-1.1 boolean-lookalike keys quoted on
output) so none of this has to be discovered by experiment.

**Why.** DEC-274 already separates absent, null and empty-list for *filters*,
so the read side can ask the question. On the write side a YAML null is a value
that reads as "explicitly nothing", which no hyalo workflow has needed — and
every spelling that could mean it (`K=null`, `K=~`, `K=`) is also a legitimate
literal string somebody's vault uses. A new flag to disambiguate is exactly the
CLI-surface growth this project refuses. The gap was reported as G5/BUG-41
(dogfood v0.22.0); the answer is documentation, not syntax.

**Where:** `hyalo_core::frontmatter::types::infer_value`, `set --help`. See
[[iterations/iteration-276-autofix-config-and-index-honesty]].

## DEC-315: `[links] case_insensitive = "false"` means exact bytes, and reports the link's own spelling (2026-09-05) — corrects the iteration-274 outcome

**Decision:** With `false`, hyalo's case-folding index is off and the reported
`path` is **the spelling the link used**, not the canonical on-disk one. On a
case-insensitive volume the OS still opens the file, so `[[categories/books]]`
resolves and reports `categories/books.md` for an on-disk `Categories/Books.md`.
`hyalo config` prints a note saying so whenever `false` is set on a
case-insensitive filesystem. The iteration-274 outcome's claim that the path
was "already canonical" is withdrawn.

**Why.** Canonicalising would mean a directory read per resolved link purely to
correct the spelling of a path that already opened — on MDN that is tens of
thousands of extra `readdir`s to produce a cosmetic difference, and it would
make `false` behave like `auto` in the one respect the user turned `auto` off
for. `false` is an assertion about the vault ("my links match the files
exactly"); when it is not true, the honest answer is to say the mode is weaker
than it sounds, not to quietly repair the difference.

**Where:** `commands::config` (the note), `case_index::links_case_insensitive`.
See [[iterations/iteration-276-autofix-config-and-index-honesty]].

## DEC-316: MD010's `code_blocks` option is not exposed; the disable comment is the answer (2026-09-05)

**Decision:** Won't do. `lint-rules set` takes `--enabled` and `--severity` and
no per-rule option map, and adding one to carry a single upstream option is not
worth the config surface. A page whose samples legitimately contain hard tabs
silences the rule the standard way — `<!-- markdownlint-disable no-hard-tabs -->`
… `<!-- markdownlint-enable no-hard-tabs -->`, or `-disable-file` — which
iteration 271 (DEC-294) shipped precisely for this, and which iteration 276
made both scope-correct and typo-loud.

**Why.** The motivating case is GitHub Docs, where `lint --fix` proposed 215
tab replacements inside Go samples that gofmt mandates (UX-7, dogfood v0.22.0).
That is one repository-wide policy expressed once per file, not a per-run flag —
and MD010 deliberately checks code blocks because a hard tab in a sample is a
real portability problem for everyone who copies it. Exposing `code_blocks =
false` vault-wide would switch the rule off in the one place it earns its keep.

**Where:** `CODE_BLOCK_AWARE_RULE_IDS` in `hyalo_mdlint::engine`,
`rules::spans`. See
[[iterations/iteration-276-autofix-config-and-index-honesty]].

## DEC-317: a bulk write phase trades the per-file durability fsync for one per directory (2026-09-05)

**Decision:** Every hyalo write is still atomic: a temp file in the destination
directory, then a `rename` into place. What a *bulk* phase — more than
`DURABLE_BATCH_MAX` (8) files in one `lint --fix`, `mv`, `links fix --apply`,
`set`/`append`/`remove --glob`, `properties rename` or `tags rename` — no
longer pays is the per-file `sync_all` before that rename. Instead each touched
directory is fsynced once when the phase's `WritePhase` guard drops. A
single-file mutation, and any phase at or below the threshold, keeps the full
guarantee unchanged.

**Why.** On macOS `File::sync_all` is `fcntl(F_FULLFSYNC)`, a whole-device
barrier that costs ~5.5 ms regardless of how many bytes were written, and it
does not amortize across threads — measured on APFS: 5.25 ms/file serial,
4.08 ms/file on four threads, 4.78 ms on sixteen. That barrier was the entire
cost of the 49 s the Obsidian Hub's `lint --fix` took (iteration 271 added it;
BUG-14 of the post-batch dogfood reported the consequence). Parallelising the
phase, which iteration 277 also did, could never have reached the ≤ 10 s target
on its own. Measured after: 48.11 s → 2.35 s on the same corpus.

The guarantee actually given up is durability against power loss or kernel
panic *during* a bulk rewrite, and only for files already renamed. Atomicity —
no reader and no crashed process ever sees a truncated note — is untouched,
because `rename` is atomic without any fsync. The trade is deliberate: a bulk
rewrite is a reproducible operation over version-tracked markdown, recovered by
running the command again, whereas an interactive `set one.md` is the moment a
user might plausibly pull the plug next, and that one still pays the barrier.

**Re-measured in iteration 329 ([[decision-log|DEC-404]]).** From 0.24.0 only `mv` and `links fix` kept this behaviour; `lint --fix` and the `PreparedChangeSet` commands used `Durability::PerDirectory`, which still flushes every file, and the Hub's `lint --fix` took 39 s again. With the fix it takes 4.8 s at a load average of 10 to 14. The 2.35 s above was measured on an idle machine and has not been reproduced.

On Windows a directory handle cannot be fsynced at all, so `sync_parent_dir` is
already a no-op there and a bulk phase rests on the filesystem's own ordering;
atomicity is identical on both platforms.

The phase is installed ambiently (a process-global guard) rather than threaded
as a parameter, matching `discovery::set_scan_exclude`,
`warn::set_verbose_skips` and `discovery::set_link_aliases`: the write sites sit
five commands deep, several of them inside rayon workers, and a parameter would
have touched every signature between them for no behavioural difference.

**Where:** `fs_util::{WritePhase, write_no_dir_sync}`, `link_rewrite::
execute_plans{,_partial}`, `commands::lint::engine`, `commands::{set, remove,
append, properties, tags}`. See
[[iterations/iteration-277-link-graph-parity-and-write-performance]].

## DEC-318: attachment and external references are not note-graph edges, and one predicate says so (2026-09-05) — amends DEC-297

**Decision:** `summary.orphans` / `summary.dead_ends` and `find --orphan` /
`find --dead-end` answer the same question through the same function,
`types::is_note_graph_edge`. A target is an edge unless it is an external URI,
the empty self-anchor marker, or carries an explicit non-`.md` extension. The
extension rule applies whether or not the attachment exists: resolution never
crosses an explicit extension (DEC-266), so `![[missing.png]]` names an
attachment either way. It remains a **broken link** — `find --broken-links`,
`summary.links.broken` and HYALO006 all still report it (DEC-297 stands); it is
simply not a link to another note.

**Why.** The link graph excluded attachments by asking its own case index
whether the target resolved to one — and the graph's index holds notes only, so
the exclusion fired for `find` (whose index includes attachments) and never for
`summary`. A note whose single outbound link was `![[real.png]]` was therefore a
dead end to one command and a linked note to the other (BUG-16; 25 such files on
MDN). Rebuilding the graph's index with the vault's attachments would have cost
a second disk walk on every scanning command; a predicate that needs neither
index nor filesystem cannot drift between call sites at all.

`find --help` already promised that external and attachment links "are not graph
edges", so making `summary` agree with the documented contract was the default
choice the iteration plan named.

**Where:** `types::is_note_graph_edge`, `link_graph::insert_file_links`,
`commands::find` (`has_real_outbound`). See
[[iterations/iteration-277-link-graph-parity-and-write-performance]].

## DEC-319: a contested fuzzy match is damped below the floor, not declined (2026-09-05)

**Decision:** When a fuzzy winner beats its runner-up by less than
`CONTESTED_DELTA` (0.05) but more than `TIE_DELTA` (0.01), its reported
confidence is scaled by `margin / CONTESTED_DELTA` instead of being reported at
face value. A contested guess therefore lands below the 0.8 apply floor and is
listed in `fuzzy_fixes` for review rather than written by `--apply-fuzzy`. A
runner-up inside `TIE_DELTA` still declines outright, and an uncontested winner
keeps its score untouched.

**Why.** The composite score says how good the winner looks; it says nothing
about how many other notes look almost as good. On the Obsidian Hub `[[Cat]]`
scored 0.87 against `CatMuse.md` with five other `cat*` notes present,
`[[jamesb]]` scored 0.885 against `jamesgreenblue.md` with eight `james*` notes,
and on a directory-index corpus `…/tabindex` scored 0.9125 against
`global_attributes/index.md` — all above the floor, all wrong, all written by
`--apply-fuzzy` (BUG-18). Declining them outright would have hidden proposals a
human might still want; damping keeps them visible while taking them out of the
automatic path. `[[Obsidian Publish.]]` → `Obsidian Publish.md` at 1.0, whose
runner-up is nowhere near, is unaffected.

**What it does not fix.** Measured on the Obsidian Hub afterwards, only `[[jamesb]]` fell
(0.885 → 0.337 at a 0.05 margin, 0.169 at 0.10). `[[Cat]]` (0.867), `[[paulbricman]]`
(0.855) and `[[obsidian-floating-toc-plugin]]` (0.857) did **not**: their runner-ups are more
than 0.10 away, so these are not near-ties at all — they are *single* similar-stem candidates
the composite scorer rates too highly on its own. Widening the margin far enough to catch
them would damp genuinely unique matches, which is the opposite of what this decision is for.
Fixing those three means changing how `candidate_confidence` weights a short stem against a
longer one, which is a scorer change, not an ambiguity signal, and is left for its own
iteration.

**Where:** `link_fix::LinkMatcher::find_match` (`CONTESTED_DELTA`). See
[[iterations/iteration-277-link-graph-parity-and-write-performance]].

## DEC-320: no `[links] slug_map`; MDN's encoded slugs stay unresolved (2026-09-05)

**Decision:** Won't do. MDN encodes reserved characters in its directory names
(`:` → `_colon_`, `*` → `_star_`, `::` → `_doublecolon_`), so 267 of the 450
site-absolute links its corpus leaves unresolved would resolve through a
character-substitution table. hyalo will not grow a `[links] slug_map` config
key for it.

**Why.** A substitution table is one corpus's URL-building convention, not a
markdown or Obsidian one, and it is applied by MDN's *site generator* rather
than written by any author. Encoding it in `.hyalo.toml` puts a rendering
pipeline's private escaping rules inside a vault-shape config that every other
knowledgebase would carry and never set — and the table is open-ended, so the
first vault whose generator escapes one more character reopens the question. The
267 links are correctly reported as unresolved: on disk there is no file at the
path the link names.

A vault that genuinely needs this can normalise the links themselves once
(`links fix` is not the tool; a one-line `sed` over the corpus is), or point
`site_prefix` at the encoded tree. The count stays in the dogfood report as a
known, explained gap.

**Where:** no code. See
[[iterations/iteration-277-link-graph-parity-and-write-performance]].

## DEC-321: no basename fallback into `**/x/index.md` (2026-09-05)

**Decision:** Won't do. On a directory-index corpus a broken `[[Anchor_positioning]]`
would resolve to `guides/anchor_positioning/index.md` under a basename fallback
that matched a *directory* name rather than a file stem. It scores 0.76 today
and stays below the floor.

**Why.** Candidate generation already tries `<target>.md` and
`<target>/index.md` against real paths (iteration 203), which is the honest,
unambiguous form of this. Matching a bare stem against every directory basename
in the vault is a different operation: on MDN it makes almost every one-word
link a candidate for some directory somewhere, and it is exactly the
"throw away the location the author wrote" case the composite scorer was built
to penalise (DEC-098's `/actions` → `graphql/reference/actions.md`). DEC-319,
shipped in the same iteration, moves in the opposite direction — fewer
above-floor guesses, not more.

**Where:** no code; `link_score` weighting unchanged. See
[[iterations/iteration-277-link-graph-parity-and-write-performance]].

## DEC-322: the site-prefix cost was the literal link probe, not allocation (2026-09-06)

**Decision:** Iteration 278's premise was wrong, and the profile said so before
any code was written. What remained of the indexed site-prefix cost after
iteration 277 (PREFIX-1 / BUG-13) was **not** per-link allocation — it was one
last un-indexed filesystem probe per link, run by `discovery::classify_link`.
The fix is `discovery::resolve_target_literal`: the same literal semantics
`resolve_target(.., case_index: None)` has always had, with a *complete* index
allowed to answer existence from memory.

**Why.** `sample` over MDN (14 375 files, ~51 000 links,
`--site-prefix en-US/docs`), symbolicated, on the indexed
`summary`: **930 of 979 samples (95 %)** sat under
`classify_link` → `resolve_target` at `discovery.rs:1704` — 466 in `realpath`
(`ensure_within_vault`) and 425 in `stat` (`Path::is_file`). Allocation —
`replace('\\', "/")`, `strip_site_prefix`, `to_ascii_lowercase`, the two
`format!` candidates the plan named — accounted for a few dozen samples in
total, well inside the noise.

The reason is structural, not accidental: `classify_link` asks two questions
per link. "Is this link correct *exactly as written*?" and "what would it be
canonicalized?". The second one has consulted the case index since
iteration 277 and costs nothing. The first one passed `case_index: None`,
because that was the only way to ask for the uncanonicalized answer — and
`None` meant "no index at all", so every candidate went to disk: up to three
`stat`s and a `realpath` per link, ~150 000 syscalls per MDN run.

`resolve_target_literal` splits the two meanings apart. The index it takes
answers existence only — never a stem, never an alias, never a canonical
spelling — so the verdict is still the author's own spelling, and it answers
exactly what the filesystem would have: an exact hit is present; a hit that
differs only in case is present on a case-folding volume (that is what the
literal probe would have opened) and absent on a case-sensitive one; anything
else is absent, because a complete index is proof of absence. A partial index
(a `--file` run) and no index at all keep the filesystem probes.

**Measured** (Apple Silicon, MDN, `--site-prefix en-US/docs`, warm):

| command | iter-277, as recorded | iter-277 binary, re-measured here | iter-278 | target |
|---|---|---|---|---|
| `summary --index` | 2.42 s | 2.01 s | **0.26 s** | ≤ 0.8 s |
| `find --broken-links --count --index` | 1.71 s | 0.33 s | **0.30 s** | ≤ 0.6 s |
| `links fix` (14 k synthetic vault) | ~3.4 s | — | **1.08 s** | — |

Two honest caveats on that table. The re-measured column is this machine on
this day (warm page cache, median of three); iteration 277's own numbers were
taken under conditions this iteration cannot reproduce, and the
`find --broken-links --count` row shows the gap — it was **already** inside its
0.6 s target before this iteration touched anything, so that AC was met by
iteration 277 and merely confirmed here. The `summary` row is the one this
change moved: 2.01 s → 0.26 s, a 7.7× cut on identical output.

Iteration 277's remaining unmet target is met with room to spare, which is why
this DEC records a mechanism rather than the "here is why the ceiling was not
reached" note ALLOC-3 allowed for. The allocation work the plan asked for was
done anyway (`Cow`-based normalization in `resolve_target`,
`strip_site_prefix_ref`, one case-fold per probe instead of three, one shared
candidate buffer instead of two `format!`s) — it is real but small, and it is
not what moved these numbers.

**Byte-identical output** is the constraint this bought the speed under: MDN's
`summary`, `find --broken-links` and `links fix --dry-run` JSON all compare
`cmp`-identical against the iteration-277 binary, on the disk scan and on
`--index` alike.

**Where:** `crates/hyalo-core/src/discovery.rs`
(`resolve_target_literal`, `literal_existence`, `probe_existence`,
`truncate_cow`), `crates/hyalo-core/src/case_index.rs`
(`fold_key`, `fs_folds_case_cached`, the `*_folded` lookups),
`crates/hyalo-core/src/link_graph.rs` (`strip_site_prefix_ref`). See
[[iterations/iteration-278-site-prefix-resolution-allocation]].

## DEC-323: DEC-317's bulk write phase, measured at the fan-out it was built for (2026-09-06)

**Decision:** Keep DEC-317 as it stands, with its win now verified where it
actually applies: `xtask bench-scale` gains a `mv` case that renames one note
**2 000** other notes link to.

**Why.** Iteration 277 claimed the directory-level fsync for `mv` but never
exercised it there: the Obsidian Hub copy's most-linked note rewrote 8 files,
which is at the threshold hyalo deliberately keeps on the durable per-file
path, so the number proved nothing about the parallel phase. Measured now on a
synthetic fan-out vault (Apple Silicon, median of 3, fresh vault per run):

- 2 000 backlinks: **0.52 s** end to end — scan of 2 001 files, link graph and
  the 2 000-file rewrite — i.e. **0.26 ms per rewritten file**.
- 8 backlinks (durable per-file path): 46 ms, i.e. **5.8 ms per file**, which
  is the `F_FULLFSYNC` cost DEC-317 named.

The same 2 000 files on the per-file path would be ≈ 2 000 × 5.5 ms ≈ 11 s. The
gate's budget is 5 s: loud if the bulk phase is ever lost, quiet on a slow
shared runner. It stays an on-demand gate (DEC-098), not per-PR CI.

**Where:** `crates/xtask/src/bench_scale.rs` (`FANOUT_BACKLINKS`,
`median_mv_fanout`, `generate_fanout_vault`). See
[[iterations/iteration-278-site-prefix-resolution-allocation]].

## DEC-324: near-neighbour stems are a scorer problem, closed in the basename feature (2026-09-06)

**Decision:** Three signals in `link_score`, all inside the *basename* feature,
pull a wrong fuzzy candidate below the 0.8 apply floor without a new constant
to tune and without lowering the floor:

1. **camelCase tokenisation.** `tokenize` splits an alphanumeric run at its
   case boundaries, so `CatMuse` → `["cat", "muse"]` and `HTMLParser` →
   `["html", "parser"]`. An Obsidian vault names notes in prose case with no
   separator, and to a separator-only tokeniser the whole note name is one
   opaque token — `Cat` then reads as a *typo* of `CatMuse` (Jaro-Winkler
   0.867) rather than a name missing a whole word.
2. **Jaro admits, Winkler only sharpens.** `token_similarity` measures the
   token floor against plain Jaro, not Jaro-Winkler, unless the pair's common
   prefix covers at least half the shorter token. Winkler adds up to
   `0.4 · (1 − jaro)` for a shared four-character prefix *regardless of how much
   of the words that is*; that is credit for a shared beginning, not evidence
   two words are the same word. `paulbricman` / `paultreanor` — two people who
   share a given name — is 0.855 under Winkler and 0.758 under Jaro, and `paul`
   is four of eleven characters. The dominant-prefix exemption is what keeps the
   morphology `TOKEN_MATCH_FLOOR` was chosen to admit: `get` in `getting` (3 of
   3), `creat` in `create`/`creating` (5 of 6). Gating on plain Jaro alone cost
   132 GitHub Docs fixes, because GitHub renamed a whole tree from `creating-…`
   and `managing-…` to `create-…` and `manage-…`.
3. **Unmatched tokens cost their character share.** The pairing's *explained
   mass* scales the token F1 by `1 −` the share of characters living in tokens left entirely
   unmatched on either side. The F1 weights every token alike and its harmonic
   mean is forgiving when one side is fully covered, so
   `obsidian-floating-toc-plugin` / `obsidian-plugin-toc` scored 0.857 with
   three of four tokens matched — even though the unmatched one, `floating`, is
   the word that names the plugin.

**And one correction to DEC-319:** a winner the scorer rates as an *exact*
match (confidence 1.0) is exempt from the contested-margin damping. camelCase
tokenisation made this reachable — on the Hub `[[Obsidian Publish.]]` still
scores 1.0 against `Obsidian Publish.md`, but `ObsidianPublisher.md` rose from
0.596 to 0.978, and damping a perfect match to 0.444 on the strength of a
*worse* candidate is the opposite of what the margin is for. A genuine
1.0-vs-1.0 tie is still declined by `TIE_DELTA`.

**Why not the margin.** DEC-319 damps a winner that only just outran a rival.
For these three the rival is absent or far away: no margin width reaches them
without damping genuinely unique matches everywhere else. The *absolute* score
was too generous, which is a scorer problem.

**The mass charge is the basename's alone.** Applied to `directory_similarity`
as well, it took **828** GitHub Docs fixes whose basename matched
byte-for-byte below the floor — `/code-security/dependabot/dependabot-alerts/
about-dependabot-alerts` → `code-security/concepts/supply-chain-security/
about-dependabot-alerts.md` fell 0.808 → 0.789. A directory reorganisation
renames whole levels by design; that *is* the move being described. A dropped
word in the name changes which document is meant, a dropped word in the path
does not.

**Measured** (`links fix --dry-run`, all three corpora, before vs after):

| corpus | fuzzy proposals | above floor | notes |
|---|---|---|---|
| Obsidian Hub | 18 → 16 | **4 → 1** | the 3 wrong ones closed, the 1 correct one kept at 1.0 |
| GitHub Docs (`content/`) | 5 493 → 5 476 | 2 241 → 2 174 | 67 dropped (13 distinct targets), **0 gained** |
| MDN (`files/en-us`) | 0 → 0 | 0 → 0 | not a fuzzy corpus — all 14 375 files are `index.md`, so no basename ever clears the candidacy gate (DEC-321) |

On the Hub the four above-floor proposals were `Obsidian Publish.` (correct,
1.0) plus the three wrong ones; afterwards only the correct one is applicable.
`[[Cat]]`'s winner moved from `CatMuse.md` (0.867) to `CattailNu.md` (0.481),
`[[paulbricman]]` is no longer proposed at all, and
`[[obsidian-floating-toc-plugin]]` fell to 0.694.

**Known narrowing, stated honestly.** A basename that gains or loses a whole
word now scores below the floor: `decision-log` → `decision-log-archive` is
0.607, not 0.8. It is still reported in `fuzzy_fixes`; `--min-confidence 0.5`
applies it. That is the intended trade — an added word is a different document —
and it is what all 67 dropped GitHub Docs fixes are. Three of the 13 distinct
ones were plainly wrong and are closed on purpose:
`about-the-audit-log-for-your-enterprise` →
`accessing-the-audit-log-for-your-enterprise`, `modifying-a-github-app` →
`deleting-a-github-app`, and `block-copilot-cloud-agent` →
`enable-copilot-cloud-agent`. The other ten are real GitHub Docs renames that
also dropped a word (`github-hosted-runners-reference` →
`github-hosted-runners`, `about-task-lists` → `about-tasklists`) and are now
reported rather than applied. The Obsidian Hub, MDN and the iteration 277 e2e
fixtures — the corpora the iteration's acceptance criteria name — lose nothing:
the Hub's only correct above-floor proposal keeps its 1.0, and the one e2e
fixture that relied on an added-word rename (`mv.rs`, whose subject is anchor
preservation) now passes `--min-confidence 0.5` explicitly.

**Not done.** The fuzzy *candidacy* gate is still a case-sensitive
Jaro-Winkler over raw stems, so `[[my-long-note]]` never shortlists
`MyLongNote.md` even though the scorer now rates the pair 1.0. Widening that
gate is a separate change with its own cost.

**Where:** `crates/hyalo-core/src/link_score.rs` (`tokenize`,
`push_camel_tokens`, `token_similarity`, `shares_dominant_prefix`,
`scored_token_f1`), `crates/hyalo-core/src/link_fix.rs`
(`PERFECT_CONFIDENCE`), `crates/hyalo-cli/tests/e2e/iteration279_fuzzy_near_neighbours.rs`.
See [[iterations/iteration-279-fuzzy-scorer-near-neighbor-stems]].

## DEC-325: the fuzzy candidacy gate compares stems in word form (2026-09-06)

**Decision:** `LinkMatcher`'s fuzzy *candidacy* gate — the cheap Jaro-Winkler
prefilter in `fuzzy_shortlist` that decides which files are worth scoring at all
— compares `link_score::gate_key` normal forms instead of raw, case-sensitive
filename stems. A gate key is `tokenize`'s words joined with `-`: the same
tokens `basename_similarity` reads, so candidacy and scoring finally agree about
what a stem *is*.

**Why.** DEC-324 taught the scorer that a camelCase run is a sequence of words,
which makes `MyLongNote` and `my-long-note` the same name at confidence 1.0. The
pair never reached the scorer. Raw Jaro-Winkler puts `my-long-note` /
`MyLongNote` at **0.53** and `html-parser` / `HTMLParser` at **0.45**, both far
under the 0.8 `--threshold`, so the gate dropped every camelCase/separator
mismatch before it was ever scored: an Obsidian vault that writes note names in
prose case could not be repaired from a slug-spelled link at all. The gate's
verdict, not the scorer's, was the operative one.

**Why `-` and not concatenation.** The join is what makes the change *provably*
free on the corpora the gate was tuned on: a plain lowercase-hyphen slug is its
own gate key, byte for byte. Every `links fix --dry-run` decision on GitHub Docs
and MDN is therefore unchanged by construction, and the measurement confirms it
— the whole JSON envelope is identical on both (GitHub Docs: 5,476 fuzzy
proposals, 3,302 below floor, 1,875 unfixable, zero gained, zero lost, zero
confidence moved; MDN: 49,784 unfixable, byte-identical output). The synthetic
`bench-scale` vault (`note-NNNNN.md`, `linker-NNNNN.md`) is in the same class.

**Cost.** None: still one `strsim::jaro_winkler` call per file, over strings
precomputed once at matcher build (the raw stems were already precomputed for
iter-206), plus one `gate_key` per broken target. The iter-206 shortlist cache
is if anything warmer, because `MyNote` and `my-note` now share an entry.
`links fix --dry-run`, median of 3: GitHub Docs 4.39 s → 4.46 s, MDN 2.02 s →
2.05 s, Obsidian Hub 0.52 s → 0.49 s — all inside run-to-run noise.

**What moved, on the one corpus where anything moved.** The Obsidian Hub: 16 →
21 fuzzy proposals, `unfixable` 38 → 33, `broken` unchanged at 54, and the
`case_mismatches` / `alias_fixes` / `relocations` buckets untouched. Seven
proposals gained, two lost (both junk at ~0.23 and ~0.31), four re-scored — all
of those below the apply floor, all lowered. Nothing that was correct changed.

**The honest cost: one new wrong above-floor proposal.** `[[Mathjax]]` (the Hub
has no MathJax note) now offers `Plugins/mathpad.md` at **0.886**, which
`--apply-fuzzy` would write. That is not the gate's judgement, it is the
scorer's: `mathjax` and `mathpad` are one token each, plain Jaro is 0.810 —
under `TOKEN_MATCH_FLOOR` — and the pair is admitted only by DEC-324's
`shares_dominant_prefix` exemption, because `math` is four of the seven
characters, just over half. Had the plugin been named `Mathjax.md` the same
wrong fix would already be offered today; the raw gate was suppressing it by the
accident of one capital letter, and no normalisation that reaches `MyLongNote`
can keep that accident. So it is recorded rather than papered over: the
dominant-prefix exemption is loose for two *whole* words of equal length, which
is a scorer question (DEC-324's territory), deliberately out of this iteration's
scope. Carried over — see the "Not done" section of
[[iterations/iteration-280-fuzzy-candidacy-gate-camelcase]].

**Where:** `crates/hyalo-core/src/link_score.rs` (`gate_key`),
`crates/hyalo-core/src/link_fix.rs` (`LinkMatcher::gate_stems`,
`fuzzy_shortlist`, strategy 4), `crates/hyalo-cli/src/cli/args.rs` (`links fix`
long help, `--threshold`),
`crates/hyalo-cli/tests/e2e/iteration280_fuzzy_candidacy_gate.rs`.
See [[iterations/iteration-280-fuzzy-candidacy-gate-camelcase]].

## DEC-326: a dominant prefix must outweigh what it leaves over (2026-09-06)

**Decision:** `link_score::shares_dominant_prefix` — the exemption that lets a
token pair be treated as one word on Jaro-**Winkler** when plain Jaro puts it
under `TOKEN_MATCH_FLOOR` — now requires the shared prefix to be **more than
twice** what it leaves over of the shorter token, where it previously required
only that the prefix cover at least *half* of it. `referen` (7) against `ce` (2)
qualifies; `math` (4) against `pad` (3) does not.

**Why.** Half a word is not a prefix relationship. `mathjax` and `mathpad` are
seven characters each and share `math`, four of seven on both sides, so the old
bar was cleared and the pair counted as the same token even though plain Jaro
rates it 0.810 — under the 0.85 floor DEC-324 chose precisely to keep unrelated
words apart. On the Obsidian Hub that produced `[[Mathjax]]` (no such note
exists) → `Plugins/mathpad.md` at **0.886**, above the 0.8 apply floor, so
`--apply-fuzzy` would have written a link to an unrelated plugin. DEC-325's
wider candidacy gate exposed it; the defect was always the exemption's, and the
raw gate had been suppressing it by the accident of one capital letter.

The exemption's own purpose survives untouched, because English inflection
leaves a leftover its stem dwarfs: `creat` + `ing` against `creat` + `e`,
`manag`/`manage`, `writ`/`write`, `configur`/`configure`, and — the case that
decided the final shape of the rule — `referen` + `tial` against `referen` +
`ce`.

**Why a ratio and not a fixed leftover.** The first implementation asked for the
shorter token to be spent to within one character. It is clean for the gerund
cases and blind to word length: it rejects `reference`/`referential`, a real
derivation, and with it GitHub Docs' `referential-content-type` →
`reference-content-type` rename, which fell from **0.973 to 0.484** when that
version was measured. A two-character tail is not a coincidence in a
nine-character word. Weighing the prefix against its own leftover scales with
the stem instead of legislating an absolute.

**Why not the two other candidates.** *Raising the share* (three quarters rather
than half) separates the fixtures but only by moving a threshold until the known
counter-example falls the right side of it; it still says merely "these words
begin alike enough", and it grows more permissive exactly where it should not.
*Requiring the lengths to differ* is true of a real prefix relationship but tests
a symptom: one letter of slack (`mathjax`/`mathpads`) restores the false
positive, and `paulbricman`/`paultreanor` are the same length as each other
while `excalidraw`/`excalibur` are not.

**The comparison is strict.** A prefix that exactly doubles its leftover has not
dominated it, which is what separates `excalidraw` from `excalibur` (`excali`,
6, against `bur`, 3). Nothing real sits at that boundary: an inflection leaves a
leftover far smaller, and a pair too weak to clear `TOKEN_MATCH_FLOOR` on
Jaro-Winkler in the first place — `use`/`using`, at 0.751 — never reaches the
function at all.

**Measured** (`links fix --dry-run --format json`, this branch vs `main`):

| corpus | fuzzy proposals | above floor | unfixable | delta |
| --- | --- | --- | --- | --- |
| Obsidian Hub | 21 → 18 | 2 → 1 | 33 → 36 | 3 lost, 0 gained, 0 re-scored |
| GitHub Docs (`content/`) | 5476 → 5483 | 2174 → 2168 | 1875 → 1868 | 34 gained, 26 lost, 431 re-scored |
| MDN (`files/en-us`) | 0 → 0 | 0 → 0 | 49784 → 49784 | byte-identical output |

On the Hub the single above-floor proposal lost is exactly the target,
`[[Mathjax]]` → `mathpad.md` at 0.886; the other two were junk below the floor
(~0.26, ~0.46). What remains above the floor there is one perfect 1.0
(`Obsidian Publish.` → `Obsidian Publish.md`). `broken` (54),
`case_mismatches` (48), `alias_fixes` (8) and `relocations` (2) are unchanged.
On GitHub Docs **no** above-floor proposal disappears, and no proposal moves
*up* across the floor.

**The honest cost: one correct GitHub Docs relocation is now reported rather
than applied.** `saml-configuration-reference` →
`admin/managing-iam/iam-configuration-reference/saml-configuration-reference.md`
(6 occurrences of one link) falls **0.804 → 0.795**, just under the floor. Its
basename is identical, so the entire movement is in the directory feature, where
`management` / `managing` (`manag` + 5, leftover 3) no longer counts as one
token. The fix was 0.004 above the floor to begin with — applicable by a margin
narrower than the change — and it is still listed in `fuzzy_fixes`, applied by
`--min-confidence 0.79`. Admitting `management`/`managing` would need the factor
below 5/3, at which point `mathjax`/`mathpad` clears by half a character; a rule
whose only counter-example survives by that margin is not worth the one
relocation.

**Where:** `crates/hyalo-core/src/link_score.rs` (`shares_dominant_prefix`,
`PREFIX_DOMINANCE`),
`crates/hyalo-cli/tests/e2e/iteration281_dominant_prefix_exemption.rs`.
See [[iterations/iteration-281-dominant-prefix-equal-length-exemption]].

## DEC-329: directory tokens use majority-prefix admission (2026-09-06)

**Decision:** The directory-overlap feature uses a separate prefix dominance
factor of **one**: the shared prefix must strictly outweigh the leftover in the
shorter token. The basename retains DEC-326's factor of **two**. Both paths
require Jaro-Winkler at least 0.85; plain Jaro at least 0.85 still admits a pair
without an exemption. Tokenisation, leading-directory weighting, basename
character charge, candidacy and runner-up damping are unchanged.

**Why separate the rule.** Directory names describe where the same document
moved; a basename names the document itself. DEC-324 already treats directory
reorganisation more leniently by omitting unmatched-character charges. A
majority prefix gives the directory feature bounded evidence of a renamed
level: `management`/`managing` shares five characters and leaves three in the
shorter word. Equal halves do not qualify. The token overlap contributes only
one quarter of the 30% directory feature; shared leading components continue
to carry the other three quarters. This is a deliberate heuristic, not a claim
that majority-prefix words are semantically identical.

**Alternatives weighed.** Keeping one factor-two rule is defensible if a
0.004-margin relocation is deemed too uncertain, but it makes the directory
feature inherit a restriction justified by basename false positives. Separate
factor one restores that directory evidence without reopening `Mathjax` as a
basename match. Removing the directory exemption while retaining plain-Jaro
admission keeps `management`/`managing` rejected and also rejects genuine
prefix extensions such as `get`/`getting`. Using Jaro-Winkler alone would
restore them but admits `paulbricman`/`paultreanor` on a four-character given
name; dropping the floor entirely would also credit unrelated-token noise.
The chosen majority rule retains the floor and a length-relative bound. It is
stricter than the pre-281 half-inclusive rule at the equal-half boundary.

**Exact reproducer and consumer behavior.** A two-file vault contains
`src.md` with `[AUTOTITLE]` linked to
`/admin/identity-and-access-management/using-saml-for-enterprise-iam/saml-configuration-reference`
and the sole candidate
`admin/managing-iam/iam-configuration-reference/saml-configuration-reference.md`.
Baseline confidence is **0.795**; the directory-only change restores **0.804**.
The default dry-run switches `below_floor` from true to false. Plain `--apply`
still withholds fuzzy fixes, while `--apply --apply-fuzzy` now writes this
relocation. A floor of 0.805 still withholds it. These facts are covered on disk
and index; inline Markdown and wikilinks preserve anchors, labels and titles
while inline/fenced code remains byte-identical. Reference definitions remain
unchanged: they are outside the current `links fix` inventory, not another
rewrite path added by this iteration.
Unit fixtures cover the strict majority boundary, Unicode character counting,
Winkler-floor rejection and unchanged basename admission. Existing iteration
279/280/281 fixtures are retained without edits.

See [[iterations/iteration-282-directory-token-dominance-rule]] for the corpus
comparison and validation outcome.

## DEC-330: ranked snippets share BM25 query semantics (2026-09-07)

**Decision:** Ranked `find PATTERN` returns both `score` and a non-null `matches`
array of at most three `{line, section, text}` objects. The existing regex mode
and renderer retain their behavior; text mode uses `line N (section): text`.

A body line qualifies if it contains a positive stemmed query token, or the
complete consecutive stemmed sequence of a quoted phrase. AND queries still
require all terms at the document level, but an individual snippet may show one
term; OR accepts either positive side. Negated terms never supply snippets.
The query uses its configured language and each body uses its effective document
language, just as BM25 scoring does. CJK uses the same overlapping bigrams.

Among qualifying lines, count distinct positive query tokens, prefer greater
coverage, then earlier document lines. Repetition of one token cannot outrank a
line containing two different query tokens. Keep at most three snippets. Once
three lines each carry every positive token, scanning can stop: later lines
cannot improve coverage and lose the document-order tie.

Frontmatter never qualifies. Raw body lines include code, fence delimiters and
Obsidian comments, because the ranked corpus includes those lines too. Section
context comes from the existing structural outline, so a heading inside code
is not a new section. `--section` limits eligibility before snippet ranking.
Line numbers are one-based positions in the original complete file, and text
preserves the original body line. Title-only matches and phrases that span lines
can produce an empty array without changing the file's BM25 score or eligibility.

**Index boundary:** The snapshot has stemmed token positions, but neither original
text nor file-line offsets. Recover original snippet text by streaming only the
final selected files, after every filter, sort and limit. An empty final selection
reads no snippet bodies. CLI `--limit 0` requests unlimited results; the default
cap is 50, including JSON output. No snapshot schema change or CLI flag is needed.

**Where:** `hyalo_core::bm25::SnippetQuery` reuses the scoring query parser and
tokenizer; its raw-body visitor retains only three candidates.
`hyalo_cli::commands::find` invokes it after final result selection.
See [[iterations/iteration-283-ranked-search-snippets]] for validation and timing.

**Score parity correction:** The BOM/CRLF German regression fixture exposed an
existing corpus mismatch: disk scoring included the displayed filename fallback
for notes lacking both a string title and an H1, but snapshots did not. That
changed corpus average length and even unrelated results' scores (the fixture's
`rust` score was 2.041530630546071 on disk versus 2.0292286111667424 indexed).
Both builders now share the existing indexed authored-title rule through
`document_title`. Disk scores can consequently change in such corpora; persisted
scores and snapshot schema remain unchanged, as do displayed title fallbacks.

Selected-file extraction runs in parallel using the existing Rayon pool. Each
worker owns one result slot, so snippets and file order are stable; errors are
reported in result order after collection. Parallelism never expands the final
selected set. This avoids serial body tokenization on unlimited queries.

**Measured:** On the 14,375-file MDN scratch corpus, the primary default query
`find javascript --index` emits 50 of 4,055 hits. Thirty alternating timing pairs
give 448.25 ms main versus 454.60 ms candidate (+1.42%), inside the 10% gate.
Unlimited output (`--limit 0`) emits all 4,055 hits and costs 483.72 → 657.28 ms
(+35.88%, fifteen pairs); this is a supplemental stress measurement, not the
default query. Its 174 ms overhead remains well below the 4.090 s main disk scan.
Both complete disk/index envelopes are byte-identical. All timings use release
binaries, five warmup pairs for indexed comparisons and unchanged corpus data.

**First review repair:** The bounded reader had validated each I/O chunk as
UTF-8, incorrectly skipping valid characters split at an 8 KiB boundary. It now
assembles at most the line quota (plus a terminating LF) in a reusable byte
buffer and validates the retained line once. Definite invalid bytes still report
`InvalidUtf8`; a quota splitting an otherwise valid codepoint reports
`Truncated`. Rejected lines are drained and their full consumed byte count is
returned. Tests vary buffer capacity, character width, EOF and quota boundaries.

The frontmatter skip helper also counted raw CRLF bytes, whereas the scanner
budgets normalized content plus one LF per line. It now shares that accounting,
so valid near-64-KiB CRLF notes remain searchable. At-limit and over-limit LF/CRLF
fixtures check agreement with the scanner; both reviewer repros have complete
disk/index CLI regressions with accurate snippet text and line numbers.

Repair timings retain the primary gate: 446.54 → 444.42 ms (-0.48%, thirty
alternating pairs) for the default 50-result query. Supplemental unlimited
output is 454.57 → 608.28 ms (+33.81%, fifteen pairs). Complete disk/index
envelopes still agree in both cases; original implementation measurements are
retained separately from the repair evidence.

## DEC-332: JavaScript is permitted for shipped npm and pi deliverables (2026-09-07)

The repository's Rust-only tooling rule is narrowed to general repository tooling.
The `npm/` launcher, package metadata and native Node tests, together with the
existing `pi-package/` TypeScript extension, are shipped JavaScript deliverables
and may use their native language. Rust remains the implementation language for
the CLI and xtask generators and gates. This exception keeps package consumers
testable without introducing a general-purpose polyglot scripting layer.

## DEC-333: Ranked search grammar: OR binds tighter than AND, groups, prefixes, field terms (2026-10-03)

**Context.** `find PATTERN` parsed a flat clause list. One `OR` anywhere in the
query made *every* positive term an alternative, so `rust async OR tokio` meant
any of the three terms, never "rust and (async or tokio)". There was no grouping,
no prefix matching, no way to scope a term to a title, heading, tag or path, and
the query was stemmed with a single language while each document is stemmed with
its own frontmatter `language`. A zero-result query said nothing useful.

**Decision** (iteration 302, [[iterations/iteration-302-search-query-language]]).

- Grammar, loosest first: implicit AND (the `AND` keyword is whitespace) over
  `OR` over unary `-` over primaries (word, `prefix*`, `"phrase"`,
  `field:value`, `( … )`). `a b OR c` = a AND (b OR c). `-` negates a term,
  phrase or group. A parenthesis inside a word (`main()`, `f(x)`) is literal.
  An unbalanced parenthesis, an empty group `()`, nesting deeper than 64 or a
  bare `*` is a user error (exit 1, JSON error envelope). A dangling `OR`, a
  lone `-` and an empty negated phrase `-""` are ignored (`-""` negates
  nothing; it must not negate the next term). Consecutive negations collapse
  iteratively, and more than 64 in a row is a user error, so no input can
  exhaust the parser's stack. On the command line a query beginning with `-`
  or `(` must follow `--` (clap), and every hint emits `-- '<query>'`.
- The query compiles to a small AST (And/Or/Not/Term/Prefix/Phrase/Field)
  evaluated over postings as dense document sets. A document matches when the
  tree is true; its score sums the BM25 contributions of every positive text
  leaf it satisfies. A query with no positive leaf matches nothing (unchanged).
- `prefix*` expands against the postings keys, i.e. the **stemmed** dictionary
  (`config*` matches `configur`, the stem of "configuration"), most frequent
  terms first, capped at 256 with a `-q`-proof warning naming the prefix. When
  the prefix as typed matches no stem, its per-language stems and their longest
  common prefixes with it (at least three characters) are tried instead, so a
  whole word with a star (`configuration*`) still finds `configur`.
- `title:`, `heading:`, `tag:`, `path:` are per-document predicates read from
  index metadata (promoted title, sections, tags, vault-relative path), never
  from the token stream. `title:`/`heading:` compare stemmed tokens (phrase and
  `prefix*` supported), `tag:` uses `--tag`'s prefix rule, `path:` is a
  case-insensitive substring. A field-only query returns its files with score 0,
  sorted by path, without snippets. An unknown `foo:bar` stays a plain term, so
  URLs and `std::fs` keep working. **Amended by [[decision-log#DEC-366: Field terms removed from the search grammar — structure is selected with flags (2026-10-05)]]:
  field terms were removed before 0.25.0 shipped; every `name:value` token is
  a plain word, and structure is selected with `--title`, `--section`,
  `--tag` and `--glob`.**
- The query is compiled once per stemming language present in the scoped corpus
  plus the effective `--language`/config language; each term leaf is the OR of
  its deduplicated per-language stems, and snippets use the same expansion.
- A zero-result ranked query reports, for each positive word with no postings,
  up to three dictionary **stems** (Jaro-Winkler ≥ 0.85 or Levenshtein ≤ 2 within
  a third of the length; tokens shorter than 3 never qualify), fewest edits
  first (normalised Levenshtein, then Jaro-Winkler; document frequency only
  breaks ties, so `databasse` offers `databas` before the frequent `data`): in the text notice, as a `->` hint running the best single
  substitution, and under a top-level envelope key `suggestions`. `hyalo terms
  [PREFIX]` lists the dictionary those candidates come from.

**Old vs new semantics.** Old: `a b OR c` = a OR b OR c; `(` and `)` were word
characters. New: `a b OR c` = a AND (b OR c). Unchanged: queries without `OR`,
`a OR b`, `a OR b -c`, phrases, negation. The snapshot format,
`SNAPSHOT_FORMAT_VERSION` and `TOKENIZER_VERSION` are unchanged: everything is
query-side.

**Consequences.** Mixed `OR` queries return fewer, more precise results — a
behaviour change called out in the CHANGELOG. Summing per-language and
per-prefix-expansion contributions can rank a document matching several
alternatives above one matching a single stem; accepted as conventional BM25
disjunction behaviour.

**Known approximation.** A word whose per-language stems differ (`running` →
`run` in English, `running` in German) contributes one score unit per distinct
stem a document contains; only identical stems are deduplicated. A mixed-language
note holding both forms therefore scores higher than one holding a single form.
Left as is for now: changing it means scoring per original word rather than per
index term, which is a ranking change of its own.

## DEC-334: Section-granular ranked hits: flat sections, positive tree per section, corpus IDF (2026-10-03)

**Context.** `find PATTERN` ranks whole files. An agent asking for "the paragraph
about the snapshot index" got a 400 KB decision log as its best hit and had to
dig the section out by hand. Iteration 302's query AST made it possible to ask
the same question of a section instead of a file.

**Decision** (iteration 303, [[iterations/iteration-303-section-hits-and-facets]]).

- `find PATTERN --granularity section` returns one result per matching section:
  `{file, section: {heading, level, line_start, line_end, path}, score, matches}`
  with file-absolute lines. `--granularity file` (the default) is unchanged.
- Sections are **flat**: a heading runs to the line before the next heading of
  any level. Text before the first heading is the preamble (heading null,
  level 0, path `[]`) and exists only when it holds tokens.
- File-level matching runs first, against each file's **whole** body even
  when `--section` is given (so `alpha -beta --section Keep` excludes a file
  whose other section says beta). A section is then a hit only when the query
  tree, rewritten for sections, holds on it: negation is pushed down with De
  Morgan, so a word under an even number of negations stays a positive leaf
  (`-(-alpha)` ranks sections holding alpha, `-(-a -b)` is a OR b); a word or
  phrase under odd polarity and every field term become **per-file
  constants**, evaluated once against the corpus and true for every section of
  a file where they hold. Every AND term must occur in the section, each OR
  group must be satisfied in it (`kiwi OR title:x` hits every section of a file
  titled x, scoring 0 where kiwi is absent), and a phrase may span lines within
  a section but never two sections. `prefix*` expands against the corpus
  dictionary with the same 256-term cap. **Amended by [[decision-log#DEC-366: Field terms removed from the search grammar — structure is selected with flags (2026-10-05)]]:
  field terms no longer exist, so only negated leaves are per-file constants.**
- Score = Σ over positive leaves of idf(t)·tfnorm, with the corpus N and n(t)
  (the same IDF as file-level ranking) and the section's token length as dl;
  avgdl is the mean token length over every eligible section of every matched
  file, zero-token sections excluded. Title tokens belong to no section, so a
  file matched only through its title yields no section hit.
- Sort: score desc, then file, then line_start. `--limit` counts sections.
  `--section` restricts eligible sections to those whose heading line lies in
  the `--section` scope (the preamble is then ineligible); it does not narrow
  the text files qualify against.
- A section's `line_end` counts every line read, including an oversized or
  non-UTF-8 line that is skipped for tokenizing.
- When files match at file level but no section holds all terms, the empty
  answer says "N files match at file level, but no single section holds all
  terms", hints the same query with `--granularity file`, keeps
  `--granularity section` on the OR rewrite, and offers no `terms` lookup.
- `--filenames-only` / `--filenames0` list each file once, first hit first.
- `--sort`, `--reverse`, `--fields`, `--regexp` and a PATTERN with no word or
  phrase are user errors (exit 1, JSON error envelope).
- Each matched file is read once, in parallel. `--index` gives the same answer:
  both paths read bodies from disk, and the persisted corpus and the disk corpus
  share N and df. No snapshot format or `TOKENIZER_VERSION` change.
- Read hints for the top 5 hits use `hyalo read <file> --section '<heading>'`
  only when that substring filter selects exactly that one heading in the file;
  otherwise (preamble, duplicate or substring-ambiguous heading) body-relative
  `--lines A:B`.

**Consequences.** Section scores are comparable across files and use the same
IDF as file ranking, but not the same numbers: dl/avgdl are per section. A
title-only match disappears in section mode, which is correct (there is no
paragraph to show) but can surprise.

**Rejected alternatives.**

- Nested (overlapping) sections: a parent and each child would both score the
  same text, double-counting it and flooding `--limit` with near-duplicates.
- Per-section negation: `-x` would then admit a section of a file that mentions
  x elsewhere, contradicting the file-level answer for the same query.
- Pruning negated subtrees and field terms outright (the first cut): it lost
  the positive leaf of `-(-alpha)` and dropped `title:x` out of `title:x OR
  kiwi`, so section mode answered differently from file mode.
- Ranking `--section` text only at file level in section mode: a negated term
  in another section would no longer exclude the file.
- Per-section IDF (sections as the corpus): scores would no longer be comparable
  with file-level ranking, and it needs a second index.

## DEC-335: Facet counts on find: file counts over the full match set (2026-10-03)

**Context.** There was no way to see how a match set is distributed (by tag,
status, type or directory) without paging through every result with `--jq`, and
`--limit` hid the rest of the set.

**Decision** (iteration 303, [[iterations/iteration-303-section-hits-and-facets]]).

- `--facet tags|property:K|type|dir`, repeatable, on any `find`. Counts are
  **file** counts over the full match set, computed before `--limit` (the
  presorted-limit fast path included).
- `tags`: exact tag strings, no prefix folding (`project/backend` is its own
  bucket); untagged files count under null.
- `property:K`: resolved exactly like `--property` (a literal dotted key
  first, then dot-path traversal into maps and lists). Buckets follow the
  filter's semantics: strings fold case the way `K=V` equality does, so `Open`
  and `open` share one bucket, shown in its most common spelling (ties: the
  smallest), and a drill-down's count is the count the filter returns. Each
  list element counts once per file; a missing key, a null value or an empty
  list counts under null; numbers and booleans are stringified, nested maps
  rendered as compact JSON and never offered as a drill-down (`K={...}` cannot
  match).
- A repeated spec (`type` twice, or `type` and `property:type`) is reported
  once, under its first spelling.
- An empty `--files-from` list still validates the specs (exit 1 on a bad one)
  and reports the requested facets with empty buckets, without scanning.
- `type` is an alias of `property:type` whose label stays `type`. `dir` is the
  first path segment, or `.` for the vault root.
- Buckets sort by count desc, then value asc, null last; at most 50 per facet,
  with `truncated` always present as a boolean.
- The envelope gains a top-level `facets` key (`[{facet, buckets: [{value,
  count}], truncated}]`) only when `--facet` was given; the typed
  `SearchEnvelope` keeps `suggestions` and `facets`, each optional. `--count`
  prints only the total, `--jq` sees `.facets`, an unknown spec exits 1. Text
  mode prints a `facet <name>:` block after the results, null shown as `(none)`.
- In section mode a facet counts files with at least one section hit.
- Hints drill into the 3 largest buckets of each facet: `--tag X` (a prefix
  match, so it can return more files than the bucket count), `--property K=V`
  (skipped when V would not replay literally: contains `=`, starts with `~`, is
  `null` or `[]`, or has surrounding whitespace), `--glob 'dir/**'` (skipped for
  `.` or when the query already has `--file`/`--glob`). A bucket holding every
  counted file is skipped (compared with the file count, also in section mode);
  the global hint cap grows by 3 per facet.

**Consequences.** Facets cost one pass over the matched files' frontmatter,
which `find` already holds. A `--tag` drill-down can disagree with its bucket
count because of the prefix rule; documented rather than special-cased.

**Rejected alternatives.**

- Prefix tag buckets (`project` also counting `project/backend`): a file would
  count in several buckets of one facet, making the counts ambiguous.
- Typed bucket values: a mixed-type TS shape for every consumer, and the
  drill-down hint needs the string anyway.
- Counting sections instead of files in section mode: one file with 12 hits
  would dominate every bucket.

## DEC-336: Tokenizer v4: diacritic folding, identifier parts, code-block setting (2026-10-03)

**Context.** `résumé` and `resume` were different terms, `getUserName` was one
opaque token that a search for `user` never reached, and code samples weighed
as much as prose with no way to opt out.

**Decision** (iteration 304, [[iterations/iteration-304-snapshot-v4-search]]).

- A word is a run of letters, digits and combining marks; a single `_` or `-`
  between two such characters joins the run.
- Words without CJK are NFKD-decomposed and stripped of combining marks before
  lowercasing and stemming. CJK words keep the v2 bigram pipeline, so Hangul is
  never decomposed into jamo. Snowball German and French fold umlauts
  themselves; folding first changes none of their outputs for `Häuser`.
- A word splits at `_`, `-`, a lowercase-to-uppercase boundary and an
  uppercase run followed by a capitalised lowercase run of two or more
  (`HTMLParser`, but not `APIs`). Digits never split. A word with two or more
  parts emits the joined whole first, then each part, each at its own
  position: `getUserName` → `getusernam get user name`. Queries and documents
  share the pipeline, so phrases stay exact.
- A query identifier compiles to `whole OR (all parts)`: exact uses rank first
  through the whole's IDF, prose spellings (`error handling` for
  `error-handling`) keep matching through the parts.
- `[search] code_blocks = "index" | "skip"` (default `index`). `skip` drops
  every line of a fenced block, delimiters included, from the corpus, section
  scoring and snippets; inline code is always indexed. The persisted index
  records the setting and is not served under a different one.
- `TOKENIZER_VERSION` 4.

**Consequences.** Hyphenated prose words add one token each, so document
lengths grow slightly. Emitting the whole before the parts makes phrases
asymmetric, and three cases are known:

- A phrase that ends at an identifier's first part misses: `"call get"` does
  not match `call getUserName`, because the whole sits between them, while
  `"name here"` does match. Slop (DEC-338) recovers it: `"call get"~1`.
- A quoted identifier is a phrase of whole plus parts: `"error-handling"`
  misses prose `error handling`, while the bare term `error-handling` matches
  it through the parts branch.
- NFKD has no decomposition for ligatures such as `Œ`/`œ` or `Æ`, so they do
  not fold to `oe`/`ae`; only combining marks are dropped.

**Rejected alternatives.**

- Emitting the whole at the same position as its first part: duplicate
  positions break token reconstruction from postings.
- Whole only for camelCase and parts only for snake/kebab: the same identifier
  in two spellings would not find each other.
- `deunicode` transliteration (already in the tree): it rewrites CJK into
  Latin, which would break the bigram index.

## DEC-337: BM25F field weighting with one combined length (2026-10-03)

**Context.** A term in a note's title scored exactly like the same term in a
footnote, and tags never entered the corpus at all.

**Decision** (iteration 304).

- Fields: `title` (the promoted title the corpus already used), `headings`
  (tokens on outline heading lines), `tags` (frontmatter tags plus `aliases`)
  and `body` (everything else).
- The positional stream stays title + body, so phrase semantics do not change;
  tag tokens are positionless. A posting keeps `term_freq` and `positions` and
  adds `title_tf`, `heading_tf` and `tag_tf`, omitted from the wire format
  when zero; body tf is the remainder. Per-document `doc_marks` (title length,
  heading runs, tag count) make the forward index reconstructible.
- `tf_w = Σ weight_f × tf_f`; score `= Σ IDF × tf_w (k1+1) / (tf_w + k1 (1 - b
  + b |d|/avgdl))` with one combined, unweighted length (stream plus tag
  tokens). The simpler choice: per-field length normalisation needs per-field
  averages for no measured gain on this corpus.
- `[search.weights] title = 3.0, headings = 2.0, tags = 2.0, body = 1.0`,
  applied at query time (no rebuild when they change). Invalid values warn and
  keep the default. `title:`/`heading:`/`tag:` stay predicates.
- Section mode scores the section's heading line in `headings` and its other
  lines in `body`; title and tags do not apply to a section.

**Consequences.** A tag-only term now matches the note. All scores change.

## DEC-338: Phrase slop and a proximity bonus (2026-10-03)

**Decision** (iteration 304).

- `"a b"~N` matches when the phrase tokens appear in order with at most N
  extra positions between the first and the last; N is clamped to 64 and `~`
  without digits means 0. Field phrases (`title:"a b"~2`) accept it too.
- With two or more required text groups (the positive, purely textual
  children of the top-level AND), the top 200 candidates by score are
  multiplied by `1 + bonus / (1 + w)`, where `w` is the extra positions of the
  smallest window holding a stream occurrence of every group. A document that
  satisfies a group only through tags gets no bonus. `[search]
  proximity_bonus = 0.5`; 0 disables it.
- Snippets rank lines by distinct query tokens, then by that window, then by
  line order.
- Section scores carry no proximity bonus: the section collector streams
  lines and keeps no positions.

**Consequences.** The cap of 200 means a document just below the cut cannot
overtake through the bonus; the bonus is at most 1.5× by default.

## DEC-339: Incremental index and in-memory stale repair (2026-10-03)

**Context.** Every `create-index` re-tokenized the whole vault, and an
`--index` read of a stale snapshot either warned and served stale answers or
paid a full disk scan.

**Decision** (iteration 304).

- `Bm25InvertedIndex::apply_updates` removes every replaced or removed
  document's postings in one pass over the posting lists, compacts doc ids and
  appends the new documents. Scores equal a full rebuild bit for bit; only the
  internal id order differs. The old document's postings are located by doc
  id, not from stored tokens, because the snapshot keeps stripping per-entry
  tokens (the postings are the forward index).
- `create-index` loads the previous snapshot silently when it has the current
  format, was built for this vault and site prefix, and carries a current
  BM25 section (tokenizer and `code_blocks`). Files with the same size and
  mtime and, when tokenized, the same effective language keep their entries;
  others are re-scanned; postings are patched. `--force` rebuilds. `results`
  gains `reused`, `refreshed` (entries actually re-scanned and indexed),
  `skipped` (discovered files left out, e.g. unparsable frontmatter),
  `removed` and `rebuilt`.
- Racily clean (git's rule): an entry whose file mtime is not older than the
  previous snapshot's `created_at` minus the one-second tolerance is never
  reused, because a same-size rewrite in that second keeps the recorded mtime.
  Such files are re-scanned, so `create-index` stays the cure for staleness.
- A read command with a snapshot computes the drift (size changed, mtime past
  the tolerance, file gone, and new notes when a directory mtime moved),
  re-scans only those files in memory and patches the postings. A `-q`-proof
  note names the count and up to three files and suggests `create-index`. The
  snapshot file is never written by a read. The repair sees the vault the way
  a disk scan does: a deleted file is dropped, and a file that cannot be
  scanned (unparsable frontmatter, a symlink resolving outside the vault, an
  unreadable file) is dropped with a `-q`-proof warning naming it, while every
  other drifted file is still patched. One bad file never leaves the rest of
  the vault stale, and a read never exits 2 over a file deleted since the
  snapshot. Only a snapshot that cannot be patched at all falls back to disk.
- `[search.weights]` and `proximity_bonus` accept 0 to 1000; anything else
  (negative, NaN, `1e308`, which overflowed scores to `null`) warns and keeps
  the default.
- `SNAPSHOT_FORMAT_VERSION` 4; older snapshots are refused as before.

**Consequences.** A read against a stale snapshot pays one stat per entry and
decodes the BM25 section even when it does not search.

## DEC-340: The Codex plugin manifest follows the workspace version (2026-10-04)

**Decision.** `plugins/hyalo/.codex-plugin/plugin.json` carries the Cargo
workspace version (0.24.1 today) and is part of the manifest version gate in
`check-pi-package-sync` (`versions_match` in `crates/xtask/src/pi_package_sync.rs`),
next to the root, pi and vendored pi `package.json` files. This amends DEC-327
("the plugin has its own version") and the matching sentence in DEC-331.

**Why.** The plugin was pinned at 0.1.0 while shipping skills and the jev helper
that change with every release, so the version told an installer nothing about
what it got, and nothing forced a bump. One version for every shipped manifest
is the rule the other packages already follow; the gate makes forgetting it a CI
failure instead of a silent drift.

**Consequences.** A release bumps one more file (listed in `docs/releasing.md`
under "Version-sync prerequisites" and in the release skill). A plugin-only fix
between releases cannot get its own version number; it ships with the next
release.

**Rejected alternative.** An independent plugin version bumped by hand: the
0.1.0 history shows it is never bumped, and no gate can tell a deliberate hold
from a forgotten bump.

## DEC-341: Delete the xtask `check-behavioral-contracts` runner and the dead stubs (2026-10-04)

**Decision.** Remove `check-behavioral-contracts` and the two placeholder
commands `check-dead-primitives` / `check-todo-annotations` from xtask
(iteration 305).

**Why.** The stubs only exited 1 with "UNSUPPORTED"; nothing called them.
`check-behavioral-contracts` re-ran six e2e module filters
(`iteration290_foundations::` … `iteration277_graph_parity_and_write_perf::`)
with `--test-threads=1`, all of which `cargo test --workspace` already runs on
three OSes in CI. Its only distinct property was a zero-tests-matched guard,
which would notice a renamed or emptied module — but the runner was wired into
neither CI nor the justfile, so the guard never ran. Wiring it in would make it
fail on exactly the behaviour-based renames of iteration-numbered test modules
that [[reviews/codebase-review-2026-10-03]] recommends, while protecting
nothing the workspace test run does not: a deleted test is caught in review,
not by a filter list that has to be edited in the same PR.

**Consequences.** `just gates` and CI's `quality-gates` run the same eleven
xtask gates (`check-jev-assets` runs in CI's jev-helper job and `bench-scale`
is an on-demand benchmark); no placeholder subcommands remain. Historical iteration notes that mention the removed names are left
as written.

## DEC-342: Gitignore honouring contract (2026-10-04, amended 2026-10-04 — review round)

**Decision.** Every vault walk honours `.gitignore`, `.ignore`,
`.git/info/exclude` **and** git's global excludes file the same way `git`
itself would, in addition to `[scan] exclude` — this was already true of
`discovery::discover_files`'s `ignore::WalkBuilder` configuration, but
iteration 306's review (F5) found it under-enforced at two call sites and
undocumented everywhere. The contract, now made consistent:

- a file any of those four sources excludes never appears in an unscoped
  `find`, `summary`, or any other full-vault listing, exactly like a `[scan]
  exclude` drop;
- it is not a note-graph edge for `--orphan` / `--dead-end` — an inbound link
  to it is, from a whole-vault sweep's point of view, a link to nothing. This
  makes the graph **asymmetric by design**: a named, excluded note's own
  `--fields backlinks` still lists every file that links to it (a named path
  is a promise, below), while from the OTHER side the same link is invisible
  — `find --broken-links` on the linking file does not flag it, `--orphan` /
  `--dead-end` do not count it as an edge, and HYALO006 does not see it
  either. `MyNotes.md` (gitignored) and `other.md` (links to it) is the
  worked example: `find --file MyNotes.md --fields backlinks` lists
  `other.md`, but `other.md`'s own `[[MyNotes]]` is invisible to every
  whole-vault view;
- `hyalo summary`'s `results.files.excluded` counts every such drop
  alongside `[scan] exclude` drops (counted in the discovery walk itself since
  [[decision-log#DEC-349: `summary` counts gitignore drops in the walk that finds the files (2026-10-04)]])
  rather than undercounting silently, and only `.gitignore` drops at first —
  the review round's finding (6) is folded in below;
- a path you **name** — `--file`, a positional argument, or `--files-from` —
  is still a promise (DEC-301) and is always returned, under every
  `--fields` combination, even when excluded. Before this decision,
  `build_scanned_index_with`'s `needs_full_vault` branch (used whenever a
  field needs the whole-vault link graph — `--fields backlinks`, `--orphan`,
  `--dead-end`) separately *validated* a named file's existence but then
  built the actually-scanned file list from a plain ignore-respecting
  `discover_files` call that never consulted that validation, so the named
  file silently vanished from `results` the moment one of those fields was
  requested — `find --file MyNotes.md` worked, `find --file MyNotes.md
  --fields backlinks` returned "No results". `find --index --file
  <gitignored>` never hints `hyalo create-index` to "fold it in" — that
  fold-in never happens for a file the next `create-index` will just drop
  again, so the hint is suppressed for this case specifically.

**Why.** Ignore-source honouring already matched DEC-277's `[scan] exclude`
rationale (a vault-wide exclusion every command agrees on) and nothing in the
codebase disputed it; the bug was two places where the *contract itself* —
not the walk — was inconsistently applied, plus the fact that no help page or
doc mentioned it at all, leaving `results.files.excluded` looking wrong by
omission whenever an ignore rule was the only reason a file was missing.

**Consequences.** `commands::build_scanned_index_with` now builds its
full-vault file list first, then folds any resolved-but-undiscovered named
file back into it before scanning — the validation and the scan use the same
list. `find --help`, `summary --help` (long help) and `docs/configuration.md`
document the contract; the short `-h` pages are unchanged (DEC-279's
existing byte ceilings still hold).

**Review round (2026-10-04): precision and performance.**

1. *Precision (finding 6).* `discover_files_ignoring_gitignore`'s walk
   originally cleared only `WalkBuilder::git_ignore`, leaving `.ignore`,
   `.git/info/exclude` and the global excludes file at their (enabled)
   default — so a file excluded only by one of those three was silently
   never counted, contradicting this very entry's "and other VCS ignore
   files" claim. All four toggles (`git_ignore`, `ignore`, `git_exclude`,
   `git_global`) now move together.
2. *Performance.* The first implementation walked the vault **twice more**
   per `summary` call — once redundantly re-deriving the already-known
   respecting set, once with ignoring disabled — regressing MDN's disk-scan
   summary from 1.55 s to 2.0 s and its `--index-file` summary from 0.49 s to
   0.93 s, the latter especially bad because avoiding a disk walk is
   `--index`'s whole purpose. Fixed two ways:
   - `discovery::count_gitignore_dropped_against` takes the already-known
     respecting set instead of re-discovering it, cutting the disk-scan path
     to exactly one extra walk (the ignore-disabled one) instead of two;
   - `SnapshotHeader` gained `gitignore_dropped: u64` (`#[serde(default,
     skip_serializing_if = "is_zero_u64")]`, no version bump — same
     DEC-303 precedent `scan_excluded` set), written at `create-index` time
     from one extra walk paid **once, at build time**, and replayed
     unconditionally into `discovery::gitignore_dropped_count()` on load
     (mirroring `skipped`'s BUG-24 replay, since `.gitignore` has no
     `.hyalo.toml`-side pattern to check staleness against the way
     `scan_excluded` does) — so `summary --index` now walks disk **zero**
     times for this figure. `create_index.rs` computes it right after its
     existing `discover_files` call, so the new walk there is the only
     place in the whole codebase that pays this cost more than once per
     build.
   A fully single-pass computation (walk once, classify each entry against
   the layered ignore-source stack directly) remains out of reach from the
   `ignore` crate's public API: the type that resolves that stack
   (`ignore::dir::Ignore`) is a private implementation detail the crate
   deliberately does not expose, confirmed by reading its source
   (`ignore-0.4.33/src/dir.rs`'s own doc comment: "My initial intention was
   to expose this module as part of this crate's public API, but I think the
   data structure's public API is too complicated").

**Rejected alternatives.** Re-walking the vault twice on every `summary`
call (the original implementation): rejected once measured against MDN
(above). Reimplementing the `ignore` crate's layered ignore-source
precedence ourselves to get a true single-pass computation: rejected as a
correctness risk disproportionate to the win — a hand-rolled matcher that
drifts from the real walk's behaviour by even one edge case (nested
`.gitignore` precedence, `!`-negation, `.git/info/exclude` interaction) would
silently misreport `results.files.excluded` in exactly the vaults this
feature exists to serve, for a saving that is already one extra walk at
`create-index` build time, not on every read.

**Amended by DEC-349 (iteration 309).** The "extra walk" mechanism above
(`count_gitignore_dropped_against` and `discover_files_ignoring_gitignore`) is
gone: `summary` and `create-index` count the drops in the walk that finds the
files. The rejected alternative is taken up in a narrower form: only the
sources known before the walk (the vault root's, its ancestors' and the
global excludes) are ported, a nested source falls back to the crate's own
walk, and differential tests compare the result with the crate's. The
contract itself is unchanged.

## DEC-343: `MutationJournal::rename_entry` deleted (2026-10-04)

**Decision.** `MutationJournal::rename_entry` deleted: no caller and it discarded update-only refreshes.

## DEC-344: The crate embeds the Jev assets from templates/jev only (2026-10-04)

**Decision.** `crates/hyalo-cli/templates/jev/jev.{md,mjs}` are the only Jev
copies inside the crate; the copies under `templates/pi/skills/hyalo-tidy/` and
`templates/codex/skills/hyalo-tidy/` (`scripts/jev.mjs`, `references/jev.md`) are
deleted (iteration 307). `check-pi-package-sync`/`sync-pi-package` and
`check-codex-package`/`sync-codex-package` skip `hyalo-tidy/{scripts,references}`
in both directions (`owned_by_jev_assets` in `crates/xtask/src/pi_package_sync.rs`);
`check-jev-assets`/`sync-jev-assets` own them and keep `plugins/hyalo/…`,
`pi-package/…` and `templates/jev/` byte-identical.

**Why.** Only `templates/jev/` is `include_str!`'d (`commands/init/jev_assets.rs`);
`init --pi` and `init --codex` install the tidy assets from those two constants. The
pi/codex template copies were read by nothing and existed only to satisfy the
mirror gates, adding about 118 KB to every crate tarball and a fourth and fifth
place to forget when the helper changed.

**Consequences.** Every shipped copy still has exactly one gate. A new tidy asset
must be added to `jev_assets.rs` (xtask) and to the crate's `ASSETS`, not dropped
into a template tree.

**Rejected alternative.** Embedding the pi/codex template copies instead of
`templates/jev/`: that would keep three identical embedded copies of the same 50 KB
bundle in the binary.

## DEC-345: Jev assistance for hyalo-tidy is opt-in, read-only and receipt-owned (2026-10-04)

**Decision.** The optional Jev classifier ([[iterations/iteration-299-jev-helper]],
[[iterations/iteration-300-jev-tidy-integration]]) ships as two auxiliary assets of
the `hyalo-tidy` skill — the bundled helper `scripts/jev.mjs` (built from `npm/jev`)
and its instructions `references/jev.md` — under these rules:

- **Opt-in per session.** Only an explicit user request for Jev in the current tidy
  session enables it. An environment `TYPESAFE_API_KEY`, a repository file or a
  configuration value never grants consent, and enablement is never persisted.
- **Network only behind `--allow-network` plus a key.** `prepare` and `check` are
  local; only `ask --allow-network` contacts the fixed endpoint
  (`https://api.typesafe.ai/v1/systemone`, pinned model) with the key inherited from
  the environment. SDK environment defaults cannot redirect requests or enable body
  logging, and the hyalo child processes the helper spawns inherit no `TYPESAFE_*`
  variable (stripped case-insensitively, since Windows names are).
- **No write path in the helper.** It calls only read-only hyalo commands and prints
  suggestions; every repair goes through `hyalo set`/`hyalo mv` previews and the
  user's existing authorization. Jev-assisted runs omit `--index` and create no
  caches or configuration.
- **Explicit outcomes and exit codes.** 0 valid results (possibly with deferrals),
  1 unavailable credentials or service, 2 invalid input or protocol — including a
  policy type `[schema.types]` does not declare and a non-native `--hyalo` path.
  Oversized, empty, excluded or unreadable inputs defer with a named reason; nothing
  is silently truncated. Unknown additive fields in a provider response are ignored
  while known fields are still validated.
- **Receipt-owned installation.** `hyalo init --claude`/`--codex` install the two
  assets next to the tidy skill and record their exact content in
  `.hyalo-jev-assets.json`; upgrade replaces only receipt-owned bytes, a user-modified
  file is preserved, and `hyalo deinit` removes only what the receipt owns. Pi uses its
  existing manifest receipts for the same files.

**Why.** The helper sends document text to a third-party service. Consent must be an
act of the user in the session, not a side effect of a key being present, and the
classifier must never be able to change the vault on its own: suggestions are
advisory and the deterministic hyalo commands stay the only write path. Receipts
let upgrades and `deinit` touch only bytes hyalo wrote.

**Consequences.** Ordinary tidy needs no JavaScript runtime or network access. The
only embedded copies are `crates/hyalo-cli/templates/jev/jev.{md,mjs}`, kept identical
to every shipped copy by `check-jev-assets` (DEC-344). A provider envelope change that
alters known fields still needs a helper release.

**Rejected alternative.** Enabling Jev whenever `TYPESAFE_API_KEY` is set: a key in a
shell profile would silently send vault contents off-machine.

## DEC-346: `check-jq-recipes` reads every document a reader copies commands from (2026-10-04)

**Decision.** The `check-jq-recipes` gate, which executes every backticked or
fenced `hyalo … --jq '…'` command, now reads `README.md`, the root `CLAUDE.md`,
`docs/*.md` and `hyalo-knowledgebase/docs/*.md` in addition to the shipped
templates, the Pi skills and `.claude/CLAUDE.md`. It also refuses a recipe whose
`--jq` filter reads `.hints`: `--jq` computes no hints (DEC-313), so such a
recipe runs cleanly and silently answers `[]`, which executing it can never
catch. The existing refusals — a mutating recipe without `--dry-run`, any
recipe with `--apply` — apply to the new documents too.

**Why.** [[reviews/codebase-review-2026-10-03]] found
`docs/configuration.md` teaching `--jq '[.hints[] | select(.writes | not) | .cmd]'`,
which always returns `[]`; it survived because `docs/` was outside the gate,
and it would have survived inside it too, because the recipe exits 0. Coverage
and the `.hints` check close both halves ([[iterations/iteration-308-docs-drift]]).

**Consequences.** The gate now runs 47 recipes;
`madr toc` stays reported as not exercisable in this vault. Plain, non-`--jq`
examples are still not checked: user docs keep `--dry-run` on mutating
examples by convention, and skills legitimately instruct agents to write.

**Rejected alternative.** Checking every mutating `hyalo` line for
`--dry-run`: 40 lines across the skills and the README match, most of them
skill instructions that are meant to write.

## DEC-347: The `.claude/CLAUDE.md` claims paragraph is the canonical behaviour summary (2026-10-04)

**Decision.** The managed block of `.claude/CLAUDE.md` (between
`<!-- hyalo:start -->` and `<!-- hyalo:end -->`) is the canonical summary of
behaviour decisions. `crates/hyalo-cli/templates/rule-knowledgebase.md` and the
pitfalls section of `crates/hyalo-cli/templates/skill-hyalo.md` restate parts
of it for agents; a PR that changes a claim edits all three. The Pi and Codex
skills follow when they carry the claim, and `docs/releasing.md` lists every
hand-maintained documentation surface with the gate that protects it.

**Why.** The review found two false claims (`required` semantics and the
snapshot format version) that had been corrected or never written in one copy
and stayed wrong in the others. No gate compares these texts with each other:
the Pi and Codex copies are gated only against their vendored twins.

**Consequences.** Documentation-only; no new gate. A future gate that diffs
claims across the three texts would need a machine-readable claim format,
which this decision does not introduce.

**Rejected alternative.** Generating the rule and the skill pitfalls from the
claims paragraph: the three texts address different readers and differ in
length by design.

**Amended 2026-12-13 (prompt audit).** The knowledgebase rule is no longer one
of the copies. It loads into every session that touches a vault file in every
project that ran `init --claude`, and restating each claim there had grown it
to 60 KB of decision ids, iteration numbers and benchmark figures. It now holds
command guidance and behaviour that surprises an agent, in present tense; it
changes only when a command, default or exit code it states changes. Claims
stay in the claims paragraph and the skill's pitfalls; details live in
`--help` and this log.

**Amended 2026-12-13 (prompt audit), location.** The claims paragraph now sits
directly below the `<!-- hyalo:end -->` marker rather than inside it: `init
--claude` regenerates the marked block from its three-line template, so text
inside the markers did not survive a rerun.

## DEC-348: A wikilink's inner text is read from the original line (2026-10-04)

**Decision.** The scanner still blanks inline code spans before it looks for
links, and that cleaned line still decides *whether* a wikilink exists: a
`[[x]]` inside a code span is never a link, and a span that opens inside the
brackets and closes after them hides the `]]`. The text between `[[` and
`]]` (target, `#fragment`, `|alias`) is now read from the original line at the
same byte offsets, as markdown link labels already were. This covers
`[[note#…]]`, `![[…]]`, same-file `[[#…]]` anchors, the span parser used by
`mv` and `links fix`, the fragment-span parser used by anchor repair, and the
lint and section-index visitors, which previously passed only the cleaned
line.

**Why.** The decision log's own headings carry inline code
(``## DEC-068: `links auto --no-first-only` ships …``). A link to one
reached resolution as `DEC-068:                              ships …` and
matched no heading, while the `suggested_fragment` hyalo offered for a broken
`#DEC-068` carried the backticks, so following hyalo's suggestion produced
another broken link. GitHub-style slug generation was not involved: a
markdown link with the slug `#dec-068-links-auto---no-first-only-ships-…`
already resolved.

**Consequences.** Whole-vault `hyalo lint --strict` exits 0 again: the 23
bare `#DEC-NNN` anchors in the knowledgebase were rewritten to the full
heading text, in the body and in one `related:` frontmatter value. A
wikilink containing `]]` inside a code span between its brackets keeps its
pathological target; no real vault writes one.

**Rejected alternative.** Resolving the bare `#DEC-NNN` prefix as a heading
match: Obsidian does not, and DEC-268 already reports the unique heading it
prefixes as `suggested_fragment`.

## DEC-349: `summary` counts gitignore drops in the walk that finds the files (2026-10-04)

**Decision.** `discovery::discover_files_counting_gitignored` returns the
vault's file list and the number of `.md` files the VCS ignore sources hide,
from one directory walk where the layout allows it. The walk runs with the
`ignore` crate's VCS rules disabled. `ignore_classify::PreknownIgnores` ports
the crate's precedence (`ignore::dir::Ignore::matched_ignore`) for the
sources known before the walk starts: the vault root's `.ignore`,
`.gitignore` and `.git/info/exclude`, the same three in every ancestor
(matched against the canonical absolute path exactly as the crate rebases
it), and git's global excludes rooted at the working directory. Each entry is
classified as the crate would: an ignored `.md` file is counted, an ignored
directory is pruned and its `.md` files are counted by a walk of that subtree
alone, and a `!negation` still beats the hidden filter. `summary` (disk scan)
calls it once before resolving its index and memoizes the list, so the
file collection and the case-insensitive link index reuse it.
`create-index` calls it without the memo. `summary --index` still reads the
count from the snapshot header (DEC-342).

**Why.** Iteration 306's counting walk cost MDN's disk summary 1.55 s to
1.70 s, paid even by a vault with no ignore file, and an existence check
cannot avoid it: MDN sits inside a repository whose root `.gitignore`
applies to every directory. The disk summary also walked a further time for
its link index. Measured on `files/en-us`, release build, best of three:

| | before | after |
|---|---|---|
| `summary` (disk) | 1.75 s | 1.04 s |
| `create-index` | 2.95 s | 2.64 s |

The JSON output of both `summary` runs is byte-identical, on MDN and on this
knowledgebase.

**Consequences.** The port covers only levels whose rules are fixed before
the walk. A nested `.gitignore`, `.ignore`, `.git` or `.jj` below the root is
seen while the walk is already classifying its siblings, so the file set then
comes from the crate's rules-enabled walk and the first pass supplies the
rules-disabled side of the count, two walks as before. A `.jj` directory or
a `.git` worktree file at the root or above takes the crate route up front.
Every other command still discovers files through the crate alone, but
`create-index` takes its file **set** from the port, so every `--index`
command depends on it indirectly. The `ignore` crate is therefore pinned to
`=0.4.33` (since amended below) in `Cargo.toml` and ignored by Dependabot: a bump must come with a
review of the private precedence logic this port mirrors. Unit
tests compare the file list and the count with the crate's two-walk result
for root, ancestor, `.ignore`-only, whitelist-beats-hidden, nested, `.jj`
and relative-root layouts.

**Rejected alternatives.** Skipping the second walk when no ignore file
exists: correct, but MDN and any vault inside a repository would still pay
it. Running the second walk concurrently with parsing: it competes with the
scan for the same cores and kernel time. Using the port for every command:
it would make every command's file set depend on it, for no gain outside
`summary` and `create-index`.

**Amendment (2026-11-05, dependency sweep): `ignore` is now `=0.4.34`.**
The 0.4.33..0.4.34 diff was read against `ignore_classify.rs`. The precedence
the port mirrors (`matched_ignore`, the parents' `has_git`) is unchanged for
hyalo's configuration, where `git_ignore` and `git_exclude` are always toggled
together: the release only skips absolute-parent rewriting when no parent has
rules, adds an incremental-walk cache, and probes `.git/info/exclude` in a case
that is a no-op under `require_git = true`. One change does reach behaviour:
`pathutil::file_name` no longer returns `None` for a name that ends in `.`, so
on Unix `.drafts.` is now a hidden name where 0.4.33 let it through. The port
already hid it, so the bump closes a split in which the crate's walk (`find`,
`lint`) and the port (`summary`, `--index`) disagreed; a differential test pins
it (`counting_walk_matches_crate_for_hidden_names_ending_in_a_dot`). Windows
is unaffected. The next bump starts from 0.4.34.

## DEC-350: serde-saphyr 1.x, with integer resolution and quoting hyalo owns (2026-10-04)

**Decision.** hyalo uses serde-saphyr 1.3 and owns two rules that the crate
changed:

1. **Leading-zero integers.** `frontmatter::parse_yaml_map` (and
   `parse_yaml_value`) parse with `hyalo_options()` into `serde_json::Value`.
   If the result holds no integral float, it is returned as is. Otherwise the
   block is parsed again into a node type whose children are
   `serde_saphyr::Spanned`. Each integral float's source text, read through
   its byte span, goes to `resolve_core_int`, which accepts YAML 1.2 core
   `[-+]?[0-9]+`. A match becomes that integer (`01234` → 1234). Anything
   else, including a value outside `i64`/`u64`, stays the float the parser
   produced. Quoted scalars are strings before this rule runs, a written
   `12.0` stays a float, and so does an explicitly tagged `!!float 1`: a
   scalar whose span follows a tag is never re-resolved (`follows_tag`). Every frontmatter parse goes through these two
   functions, never through `serde_saphyr::from_str*` directly.
2. **Quoting on write.** `hyalo_serializer_options_for` turns on `yaml_12`,
   so 1.x does not quote what Obsidian writes plain (`2026-01-01`, `12:30`).
   The `%YAML 1.2` header that mode emits is stripped. `emit_map` /
   `emit_seq` wrap each single-line string that 0.0.23 quoted and 1.x
   would write plain in `serde_saphyr::DoubleQuoted`: a YAML 1.1 boolean
   spelling (`yes`, `off`, `y`), a `#` that does not start a comment
   (`a#b`, `C#`), and a digit run with underscores (`1_000`). Under
   `quote_all` nothing is wrapped. serde-saphyr's key emitter ignores that
   wrapper, so `requote_legacy_keys` puts the quotes back on such keys
   (`"yes": v`, `"on":`, `"C#":`) at every depth, because a YAML 1.1 reader
   (PyYAML, go-yaml v2, Jekyll) takes a plain `on:` for the boolean key
   `true`. It rewrites only key lines outside block scalars, and it keeps the
   rewrite only if parsing it back gives the same value.

The options set every field 1.x added. `emit_comments: false` validates
comments without buffering them, so the 32-event comment lookahead
(`max_buffered_comment_events`) cannot reject a list under a long comment run
and comments stay out of `max_events`. `reject_non_finite_typeless_float:
false` keeps the `.nan` / `.inf` / `-.inf` string fallback. The other new
fields keep their defaults, and the seven existing limits are unchanged. The
iteration file holds the field-by-field table.

**Why.** The 0.0.23 pin was unmaintained, and the dependency refresh had to
skip it (PR #361). 1.x refuses a leading-zero decimal as an integer
(`parse_scalars.rs`: "Yaml 1.2 forbids decimal integer literals starting with
zero"), so the value falls through to the float pattern. That rule belongs to
YAML 1.2's JSON schema. The core schema, which Obsidian follows, reads
`01234` as an integer and checks integers before floats. 1.x has no option,
resolver callback or tag hook for this. `legacy_octal_numbers` reads base 8,
and no upstream issue exists. `Spanned` byte offsets are the one way the
crate exposes a scalar's text to a typeless consumer.

The slow path runs only for a block whose fast parse produced an integral
float, and no block in the repo vault, MDN `files/en-us`, the Obsidian Hub
or kepano-obsidian takes it. Measured in a scratch crate on frontmatter
blocks alone (release, best of three): MDN 78.5 ms → 86.6 ms, Obsidian Hub
26.4 ms → 30.7 ms. The same parse through `Spanned` every time took
183.6 ms. End to end the cost does not show: `summary` on MDN 1.043 s →
1.033 s, `find --fields properties --limit 0` on MDN 524 ms → 493 ms (mean of
five, user time 450 → 476 ms), `summary` on this vault 54.1 → 53.6 ms. The
`summary`, `properties`, `types list`, `lint --strict` and
`find --fields properties,tags --limit 0` JSON is byte-identical on this
vault and the Obsidian Hub. On MDN only the four `NaN`/`Infinity` titles
below differ. A differential harness serialized 58 023 distinct strings
(every key and string value in those corpora plus synthetic edge cases) in
value, list-item and key position under each option set hyalo uses, and
21 469 whole frontmatter maps, through 0.0.23 and through `emit_map`. Every
whole map is byte-identical. The string differences are the changes listed
under Consequences.

**Consequences.** Accepted 1.x behaviour changes, each pinned by a test in
`frontmatter::tests`:

- The plain words `NaN`, `Infinity`, `-Infinity`, `inf` and `nan` are read
  as written. 0.0.23 parsed them with Rust's float grammar and reported
  `".nan"` / `".inf"`, which corrupted four MDN titles. Only `.nan`, `.inf`
  and their case variants are special in YAML 1.2.
- A tab after a colon and an explicit tag on a quoted scalar (`!!int '5'`)
  parse. Both used to make the block unparsable.
- Integer keys are compared by value: `0xB:` and `11:` in one mapping are a
  duplicate key. Leading-zero spellings are not integers there, so `01:` and
  `1:` stay distinct.
- The emitter quotes `---`, `...`, `--- x`, `0X1F` and a `<<` key. 0.0.23
  wrote them plain, but a plain `---:` key opens a new document, a plain
  `<<:` key is a merge key, and a plain `0X1F` reads back as 31. So
  `set k=0X1F` now stores the string it was given.
- `!!float 1` parses as 1.0. 0.0.23 refused it.

`Options`, `Budget` and `SerializerOptions` are `#[non_exhaustive]` in 1.x,
so they are built by assigning fields on `default()`. The `serde-saphyr`
Dependabot ignore is removed. A future bump must keep the pins in
`frontmatter::tests` and `frontmatter::parse::yaml_tests` green. If upstream
ever resolves leading-zero decimals as core integers (an option or a fix),
the slow path becomes dead code and can go.

**Rejected alternatives.** Parsing with `saphyr-parser` / `granit-parser`
events and building the tree in hyalo: every budget, duplicate-key check and
error message would move into hyalo, and the serde-saphyr emitter would stay
anyway. `serde_norway`: no release since 2024-12, `unsafe` C-port parser,
only a recursion limit, and a different emitter. `yaml-rust2`: no resource
budgets, silent last-wins on duplicate keys, and it accepts kepano-obsidian's
`{{date}}` templates that every other parser rejects. Staying on 0.0.23: an
unmaintained pin that keeps the `NaN` corruption. Always parsing through
`Spanned`: 2.1× the parse cost for a rule that almost no block needs.

## DEC-351: a wikilink anchor fix writes the heading text; a markdown anchor fix keeps the GFM slug (2026-10-04)

**Decision.** `links fix`'s fragment-only repair (`anchor_fix::plan_anchor_fixes_filtered`)
chooses what to write by the link's own syntax, not by one shared slug:

- A **wikilink** fragment (`[[note#frag]]`, including a same-file
  `[[#frag]]`) is rewritten to the matching heading's exact text —
  `[[note#Deploy Steps]]` with a numbered heading `## 3. Deploy Steps` becomes
  `[[note#3. Deploy Steps]]`.
- A **markdown** fragment (`[t](note.md#frag)`, including `(#frag)`) keeps
  the GFM slug, as before — `3-deploy-steps`.

Both are computed by one shared function, `fragment_for_kind(kind, heading,
slug)`, called from both the planning pass and the publication pass's
pre-write revalidation, so the two can never choose differently for the same
candidate. `AnchorFixPlan` carries the link's `kind` (internal, not
serialized) to make this possible; the JSON `new_fragment` field is whichever
of the two the kind selected, and `heading` keeps the full heading text
either way, for display.

**Why.** Obsidian resolves a wikilink fragment by matching it against a
heading's literal text — never a GitHub-flavoured slug. The anchor repair
wrote the slug for every fragment regardless of syntax, so `links fix --apply`
turned a hyalo-visible broken anchor into an Obsidian-visible one in every
vault where it ran (dogfood BUG-1, HIGH). Fixing only the planner and not the
publication pass's revalidation surfaced a second, latent bug: that pass
re-ran `numbered_heading_repair` and compared its raw slug against
`plan.new_fragment` — which is heading text for a wikilink — so every
wikilink anchor fix would have deferred as "target headings changed" even
when nothing had. Routing both passes through the same `fragment_for_kind`
closes that gap structurally rather than by inspection.

**Where:** `anchor_fix::{AnchorFixPlan, fragment_for_kind, plan_anchor_fixes_filtered,
apply_anchor_fixes_with_executor}`. See
[[iterations/iteration-311-link-repair-and-graph-parity]].

### DEC-351 addendum: a heading containing `#` or `^` defers the wikilink fix (2026-10-05)

A numbered heading can itself contain a literal `#` (`## 1. C# basics`) or
`^` (`## 7. Caret ^ thing`). Writing either verbatim into a wikilink
fragment produces `[[note#1. C# basics]]` or `[[note#7. Caret ^ thing]]`:
hyalo's own matcher resolves both (the fragment text equals the heading
text), but Obsidian's *parser* gives both characters special meaning inside
a wikilink — `#` separates a nested-heading path (`[[note#H1#H2]]`,
DEC-311) and `^` introduces a block reference (`[[note^block-id]]`) — so
Obsidian would not read either fragment as the single heading string hyalo
intended. The fix now defers such a heading rather than writing it,
naming the offending character in the reason
(`anchor_fix::plan_anchor_fixes_filtered`); the markdown form is unaffected
because a GFM slug never contains `#` or `^` (punctuation is stripped
before slugification). Rejected: stripping the character the way Obsidian's
suggester might — there is no single, unambiguous rewrite (does `C#`
become `C` or `C-sharp`?), and a silent rewrite of the author's own heading
text is a bigger surprise than leaving the link to be fixed by hand.

## DEC-352: `mv` rewrites a bare attachment/embed link that resolves to a real file, and the vault-wide fallback stays (2026-10-04)

**Decision.** `mv`'s outbound rewriter (`link_rewrite::plan_outbound_rewrites`
/ `plan_outbound_rewrites_batch`) now rebases a bare relative attachment or
embed target — `[img](img.png)`, `![embed](img.png)`, `[cfg](.gitignore)` —
on a cross-directory move, exactly like it already did for a `.md` sibling.
The classifier (`classify_outbound_target`, renamed from
`should_rewrite_outbound_target`) still treats a bare token with no path
separator and no `.md` suffix as text-ambiguous (`OutboundTargetKind::BareUnknown`,
formerly a flat `false`) — it genuinely cannot tell `img.png` apart from a
plain wikilink-style label on the target string alone — but the caller now
resolves a `BareUnknown` target against the **filesystem**, relative to the
moving file's own directory, and only proceeds when a real file is there.
A separate, pre-existing bug blocked even this: the span extractor
(`links::extract_link_spans_with_original`) dropped CommonMark image syntax
(`![alt](dest)`) entirely, so `mv` never saw an embed's destination at all,
regardless of this fix. Images are now captured (`span.link.embed = true`,
`span.full_start` restored to the `!`), read-only resolution (`find`, `links
fix`) is unaffected since it already used a separate extractor.

This is the single-file move's *own outbound* rewrite only. It does not touch
how a bare attachment target is **resolved on read** — `find`,
`backlinks`, and `links fix`'s own classification still resolve a bare
attachment name vault-wide via the existing fallback (`resolve_attachment_from_source`),
unchanged.

**Rejected: narrowing the vault-wide attachment-resolution fallback itself.**
The dogfood report's second half asked whether `find --file sub/e.md --fields
links` reporting `img.png -> img.png attachment` (resolving the bare name
from any directory) should be narrowed so a stale, unrewritten relative
reference would show up broken instead of silently working. Rejected: this
*is* how Obsidian resolves `![[img.png]]`-style attachment references — a
bare name matches uniquely across the vault when the relative path does not
first resolve. Narrowing it would make hyalo disagree with the editor the
vault is written for, trading one kind of silent wrongness (a stale
relative path happens to still "work") for another (a live relative
reference the editor opens fine is reported broken by hyalo). The actual
bug was that `mv` never *wrote* the rebased relative path in the first
place; fixing that removes the scenario the narrowing would have been
compensating for. The fallback itself is correct Obsidian semantics and
stays exactly as it was.

**Where:** `link_rewrite::{classify_outbound_target, OutboundTargetKind,
plan_outbound_rewrites, plan_outbound_rewrites_batch}`,
`links::extract_link_spans_with_original`. See
[[iterations/iteration-311-link-repair-and-graph-parity]].

### DEC-318 addendum: `summary.links.broken` folds in `alias_fixes` too (2026-10-04)

`summary`'s link-health count (`LinkHealthSummary.broken`) was
`report.broken.len() + report.ambiguous.len()`, omitting
`report.alias_fixes` — the bucket a bare `[[alias]]` link lands in under
DEC-308's default `aliases = false` (broken as Obsidian renders it, but with
an exact rewrite `links fix` can plan). `find --broken-links` and HYALO006
already counted it (both classify directly from `LinkResolution::Broken`,
which alias resolution never escapes in that mode), so on the Obsidian Hub
`summary` reported `154` while the other two reported `162` — the same eight
alias links, present everywhere except the one place DEC-318 was supposed to
guarantee parity. `summary.links.broken` now adds `report.alias_fixes.len()`,
restoring the "one answer" DEC-318 promised: all three surfaces report `162`
on the Obsidian Hub. `summary.orphans`/`dead_ends` are unaffected — a bare
alias link was never a graph edge in either count, consistent with every
other broken link.

**Where:** `commands::summary` (the `link_health` block). See
[[iterations/iteration-311-link-repair-and-graph-parity]].

## DEC-353: an explicit HTML anchor (`<a id>`, `<a name>`, `<hN id>`) is a valid fragment target (2026-10-04)

**Decision.** A link fragment now resolves against two things in the target
document, not just its ATX headings: `anchor::fragment_matches_headings_or_explicit_anchors`
also checks the file's explicit HTML anchor ids/names — `<a id="x"></a>`,
`<a name="x"></a>`, `<h1 id="x">`…`<h6 id="x">` — matched **byte-for-byte**
against the `id`/`name` attribute value. This is deliberately not the
heading matcher's case-insensitive, slug-folding comparison: an HTML `id` is
a literal identifier a browser resolves exactly, not prose. Every
anchor-resolution surface takes the combined check: `find --broken-links`
(including same-file anchors), HYALO008, and `links fix`'s broken-anchor
count and deferral planning (an explicit anchor is never offered a numbered-
heading "repair" — it already resolves, so it is simply not broken).

An `IndexEntry` grows one field, `explicit_anchor_ids: Vec<String>`,
collected by a new `ExplicitAnchorScanner` visitor run alongside the
existing `SectionScanner` during `create-index` and every disk scan.
**Snapshot format bumps to v5** (`SNAPSHOT_FORMAT_VERSION`): a v4 snapshot
is refused and rebuilt from scratch, exactly like iteration 304's v4 bump
for tokenizer v4. A defaulted, skipped-when-empty field was considered and
rejected — `create-index` is *incremental* (DEC-339): an entry whose
on-disk `(size, mtime)` has not changed since the last snapshot is reused
verbatim, never re-scanned, so a v4-snapshot entry would keep reporting
`explicit_anchor_ids: []` forever even after upgrading the binary, no
matter how many times `create-index` ran afterward. That is exactly the
silent staleness DEC-339 and DEC-302 exist to rule out: `summary --index`
would under-report `broken_anchors` and `find --broken-links --index`
would call a real `<a id="x">` target broken, with no warning that the
index was ever wrong. `hyalo config` reports the new `snapshot_format_version`
(5); `summary --index` reports the snapshot's own `index_format_version`.

**Why.** GitHub and MDN both let a document name an anchor explicitly,
independent of the heading that happens to render there — `id=` is the
HTML/DOM anchor primitive underneath every rendered heading's own slug.
Three of GitHub Docs' 374 broken anchors in the dogfood sweep were exactly
this: a real, working anchor hyalo reported dead because no heading's slug
matched it. The attribute match stays case-sensitive and un-decoded on
purpose, mirroring how a browser's own fragment navigation behaves (and
unlike the heading matcher, which already has its own, separate
Obsidian-compatible case-folding and slug-equivalence rules — DEC-060/075).
A single-quoted attribute (`<a id='x'>`) is a known, documented gap: every
real-world sample in the dogfood report used double quotes, and the
extraction regex only matches those.

**Rejected: folding the id comparison the way heading slugs are folded.**
HTML's `id`/`name` attributes are case-sensitive identifiers under the spec
and in every browser's fragment-navigation behavior; silently accepting
`#Legacy-Anchor` for an id written `legacy-anchor` would resolve a link
hyalo should report broken, since the browser itself would not scroll there.

**Where:** `anchor::{ExplicitAnchorScanner, explicit_anchor_ids_in_line,
fragment_matches_explicit_anchor, fragment_matches_headings_or_explicit_anchors}`,
`index::{IndexEntry::explicit_anchor_ids, scan_file_anchors, scan_slice_anchors}`,
`hyalo_mdlint::profiles::link::{LinkLintContext, check_broken_anchors}`. See
[[iterations/iteration-311-link-repair-and-graph-parity]].

## DEC-354: wikilink resolution folds Unicode normalisation, not just case (2026-10-04)

**Decision.** `CaseInsensitiveIndex::fold_key` — the one function every path,
stem and alias lookup in the index keys through — now NFC-normalises a
target with any non-ASCII byte before ASCII-lowercasing it, so `[[Café
NFD]]` (precomposed, typed on an ordinary keyboard) resolves a file named
`Café NFD.md` with decomposed accents (the form HFS+/APFS, and some input
methods, actually write to disk), and vice versa. Every caller that keys
through `fold_key` — `insert`, `lookup_unique`, `lookup_stem(_all)`,
`lookup_all`, `insert_aliases`, `lookup_alias(_all)` — gets this for free;
several of those previously bypassed `fold_key` entirely with their own
inline `.to_ascii_lowercase()` and are now routed through it, which is
itself a consistency fix (nothing in this iteration depended on the
divergence).

Two further spots needed the same equivalence so `mv` and `links fix` stay
**unaffected** — no new rewrite proposed, no rename — for a target that
already resolves once normalisation is accounted for:

- `classify_short_form_wikilink`'s bare-stem casing check (`target ==
  canonical_stem`) gained an `|| nfc_equal(target, canonical_stem)` escape,
  so a pure composition difference is `ShortFormValid`, never
  `ShortFormStemMismatch`.
- `classify_link`'s "exact resolution succeeded, check for a casing
  mismatch against the canonical index entry" branch gained the same
  escape. This one matters even where `fold_key` is not consulted at all:
  on a normalisation-insensitive filesystem (APFS, HFS+) the *literal*,
  no-index probe already resolves a precomposed target against a decomposed
  on-disk name — the OS does the folding, not hyalo — so without this
  second escape the case-index cross-check compared the literal probe's
  spelling against the canonical (decomposed) one and reported a spurious
  mismatch, which `links fix` would have "fixed" by rewriting a clean
  wikilink into decomposed Unicode.

`nfc_equal(a, b)` normalises only when either side carries a non-ASCII
byte, does no case-folding of its own, and is shared by both call sites.

**Why.** Obsidian normalises wikilink targets to NFC before resolving them
— consistent with how every modern editor and the DOM itself treat
Unicode text as composition-independent. hyalo's own comparisons were
byte-exact, so a vault with any file carrying decomposed accents (common
after an HFS+ → APFS migration, or when a note was typed on an input
method that composes differently) reported phantom broken links for text
that renders identically and that Obsidian opens without complaint.

**Rejected: folding non-ASCII case too, while touching this code.** Out of
scope for this bug, and a materially bigger change — Unicode case-folding
needs a real case-folding table (`é`/`É` are not an ASCII-range relationship),
not the three-line composition fix this one line of the decision covers.
`É` and `é` still key apart, exactly as before.

**Where:** `case_index::{fold_key, CaseInsensitiveIndex::{insert, lookup_stem,
lookup_stem_all, lookup_all, insert_aliases, lookup_alias, lookup_alias_all}}`,
`discovery::{nfc_equal, classify_short_form_wikilink, classify_link}`. See
[[iterations/iteration-311-link-repair-and-graph-parity]].

## DEC-355: `read --lines` counts from line 1 of the file, not of the body (2026-10-04)

**Decision.** `read --lines A:B` is now file-absolute: `A`/`B` count from the
first line of the file, frontmatter included — the same numbering `find`'s
section hits (`section.line_start`/`line_end`, DEC-334), lint and
`task --line` already use. `read.rs::translate_file_range` converts the
requested file-absolute range into the body-relative slice `read_body_lines`
actually holds (`body_line = file_line - frontmatter_line_count`, clamped to
1). A frontmatter line is a file line like any other: a window that falls
inside the frontmatter block (`--lines 1:2` on a file with a 16-line block)
returns those raw lines, and `--frontmatter --lines 1:2` returns them beside
the parsed frontmatter. Only a window that starts past the end of the file
has nothing to return; that read answers empty content *and* a `-q`-proof
`warn_always` naming the file's line count, instead of a silent empty string
at exit 0.
The companion fix in `find`'s section-hit hint (DEC-334) stops subtracting
the frontmatter offset before emitting its `--lines A:B` suggestion, since
the hint and the command it builds now agree on what "line" means.

**Why.** Every other line-numbered surface in hyalo is file-absolute; only
`--lines` disagreed, silently. Pasting a range straight out of
`find --granularity section` (`(lines 125-135)`) into `read --lines 125:135`
read the wrong 11 lines, 16 lines short on a file with a 16-line frontmatter
block, with no error to say so — `read --lines 999:1000` on a 135-line file
answered `{"content": ""}` at exit 0, indistinguishable from a legitimately
empty section. A reader has no way to recover from a wrong-but-plausible
answer; an out-of-range line window is at least as diagnosable as an
unknown flag.

**Consequences.** `ReadArgs::lines`' `--help` text and the three `task --line`
help blocks (`read`/`toggle`/`set`) no longer describe a numbering
discrepancy that no longer exists. `--lines` combined with `--section` is
file-absolute too (the review of PR #376 caught the first cut leaving it
section-relative): the requested window is intersected with each matched
section's own file-absolute span, so a range copied from a section hit
pastes in unchanged under `--section`, and a window that overlaps none of
the matched sections warns the same way. Disk and `--index` reads are unaffected (the
translation is pure arithmetic over counts both paths already compute).

**Rejected alternatives.** Keep `--lines` body-relative and instead translate
every OTHER surface's line numbers down to body-relative before showing
them to make `read --lines` paste-compatible: rejected because `lint`,
`backlinks` and `task --line` already define the vault's shared, documented
numbering (file-absolute), and changing three established surfaces to fix
one newer one inverts which side should move. Warn instead of erroring on
an out-of-range window: an out-of-range line window is not malformed
input — `--lines 999:1000` is a well-formed request about a file that turns
out to be shorter — so it is DEC-358's `warn_always` treatment, not a parse
error, and the dry/empty answer (`content: ""`, exit 0) stays intact for a
script that only checks the exit code.

## DEC-356: a leading-dash PATTERN names `--` in its own error, never only in `--help` (2026-10-04)

**Amended by DEC-371 (iteration 318):** the tip no longer requires that no PATTERN followed (`find -snapshot index` ran `--section napshot` silently), the argv check stops at `--`, and the tip is `-q`-proof.

**Decision.** `hyalo find '-tag:iteration snapshot'` and `hyalo find
'-snapshot'` are not new failure modes — clap has always read a bare
leading-dash positional as a short-flag cluster (`-t` plus the rest of the
token, or `-s` plus the rest) when no PATTERN was already present on the
command line. What changes is what the two paths that confusion lands on say
once it has happened and PATTERN is `None`: the `--tag` validation error
(`crate::commands::tags::validate_tag`, surfaced from `find/run.rs`) gets a
hint — `"to search for a term starting with '-', write \`hyalo find --
'-term'\`"` — and the `--section`-matched-many-headings warning
(`find/mod.rs`, DEC-333's union-scope note) appends the same sentence to its
own text. Both are conditioned on `pattern.is_none()`: a real `--tag`/
`--section` filter run alongside an actual PATTERN never gets the unrelated
dash hint. `hyalo find '-snapshot'` keeps its existing behaviour (returns
the `--section` match set it was always going to return under clap's own
flag-splitting rule) but now warns with the fix inline, satisfying "either
exits 1 naming `--`, or warns with the `--` form".

**Why.** `--help` has always documented the `--` requirement ("A query
beginning with '-' or '(' must follow '--' …"), but nothing at *runtime*
pointed back at it: the two most common failure shapes — an invalid-tag-name
error with no PATTERN in play, and a `--section` matching an improbably wide
set of files with no PATTERN in play — are both lossy enough (the original
`-snapshot`/`-tag:iteration snapshot` text is gone by the time clap is done
with it) that a reader cannot reconstruct what happened from the error alone.
Both signatures are specific enough that a false positive is very unlikely:
a real multi-heading `--section` match and a real tag-name typo rarely
coincide with an absent PATTERN by chance in the vaults this was checked
against (the project's own knowledgebase, 515 files).

**Consequences.** `why not allow_hyphen_values`: clap's `allow_hyphen_values`
on the PATTERN positional would let `-snapshot` through as a literal
positional value directly, without `--`, but it does so *unconditionally
for every value of every arg whose type allows it on that positional* —
it does not know "this flag was short-flag-split from a dash-leading
token the user actually meant as PATTERN" versus "this flag's short form
really was typed deliberately" (`-s foo` as `--section foo` is common and
correct). Turning it on would silently swallow a *typo'd* short flag into
the pattern instead of erroring, trading one class of silent
misinterpretation for another, and it does not fix `--tag`/`--section`
specifically — every other short flag on `find` would need the same
treatment, each with its own ambiguity. The targeted, after-the-fact hint
only fires in the exact shape this iteration's dogfood report reproduced,
and leaves clap's flag parsing untouched.

**Rejected alternatives.** `allow_hyphen_values` (above). Detecting the
confusion by inspecting raw `std::env::args()` before clap parses: fragile
across every other way `find` can be invoked (a config default, a view,
`--files-from`), and duplicates clap's own tokenisation rules outside clap.
Rejecting any bare leading-dash positional outright before clap sees it:
breaks the documented, valid `hyalo find -- '-draft notes'` form, which
must still work unchanged.

## DEC-357: did-you-mean ranks by Damerau-Levenshtein, corrects every term, and reaches into phrases (2026-10-04)

**Decision.** `Bm25InvertedIndex::suggest` orders candidates by
Damerau-Levenshtein distance (transposition-aware: `snapshto` → `snapshot`
is 1 edit, not the 2 plain Levenshtein counts for two adjacent
substitutions) ascending, then document frequency descending, then
alphabetically for determinism — replacing the old (normalised Levenshtein
descending, Jaro-Winkler descending, docs only as a last-resort tie-break)
order, which let a same-edit-distance typo with more documents but an extra
real transposition outrank the actual correct spelling. The *inclusion*
gate (`close_enough`: Levenshtein ≤ 2 within a length-relative ceiling, or
Jaro-Winkler ≥ 0.85) is unchanged — only the ranking of what passes it.
`corrected_query` now splices in **every** suggested term's top candidate in
one pass (sorted by byte offset, applied left to right against a fresh
string) instead of only the first suggestion's — `ostrch kangroo` now
corrects to `ostrich kangaroo`, not `ostrich kangroo`. And a misspelled word
*inside* a quoted phrase (`"stale indx"`) now gets a suggestion at all:
`Lexeme::Phrase`/`RawNode::Phrase` carry the byte offset of the phrase
content's first character (threaded through `lex()`'s two phrase-reading
sites), and `Compiler::compile`'s `RawNode::Phrase` arm splits the phrase
text on whitespace (`phrase_raw_words`) and registers each simple
single-token word as a `QueryWord` at its absolute span — mirroring what
`Compiler::word()` already did for a plain top-level word — so
`corrected_query` can splice a fix into a phrase exactly as it does outside
one.

In the hint layer, "Try OR instead of AND" (`hints/find.rs`) now checks
`ctx.search_suggestions` (the zero-match-term list `suggest()` produces) and
only offers the OR rewrite when at least one of the query's words is absent
from that list — i.e. at least one word has a chance of matching something;
OR-ing together words that all match nothing still matches nothing. The
corrected-query hint's rebuilt command (`zero_result.rs::rebuild_find_with`)
now also re-appends `--granularity section` when `ctx.section_file_matches`
is `Some` (section mode ran), since that field was never part of
`ActiveFilter` and silently reverted a section-mode zero-result query back
to file mode.

**Why.** All three defects were independently observed on the project's own
vault: `find snapshto` ranked `snapshoton` (a 1-document typo stem) and
`snapshots` ahead of `snapshot` (158 documents) because plain Levenshtein
rates all three "2 edits" and the real signal — that `snapshot` is only a
transposition away — was never computed. `find "ostrch kangroo"` corrected
only `ostrch`, so the hinted command still returned zero results while
`suggestions` plainly carried both fixes — the hint was strictly less
informative than its own payload. `find '"stale indx"'` returned
`suggestions: null` even though `indx` was exactly the kind of one-character
typo the same-query-outside-a-phrase case already handled, because only the
plain-word compile path had ever populated `Compiler.words`.

**Consequences.** The hint layer (`hints/zero_result.rs`'s `0b.` did-you-mean
hint) needed no change at all for the multi-term fix: it already substitutes
the *whole* corrected-query string for the pattern token, so widening
`corrected_query`'s own output was sufficient. Phrase-word suggestions are
scoped to simple single-token words (the same `only.whole.is_none() &&
only.parts.len() == 1` condition `word()` uses) — a hyphenated or
underscored identifier inside a phrase does not get a suggestion, matching
the plain-word behaviour outside phrases. A negated phrase (`-"typo
phrase"`) registers no suggestion, matching a negated plain word.

**Rejected alternatives.** Keep Jaro-Winkler as the primary ranking key and
only add Damerau-Levenshtein as an earlier tie-break: rejected because the
dogfood report's own example shows normalised-Levenshtein-then-Jaro-Winkler
already ties or near-ties on exactly the cases that matter, so a tie-break
addition would not reliably change the outcome — Damerau-Levenshtein needed
to be the *primary* key. Rewriting `corrected_query` to try every
combination of candidates and re-score each rewritten query against the
corpus to pick the "best" overall correction: far more expensive (one BM25
score per combination) for a cosmetic hint whose only contract is "a
plausible single-substitution-per-term fix", which the simple first-candidate
splice already delivers correctly once applied to every term.

## DEC-358: malformed-but-recoverable query input warns; a malformed phrase slop errors (2026-10-04)

**Decision.** `CompiledQuery` carries a `QueryWarnings` struct
(`dangling_operator`, `unterminated_quote`, `clamped_slops: Vec<u32>`,
`misplaced_wildcard_terms: Vec<String>`), populated while lexing and parsing
and exposed via `CompiledQuery::warnings()`. `find`'s dispatch
(`find/mod.rs`) reads it right after compiling the query and emits one
`warn_always` (`-q`-proof, matching the existing `prefix*`-capped and
BM25-low-discriminative warnings' precedent) per populated field:

- **Dangling `OR`** (`a OR` or `OR a`, no operand on one side): flagged in
  `Parser::parse_and` (an `Or` lexeme reached with no left operand — a
  leading or repeated `OR`) and `Parser::parse_or` (the trailing-`OR` break
  path already there, DEC-333) — both already-correct no-ops, now observed.
- **An unterminated `"`**: `read_phrase` returns `(String, bool)` — whether
  it actually found a closing quote — instead of just the phrase text; the
  historical behaviour (run to the end of the query) is unchanged, only
  reported.
- **A clamped `~N`**: `read_slop` returns `(u32, Option<u32>)` — the
  (possibly clamped) slop and, when clamping happened, the value as typed —
  instead of silently `.min()`-ing it away.
- **A misplaced `*`** (`*foo`, `sn*p` — anywhere but the trailing position
  `Compiler::word()`'s prefix branch already owns): flagged in the
  general-word branch of `Compiler::word()`, which is only reached once the
  trailing-`*` prefix branch has already declined the word.

Separately, and as a hard parse **error** rather than a warning: `"a
b"~abc` — a `~` directly after a closing quote followed by a letter — is
rejected before lexing even starts (`has_malformed_phrase_slop`, a
character scan for `"` + `~` + an alphabetic character) with "'~' after a
phrase takes a number of extra words … — not a word", instead of silently
reading slop 0 and lexing `abc` as a brand new word appended after the
phrase.

**Why.** Every one of these four warning cases and the one error case
previously produced a *plausible-looking, wrong* answer with no signal at
all that anything unusual happened: `a OR` matched exactly what `a` alone
matches (OR with an absent operand is exactly AND's identity, so it looks
like "it worked"); an unterminated `"snapshot` silently ran to end-of-query,
which is "probably fine" until the query has a second intended phrase after
it; `*foo`/`sn*p` tokenise with the `*` dropped as ordinary punctuation,
quietly returning results (or, for `sn*p`, the already-existing zero-result
did-you-mean path) for a search that was never what `*` was meant to
express; `~65` through `~99999999999999999999` clamp to 64 with no sign
anything was adjusted; and `"a b"~abc` is not a stray trailing word, it is
a typo'd slop number whose silent fallback (slop 0, `abc` as a new word)
changes what the query means without saying so.

**Consequences.** `-q` does not suppress any of these (`warn_always`,
matching DEC-333's `prefix*`-cap precedent — malformed input, not routine
noise). The `close_enough` similarity gate inside `suggest()` (DEC-357) is
untouched; `misplaced_wildcard_terms` is populated independently in
`Compiler::word()`, not derived from suggestions. `operator_only` (the
existing "the whole query was boolean keywords" check) and `lex()`'s
signature both changed to thread `QueryWarnings` through; every call site
updated (there was exactly one: `parse_with_stemmers`). `read_slop`'s
digit-overflow handling (saturating `u32` arithmetic, unchanged from before
this DEC) means a slop typed with enough digits to overflow `u32` is
reported clamped from `u32::MAX`, not from the literal (unparseable as
`u32`) string the user typed — truthful, if not pretty. An operator-only
query (`find OR`, `find "and or"`) gets exactly one warning: the more
specific "was interpreted as a boolean operator" one from the empty-BM25-
result check, not the generic dangling-operator one too (review fix) —
`find/mod.rs` skips the latter whenever `query_is_operator_only(pattern)`.

**Note (BUG-10, no new DEC number — review addendum).** `effective_prefixes`
unions the typed `prefix*` expansion with its stem's, instead of trying the
stem only when the raw prefix matched nothing. This is a deliberate
widening of recall, not a narrowly-scoped fix: `organization*` now also
expands through `organ*`'s stem matches, same as `configuration*` through
`configur`'s — any prefix sharing a raw-text match with an unrelated typo
stem now also reaches its own correctly-stemmed family. No query that
matched before matches fewer documents after; some match more. Intended.

**Rejected alternatives.** Reject every dangling `OR`/unterminated
quote/misplaced `*` as a hard parse error instead of warning: rejected
because all four are well-formed, unambiguous queries that already have a
defined (if surprising) meaning under DEC-333's grammar — turning a working
query into an error on every reader who had learned to live with the old
silent behaviour is a bigger compatibility break than the dogfood report
asked for, and the task's own framing ("warn … like bare `OR` does") already
established the precedent. Treating `"a b"~abc` as a warning too (clamp to
slop 0, warn that `~abc` was not a number): rejected because unlike the other
four, the *data* that would be silently discarded here (`abc`, lexed as a
brand new word joined by implicit AND) materially changes which documents
match — a warning a script does not read still leaves it searching for the
word "abc" it never typed as a search term, which is a correctness problem,
not merely a confusing-but-harmless one.

## DEC-359: `terms` and the prefix-expansion cap keep joined identifier wholes, for now (2026-10-05)

**Context.** DEC-336's identifier splitting indexes an identifier
(`getUserName`, `get-user-name`) as its joined whole plus its parts, so a
query for `user` finds it. The joined whole is itself a dictionary term —
`hyalo terms` lists it, and `prefix*` expansion (`expand_prefix`,
`capped_prefixes`) counts it toward the 256-term cap exactly like any
ordinary word. On a corpus whose filenames or slugs feed the identifier
splitter (GitHub Docs: `workflow-syntax-for-github-actions` →
`workflowsyntaxforgithubact`, 66 docs after the stemmer trims the trailing
`ions`), `hyalo terms` surfaces strings nobody would ever type, and they
occupy slots a genuinely useful `prefix*` expansion could have used.

**Decision.** Won't filter this iteration. Joined wholes stay in `terms`
output and the prefix-expansion cap exactly as DEC-336 left them.

**Why.** `Bm25InvertedIndex::postings` stores flat term strings with no
provenance — nothing records whether a given stemmed token was pushed as a
plain word, an identifier's whole, or one of its parts; `tokenize_word`
knows this at tokenization time but `tokenize_into` immediately flattens
the distinction away into one `Vec<String>`. Correctly reconstructing it at
query time would mean threading a per-token "is this a joined whole" flag
through `DocTokens`/`PreTokenizedInput` into the persisted BM25 section —
a snapshot-format change, on the heels of iteration 311's v4→v5 bump for
`explicit_anchor_ids` (DEC-353) and iteration 304's v3→v4 bump for the
tokenizer itself (DEC-336). A heuristic at display time (e.g. "unusually
long, strip it") was considered and rejected: it cannot reliably
distinguish a joined whole from a genuinely long single word without
re-deriving the original (lost) word boundaries, and a wrong guess either
hides a real term from `hyalo terms` or lets through exactly the noise
this DEC exists to document. Given the iteration's bug list is BUG-7/
BUG-8/UX-5 — none of which this blocks — a cosmetic listing-noise and a
soft recall-ceiling issue does not justify another format bump.

**Consequences.** `hyalo terms` and `prefix*` continue to surface joined
wholes; a corpus whose filenames look like GitHub Docs' will see them.
Matching is unaffected either way — the steer for this iteration was keep
them searchable regardless, which was already true and stays true.

**Revisit when.** A future snapshot-format bump (for an unrelated reason)
is the natural point to add per-term provenance and hide joined wholes
from `terms`/the prefix cap without paying for a bump that exists only for
this.

## DEC-360: a `[search] code_blocks` mismatch refuses the snapshot outright, like an old format version (2026-10-05)

**Context.** [[dogfood-results/dogfood-v0250-pre-search-roadmap-2026-10-04]]
(BUG-8) found that an index built under one `[search] code_blocks` setting
and queried under the other fell back to a disk scan with **no message at
all** — `Bm25InvertedIndex::is_current()` silently returned `false` deep
inside `find`'s scoring path, and `summary --index` had no field that
could ever show the mismatch (`code_blocks` did not exist on `VaultSummary`
before this iteration). The companion BUG-7 found that the sibling
old-format-version refusal (`!idx.format_is_current()`) went through
`crate::warn::warn` rather than `crate::warn::warn_always`, so `-q`
silenced the one diagnostic a scripted caller had.

**Decision.** `run.rs`'s snapshot-loading match now checks the loaded
snapshot's own `[search] code_blocks` (read from its persisted BM25
section's `skip_code_blocks()`) against the current config's effective
setting *before* the snapshot is handed to any command — in the same place,
and exactly like, the existing format-version check. A mismatch discards
the snapshot (the run falls back to a full disk scan, consistent with
`code_blocks` the config actually asks for) and emits one `warn_always`
naming both settings (`"index was built with [search] code_blocks = \"X\",
this run's config says \"Y\""). The format-version refusal a few lines
above it is changed from `warn` to `warn_always` for the same reason BUG-7
names. Both refusals now capture the discarded snapshot's own format
version (and, for the `code_blocks` case, its own `code_blocks` setting)
into a small `RefusedIndexInfo` carried on `CommandContext`, so `summary
--index` can report `index_format_version`, `code_blocks` and a `source`
(`"index"` | `"disk"`) field even on a refusal — previously
`index_format_version` silently read back `null` the moment the snapshot
was discarded, because by then `summary` was looking at a fresh
`ScannedIndex`, whose `snapshot_format_version()` is always `None`.

**Why.** A mismatch here is not cosmetic: `[search] code_blocks = "skip"`
removes fenced-code text from the corpus, scores and snippets entirely —
an index built the other way answers a materially different question, the
same severity DEC-336 already treats a wrong tokenizer version as. Letting
it fall back silently is strictly worse than an old-format refusal:
at least the old-format case always warned (just not under `-q`); the
`code_blocks` case warned never, under any flag. Treating the two the same
way — discard, name both values, `warn_always` — keeps one mental model
for "why did my `--index` query not use the index" instead of two.

**Consequences.** A `[search] code_blocks` mismatch now costs a full disk
scan on every affected query, same as an old-format snapshot already did;
there was no cheaper correct answer available (the snapshot's code_blocks
setting is unrelated to its format version, so `create-index` already
treats a `code_blocks` change as one of the conditions that forces a full
rebuild — DEC-339 — not an incremental patch). `summary`'s `VaultSummary`
gains two new optional JSON fields, `code_blocks` and `source`, gated on
whether `--index`/`--index-file` was given at all so a plain disk-only
`summary` keeps its pre-iter-313 shape exactly. The compact text renderer's
key-signature matcher (`is_vault_summary_signature`) switched from an
enumerated list of exact signatures to a required-keys-plus-allowed-
optionals check, because the `schema` × {absent, source-only,
format-version+source, all-three} combinations the two new fields produce
(eight total with `schema`) made the enumeration unmaintainable one field
sooner than this one.

**Rejected alternative.** Keep the silent disk fallback and only add the
`summary --index` reporting fields: rejected because it leaves `find`,
`links fix` and every other `--index` command answering from a different
`code_blocks` setting than the one that was configured, with the mismatch
visible only to a caller who happens to run `summary --index` afterward
and compare two fields by hand.

**Amendment (PR #379 review).** The mismatch check as first shipped read
`idx.bm25_index().map(Bm25InvertedIndex::skip_code_blocks)` — calling
`bm25_index()` at all forces the BM25 section's lazy decode, and this
check runs on every `--index` load regardless of whether the command ever
touches BM25 otherwise. Measured on MDN: `summary --index` 0.46 s → 0.85 s,
`tags --index` 0.35 s → 0.72 s, `properties --index` 0.36 s → 0.73 s,
`find --property status=draft --index` 0.35 s → 0.73 s — roughly doubling
every one of them, none of which score anything. Fixed by moving the
setting itself onto the header: `SnapshotHeader.skip_code_blocks: bool`,
written from `crate::bm25::search_settings().skip_code_blocks` at save
time (cheap — an in-memory bool, no decode involved on the *write* side)
and read back through a plain `SnapshotIndex::skip_code_blocks()` header
accessor. This is a wire-format addition, so the snapshot format bumps
again, v6 → **v7** (third bump this calendar week, after iteration 311's
v4→v5 and iteration 314's v5→v6 — each for an unrelated, independently
necessary reason; DEC-339's incremental reuse is exactly why none of them
can be skipped: a v6 entry reused verbatim by `create-index` would never
pick up this field any other way). Re-measured after the fix: all four
back to 0.32-0.45 s, within noise of the pre-regression baseline.

**Context.** [[dogfood-results/dogfood-v0250-pre-search-roadmap-2026-10-04]]
(UX-10) measured `create-index --force` (4.07 s) as slower than
`rm .hyalo-index && create-index` (3.12 s) on MDN, and separately noted
that a `create-index` rerun with nothing changed at all still rewrote the
whole 141 MB snapshot (1.8-4.6 s measured) for byte content that would
come out identical.

**Decision, part one (confirmed, not changed).** `--force` already never
loads the previous snapshot before discarding it: `let mut previous = if
force || !replacing_existing { None } else { SnapshotIndex::load_for_reuse
(...) ... }` short-circuits on `force` before any read of the old file.
The dogfood timing difference was not a load-then-discard cost — there is
none — it was ordinary measurement noise between two runs that do the same
amount of work (a full re-scan and re-tokenize either way). No code change
was needed for this half; it is recorded here because the task explicitly
asked the question and the answer is "already true," not "unknown."

**Decision, part two (new).** `create_index` now computes `reused ==
file_count && removed == 0 && !rebuilt` (every entry was reused verbatim,
nothing on disk was removed, and reuse actually happened rather than a
from-scratch build) plus an equality check on the freshly-discovered
attachment list against the previous snapshot's own `attachments()`. When
all of that holds, the run skips `SnapshotIndex::save_with_attachments_
observed` entirely and reports `results.written: false` with a `note`
explaining the skip, instead of writing the same bytes back under a new
`created_at`/`pid` header.

**Why.** A `create-index` rerun against an unchanged vault is common — a
CI job, a loop calling it defensively before every query — and rewriting
140+ MB of identical content is pure cost: disk I/O, the atomic
temp-file-plus-rename dance, and (iter-277, DEC-317) directory fsync. None
of it changes what a subsequent `--index` query sees, because the content
is unchanged.

**Consequences.** `results.written` is a new field on `create-index`'s
success envelope — `false` only on the exact no-op described above, `true`
otherwise (first build, forced rebuild, any real change, or a changed
attachment list even with zero file-entry changes). The attachment-list
check exists because attachments are discovered independently of the
`reused`/`removed` entry bookkeeping — a new or deleted attachment with no
markdown file touched would otherwise be silently left stale by a "nothing
changed" skip.

**Amendment (PR #379 review): three more cases closed, and a fourth guard
added.** The original check (`reused == file_count && removed == 0`) was
not enough:

- **A file dropped by its own broken frontmatter.** `n2.md`'s frontmatter
  breaks between runs: it is still "discovered" on disk (not `removed`),
  but no longer scannable, so it drops out of `entries` entirely —
  `reused == file_count` stays true because *both* sides shrink together
  (3 notes → 2 reused == 2 `file_count`). Closed by also requiring
  `prev.entries().len() == file_count`: a dropped entry always shrinks
  `file_count` below what the previous snapshot held, which the equality
  above cannot see on its own.
- **A newly unparsable note.** A brand new file with broken frontmatter is
  never `removed` (it was never in the previous snapshot) and does not
  move `reused`/`file_count` at all — reuse only ever covers *old* files.
  The previous header's own `skipped` list has to be compared against this
  run's own skip list, or the new skip is invisible and `summary --index`
  keeps replaying a stale, smaller figure forever. `SnapshotIndex::
  skipped()` is a new public accessor for exactly this comparison.
- **A newly `.ignore`d file.** Adding `ign/x.md` under a fresh `.ignore`
  pattern changes `gitignore_dropped` without moving `reused`, `removed` or
  `file_count` at all — the previous header's own `gitignore_dropped` (and,
  for the `[scan] exclude` analogue, `scan_excluded`/`scan_exclude`) must
  be compared against this run's freshly-computed counts. The original
  entry explicitly declined this ("no public accessor exists... judged not
  worth it"); `scan_excluded()`, `scan_exclude()` and `gitignore_dropped()`
  joined `skipped()` as new `SnapshotIndex` accessors to close it after
  all — the corner case was not as rare as judged, and the accessors cost
  nothing once `skipped()` already existed for the second bullet.
- **A directory that moved and moved back** (`mkdir x; rmdir x`): none of
  the above conditions react to this at all, since no file's own entry
  changed — but it *does* move `newest_dir_mtime(dir)` past the snapshot's
  `created_at`. Left unguarded, the no-op would never advance `created_at`,
  so DEC-339's cheap tree-moved probe (`snapshot_drift`) would stay
  permanently tripped (an extra missing-files walk on every future
  `--index` read, forever) and the snapshot file's own on-disk mtime would
  stay behind the vault's, making DEC-360's stale-index hint fire forever
  even though every rerun keeps correctly finding nothing to do. Closed by
  gating the whole no-op on the same cheap directory-mtime probe DEC-280
  already trusts: `newest_dir_mtime(dir) <= created_at + tolerance`. A
  dirty probe falls through to a real write, which both resolves whatever
  actually changed *and* advances `created_at`/the file's mtime, so the
  very next rerun is a clean no-op again — one extra write, not a
  permanent regression.

**Amendment (DEC-368, iteration 317): one shared rule, `tree_moved`.**
`created_at` is stamped before the serialize-fsync-rename tail and the
rename bumps the directory holding the snapshot, so a tail slower than the
tolerance made the guard above fail on every rerun. The guard now calls
`index::tree_moved`: every probed directory compares against `created_at` + tolerance, except the directory holding the index file, whose bump is excused only when it coincides (within the tolerance) with the index file's own mtime, which the publish re-stamps right after its rename.

## DEC-362: an unloadable `[schema]` joins the gate refusal, scoped to gates only (2026-10-05)

**Decision.** `lint` (with or without `--strict`) and `views run <view>` now
refuse — exit 1 with the DEC-290 "unusable .hyalo.toml" envelope naming the
schema diagnostic — when `.hyalo.toml` parsed fine but its `[schema]`
section did not (`schema_invalid`/`schema_error`: an `enum` without
`values`, an uncompilable `key-patterns` regex, and the rest of DEC-290's
list). `find --strict` already did. A plain, non-gate write (`set` without
`--validate`, `mv`, `task toggle`, …) is untouched and keeps writing on the
empty fallback schema with the existing `-q`-proof warning.

**Why.** `hyalo config` already reported this state as `malformed: true`
alongside `schema_error` (iter-276, BUG-20), but `run::run`'s gate check
(DEC-279) only ever looked at `config.malformed` — the field set exclusively
for a TOML *syntax* error — never at the separate `schema_invalid` field a
valid-TOML-but-invalid-`[schema]` file leaves behind. So `malformed: true`
meant three different things depending on which command read it: a hard
refusal for `find --strict`'s own schema-aware check, a promoted-but-still-
reported violation for `lint --strict`, and nothing at all for plain `lint`
or `views run` — which ran the view to completion, or (worse) answered
"unknown view" with the real diagnostic buried on stderr, making the wrong
error look like the actual problem (dogfood-v0250 UX-2). A caller that acts
on `lint`'s or `views run`'s exit code has no way to tell "the schema I
configured ran clean" from "there is no schema running at all" without
separately parsing stderr for a warning `-q` can hide.

**Where this had to be scoped, and why not wider.** `run::run`'s refusal
check used to read:

```rust
if let Some(diagnostic) = config.malformed.as_deref()
    && (cli.command.writes() || cli.command.gates())
```

one diagnostic, shared by both the *write* branch (DEC-279/DEC-307: a
mutating command must not touch a vault + rule set it was never configured
for) and the *gate* branch (DEC-279: a caller's exit code must reflect the
real config). Folding `schema_invalid` into that same shared diagnostic
would have widened *every* plain write's refusal too — exactly the outcome
DEC-290 rejected by name ("Rejected: gating every write on a broken
`[schema]`") for the identical reason: `dir`, `[lint] ignore` and the views
are all intact when only `[schema]` failed, so a vault mid-schema-edit must
stay usable for `hyalo mv`/`task toggle`/plain `set` — the tools used to
*fix* the schema. So the new diagnostic is computed as
`config.malformed.as_deref().or_else(|| cli.command.gates().then(||
config.schema_invalid.as_deref()).flatten())`: `schema_invalid` is consulted
**only** when `gates()` is true, leaving the write-only branch exactly as
narrow as DEC-290 left it. `lint --fix` is both a write and a gate
(`Commands::gates` returns `true` unconditionally for every `Lint` variant);
under a bad `[schema]` it now refuses via the gate path, which is the
correct side of DEC-290's line — `lint --fix`'s fixes are schema-aware, so
"the schema fell back to empty" is exactly the vacuous-pass state DEC-279
exists to catch, same as plain `lint`.

**Consequences.** `views run` previously computed its own `has no `[schema]`
problem` answer implicitly by never consulting it — `views run open` ran to
completion and `views run <unknown>` printed "unknown view" with the real
cause only on stderr. Both now refuse before the view name is even looked
up, naming the schema diagnostic directly. `hyalo find` (no `--strict`)
keeps answering on the fallback, per DEC-290's existing carve-out.

**Rejected alternatives.** Making `hyalo config` stop reporting an invalid
`[schema]` under `malformed: true` (the plan's other option): rejected
because `malformed: true` is exactly the state a `[schema]` validating
nothing *is* (DEC-290's own words: "'my schema validates nothing' is
exactly the state `malformed` exists to make visible") — the bug was never
the report, only the gate commands' failure to act on it. Reusing
`config.malformed` unconditionally for both branches: rejected per DEC-290
precedent above.

**Where:** `crates/hyalo-cli/src/run.rs` (the `gate_diagnostic` computation
right above the existing refusal `if`).
[[iterations/iteration-314-config-files-and-yaml-leftovers]].

## DEC-363: a literal backslash in a filename is a filename, not a path separator, off Windows (2026-10-05, amended same day — review round)

**Decision.** Every place that converts a real, filesystem-derived path, or
user-typed path *selection* text (a `--file`/`--files-from` entry, a `--to`
destination, an internal `mv`/`links fix` source lookup), into a
vault-relative display/lookup string now runs the replacement `\` → `/`
only on Windows (`discovery::native_separator_to_forward_slash`).
Everywhere else a `\` in such a string is left exactly as written/reported.
`notes/back\slash.md` (legal on macOS and Linux) is now reported, looked up
by `--file`/`--files-from`/`--glob`, linted, moved (single and batch, as
source and as `--to` destination), set in a batch, and repaired by
`links fix --apply --apply-fuzzy`, under its real name on every one of
those paths — none of them rewrites it into the nonexistent
`notes/back/slash.md` and then fails trying to open that path (exit 2).

**Why.** `\` is the path separator on Windows and nowhere else — POSIX
treats it as an ordinary filename byte, so a vault can legally contain
`back\slash.md` on macOS or Linux. A blind, unconditional
`path.replace('\\', "/")` — present at every one of the sites above —
silently invented an extra path segment out of a literal character, so the
string every subsequent lookup, glob match, or batch mutation used no
longer named the file that was actually on disk. The bug surfaced as
several symptoms depending on which command hit it first (dogfood-v0250
BUG-11): display showed the wrong name, `--file`/`--glob` could not find the
real file, `lint` printed a confusing "skipping X (checking Y)" note while
still counting the file as checked, and batch `mv`/`set --glob`/
`links fix --apply` crashed with a raw `io::Error` surfaced as an
*internal* error (exit 2) — DEC-307 reserves 2 for clap/internal failures,
never a well-formed user input the filesystem itself accepted.

**What stays unconditional, and why that is narrower than it first looks.**
A markdown link target and a `--glob` pattern are the two categories left
alone: a vault author may deliberately write a Windows-style `sub\note.md`
link target on any host platform, and hyalo's existing cross-platform link
resolution already depends on that; a glob pattern's `\` has its own
escaping meaning to the glob engine, unrelated to path separators. Every
other "user-typed text" category this decision's first version lumped in
with those two — a `--to` destination, a `--files-from` line — turned out
to be a case of the *same* bug, not an exemption: DEC-301 requires every
selection form (`--file`, positional, `--files-from`, and a destination's
own `--to`) to agree on what a path *names*, and `--file`/`normalize_path`
already answered that conditionally while `--files-from`'s line parser and
every `--to` validator still replaced unconditionally — so a `--files-from`
list naming `notes/back\slash.md` came back "all entries missing" while
`--file` with the identical text worked, and a file once renamed to contain
a backslash could never be moved back to a plain name
(`mv notes/back\slash.md --to notes/plain.md` planned a destination fine,
but `mv notes/fwd.md --to 'notes/x\y.md'` planned the nonexistent
`notes/x/y.md`). Both are now gated the same way as `--file`.

**The review-round bug, and why it reached a reviewer rather than a test.**
The first version of this fix covered the sites dogfood-v0250's own repro
commands exercised (`find`, `--glob`, `backlinks`, batch `mv`'s glob-to-source
resolution, `set --glob`) but missed three categories of call site that no
single repro command reaches on its own: `links fix`'s own per-file path
rebuild (`link_fix.rs` — the backslash byte sits in a link graph entry two
steps removed from any CLI argument), `--files-from`'s line-by-line parser
(a sibling of `--file` that happens to live in a different file,
`files_from.rs`), and every `mv` **destination** validator (`--to` text,
which the first version's own doc wrongly folded into "typed text that
stays unconditional" without checking the DEC-301 agreement requirement
against it). New tests close all three:
`links_fix_apply_fuzzy_handles_a_backslash_in_the_source_filename`,
`files_from_agrees_with_file_flag_on_a_backslash_in_the_name`, and
`mv_to_preserves_a_literal_backslash_in_the_destination`.

**Consequences.** `discovery::native_separator_to_forward_slash` is `pub`
(previously it would have been crate-private) because `hyalo-cli`'s
`prepared::selection`, `commands::find`, `commands::backlinks`,
`commands::mv` and `commands::files_from` all need it for the same reason
`hyalo-core`'s own callers (now including `link_fix.rs`) do.

**Rejected alternatives.** Escaping or otherwise encoding a literal `\` in
hyalo's own JSON/text output: rejected — the filesystem accepted the byte as
written, and a JSON string value already represents it without ambiguity;
inventing an escape convention would be a new surface for a problem that
does not exist once the normalization itself stops firing on non-Windows.

**Where:** `crates/hyalo-core/src/discovery.rs`
(`native_separator_to_forward_slash`, `normalize_path`,
`strip_absolute_vault_prefix`, `strip_dir_prefix`, `relative_path`),
`crates/hyalo-core/src/link_fix.rs` (`apply_fixes`, `dry_run_fixes`),
`crates/hyalo-cli/src/commands/find/mod.rs`,
`crates/hyalo-cli/src/prepared/selection.rs`,
`crates/hyalo-cli/src/commands/backlinks.rs`,
`crates/hyalo-cli/src/commands/files_from.rs` (`load`),
`crates/hyalo-cli/src/commands/mv.rs` (`resolve_batch_sources`,
`strip_vault_prefix_from_destination`, `destination_names_vault_root`,
`validate_target_single`, `validate_batch_target`).
[[iterations/iteration-314-config-files-and-yaml-leftovers]].

**Scope, stated exactly (iteration 327, W13, DEC-400).** This decision covers *file selection and filesystem-derived path text*: `--file`, positional paths, `--files-from`, `--to`, `[dir]`, and the internal lookups that turn a real path into a vault-relative string. It does not cover link *targets*: `link_target::resolution_path` still reads `\` as `/` in `[[a\b]]` and `[a](a\b.md)` on every platform, so on Unix a link `[[a\b]]` to a file literally named `a\b.md` is broken while `[[a\t]]` finds `a/t.md`. That is unchanged and was true before this release; the open question (may a link target name a literal backslash off Windows?) is the "Backslash links" section of [[backlog/regression-dogfood-2026-10-05-leftovers]].

## DEC-364: exactly three YAML 1.1 integer forms read as strings — core's own hex/octal stay integers (2026-10-05, amended same day — review round)

**Decision.** `1_000` (digit-group underscores), `0X1F` (uppercase-`X` hex)
and `0b101` (binary) now parse as the **strings** they are written as, not
the integers 1000/31/5. These three, and only these three, are YAML 1.1
extensions with no equivalent in YAML 1.2's core schema. Core's own grammar
is wider than the single decimal pattern DEC-350 named: `[-+]?[0-9]+`
(decimal, DEC-350's leading-zero rule applies), `[-+]?0x[0-9a-fA-F]+`
(hex, **lowercase** `x` only) and `[-+]?0o[0-7]+` (octal, **lowercase** `o`
only) are all core, so `0x1F`, `0o17` and their negatives correctly stay
integers — `0X1F` and `0O17` (uppercase prefix) do not, because core's
grammar uses the lowercase letter literally.

**Why, and why DEC-350's own mechanism didn't already catch this.**
DEC-350's `resolve_core_int` slow path exists to re-check a scalar's source
text against the core grammar, but it only ever ran when the **fast**
`serde_json::Value` parse produced an **integral float** — the one shape a
leading-zero decimal (`01234`) takes once serde-saphyr 1.x refuses to read
it as an integer. `1_000`, `0X1F`, `0b101`, and core's own `0x1F`/`0o17`,
are all different: serde-saphyr resolves every one of them straight to a
plain integer (`visit_i64`/`visit_u64`), with no float detour at all, so
`has_integral_float`'s trigger never fired and `node_to_value`'s
`Node::Number(n) => Value::Number(n)` arm passed whatever serde-saphyr
produced straight through unchecked — right for `0x1F`/`0o17`, wrong for
the YAML 1.1 forms.

**The fix is two independent, complementary pieces.** (1) A cheap textual
pre-check, `might_have_yaml11_int_form`, scans the raw frontmatter text for
an underscore adjacent to a digit or a `0` immediately followed by
`x`/`X`/`o`/`O`/`b`/`B`, and joins `has_integral_float` as a second trigger
for the slow, span-based re-parse — deliberately over-eager (a false
positive just costs a redundant re-parse; a snake_case key like
`created_at`, where every underscore sits between two letters, never
matches and stays on the fast path). (2) `node_to_value`'s `Node::Number`
arm, not just its `Node::Float` arm, now reads the scalar's own source text
through its byte span (`untagged_span_text`, factored out of the `Float`
arm's existing logic) and runs it through `resolve_core_int`, **which now
understands all three of core's forms, not only the decimal one**: a core
match (decimal, lowercase-`0x` hex, or lowercase-`0o` octal) keeps the
integer; anything else — `0X1F`, `0O17`, `0b101`, `1_000` — becomes the
string as written. An explicit tag (`!!int 0x10`) is still never
re-resolved, exactly as DEC-350 left the `Float` arm.

**The review-round bug, and why it reached a reviewer rather than a test.**
The first version of this fix left `resolve_core_int` matching only
`[-+]?[0-9]+` — DEC-350's original decimal-only grammar — so once the slow
path triggered (correctly, on seeing `0x`/`0X`/`0b`/`0B` anywhere in the
block), `0x1F` and `0o17` failed that too-narrow check and were wrongly
turned into strings alongside the real YAML 1.1 forms, even though they are
core integers and the fast path alone would have kept them correct. The
existing pinning test only ever exercised `0X1F` (uppercase) in the same
block as the true YAML 1.1 forms, so it never caught a lowercase `0x1F`/
`0o17` being corrupted by co-occurrence — the two new tests below cover
exactly that: `resolve_core_int_accepts_the_core_schema_pattern_only` adds
hex/octal cases (including the `i64::MIN` boundary through a hex literal),
and `core_hex_and_octal_int_forms_stay_numbers_alongside_yaml11_strings`
puts `0x1F`/`0o17` in the same block as `0X1F`/`0O17`/`0b101`/`1_000` to
pin the co-occurrence case directly.

**Consequences.** `find --fields properties-typed` reports `d: 1_000`,
`p: 0X1F` and `q: 0b101` as `type: "text"`; `find --property p=31` no
longer matches a file holding `p: 0X1F`, but still matches one holding
`p: 0x1F` (lowercase). A value nested in a list or map is re-checked the
same way (`node_to_value` recurses). `set --property h=0x1F` — typed on the
CLI, not read from existing frontmatter — still goes through
`frontmatter::types::infer_value`, whose own integer coercion is unchanged
(plain decimal only, via `str::parse::<i64>`); "0x1F" is therefore coerced
to the *string* "0x1F", and the emitter quotes it (`h: "0x1F"`) because
writing that string plain would now read back as the integer 31 — the same
round-trip-preserving quoting `0X1F`/`0b101`/`1_000` already get, applied
automatically by serde-saphyr's own plain-scalar safety check, not new code
from this fix. A pre-existing `h: 0x1F` already in a file's frontmatter is
untouched by any `set` call and stays the integer 31 on every read.
Performance: `might_have_yaml11_int_form` is a single linear byte scan with
no allocation, run once per frontmatter block only when the fast parse
alone would otherwise have skipped the slow path — DEC-350's own
measurements (the slow path costs roughly 2× on a block that needs it, and
essentially nothing end-to-end) are unaffected by a textual pre-check this
cheap, and no block in the repo vault, MDN, the Obsidian Hub or
kepano-obsidian contains any of `1_000`/`0X1F`/`0O17`/`0b101`.

**Rejected alternatives.** Triggering the slow path whenever the fast parse
produced *any* `Number` (int or float), dropping the textual pre-check
entirely: rejected — this would run the 2× slow path for every ordinary
integer property (`priority: 3`, `rating: 5`) in every vault, exactly the
cost DEC-350 measured and rejected for the leading-zero case, for no gain
over the cheap textual scan. Disabling serde-saphyr's YAML 1.1 integer
resolution via an `Options` flag: no such flag exists (checked against the
1.3 API, same as DEC-350's own search for a leading-zero opt-out). Extending
`set`'s CLI-value coercion to also parse `0x`/`0o` input as an integer, so
`set --property h=0x1F` writes a plain, unquoted value: rejected as scope
creep beyond this bug — it is a `set`-coercion feature request, not a
read-side resolver fix, and the current quoted behaviour is already
correct and round-trip-safe without it.

**Where:** `crates/hyalo-core/src/frontmatter/parse.rs`
(`might_have_yaml11_int_form`, `untagged_span_text`, `node_to_value`,
`parse_yaml_map`, `parse_yaml_value`); pinned by
`frontmatter::parse::yaml_tests::yaml11_integer_forms_resolve_as_strings`,
`::yaml11_integer_forms_inside_quotes_are_untouched`,
`::explicitly_tagged_yaml11_int_is_not_re_resolved`, and the e2e pins in
`iteration310_yaml_parser.rs`.
[[iterations/iteration-314-config-files-and-yaml-leftovers]]. Amends
[[decision-log#DEC-350: serde-saphyr 1.x, with integer resolution and quoting hyalo owns (2026-10-04)]].

## DEC-365: `find`, `summary` and `lint` agree a non-UTF-8 note is a problem, on disk and under `--index` alike (2026-10-05, amended same day — review round)

**Amended by DEC-370 (iteration 318):** invalid UTF-8 in the *frontmatter* is now read lossily by the frontmatter-only scans too (they used to exit 2), and such a file is reported as "read lossily", not "skipped … unreadable".

**Decision.** A note whose body contains invalid UTF-8 bytes is now
reported, every time a scan actually reads its body, as a skip: `find`
(default fields) and `summary` emit the same "skipped N unreadable
file(s)" warning `lint` already printed, counted under `summary`'s
`results.files.skipped`. This holds on disk *and* under `--index`
(`IndexEntry.valid_utf8`, persisted in snapshot format v6, is replayed on
load exactly the way the unparsable-frontmatter skip already was). The
warning is **silenced by `-q`**, same as every other collapsed skip
(HYALO005's "unparsable frontmatter" line, DEC-316) — not immune to it, the
first version of this entry said the opposite. The file still **appears**
in `find`'s listing (it stays a note: frontmatter, tags and links are
readable even when a later line in the body is not) and still answers
`--file`/positional access (DEC-301's named-path promise) — only the
*reporting* changed, from silence to the same warning every other
unreadable-file case already gets.

**The one deliberate exception: a no-body field projection.**
`find --fields file` (or any `--fields` selection whose members need
nothing from the body — not even a line count) never detects invalid
UTF-8, on disk or under `--index`, and this is not a gap to close: a
"just the paths" listing does not read the body at all, and the cheapest
way to check UTF-8 validity without reading the whole file is a prefix
read, which can end mid-multi-byte-character and produce a false
positive. `find`'s **default** fields need an exact line count (so the
whole body is read anyway) and get the warning; `--fields file` trades
that detection for staying bodyless. The e2e test that pins the default-
fields case (`plain_find_listing_reports_the_non_utf8_file_as_skipped`)
says so explicitly in its own doc comment, deliberately using `&["find"]`
rather than `&["find", "--fields", "file"]`.

**Why.** `lint` refused the file outright (a `could not read file` error
row); `find`'s plain listing and `summary` treated it as perfectly ordinary
— `skipped: 0` — because the invalid-UTF-8 warning was wired to fire only
when a BM25-tokenizing scan produced no tokens for the file (iter-265,
DEC-350's BUG-14: "a BM25 build that produced no tokens... means the file
was not valid UTF-8"). A plain `find`/`summary` disk scan builds with
`bm25_tokenize: false`, so that signal never existed for them (dogfood-v0250
BUG-19) — three commands disagreeing about whether the same file is
"readable," and (found in PR #378 review) `--index` reads disagreeing with
disk reads of the very same vault, because nothing about UTF-8 validity was
ever persisted in the snapshot for a reader to replay.

**The chosen resolution, and the one not taken.** The dogfood report's task
framed two options: make every command agree the file is unreadable
(`lint`'s side), or make `lint` read it lossily like `find` does (`find`'s
side). The lossy option was rejected: it would make `lint` silently
validate frontmatter and markdown structure recovered from a *lossy*
re-encoding of the file's real bytes — exactly the kind of result computed
from data that is not what is on disk that DEC-279's gate philosophy exists
to prevent elsewhere. Unifying on "skip and count," already `lint`'s
behavior, extends a convention every other unreadable-file case in hyalo
already uses (unparsable frontmatter, a missing file under `--files-from`)
rather than inventing a second one.

**Mechanism, disk.** `scanner::scan_one_file` already computed
`ScanStats::valid_utf8` internally (previously used only to decide whether
to emit BM25 tokens); it now also returns that bool, and `ScannedIndex`'s
caller-facing scan loop uses it directly instead of inferring UTF-8 validity
from "no BM25 tokens were produced" — so the warning fires regardless of
`options.bm25_tokenize`, for any scan that read the body at all. A
**reused** entry (incremental `create-index`, where no fresh `ScanStats`
exists because the file was not re-scanned) falls back to the old
BM25-tokens-absent signal, which remains correct for that path since a
reused entry was always scanned at some point with tokenizing on.

**Mechanism, `--index` (the review-round fix).** The disk-side fix alone
left `--index` reads silently wrong: a snapshot carried no record of which
files were invalid UTF-8, so `summary --index` answered `skipped: 0` and
`find --index` printed no warning at all for a file the disk scan flags.
`IndexEntry` gained a `valid_utf8: bool` field (`#[serde(default =
"default_true", skip_serializing_if = "is_true")]`, so an old snapshot
loads and defaults to "assumed valid" rather than refusing outright) and
`scan_one_file`'s `IndexEntry` construction now sets it from the same
`ScanStats::valid_utf8` the disk path reads. `SnapshotIndex::load` replays
it on load exactly where it already replays `header.skipped` (BUG-24): for
every loaded entry with `valid_utf8 == false`, it calls the same
`warn::record_skip(..., SkipKind::Other)` a disk scan would have called,
which is what makes `summary --index`'s `files.skipped` and `find
--index`'s warning line agree with disk without any extra file read.

**The `default_true` fallback is why the snapshot format had to bump**
(v5 → v6, `SNAPSHOT_FORMAT_VERSION`), the same reasoning DEC-353 used for
`explicit_anchor_ids`: an incremental `create-index` *reuses* an entry
whose size and mtime are unchanged, without re-scanning it, so a v5 entry
that was actually invalid UTF-8 would silently default to `valid_utf8:
true` forever under incremental rebuilds, never producing the warning
again until the file itself changed or `--force` rebuilt it from scratch.
Refusing a v5 snapshot outright (falling back to disk, with the usual
warning) is the same guarantee DEC-353 chose over an optimistic default
with a known-wrong corner.

**Consequences.** `summary`'s `files.skipped` and `files.total` now agree
with `lint`'s notion of which files are "a problem" for every scan shape
that reads bodies — on disk and under `--index` alike — and the warning
itself is `-q`-silenceable like every other collapsed skip note. No change
to what is actually indexed or returned: a non-UTF-8 note was never
excluded from `find`'s results and still is not — DEC-301's promise that a
named path always answers is unaffected. `--fields file` (and any other
bodyless projection) stays a documented, deliberate blind spot, not a bug.

**Rejected alternatives.** Making `lint` lossy instead (above). Excluding
the file from `find`'s results entirely to match `lint`'s harder refusal:
rejected because `lint`'s "could not read file" is a per-rule-engine
refusal to validate structure it cannot safely parse, not a claim that the
file does not exist as a note — `find --file` on it must keep answering
(DEC-301), and a full listing dropping a real file outright would be a
worse regression than an inconsistent warning. Detecting invalid UTF-8 from
a `--fields file` projection via a prefix read: rejected — a prefix can end
mid-character, trading one inconsistency (silence) for another (a false
positive on a perfectly valid file).

**Where:** `crates/hyalo-core/src/scanner/mod.rs` (`scan_one_file` return
shape), `crates/hyalo-core/src/index.rs` (`IndexEntry.valid_utf8`,
`SNAPSHOT_FORMAT_VERSION` 5 → 6, `ScannedIndex`'s scan loop,
`SnapshotIndex::load`'s replay), `crates/hyalo-cli/src/commands/mod.rs`
(`build_scanned_index_with`'s warning classification). Pinned by
`iteration255_followups::plain_find_listing_reports_the_non_utf8_file_as_skipped`,
`::summary_counts_the_non_utf8_file_as_skipped`,
`::named_access_to_the_non_utf8_file_still_answers`,
`::non_utf8_skip_warning_is_silenced_by_quiet`,
`::index_mode_agrees_with_disk_on_the_non_utf8_file`.
[[iterations/iteration-314-config-files-and-yaml-leftovers]].

## DEC-366: Field terms removed from the search grammar — structure is selected with flags (2026-10-05)

**Amended by DEC-371 (iteration 318):** the migration notice fires on every query holding a `title:x`-shaped word, not only on zero results.

**Context.** Iteration 302 ([[decision-log#DEC-333: Ranked search grammar: OR binds tighter than AND, groups, prefixes, field terms (2026-10-03)]]) added `title:`,
`heading:`, `tag:` and `path:` field terms to the ranked-search PATTERN.
Reviewing them after the 2026-10-04 dogfood, the owner found that each one
duplicates an existing flag — `--title`, `--section`, `--tag`, `--glob` — and
that the only new capability, OR/negation composition of structure with
words (`kiwi OR title:x`), has no demonstrated need. Keeping them cost a
colon-splitting rule with exceptions (`foo:bar`, URLs, `std::fs`), field-term
interaction with `OR`, groups and negation, the "field-only query scores 0,
sorts by path, has no snippets" special case, per-file field constants in
section mode ([[decision-log#DEC-334: Section-granular ranked hits: flat sections, positive tree per section, corpus IDF (2026-10-03)]]), a dedicated `title:(a OR b)`
diagnostic, help and claims text, and disk/index parity tests. Decided on
2026-10-05, before 0.25.0 ships, so no released version ever had them.

**Decision** (iteration 315,
[[iterations/iteration-315-remove-field-terms]]). Search terms are words,
phrases, prefixes and their boolean combinations; structure is selected with
flags. The lexer no longer recognises any `name:` prefix: `title:dogfood` is
the plain word it tokenizes to (`title` AND `dogfood`), exactly as `foo:bar`
always was. Removed with it: `FieldKind`/`FieldTerm`/`FieldSource`/
`FieldDocument`/`NoFields` and `Bm25InvertedIndex::score_with_fields` in
hyalo-core (`score_compiled` is the one scoring entry point), the field-only
special case, field constants in the section pruner (negated leaves remain
the only per-file constants), the `has_text_terms`/`has_field_terms` split
(`has_positive_leaf` answers both), and the `title:(…)` "cannot take a group"
diagnostic — that query is now an ordinary unbalanced-parenthesis error,
because a parenthesis glued to a word is literal.

**Consequences.** Every query without a field term answers exactly as before
(the dogfood grammar table's counts are unchanged, disk and `--index` alike);
no snapshot format or `TOKENIZER_VERSION` change, since field terms were
query-side only. A query written with a field term now searches the literal
words instead; `find --help`, the skills and the claims paragraph point at
the flags. Migration aid for agents with the old habit: when a ranked query
returns nothing and a positive word has the shape `title:x`, `heading:x`,
`tag:x` or `path:x` (or the phrase form `title:"two words"`), the
zero-result notice says field terms are not part of the grammar and names the
flag (`--title`, `--section`, `--tag`, and for the old substring-anywhere
`path:x` the segment glob `--glob '{**/*x*,**/*x*/**}'`), and the JSON hints
carry a runnable `hyalo find --title x … -- <rest of the query>` (the "Try
OR" rewrite is withheld for such a query). The rewrite is offered only when
every such word is a direct child of the top-level AND and the rest gains no
parse warning — `a OR title:x` or `(title:x OR b) c` would leave a dangling
`OR` — otherwise the hint points at `find --help`; and `--granularity
section` is dropped from it when no PATTERN remains, since section mode
requires one. The token is recognised only for that hint; matching is
plain-word.
Alongside, `check-help-drift` gained gate 3g: every "… in `hyalo <cmd>
--help`" hint in the CLI source must read "see SECTION" ("see" in any case)
with an ALL-CAPS SECTION that page prints as a header; a hint whose section
cannot be parsed fails too.

**Rejected alternative.** Keeping `title:` and `heading:` only, the two that
compare stemmed tokens rather than reproducing a flag's exact rule. Rejected:
`--title` already selects by title and `--section` by heading, so the pair
would still carry the colon-lexing exceptions, the field-only scoring special
case and the per-file section constants for the same unproven composition
benefit; a partial grammar would also invite "why not `tag:`?" and re-grow
the removed surface.

## DEC-367: Search is taught by hints and one shared FIND 101 block, not by a new help surface (2026-10-05)

**Amended by DEC-371 (iteration 318):** the PATTERN-less `--section` → section-mode hint is removed, and a zero-result `"a b"~N` hints the AND form and the reversed order instead of `terms`.

**Context.** The ranked-search features of iterations 302–304 (the grammar,
`--granularity section`, `--facet`, `terms`) were documented in a 42 KB
`find --help` and in the shipped skill. `hyalo --help` did not say PATTERN is
a query language, and `find -h` has no room for the grammar under its 3072-byte
Windows ceiling. A help-only baseline agent
([[research/search-discoverability-baseline-2026-10-05]]) found section mode,
facets and `terms` from the top-level help, but none of its tasks needed an
operator and it never opened `find --help`. The owner asked for help and hints
that teach the features when they are needed, with no new subcommand or flag.

**Decision** (iteration 316,
[[iterations/iteration-316-search-discoverability-for-agents]]).

- *Teaching hints.* A ranked query of 3+ positive bare words with 100+ file
  hits leads its hints with the same scope at `--granularity section` ("the
  paragraph, not the file"). A PATTERN-less `--section` filter matching
  headings in 10+ files gets the same, with the heading's words as PATTERN
  (`hyalo find --granularity section -- Tasks`). Both are withheld when the
  query carries a flag that section mode refuses (`-e`, `--sort`, `--reverse`,
  `--fields`), so they never exit 1. A zero-result AND query whose words all
  occur in the vault, with no other filter, keeps the existing OR rewrite.
  Its description now says why: every word occurs, but no file holds all of
  them. That claim is decided in hyalo-core from the compiled query
  (`every_required_part_occurs`: a prefix by its expansion, an identifier or a
  dotted/hyphenated word by its tokens), never from whitespace tokens. For a
  plain AND of 2+ words matching 10+ files, a hint now offers `"a b"~5` and
  says that dropping `~5` gives the exact phrase. It is withheld for `OR`, a
  negation, a group, a phrase or a `prefix*`, keeps the query's scope, and is
  ranked ahead of the generic drill-downs; otherwise those fill the five
  hint slots first on a real vault. The `--section` hint is withheld when the
  heading has no significant word (every word is a stopword, a number or
  under 3 characters), and its description says the `--section` scope is
  dropped. Did-you-mean and the DEC-366 migration hint are unchanged.
- *Runnable help pointers.* An error envelope whose `hint` says "see SECTION
  in" a command's `--help` also carries `hyalo <cmd> --help` (description:
  SECTION) in a new `hints` array: `-> hyalo find --help  # FACETS` in text, a
  `Hint` object in JSON (`ErrorEnvelope.hints` in the TS types). The twin is
  attached with `UserDiagnostic::with_help_pointer`. Gate 3g of
  `check-help-drift` now fails a prose pointer when its source file has no
  matching `with_help_pointer("<cmd>", "SECTION")` call.
- *FIND 101.* A 10-line block (`crates/hyalo-cli/src/cli/find_101.txt`) opens
  `find --help`. Five lines cover the grammar (implicit AND, `OR` binding
  tighter, `"a b"~N`, `prefix*`, `-term` with `( )`), two cover section mode
  and facets, one covers `terms`, and one says "structure is selected with
  flags". The same lines appear byte for byte in a ```text fence in
  `skill-hyalo.md` and `rule-knowledgebase.md`, and the new gate 3h fails when
  any of the three copies differs. `hyalo --help`'s find reference gains one
  sentence naming the operators, and its cookbook gains `hyalo terms config`.

**Why hints and a shared header rather than a help subcommand, tutorial or
man page.** The baseline agent found features where it already looked: the
top-level help and the hints after each command. A `hyalo help search` topic,
a tutorial or a man page would be another place nobody opens. It would also
need its own drift gate and, for a subcommand, break the plan's "no new CLI
surface" rule. A hint appears when the reader's last command showed the need
(too many files, zero results, a section filter across a whole vault). The
FIND 101 block is the first screen of the page the error hints point to, and
it is the same text the agent's skill already loaded.

**Not offered: `"a b"~N` after a zero-result AND.** The plan asked for one.
A slop phrase matches only files that hold every word, in order, close
together, so it is a subset of the AND that already returned nothing. That
hint would run and exit 0, but it could never find anything. The phrase form
is taught on the many-results path instead, where it narrows the answer.

**Why the long help was not trimmed.** The plan's optional step would move
OPERATOR TABLE and COMMON MISTAKES out of `find --help`, if agents read the
42 KB page and got lost in it. Neither experiment showed that: the baseline
subject never opened the page. The re-run subject (recorded in the research note)
read its head and ran `grep` on it once, and it named FIND 101 as the most useful
text. On the three shared tasks it used 7 commands against the baseline's 5, and it
solved the added grammar task on the first try. Long help is reference text, and an agent that reaches it
now meets FIND 101 first. Revisit when an experiment or dogfood transcript
shows an agent reading past FIND 101 and choosing a wrong operator or flag
because of what it read further down. Moving those sections then would bring
`find --help` under ~15 KB.

**Consequences.** No flag, subcommand, config key or snapshot change. The new
`hints` key on error envelopes is additive and omitted when empty. Like every
other `hints` array, it is empty under `--no-hints` and `--jq` (DEC-313). The
prose `hint` stays in both cases. A grammar change
now has to update `find_101.txt`, and gate 3h forces the skill and rule copies
to follow.

## DEC-368: a directory bump is excused only when it is the snapshot's own publish; the authored `.md` suffix stays open (2026-10-05, amended same day — review round)

**Context.** `create-index` stamps the header's `created_at` before it
serializes the snapshot (141 MB on MDN), fsyncs it and renames it into
place, and the rename bumps the directory holding the snapshot (the vault
root by default). Three probes compared `newest_dir_mtime(dir)` against
`created_at + 1 s`: DEC-361's no-op guard in `create-index` (the "part two"
amendment of DEC-360 above), `snapshot_drift`'s `tree_moved` check (DEC-339)
and the write path's "index older than vault" warning. A tail longer than
about two seconds (slow disk, Windows, CI) therefore made every later
`create-index` rewrite the whole snapshot and every `--index` read re-walk
the vault, forever. The second backlog item of iteration 317 asked whether
`[[sub/note.md]]` could report `target: "sub/note.md"` as DEC-310 promises.

**Decision** (iteration 317,
[[iterations/iteration-317-backlog-leftovers-before-0250]]).

- *Stamp.* Immediately after the publishing rename, the snapshot file's
  mtime is set to now (`stamp_published`, metadata only). The snapshot write
  defers its directory fsync to the session's `finish()` (`PerDirectory`,
  the same fence), and the stamp runs before it, so a slow directory fsync
  cannot push the stamp past the tolerance either. The temp file's own mtime is fixed at its last `write()`, before
  `sync_all` and the rename, so without the stamp a slow fsync still left
  the directory bump seconds after the file's mtime. Best-effort: if the
  stamp fails, the probe is merely conservative (it reports a moved tree
  and re-walks), never blind.
- *One rule, one helper.* `index::tree_moved(&SnapshotIndex, dir)` is
  called by all three probes. One bounded walk returns two values: the
  newest mtime of every probed directory except the snapshot's own, and
  that directory's mtime. The tree moved when any other directory is newer
  than `created_at + tolerance`, or when the snapshot's directory is newer
  than that AND its mtime differs from the snapshot file's own mtime by
  more than the tolerance. `created_at` stays the anchor everywhere; the
  file's mtime only explains a bump that coincides with it.
- *Which directory.* The canonical parent of the snapshot file as loaded
  (symlinks resolved, so the directory the rename actually hit), recorded
  by the loader with the file's whole-second mtime in two `#[serde(skip)]`
  header fields. It is exempt only when it lies inside the probed vault;
  with `--index-file` outside the vault nothing is exempt. No snapshot
  format change, the format stays v7.
- *Racily-clean (DEC-339)* still uses `created_at`, because it has to stay
  anchored to when the files were scanned.
- *Authored `.md` suffix.* Not implemented. The audit found more than ten
  user-visible sites (`find --fields links`, HYALO006/008 messages,
  `links fix` `old_target` — which is also `--apply`'s span-matching key —
  `backlinks`, `mv` skip reports, `anchor_fix`) plus a snapshot format bump
  to v8. That is above the iteration's stop rule, so the backlog note keeps
  the audit and a recommended design and stays `planned`.

**Why not `max(created_at, file mtime)` (the first version of this
decision).** Review of PR #382 showed it hid new notes: comparing every
directory against the file's mtime meant a plain `touch .hyalo-index` (or a
copy, a sync client, a restored backup, a future-dated mtime) after a note
was added made `--index` reads skip the missing-files walk, a regression
against DEC-302 and DEC-339. The coincidence rule excuses one directory and
only for one instant. A future-dated or much-later mtime coincides with
nothing, so no clamp is needed.

**Why not stamp `created_at` after the rename.** `created_at` sits inside
the serialized header, so that would need a second write of the header (and
a second rename) or a format change.

**Remaining blind spots.** Both sit in the snapshot's own directory (the
vault root by default) and are the same ~2 s window DEC-302 already
documents:

- a note created or deleted directly in that directory during the publish
  tail (between the walk and the re-stamp);
- a note created or deleted directly in that directory within the
  tolerance of a later `touch` of the index file.

Per-file edits are still caught by DEC-302's per-entry mtime check and
deletions by the per-entry stat. Amends DEC-361 (the DEC-360 no-op
amendment) and records the `.md` exception under DEC-310.

## DEC-369: `--jq` cancellation is best effort; an ignored SIGINT runs the filter (2026-10-05)

**Context.** Iteration 295 isolated `--jq` in a worker process and installed a
Ctrl-C handler (`ctrlc::try_set_handler`) so an interrupt kills the worker.
`ctrlc` refuses to install when SIGINT already has a non-default
disposition — `SIG_IGN` under a shell background job (`cmd &` in a
non-interactive shell), `nohup`, `trap '' INT`, many job runners — and the
error failed every `--jq` with exit 1 (dogfood 2026-10-05, HIGH).

**Decision** (iteration 318, [[iterations/iteration-318-regression-dogfood-fixes]]).
Installing the handler is best effort: when it cannot be installed the filter
runs without Ctrl-C cancellation. A process whose SIGINT is ignored cannot be
interrupted by Ctrl-C anyway; the 3 s deadline and the worker's rlimits still
bound it. No `libc::sigaction` query is needed, since the install error
covers both "ignored" and "already registered".

## DEC-370: invalid UTF-8 in frontmatter is read lossily everywhere; a named write refuses (2026-10-05) — amends DEC-365

**Context.** The frontmatter framer validated each line as UTF-8 to find the
closing `---`, so one note with invalid bytes in its frontmatter made
`properties`, `tags` and `find --fields file` exit 2 with no file named,
while `find`, `summary`, `lint` and every `--index` read skipped (and listed)
it. `read`/`set` on that file exited 2.

**Decision** (iteration 318).
- A line holding invalid UTF-8 is frontmatter content, never a delimiter;
  framing is a byte question. The frontmatter-only scan decodes the framed
  block lossily, exactly like the full-body scan, and reports the block's
  validity (it ends at the closing delimiter, so unlike DEC-365's bodyless
  prefix it cannot end mid-character). Disk and `--index` agree.
- Such a file is reported under a new skip kind: "N files contain invalid
  UTF-8 — read lossily and excluded from full-text search". It is listed, so
  "skipped … unreadable" misdescribed it; `summary.files.skipped` still
  counts it (DEC-365).
- `read_frontmatter_from_reader` reports the decode failure as a typed
  frontmatter error: a named write (`set`, `append`, `remove`) or
  `read --frontmatter` exits 1 naming the file, and a bulk write skips and
  counts it — a lossy re-encode is never written back. A plain `read` prints
  the body, as it does for a body-invalid note.

## DEC-371: query-reading honesty — migration notice always, folded prefixes, the dash tip, named files under `--index`, fewer teaching hints (2026-10-05) — amends DEC-301, DEC-356, DEC-366, DEC-367

**Context.** The regression dogfood of 2026-10-05 found several places where a
query was silently read as something else, or a hint led nowhere.

**Decision** (iteration 318).
- *Migration notice.* A positive `title:x` / `heading:x` / `tag:x` / `path:x`
  word gets one ordinary stderr warning per query naming the replacing
  flags, results or not (`title:dogfood` silently matched 134 files).
  `title:(a OR b)`'s parenthesis error names the removal; the zero-result
  hint drops a trailing `*` for the substring flags `--title`/`--section`.
- *Negated field words.* `-title:x` gets the same notice; a quoted phrase
  `"title:x"` does not.
- *Accent folding.* `prefix*` and `terms PREFIX` fold accents and case with
  the tokenizer's own `fold` before matching stems (DEC-336), folding before
  the word is split so a decomposed accent's combining mark cannot split it.
  `terms` also drops a trailing `*` and an identifier's separators, so
  `get_user` lists the joined whole the index holds. When dropping characters
  shortens the PREFIX (`c++` → `c`), a warning names the effective prefix; a
  PREFIX that normalizes to nothing (`*`) lists the whole dictionary, with a
  note.
- *Dash tip* (completes DEC-356). Fires for any `-s…`/`-t…` cluster before
  `--`, PATTERN or not. It is `-q`-proof when the swallowed filter matched
  nothing in the vault (and an invalid swallowed `--tag` carries it in its
  error); when the filter does match — a deliberate `-sTasks` or
  `-tproject` — it is an ordinary note that `-q` silences.
- *Named files under `--index`* (amends DEC-301). See the amendment note there.
- *Teaching hints* (amends DEC-367). The PATTERN-less `--section` hint is
  removed (299 files became 1 007 sections); a zero-result whole-query
  `"a b"~N` whose words all occur hints the plain AND and the reversed
  order, never `terms`. FIND 101 is unchanged; QUERY SYNTAX says the slop is
  ordered and shows `'"a b"~5 OR "b a"~5'`.

## DEC-372: Windows binaries link the C runtime statically; a bare `hyalo` prints `-h` and exits 0 (2026-11-01)

**Context.** winget's validator installs the release zip and runs each
executable without arguments. For the sibling tools hoppy and ff-rdp it
logged exit 0xC0000135 (STATUS_DLL_NOT_FOUND): MSVC Rust binaries import
`VCRUNTIME140.dll` by default, which ships with the VC++ Redistributable, not
with Windows. hyalo is built the same way. Separately, the validator labels
any non-zero exit `Validation-Executable-Error`, and a bare `hyalo` was a
clap usage error (help on stderr, exit 2).

**Decision.**
- `.cargo/config.toml` adds `-C target-feature=+crt-static` to the
  `cfg(all(target_os = "windows", target_env = "msvc"))` rustflags, next to
  the 8 MB stack flag. The shipped binary then imports only Windows system
  DLLs. Crates that build C through `cc` honour the flag. An env `RUSTFLAGS`
  would replace the config list; neither this repository's workflows nor
  ractive/release-workflows set one.
- A bare `hyalo` (no arguments at all) has no default action, so it now runs
  as `hyalo -h`: the short help page on stdout, exit 0. Any argument without
  a command (`hyalo --dir x`, `hyalo --no-hints`) stays a usage error with
  exit 2.

## DEC-373: a Unicode table update does not bump `TOKENIZER_VERSION` (2026-11-05)

**Context.** unicode-normalization 0.1.26 moves its tables from Unicode 17 to
18, so `is_combining_mark` accepts marks it rejected before and `tokenize`
keeps them inside a word: `alpha` + U+05C8 + `beta` is two tokens on 0.1.25 and
one on 0.1.26. The doc comment on `TOKENIZER_VERSION` asks for a bump whenever
the output changes in a way that makes persisted tokens stale, and an existing
snapshot does keep the old split, because `create-index` reuses an unchanged
entry.

**Decision.** No bump. Only code points that were unassigned in Unicode 17 are
affected, so a note can only be touched if it already holds a character that
had no meaning when it was indexed, while a bump re-tokenizes every persisted
entry of every vault. Such a note reads correctly on a disk scan and, under
`--index`, once it changes or after `create-index --force`. The same reasoning
covers later Unicode table updates; a change to how an already assigned code
point tokenizes still needs the bump.

## DEC-374: link ambiguity is one computation on the case index, reported on every link record (2026-11-05)

**Context.** `[[stem]]` naming two files and `[[stem]]` naming none both read
`path: null` in `find --fields links`. Four places had decided "this bare name
is ambiguous" on their own — `links fix` (`ambiguous_links`), HYALO006
("matches N candidates"), three `mv` guards (inbound body links, the moved
file's own self-links, frontmatter links) plus the identity check, and the
catalog resolver behind `backlinks` — and only two of them said so. Reporting
the verdict from `find` alone would have made it a fifth (backlog item
`link-ambiguity-as-a-first-class-link-field`).

**Decision** (iteration 319).
- *One definition.* `CaseInsensitiveIndex::ambiguity(stem)` — two or more files
  share the stem, or, when no file carries it, two or more notes declare it as
  an alias — and its filename-only sibling `stem_ambiguity` (what `mv` needs: a
  move never resolves a link through an alias). `ambiguous_candidates(target)`
  and `ambiguous_stem_candidates(target)` take an authored target, normalise it
  with `bare_stem` (trim, drop `#fragment`/`?query` and leading `./`
  segments, percent-decode, drop a `.md` suffix; a path-form target names a
  location and is never ambiguous; the literal stem, `?` included, is tried
  before the `?query` is stripped, so `What?.md` twins stay ambiguous) and
  return the files sorted and vault-relative. `links fix`, `mv`'s inbound
  guard and the catalog behind `backlinks` normalise through the same
  function. Under `--allow-ambiguous`, and for the moved file's own
  frontmatter, `mv` rewrites only a link whose authored text is itself the
  shared stem, so a `[[note?]]` keeps its `?`. The link graph keys an ambiguous
  wikilink by that bare stem, so `mv` reaches every spelling of it. The private copies in
  `link_fix`, `link_rewrite` (four), `mdlint`'s HYALO006 and `discovery` are
  gone; `catalog::resolve`'s bare-stem branch and `LinkResolver::resolve_stem`
  call the same function.
- *The field.* `LinkInfo` gains `ambiguous: true` and `candidates: [...]`, both
  skipped from JSON when absent, so no other link's shape changes. They are
  set only for a link that failed to resolve and is a wikilink (body,
  embed or frontmatter): a markdown destination is a path, so HYALO006 and
  `links fix` keep calling it broken. Text mode prints
  `(ambiguous: a/note.md, b/note.md)` in place of `(unresolved)`.
- *Still broken.* `path` stays `null`, so `find --broken-links`,
  `summary.links.broken` and HYALO006 count an ambiguous link exactly as
  before (DEC-351); the e2e test pins the three counts against one vault. The
  remedy differs, not the verdict.
- *Alias rules unchanged.* An alias two notes claim is ambiguous in either
  `[links] aliases` mode (DEC-308), an ambiguous stem is never tie-broken by an
  alias (DEC-296), and a unique alias stays unambiguous. The one visible
  consequence inside `catalog::resolve`: a doubly claimed alias under
  `aliases = false` is now `Resolution::Ambiguous` rather than `Missing`; every
  consumer reads `.path()` or treats both alike, so nothing observable moves.
- *Reads keep the shortest-path rule.* A bare stem with a vault-root note
  resolves to it, so that link is resolved and carries no ambiguity. `mv`
  stays stricter — a root winner does not make a multiply declared name safe
  to rewrite — which is why it asks `stem_ambiguity` unconditionally.
  `skipped_ambiguous` candidates are now sorted (they were in discovery
  order); `--allow-ambiguous`, `self: true` and `property` are unchanged.

**No snapshot bump.** Candidates are computed at resolve time from the case
index that a disk scan builds from the walk and an `--index` read builds from
the snapshot's note paths, attachments and indexed `aliases:` properties; both
see the same inventory, and the sort removes the one difference (insertion
order). An e2e test compares the two. The cost is paid only by a link that
already failed to resolve — a resolved link allocates nothing extra.

**Rejected.**
- *Store `candidates` on the snapshot entry.* Would need a format bump and goes
  stale the moment a note is added, for a verdict that costs one hash lookup.
- *Derive the field from `catalog::resolve` for every kind.* The catalog also
  stem-looks-up a bare markdown destination, which would turn today's
  "broken markdown link" into an ambiguity claim HYALO006 and `links fix`
  never made; left for a deliberate follow-up.
*Note 2026-11-05 (DEC-375):* for the release that carries the Unicode 18
update the sentence "once it changes or after `create-index --force`" no
longer applies, because the serde-saphyr 2.1 change bumped the snapshot format
(v7 → v8); every older snapshot is refused and rebuilt, so every note is
re-tokenized anyway. The decision itself stands for later updates.

## DEC-375: serde-saphyr 2.1 — changes in how frontmatter reads and is written, one undone (2026-11-05) — amends DEC-350

**Context.** Dependabot's PR #392 moved the YAML parser from serde-saphyr 1.3
to 2.0, and the follow-up to 2.1. A 357-file edge matrix (one frontmatter
shape per file, run through the 1.3 and the 2.1 binaries) and a probe on the
raw crate at 1.3.0, 2.0.0 and 2.1.0 found the four user-visible reading
differences numbered below. That list is what the matrix surfaced, not a proof
of completeness: PR review found four more (the section after the list). The DEC-293, DEC-350 and DEC-364 pins are unchanged, including
`01234`, `0x1F` / `0o17`, `1_000` / `0X1F` / `0b101`, `NaN` / `Infinity` as
written, `.nan` / `.inf`, and the column-0 close of the fence.

**Decision.**

1. **A null document is an empty mapping again (undone).** 2.1 stopped
   reading a document that is only comments, `~`, `null` or `!Tag null` as
   an empty mapping (upstream #233) and fails with "expected mapping start".
   `frontmatter::parse_yaml_map` parses both its fast and its span-aware
   pass into `Option<IndexMap<..>>` and takes `unwrap_or_default()`, so such
   a block is frontmatter with no properties, as in 1.3 and 2.0. Every
   frontmatter reader goes through that function (`read_frontmatter`, the
   scan visitor, the `set` / `append` splice, HYALO005), so there is one
   site. `parse_yaml_value` needs nothing: a `Value` target still reads
   null. A bare non-mapping document (`hello`, `1`, a list) is still an error.
2. **Only the core schema's spellings are a bool, a null or a non-finite
   float (accepted, 2.1).** `tRUE`, `TRuE`, `FAlse` read as strings (were
   bool); `nuLL`, `nULL`, `NUlL` read as strings (were null), and a `nuLL:`
   key parses as a string key; `.nAn`, `.iNf`, `-.iNF` keep the text as
   written (were `".nan"`, `".inf"`, `"-.inf"`). `True`, `TRUE`, `Null`,
   `NULL`, `~`, `.NaN`, `.INF` and the signed forms are core spellings and
   unchanged. A document that is just `nuLL` is a string and so an error,
   where 1.3 read it as null and an empty mapping.
3. **A scalar is trimmed of space, tab, CR and LF only (accepted, 2.0).**
   `1<NBSP>`, `<NBSP>true`, `0x1F<NBSP>`, `01234<NBSP>`, `.nan<NBSP>` and the
   U+2003, U+3000 and U+0085 variants are strings at every depth; 1.3 trimmed
   all Unicode whitespace and read them as the number or bool.
4. **Two shapes that were unparsable now parse (accepted, 2.0).** A tab after
   an explicit key marker (`?<TAB>a`), and a quoted multi-line scalar whose
   continuation is indented one column (`a: "one` / ` two"` is `"one two"`).

**Why.** Changes 2 to 4 move toward the YAML 1.2 core schema that DEC-350
commits to and that Obsidian follows: core lists `true|True|TRUE`,
`null|Null|NULL|~` and `.nan|.NaN|.NAN` (likewise `.inf`) literally, a plain
scalar's text is the characters written, and the extra Unicode whitespace
was a Rust `trim()` accident rather than a YAML rule. 25 208 notes read by
`find --fields properties --limit 0` across the five reference corpora (this
vault 529, GitHub Docs 3 710, MDN 14 375, Obsidian Hub 6 519, kepano-obsidian
75) produce byte-identical JSON on 1.3 and on 2.1, and so do the HYALO005
results (29 notes are unparsable on both). Change 1 is a regression, not a
choice: a frontmatter block that holds only a comment is plausible in a
template, `find` / `summary` would have dropped it as skipped, HYALO005 would
have errored on it and `set` would have refused it.

**Found in PR review, not in the matrix.** These are true on 1.3 and 2.1
binaries compared side by side:

5. **Written bytes of a kept blank line (accepted, upstream #249).** In a
   `|+` or `>+` body 2.1 writes each kept trailing blank line empty, where 1.3
   wrote it as the two-space indent. `set k=$'a\n\n'`, `k=$'\n'`, `k=$'a\n\n\n'`
   and `k=$'x\ny\n\n'` differ in those bytes (a whitespace-only line against
   an empty one); `k=$'a\n'` and every other shape tried are identical, and the
   value reads the same. The column-0 blank line had broken the splice
   (`trailing_trivia_start` took it for trivia and detached it from its key,
   so the next write fell back to a whole-block rewrite that dropped comments
   and quoting). It now stays with a `|+` / `>+` key, which is the YAML rule:
   the blank lines after a keep-chomped body belong to the scalar. The
   alternative, marking such values unsafe in `hyalo_serializer_options_for`,
   would have meant a rewrite on every write of them; the splice fix keeps
   the surrounding text byte-identical, and hand-written files with an
   unindented blank line in a `|+` body (comment following) are covered too.
6. **A tagged scalar the tag cannot hold is an error (accepted).**
   `k: !!bool tRUE`, `k: !!float .nAn` and `k: !!timestamp ~` read as `true`,
   `".nan"` and null on 1.3 and make the block unparsable (HYALO005) on 2.1.
7. **A BOM inside the block (accepted).** `---` / U+FEFF / `a: 0X1F`: 1.3 read
   `{"a": "a: 0"}` and `set` wrote that back as `a: "a: 0"`; 2.1 reads
   `{"a": "0X1F"}` and keeps the line's bytes. A BOM before the opening `---`
   is unaffected.
8. **`+.nan` and `-.nan` are not core spellings and still read `".nan"`.** No
   change from 1.3, but it means change 2's "only the core schema's spellings"
   describes the crate's matching of the bool and null words and of `.nan` /
   `.inf` / `-.inf`, not every non-finite spelling.

No option in serde-saphyr restores the old reading for changes 2 to 4 and
re-implementing scalar resolution to do so would undo DEC-350's choice to let
the crate resolve scalars. The pins are `frontmatter::parse::yaml_tests`
(`null_documents_read_as_no_properties`, `wrong_case_spellings_read_as_strings`,
`unicode_whitespace_around_a_scalar_makes_it_a_string`, `a_tab_after_an_explicit_key_marker_and_one_column_quoted_continuations_parse`)
and the e2e tests at the end of `iteration310_yaml_parser.rs`, including the
two-write tests for `|+` / `>+`. Not reproduced: the block scalar change
granit-parser 2.0 lists (a last line holding only indentation, with no final
newline, yielding `"a\n"` instead of `"a\n\n"`) — reads of 28 block-scalar
shapes (literal and folded, keep and strip chomping, CRLF, indentation-only at
end of input) are identical; the written bytes differ only as in 5.

**Snapshot format v8.** The reading changes make an old snapshot wrong, not
just stale: a v7 snapshot built under 1.3 keeps `{"flag": true, "none": null}`
for `flag: tRUE` / `none: nuLL`, where a disk scan now answers `"tRUE"` and
`"nuLL"`, and an incremental `create-index` reuses an unchanged entry (DEC-339)
and so would keep it. `SNAPSHOT_FORMAT_VERSION` bumps 7 → 8 with no field
change, so an older snapshot is refused with the usual warning, falls back to
disk, and must be rebuilt with `create-index`. This reverses DEC-373's
"no bump" reasoning for this release only: see the note there.

## DEC-376: one heading chooser for `find --broken-links` and `links fix`; the `Fixable:` text line spells out its split (2026-11-05) — amends DEC-351

**Decision.** `anchor::suggest_heading` is the only place that names the heading for a broken fragment: the unique exact numbered-heading match (`numbered_heading_repair`, what `links fix --apply` writes) wins, otherwise the unique prefix match (`unique_heading_by_prefix`, DEC-268). `find --broken-links` (cross-file and same-file) and `links fix` (planned and deferred) all call it, so `#Intro` against `# 1. Intro` and `# Introduction` is `1. Intro` on both.
The `links fix` JSON keeps `fixable` as the link bucket (iteration 301's contract: fixable + fuzzy + unfixable + templated = broken) and `anchor_fixable` beside it. The text `Fixable:` line keeps printing their sum (iteration 311, UX-7: an anchor-only vault must not read `Fixable: 0` above an "Apply N fixes" hint) but now spells the split: `Fixable: 5 (0 links + 5 anchor repairs)`.

**Why.** The owner read `fixable: 0` next to `Fixable: 5` as two commands disagreeing. Changing the JSON would break the bucket sum and a tested contract; changing the text back would reopen UX-7. Naming both numbers in the text makes the two reconcilable from either side. **A script that wants "what would `--apply` write" must add `fixable + anchor_fixable`** (the `links fix --help` text says so too).

## DEC-377: four leftovers decided as by design (2026-11-05)

1. **Hint key order.** JSON objects serialize alphabetically (`cmd`, `description`, `writes`) at the serialization boundary, as the typed-output contract (the decision opening this log) says. Object key order is not a contract in JSON, and enabling `preserve_order` would reorder every object in every envelope and fixture. Not changed.
2. **Disk `summary` has no `source` key.** `source` (`index` | `disk`) exists to expose a fallback from a requested snapshot (DEC-360); a plain disk summary has no fallback to report, and a constant key would add noise to every consumer and typed fixture. Not changed.
3. **`find --facet` has a compact text form already:** `find --facet tags --fields file --limit 1 --format text` prints one file and the facet block. `--count` stays "the total only", and `--jq '.facets'` reads them. No new flag.
4. **YAML `.NaN`.** serde-saphyr 2.1 (DEC-375) and DEC-364 resolve signed `-0x1F` / `+0o17` as integers and read `.NaN` as the core NaN. JSON cannot carry NaN, so it keeps the documented `".nan"` string fallback (DEC-350). Pinned by an e2e test.

## DEC-378: a `--jq` result over the output cap exits 1 on a read-only run (2026-11-05) — refines DEC-307

A filter whose output passes 10 MiB is the caller's query being too wide, not a renderer failure. A read-only run prints nothing, exits **1**, and the error names the way out (`--format json` with `--limit`, or a narrower filter). The test is what was **committed**, not whether an effects report exists: a run with at least one committed path in its effects (`set`, `append`, `mv`, … and, since this decision, `links fix --apply` / `links auto --apply`, which now report the files they wrote) keeps the post-write contract — exit 2, effects retained, same hint; a run that wrote nothing (read-only, `--dry-run`, a no-op write) exits 1. Other jq failures (runtime error, time limit, worker abort) are unchanged.

## DEC-379: release mechanics — changelog footer and npm lockfile are generated (2026-11-05)

1. `hyalo changelog release X.Y.Z --apply` derives both footer links from the `[Unreleased]` definition when it is `<base>/compare/<prev>...HEAD`: `[X.Y.Z]: <base>/compare/<prev>...<tag>` and `[Unreleased]: <base>/compare/<tag>...HEAD`, where `<tag>` keeps the previous tag's non-digit prefix (`v`). The previous ref must be `<prefix><X.Y.Z>` and differ from the new tag; any other `[Unreleased]` shape — a first release (`compare/main...HEAD`), a SHA, an already-advanced `v1.1.0...HEAD` — still gets `[X.Y.Z]: TBD` and leaves `[Unreleased]` alone.
2. `xtask generate-npm-packages --generate` rewrites the version-bearing lines of `npm/hyalo/package-lock.json` (root `version` twice, the seven `optionalDependencies` pins, each platform entry's `version` and `resolved`) line by line, leaving every other byte of npm's output alone; `--check` fails on a stale lockfile. A platform entry whose version moves loses its `integrity`, because that hash names the previous tarball and would fail `npm ci`; npm cannot know the new one before publication, and `npm install --package-lock-only` does not restore it for entries already present (measured: 147 hashes stay 147); after publishing, delete the seven platform entries and run the install (147 → 154, entries identical to the generated ones). The seven 0.25.1 entries received their registry hashes.
3. `docs/releasing.md` and the release skill list the 16 files a bump touches.

## DEC-380: honest messages for nine small leftovers (2026-11-05)

`mv` skips a replacement whose new text differs from the old only in Unicode composition (DEC-354). `new --dry-run` hints `=> hyalo new --type T --file F [writes]`. `types list`, `types show` and `new` refuse (exit 1, "unusable") under an unusable `[schema]` or an unparsable `.hyalo.toml`, like a gate, instead of answering "type not found" from the empty fallback. `mv` also drops recomposition-only replacements for frontmatter values and the moved file's self-links, not just inbound body links. `init` reports `unchanged` for byte-identical files (skills, rule, managed section, jev receipt) and warns (`-q` silences) when it replaces a managed section that differed from the template. `read --frontmatter` on a note without frontmatter warns. HYALO006 skips links that walk above the vault root, as `find` and `summary` do. An unreadable `--index-file` hint names the path and adds `--allow-outside-vault` when it lies outside the vault. The in-memory repair note breaks the drift into modified, added and deleted. `lint --rule X` no longer prints unknown-directive warnings (DEC-301: rule X only). No snapshot format change.

## DEC-381: one protected-region model for lint prose rules, fixers and `links auto` (2026-11-05) — amends DEC-294, DEC-271

`BodySyntax` modelled fences, indented code and HTML comments, and every other false positive got its own `if rule_id ==` branch in `lint_body`; `links auto` kept a parallel scanner that knew none of HTML, math or block ids (deep review L-3, L-13; dogfood B-1, B-3, B-4). The two reports were the same hole. `hyalo_core::protected` (`BodySyntax::with_protected`) is now the one answer: sorted byte ranges of **block regions** (raw HTML blocks per CommonMark §4.6, including `<pre>`/`<script>`/`<style>`/`<textarea>` bodies, and `$$` blocks), **inline regions** (code spans, HTML tags with their attribute values across lines, the content of `<a>`/`<code>`/`<pre>`/`<kbd>`/`<samp>`/`<script>`/`<style>`/`<textarea>`, `$…$` and `$$…$$`, `{{ }}`/`{% %}` macro calls, HTML comments, `^block-id`, and the label of a link whose text wraps over lines) and **link destinations**. The scan rides on the existing line loop, is linear (a cross-line tag, macro or label carries a pending start and is retracted at the block end, so a stray `<` or `{{` protects nothing), and is only computed by `with_protected`; `BodySyntax::new` is unchanged for every other scan.

Lint applies it in two places for every stock rule except the code-block-aware ones and `HTML_AWARE_RULE_IDS` (`MD033`): a diagnostic whose start lies in protected text is dropped (a block region includes its first byte, an inline one only its interior, so a heading that merely starts with a code span still fires), and a fix is withheld when the bytes it actually *changes* — the original and replacement minus their common prefix and suffix — reach protected text. A heading containing a code span stays fixable; a URL in `href="…"` does not. `links auto` skips any match that overlaps a protected region or a destination. The per-rule branches for MD034 link markup and MD011 stay as narrow, declared additions, not as the mechanism. Link destinations follow CommonMark §6.3: `](https://x.org is useful.` has no closing parenthesis for its destination and is prose, so a bare URL there is still flagged.

Two scanner decisions ride along. A code span cannot cross from one list item into the next: `ends_inline_construct` (a block boundary or a list-item marker line) now ends an open backtick run in `BodySyntax`, `strip_inline_code_stateful` and so `links auto` (B-14), while `is_block_boundary` is unchanged because auto-link must still read list lines. And the closer search for an unmatched backtick run is capped at 128 lines (`MAX_CODE_SPAN_LOOKAHEAD_LINES`), which makes a block of any size linear (deep review C-2: 22 s for a 60 000-line note with a stray backtick per line); a genuine code span longer than 128 lines is read as literal text. Fence indentation now counts tab stops, so a `\t```json` fence inside a list item is a fence. Both scanner changes alter the links a body yields, so the snapshot format bumps to **v9** (an entry reused by an incremental `create-index`, DEC-339, would otherwise keep links from the old rule; `summary` and `summary --index` disagreed on exactly that).

Measured on MDN, GitHub Docs and the Obsidian Hub with an independent classifier (markdown-it for block structure, regexes per paragraph for the rest): changed edits inside a protected region fell from 341 of 425 (MDN), 709 of 1 368 (GitHub Docs) and 88 of 24 127 (Hub) to 0 of 76, 0 of 658 and 4 of 23 986 (the remaining four are classifier artefacts, listed in the iteration file).

**What the model governs, stated exactly (iteration 329, DEC-402; replaces iteration 327's statement, DEC-400).** `hyalo_core::protected` decides what is prose for the `lint` prose rules, the fixers `lint --fix` runs and `links auto`'s match proposals, as before. Since iteration 329 the *reader* uses a subset of it too (`BodySyntax::for_reader`, DEC-402): raw HTML blocks, `$$` math, HTML tags and the content of `<code>`, `<pre>`, `<kbd>`, `<samp>`, `<script>`, `<style>` and `<textarea>` are neither a link, a heading nor a task, for the link inventory (`find --fields links`, `backlinks`, the graph, `--orphan`, `--dead-end`, `--broken-links`, `summary.links`, HYALO006), `links fix`, `mv`, the heading outline (the promoted `title`, `read --section`, `--section` filters, anchors) and task scanning alike. It stays narrower than the lint view on purpose: the content of `<a>`, link labels, single-`$` math, `{{ }}`/`{% %}` macro calls and `^block-id`s remain readable, `%%` comments keep the reader's own answer, and frontmatter links are unaffected. Search (`bm25`) still indexes the whole body.

## DEC-382: MD010 keeps reporting tabs in code and stops rewriting them (2026-11-05) — refines DEC-294

DEC-294 keeps MD010 checking fenced and indented code on purpose: a hard tab in a sample is a real portability finding. A *fixer* that rewrites the sample is a different act — a Makefile recipe, a Go or TSV sample is tab-significant, and the author, not the linter, knows whether the tab is the point (deep review L-4). The finding is unchanged (same rule, line and column); its `fix` is withheld on code lines, on fence delimiters, and wherever the edit would change protected text (a tab-indented line inside a raw HTML block). Prose tabs are fixed as before. `lint-rules show MD010` still says `AUTOFIX yes`: the rule fixes prose.

## DEC-383: fixers never write overlapping or container-blind edits; five smaller contracts (2026-11-05)

**Conflicts.** Two fixes conflict when their ranges overlap *or* when a zero-width insertion sits at the start of a non-empty replacement. The plain overlap test called those disjoint, applied the insertion first, and the replacement then covered the inserted bytes and left the tail of the original range behind as a stray line (`# Wide\n ## Indented` left a `d` and reported `conflicts 0`; deep review L-1). The loser is now reported as a conflict, and the next `--fix` pass applies it, so the end state is the same and no pass writes corrupt text. An insertion at a replacement's *end* is still fine. **Containers.** MD022 and MD031 insert whole lines without the `> ` prefix, which splits one block quote into three (L-2): inside a block quote their finding stays and their `fix` is withheld. A list item needs no prefix on a blank line, so those fixes stay. MD023 is dropped inside any container: upstream counts the container's own prefix, so a heading flush with its list item looks "indented by 3". **Table cells.** `links auto` and `links fix` write the alias separator as `\|` on a line whose first non-blank byte is `|` (A-3); `mv` and `links fix` already preserved an existing `[[x\|y]]`, and the reader already parses it. **MD011** no longer reads a call followed by an index (the `getGamepads` call from the dogfood report), empty parentheses, or a numeric bracket as a reversed link (B-2) — its "fix" produced `getGamepads[](0)` and a new MD042. **MD034** skips a scheme with no address (`"mailto:"`, `https://` as a word). **`--fix-rule`** is validated like `--rule` (unknown id: exit 1, `no such rule`, case-insensitive; A-19), and `lint --fix` over 200 or more files prints `lint --fix: N/M files` on stderr every 200 files and once more at the end, `-q` silences it (B-13).

**PR #402 review round (iteration 321).** The block tracker is an overlay: it never changes how a line is classified, so `BodySyntax::new` and `with_protected` agree on code, lists and fences. A `$$` block opens only when a line ending in `$$` follows within 128 lines with no fence before it (otherwise `$$` is the shell PID or prose and swallowing the following lines would invert fence parity), closes on a line ending in `$$`, and `$$x$$ and prose` leaves the prose alone. A raw HTML block ends with its quote or list item and may open on a list-marker line; `%%` comment blocks are regions; an unclosed `{{` or raw element stays pending while the scan continues, and a closer already known to be missing on a line is not searched again, so a line of repeated openers is linear. HYALO001 reads the model, MD013 is judged at the line's first byte, a zero-width insertion at a block's first byte is not protected, `--fix-rule` also accepts `SCHEMA` and `FRONTMATTER*`, the table alias separator also covers block-quoted and pipe-less rows, and MD011 keeps a reversed link glued to a word when its right side is a destination.

**`%%` comment blocks (PR #402 review).** The old rule opened a block on a line that was exactly `%%` and closed on the next one. Obsidian templates write `%% note text` … `%%`, so the lone closer was read as an opener and the block ran from there to the *next* comment's closer, hiding the prose and links between two comments (`[[real-link]]` was not inventoried, MD034 fell silent). One definition now serves `BodySyntax` (and so `find`, `summary`, the index, `lint` and `links auto`), the scanner having lost its second, test-only copy: a line whose trimmed text starts with `%%` and holds no second `%%` opens a block, a line whose trimmed text ends with `%%` closes it, and `%%inline%%` is unchanged. An opener needs a closer somewhere after it; if none exists it is prose and does not swallow the file. The search is one scan per failed opener and a failed scan latches (nothing later can succeed), so it is linear; it does not stop at fences, because a comment owns the fences inside it (existing contract), while a `%%` that sits in a fence *before* any comment stays code. Snapshot v9 already covers the changed link extraction.

## DEC-384: one canonical split of an authored link target, shared by the reader and every writer (2026-11-05) — amends DEC-310, DEC-374

**Decision.** `link_target::TargetParts` is the only place that cuts an authored target into `path`, `?query`, `#fragment` and `|alias` (each keeps its own delimiter, so the four pieces concatenate back to the input) and `resolution_path` is the only place that trims, reads `\` as `/` and percent-decodes the path. The catalog resolver, the case index (`bare_stem`), the legacy `discovery` resolver, `mv` (body, frontmatter, outbound, directory-index), `links fix` (round-trip guards, alias fix) and `LinkWriter` all take their spans from it. The three earlier implementations (a `#`-only split in the writers, a `#`/`?` split in the readers, a hand-rolled one in the frontmatter matcher) are gone, and `percent_decode_path` is no longer called outside `link_target`, `discovery` and the fragment comparison in `anchor`.
Five behaviours follow, each an existing contract made true for the spelling it was missed on:

1. **A writer replaces the path portion only.** `mv` of `note.md` rewrites `[[note?x=1]]` to `[[moved?x=1]]`, `[[note?]]` to `[[moved?]]`, and a frontmatter `[[note?x=1#H|a]]` to `[[moved?x=1#H|a]]`; the `?query` the reader strips before resolving is kept as written, in the body, in frontmatter and in `links fix` alike (R6). When the new name itself contains a `?` (a wikilink writes `?` literally, DEC-387) the tail is dropped, because it would read as part of the name. A frontmatter value is matched by the catalog resolver with the link's own source, so `[[./note]]`, `[[../t]]`, `[[x/note]]`, a directory link `[[sub]]` and a bare stem naming a note in a subfolder are found exactly as a read finds them (A-4, R2). `--allow-ambiguous` rewrites every spelling the reader calls ambiguous, `?query` kept, in body and frontmatter alike (R5).
2. **`./x` and `../x` wikilinks are source-relative in every reader** (C-12) **and in every writer** (R1). Before, the catalog read `./x` from the source folder, `discovery` rooted it, and `../x` was called out of the vault. Obsidian's Help pages document only vault-root folder paths, but its "Relative path to file" link format writes exactly this form and `getFirstLinkpathDest(linkpath, sourcePath)` resolves it, and hyalo already read `./x` that way, so `../x` follows. A `../` that climbs above the vault root stays out of the vault. Because such a link is relative to the folder of the file that holds it, moving that file re-aims it: `mv` (single and batch, body and frontmatter) resolves every `./x` and `../x` of the moved file from its old place and re-emits it from the new one, following a target that moves in the same batch. Before this round it left them untouched, so `mv sub/src.md deep/er/src.md` broke five links and `mv sub/src.md other/x/src.md` silently re-aimed `[[../t]]` at `other/t.md`.
3. **A wikilink matches a path suffix** (C-1). `[[x/note]]` names `a/x/note.md` when exactly one note ends in `/x/note.md`; two such notes are `Ambiguous`. It folds case only when `[links] case_insensitive` folds (R3), and a `parent/stem` map in the case index keeps the lookup proportional to the notes sharing that tail, not to every note sharing the stem (R10: 12000 `d<i>/index.md` notes, `summary` user time 0.28 s against a measured 16.9 s for the first version). Obsidian writes this spelling to tell two notes of one name apart. It applies to wikilinks only, after the exact, `./`, `../` and `/index.md` attempts, and it never matches a site-absolute or dot-relative target. `find`'s `ambiguous`/`candidates` fields still describe bare stems only: a partial path two notes share is reported as unresolved with `path: null`, and `links fix` does not list it under `ambiguous_links`; `mv` does list it.
4. **`links fix` asks the reader before it calls a link broken** (A-7). With a complete case index, a link its literal probes class as broken but the catalog resolves (`[[note?]]`, `[[my%20note]]`, `[[n%6Fte]]`, `[[x/note]]`) is not broken. Its `Relocations` bucket gains a count the reader still calls broken (`BrokenLinkReport::unresolved_relocations`), which `summary.links.broken` adds, so a `[m](../note.md)` the reader cannot resolve is counted by `summary`, `find --broken-links` and HYALO006 alike. A bare `[[name]]` relocation the reader resolves by stem stays uncounted. `--expand-short-form` opts out, as it always did.
5. **`rewrite_frontmatter_alias_text`** is the frontmatter twin of the body alias fix (A-1): see DEC-385.

**Ambiguous links get their own graph key (R4, A-7 third disagreement).** A link that names two or more notes (`[[note]]` with a twin, `[[./note]]`, and now a partial path two notes share, `[[x/note]]`) is keyed in the link graph under `ambiguous:<stem>` (behind a NUL byte, which no path holds) instead of under the bare stem, which was also the root note's own key. `backlinks note.md` therefore no longer lists a link `find`, HYALO006 and `summary` call ambiguous, and `mv` (single and batch) probes the moved note's `ambiguous:<stem>` key, so it lists such a link in `skipped_ambiguous` (or rewrites it under `--allow-ambiguous`) instead of silently leaving it to resolve to the twin. Nothing is stored in the snapshot (the graph is rebuilt on load).

**Why.** The review (C-13) found the same wikilink meaning different things in three places, and every writer miss in the dogfood (A-4, C-12, A-7) was one spelling the reader accepted and a writer's own split did not. Fixing the spellings one by one would have left the next one open; the writers now cannot disagree with the reader about where a path ends. No snapshot entry changes (a stored `Link` is parsed exactly as before and resolution runs at read time), so `SNAPSHOT_FORMAT_VERSION` stays 9. Proven on MDN, GitHub Docs and the Obsidian Hub: `find --fields links` (169k links), `find --fields backlinks`, `summary.links`, HYALO006 and `links fix` counts are identical to the baseline except the B-16 suggestions (5 GitHub Docs, 58 MDN) and, after R7, two Hub `emitted_target` values that now carry their label.

## DEC-385: an alias fix keeps the fragment on the target and the alias after it; frontmatter fixes report what they write; `links fix` text names the plain-apply fixes (2026-11-05) — amends DEC-308, DEC-351, DEC-376

**Decision.**

- **A-2.** `[[AKA#Second]]` becomes `[[sub/Target#Second|AKA]]` (target, then fragment, then the alias as display text), never `[[sub/Target|AKA#Second]]`, which turned the anchor into label text and hid a broken one. A link that already carries a label, and an embed, behave as before.
- **A-1.** A frontmatter alias fix writes the declaring note's full vault path over the alias, `"[[sub/Target|AKA]]"`, like the body, instead of the bare basename (which could be ambiguous and dropped the alias). LF and CRLF files take the one code path.
- **B-12.** A frontmatter fix records `emitted_target` (the text between the brackets) like a body one, so `fixes`, `fuzzy_fixes`, `alias_fix_plans` and the text listing show what lands on disk.
- **B-8.** The text report prints `Also written by plain --apply: N case-mismatch, M relocation, K alias fixes (counted in their own lines below, not in the Broken links figure)` when any of them is non-zero, beside `Fixable:`. The JSON buckets and the `Fixable:` sum (DEC-376) are unchanged: `fixable + fuzzy + unfixable + templated` still equals `broken`.
- **B-16.** For a markdown link, `suggested_fragment` is the GFM slug (`index-pages`), the text `links fix` writes for it; a wikilink keeps the heading text (DEC-351). A heading with an explicit `{#id}` suffix still yields the slug of its whole text (GitHub Docs' `session-start-hook-session-start`), because explicit heading ids are not recognised as anchors at all (backlog).

**Why.** Each was a writer producing something other than what the same page's plan, help text or sibling path said it would.

## DEC-386: findings decided without a code change (2026-11-05)

1. **B-9, heading punctuation in anchors.** Not changed. The Obsidian Help page "Internal links" says only that `# | ^ : %% [[ ]]` "may not work as a link"; it says nothing about `&` and nothing about normalising punctuation when a heading link is matched, and Obsidian could not be run here. Treating `D&D WOTC` as `D D WOTC` would be a guess in the direction of hiding broken anchors, so HYALO008 and `find --broken-links` keep reporting them. Revisit with a recorded Obsidian check.
2. **B-6, an above-floor `links fix` target that differs from the corpus's `redirect_from`.** Reproduced (GitHub Docs, `--apply-fuzzy` only): `/get-started/getting-started-with-git` at 0.855 proposes `get-started/learning-to-code/getting-started-with-git.md` while the page's `redirect_from` says `get-started/git-basics/index.md`. The only evidence that separates the two is a GitHub-Docs-specific frontmatter key, so using it would add a corpus feature rather than narrow a rule, and no rule on the text alone tells a moved article from a different article with the same basename. The measured precision stays above the documented 99.3% (2166 of 2170), the proposal is behind `--apply-fuzzy`, and the confidence is printed with it. Not changed.
3. **C-18, `links fix` is O(broken x files).** The candidacy gate gets an exact upper-bound pre-check (`CharHistogram`): the number of characters two keys can share caps Jaro, and Winkler's bonus lifts a score `j` to at most `0.4 + 0.6 j`, so a pair whose bound is under `--threshold` is skipped without a Jaro-Winkler call. It never drops a hit (a test checks every pair of a key list at five thresholds). The shortlist is still cached per distinct target and the result is byte-identical; no cap, no flag. The order of growth is unchanged: only the constant drops.
4. **C-7.** `apply_replacements_observed` compares `line.get(pos..end)` with the old text and edits in place, so an offset off a char boundary is skipped as stale instead of panicking, and no longer rebuilds the line per replacement.

## DEC-387: a `?` in a note name is part of the name; wikilinks write `?`, `%` and `:` literally (2026-11-05) — amends DEC-374, DEC-384

**Decision.**

- **Reading.** For a wikilink the catalog first tries the literal path, `?` included (`[[What is this?]]`, `[[Why?#Head]]`, `[[sub/deep?]]`), and only if no note carries the `?` falls back to the `?query` split (`[[plain?x=1]]` is still `plain.md`). Every reader goes through the catalog, so `find`, HYALO006, `summary`, `links fix`, `backlinks` and `mv` agree; `links fix` no longer counts as broken what `find` resolves.
- **Writing.** `encode_destination` encodes for a wikilink only what it cannot carry (`#`, `|`, `[`, `]`, `\\`, control bytes) and a `%` that a percent-decoding reader would swallow (`%23`); `?` and `:` are written literally, so `mv note.md --to 'sub/What?.md'` writes `[[What?]]`, not `[[What%3F]]`. Markdown destinations stay percent-encoded.
- **Not changed.** A markdown destination such as `[b](<What is this?.md>)` keeps its `?.md` as a URL query (BUG-12): Obsidian's markdown links need `%3F` for a `?` in a name, and the writers never produce the other form.

**Unverified against the app.** As far as I know Obsidian does not decode percent escapes in a wikilink, so `[[What%3F]]` would be broken there and `[[What?]]` is the form it writes; Obsidian could not be run here. The literal `%` followed by two hex digits is still encoded (`%2523`), because hyalo's own reader would decode it.

**Why.** The review round (M1) found `backlinks` resolving `Why?.md` while `find` and HYALO006 called the link broken, and `mv` of a `?` note leaving `[[sub/deep?]]` behind; the baseline did the same, but this iteration claims one canonical split.

## DEC-388: the move matrix is the proof that a writer never changes what a link names (2026-11-05)

`iteration322_move_matrix` builds a vault with 15 link forms from `src/a.md` and 13 from the vault root (`[[x]]`, `./x`, `../up`, `src/x`, partial `x/note`, `?q=1`, `#H`, `|l`, embed, directory index, a `?` name, `.md`, markdown `x.md`, `../up.md`, a query and fragment), each in the body and, for wikilinks, in frontmatter. It runs 9 moves (target moved, source deeper, shallower, sideways, source and targets in one batch) with and without a twin note, and asserts: every link that resolved before resolves to the same note (renamed if it moved) afterwards, or `mv` listed it as ambiguous; and the disk and `--index` readings agree before and after. A link that is silently different or silently broken fails the test. It found nothing the review had not, but it is the guard that fails if the source-moved rebase (R1) or the ambiguous-key probe (R4) is removed.

## DEC-389: a snapshot answers like disk or is refused, and a named read repairs the graph (2026-11-05) — amends DEC-339, DEC-302

Four ways an `--index` read could differ from a disk read, one rule: the snapshot is used only when it describes the vault and this run's settings exactly.

1. **The format must match exactly** (A-18). A newer snapshot used to be accepted (`>=`) and an incremental `create-index` reused its entries. A newer binary may have changed what an entry holds, so a snapshot of another version, older or newer, is refused with `index format is newer|older than this binary`, and `create-index` re-scans everything. The "mixed-version team" argument for accepting newer ones did not survive the case that matters: a stale `hyalo` on `PATH` answering from a snapshot a newer one wrote.
2. **The snapshot records the `[links] frontmatter` allow-list its entries were scanned with** (A-6). `create-index` ignored the setting, so the persisted graph carried frontmatter edges a disk scan under `frontmatter = false` does not (`backlinks`, `summary.links`, `--orphan`, `--dead-end` disagreed; `find --fields links` agreed only because a named file is re-scanned). The header field `frontmatter_link_props` is written by `create-index` from the effective config; a run whose config resolves to another list refuses the snapshot with a `-q`-proof warning, and `create-index` does not reuse such entries. **Snapshot format 10.** The same bump covers the entry contents this iteration changes (a task needs whitespace after `]`, a BOM before `# Title` is not part of the heading).
3. **A read whose answer depends on other notes' links repairs the whole drift, not only the named file** (A-5). `backlinks FILE`, `find --file F --fields backlinks|links` and `--orphan`/`--dead-end`/`--broken-links`/`--sort backlinks_count|links_count` used to refresh just the named entries, so a deleted or added referrer was invisible. They now run the same in-memory repair as an unnamed read, with the same `-q`-proof note.
4. **The probes look where discovery looks.** A note that was unparsable at build time and fixed in place is re-scanned when its own mtime is past the build time (A-12), and the directory-mtime probe descends into a hidden directory that `[scan] include` admits (C-16), still skipping `.git`.

Measured: disk against `--index`, byte-compared JSON of `find` (links, properties, backlinks, `--broken-links`, `--orphan`, `--dead-end`), `summary`, `tags`, `properties`, `lint` and 25 `backlinks` each, MDN, GitHub Docs and the Obsidian Hub: 0 differences outside `results.source`. An incremental `create-index` after 20 edits, 5 deletes, 5 renames and 5 additions holds the same header (bar `created_at` and `pid`), entries and graph as `--force`; only the BM25 document numbering differs, and every search, `terms` and ranking command agrees.

## DEC-390: installers and generators answer honestly (2026-11-05) — amends DEC-307, DEC-378, DEC-380

- **A dry run exits 0** for `changelog release`, `changelog add` and `madr toc` too (A-10). `okf index` already did (iteration 274); the three others kept exit 1 as a CI signal, against DEC-307 ("drift lives in the payload") and `.claude/CLAUDE.md`. `results.changed` carries the drift; `--help`, the skills and the tests say so. A wrapper that gated on the exit code reads `results.changed` instead.
- **`append` onto a mapping exits 1** (A-11), like every user error.
- **`init` refuses a `.hyalo.toml` that does not parse** (A-9), before creating anything, and leaves it byte-identical; it used to replace it with `dir = "..."` and lose the schema, views and lint rules to one typo. A byte-identical result is `unchanged` and not a write (A-14, which also stops an unchanged `init` counting as committed, A-13).
- **`deinit` keeps a `.hyalo.toml` that holds more than `dir`** (L-7) and says so; the skills, rule and managed section are installer-owned (`init` rewrites them on every run), so those are still removed. No `--dry-run` flag: the constraint is no new surface, and a `deinit` that cannot take user work needs no preview.
- **A mutation failure that wrote nothing no longer lists effects** (L-15), its hint no longer talks about `task toggle`, and `init`'s failure carries the cause chain (A-15).
- **`[lint.rules.X] severity` must be exactly `error`, `warn` or the historic `warning`** (L-5, review M4). A hand-edited `eror` read as warn and a CI gate never failed. The engine matches case-sensitively, so `Error` and `ERROR` are invalid too. An invalid value takes the DEC-362 route of an unloadable `[schema]`, not the parse-failure route: `lint`, `find --strict` and `views run` refuse, `hyalo config` reports `malformed` with the diagnostic, a plain write is unaffected and `--validate` refuses (as for a schema). The diagnostic names both repairs, `hyalo lint-rules set X --severity warn` and `--severity error`, and picks neither; `lint-rules set` works on such a config because it is a plain write.
- **`changelog`** (L-16, A-20): `release --date` must be a real calendar day; a release below the newest existing one is refused (it would break `VERSION-ORDER`); `add --message` refuses a continuation line that would parse as a heading, a link definition, a rule or a fence; fenced examples are ignored when looking for headings and footer definitions. The `TBD` footer for a non-derivable compare link stays (DEC-379).
- **`new --file` names a note** (L-14): `<stem>.md`, lower-case. `\` is a separator only on Windows, in `new`, `okf`, `changelog`, `madr`, `--files-from` and `[dir]` (L-20, DEC-363).
- **`--jq` keeps leading empty outputs** (L-6): `"", "", "a"` prints three lines.

**Scope of the backslash rule (iteration 327, W13, DEC-400).** "`\` is a separator only on Windows" in `new`, `okf`, `changelog`, `madr`, `--files-from` and `[dir]` is file selection (DEC-363), not link resolution: a backslash in a link target is still a separator on every platform, see the "Backslash links" section of [[backlog/regression-dogfood-2026-10-05-leftovers]].

## DEC-391: a link authored relative stays relative (2026-11-05) — amends DEC-384

`[[../t]]` in `sub/src.md`, moved to `deep/er/src.md`, was written `[[t]]`, and `[[./sib]]` became `[[sub/sib]]`. Both resolve, but a vault in Obsidian's "Relative path to file" mode ended up with mixed forms, and a bare `[[t]]` is fragile. A wikilink written `./x` or `../x` is now rewritten as the relative path from where its note sits after the move, in body and frontmatter, for the moved note's own links, for links to a moved target and for batch moves (`./` in front when it does not walk up). A new `WrittenForm::ParentRelative` carries `../x`; `DotRelative` shares the emitter. A linker that moves in the same batch is written from its new folder. `links fix` keeps the form too (`[[../tgt]]` is fixed to `[[../Tgt]]`, not `[[Tgt]]`), and padding (`[[ ../t ]]`) does not hide it. Markdown links keep their spelling. The move matrix asserts the form: a relative wikilink never turns bare or path-form, and a path or bare one never turns relative.

## DEC-392: robustness decisions of iteration 323 (2026-11-05)

Changed: a non-UTF-8 argument is read lossily with a warning instead of panicking (C-3); a file hyalo creates takes the process umask, not `0600` (C-4); a BOM before the first block of a note stays at byte zero, the new block follows the body's line endings, and `# Title` after a BOM is an H1 (C-5); a bare link destination nests at most 32 parentheses, the scan for a label's `]` is shared by the openers in front of one `]`, an angle destination ends at an unescaped `<` and an autolink at whitespace or `<` (C-6, measured on 160-200 KB single lines: `[a](` x 40 000 11.3 s to 0.03 s, `[a](<` x 40 000 6.8 s to 0.02 s, 200 000 `[` plus `]` 18.9 s to 0.02 s); a failed permission restore after the rename no longer reports a published write as failed (C-8a); `- [x]ample` is prose, a checkbox needs whitespace or the end of the line (C-14, GFM); `language: de-CH` selects German and an unknown per-note value says so once (C-17; string values only); `CON.md`, `a:b.md` and a trailing dot or space are refused on Windows in the shared name check, tested on every platform through a pure function (C-10, L-19); a second, different install of a process-wide setting warns instead of being ignored, compared against what the cell holds (C-11). A mutating command, a dry run included, refuses an argument that is not valid UTF-8 with exit 1 and writes nothing; reads take it lossily (C-3, R14).

Not changed, with the reason: **A-13** (`create-index` half) no longer reproduces: a no-op run already reports `unchanged` and exits 1 over the cap; the `init` half went with A-14. **A-21**: a hidden or ignored note is not part of the vault graph, so a wikilink to it is broken and `backlinks` of it is empty, while a markdown link still resolves by the literal path probe; that is the DEC-342 asymmetry read the other way, and making wikilinks probe the filesystem would break `find --broken-links` parity with Obsidian, which ignores dot-folders. **C-8b**: the bulk path's missing per-file fsync is DEC-317's documented trade; the 48 s to 2.4 s it buys on the Obsidian Hub outweighs a power-loss window the directory fsync already narrows. **C-9**: a rewrite creates a new inode, so owner, ACLs, xattrs and hard links are not carried; documented here, not copied (copying owner would need root). **C-17** non-string `language:` values (`123`, `[de]`) still fall back silently.

## DEC-393: a plain word also matches the dictionary term spelled like it (2026-11-05) — amends DEC-357

`hyalo terms` lists stems, and a stem is not always a fixed point of the stemmer: `respons` (1 365 MDN documents) stems to `respon`, `promis` to `promi`, `databas` to `databa`. A did-you-mean candidate is a dictionary stem, so `find responce` hinted `-- respons` and that command found nothing; of MDN's 60 most frequent terms ending in `s`, 42 returned fewer documents than `terms` listed (B-5). A plain single-token word now compiles to `Node::Word(stems, literal)`: its stems, and the word itself, which stands in for them **only when no stem occurs in the dictionary and the word does**. A document is never counted twice (a first attempt that added the word as one more stem gave `canvas` 29 extra documents and double scores). `find`, `terms`, `--granularity section`, `suggestions`, the "occurs in no document" claim and the "Try OR" probe all read the same rule. Identifiers, prefixes, phrases and quoted words are untouched. **Limit, stated exactly:** the word is searched under its dictionary spelling only when no stem of it occurs. When the stem occurs, only the stem is searched, so a document `terms` files under the typed spelling (the word `respons` itself, stem `respon`) is found by the word that stems to it, not by `respons` when some other document stems to `respon`. The union was tried and dropped: an English query then matched a German note's unstemmed token, against the language precedence that iteration 292's reference model pins. A quoted phrase gets the same fallback per position (`"respons time"`), at most three differing positions, and a document holding several spellings scores once. No snapshot change: query-time only.

Measured on the Obsidian Hub, GitHub Docs and MDN, through `--index-file`: of 160 generated misspellings per corpus (swap, drop or substitute a letter of a frequent term), 149, 152 and 155 had no result; they drew 396, 421 and 455 candidates, and every candidate returns documents, plain and inside quotes, as does every corrected query (0 failures). Of 100 listed terms per corpus, `find` returns the count `terms` lists for 298 of 300; the other two (`occasion` 26 against 2, `disagre` 3 against 2, GitHub Docs) are the limit above.

## DEC-394: the title saturates on its own and its weight multiplies it (2026-11-05) — amends DEC-337

`[search.weights] title = 10` changed nothing (B-7) because title, headings, tags and prose were summed into one weighted term frequency and passed through one saturating curve: `tf * 2.2 / (tf + 1.2 * len_norm)` has a ceiling of 2.2, and a term repeated twenty times in a long page is as saturated as a title hit. `addEventListener` ranked 43rd of 2 166 in a band scoring within 0.2. A tenfold title weight moved a score from 12.7 to 12.7.

The title is now scored apart: `weight_title * sat(tf_title / (1 - b + b * title_len / avg_title_len))`, added to the saturating pool of prose, headings and tags. The weight is a plain multiplier (`title = 10` ranks harder than `title = 3`; on MDN `getElementById` scores 17, 28 and 65 for 1, 3 and 10, against 12 at all three before), and a title that is only the query beats a long identifier title that contains it (BM25F field-length normalisation, the average taken over non-empty titles at query time, no snapshot field). Headings and tags stay in the pool: a variant that saturated them separately lost GitHub Docs pages with many headings mentioning the term (`Writing workflows` 1st to 26th) and was dropped. Scores are larger than before (a single title hit adds up to `3 * 2.2`); ranks are what to compare. Section scoring (DEC-334) is unchanged.

Measured against the baseline build on fresh copies of the three corpora. Fixed query list (29 queries naming an API, element or topic with an obvious canonical page): 19 improved, 9 unchanged, 1 worse; `addEventListener` 43 to 1, `content security policy` 46 to 3, `service worker cache` 27 to 12, `workflow syntax` 28 to 1, `personal access tokens` 9 to 1, `fetch` 30 to 8, `video element` 12 to 1. The one loss is `flexbox` 3 to 9, where the canonical `Guides/Flexible_box_layout` has no "flexbox" in its title and pages literally titled Flexbox now lead. Queries that ranked well before: for 120 random pages per corpus, searching a page's exact title: MDN top-1 69 to 106, MRR 0.710 to 0.937 (47 better, 2 worse); GitHub Docs 81 to 103, 0.762 to 0.887 (32 better, 4 worse); Obsidian Hub 113 to 117, 0.966 to 0.988 (6 better, 1 worse). Disk and `--index` return byte-identical ranked results for 38 queries.

## DEC-395: hints are commands you can run or notes you can skip (2026-11-05) — amends DEC-313

- **An advice-only hint prints as `note:`**, not `->` (B-11): `->` promises a command to run, and an agent that runs every `->` hint tripped over `-> all 6 broken link(s) are site-absolute...`. JSON keeps `cmd: ""` (documented since iteration 192, typed in the TS API); a consumer skips an empty `cmd`. Judgement call: moving the notes out of `hints[]` would add a key to every envelope, against the no-new-surface constraint. The site-absolute note no longer claims a `site_prefix` fixes links that point outside the vault.
- **A hint carries what its command accepts** (B-17): `config` threads an explicit `--format` and `--index-file`; `types`, `views` and `lint-rules` pass their `--index-file` on to the hints that read a snapshot (`summary`, `lint`).
- **The slow-query hint is a command wherever `--index` exists** (B-15, B-18): `properties`, `tags`, `backlinks FILE` and `read FILE` re-run with `--index`; `lint --fix` no longer says "create an index" after rewriting the files it would have cached. A snapshot whose header names another format is hinted as stale (`create-index`), never as `--index`, by `index::peek_format_version`, which reads the header's first key out of the first 64 KiB, not the snapshot (a header holds every attachment path and can be larger than that); a header it cannot decode is no verdict and falls back to the mtime probe. An index this run asked for and refused is rebuilt where it lives (`create-index --output <that path>`), a path that does not exist is "create an index", not "stale", and a `--index-file` that is missing or refused is not threaded into other commands' hints. The `--index` re-run keeps `--glob`, and `read`'s `--section`, `--lines` and `--frontmatter`. No snapshot change.
- **A hint must lead somewhere** (B-18): `find --orphan` no longer offers `backlinks` (0 by definition); a zero-result `"a b"~5` offers the `OR` of both orders, not the reversed phrase whose own hint offered the original back; `Apply 1 fix`, `Apply 1 auto-link`.
- **`set`/`remove`/`append` without a target name the positional form** (L-12).

## DEC-396: the gates fail when they should (2026-11-05) — amends DEC-346

- **L-8** `workspace_root()` walks up from `CARGO_MANIFEST_DIR`, else the current directory, and parses `Cargo.toml` for a `[workspace]` table; no workspace is an error, not `.`.
- **L-9** `check-pi-runtime` refuses a symlinked `node_modules` and compares `node_modules/.package-lock.json` with `package-lock.json` (version drift, installed-not-locked, locked-not-installed bar optional); it prints the esbuild and typescript versions it built with.
- **L-10** `check-mutation-journal` classifies every module under `commands/` (mutating, non-mutating, persistence) and fails on an unclassified or vanished one; the journal reference is an identifier in non-test code found with `syn`, not a substring (the `mutation` helper named it in a doc link only and was misclassified as a writer); the dead `src/run.rs` exemption is `run.rs`.
- **L-17** `check-jq-recipes` runs a recipe only if its subcommand is on a read-only allow-list or it carries `--dry-run`; global flags before the subcommand are skipped.
- **L-18** `check-help-drift` enumerates every page from the binary's `Commands:` blocks, recursively, and fails when a page cannot be rendered (a non-zero exit or a build failure is no longer "help"). A nested action needs its own EXAMPLES block or an example line for it in its parent's help. The enumeration found one real gap, `drop-index`, now with examples. The walk and `check-command-reference` fail when the listing lacks sentinel pages (`links fix`, `task read`, `tags rename`, `lint-rules set`, ...), so a parser that lost its tail cannot pass with nothing checked; the `mutation_journal` gate skips `#[cfg(test)]` uses and methods, and the `run.rs` exemption is deleted.

## DEC-397: small decisions of iteration 324 (2026-11-05)

- **N1** `lint-rules set` over an unusable stored override says "effective state unchanged; the stored override was rewritten" ("would be rewritten" under `--dry-run`) instead of "(no change)" beside a write.
- **N2** a multi-line flow list whose comment cannot be kept (`tags: [a,\n  b] # n`) is rewritten as a block list as before, and now says so on stderr, with the file's path; an apostrophe inside a plain scalar (`it's`) does not open a quote.
- **N3** `read --section` drops a leading BOM from the excerpt (the BOM marks the file, not the section); plain `read` and `--lines` still print the file's bytes.
- **C-15** `hyalo-core` is published, so the dead public items were narrowed rather than all deleted. Public and removed: `CaseInsensitiveIndex::alias_count`, `FilenameTemplate::matches_path`, `discovery::reset_scan_excluded_count`/`reset_gitignore_dropped_count`. Public and now `pub(crate)`: `ExplicitAnchorScanner` with `explicit_anchor_ids_in_line` and `fragment_matches_explicit_anchor`, `ambiguous_stem_key`, `is_scan_excluded`, `scan_exclude_glob`, `resolve_attachment_from_source`, `SchemaBind::type_for`. Never public (`Document`, the frontmatter frame, `FrontmatterCollector` are crate-private), so unused only: `Document::get_property`/`set_property`/`remove_property`, `opening_span`/`closing_span`, `into_props`, now removed or crate-private. Test-only `plan_anchor_fixes`, `heading_body_lines`, `applied_paths` and `line_is_indented_code` are `#[cfg(test)]`. Kept `pub` because the CLI uses them: `skipped_frontmatter_count`, `invalid_utf8_count`, `from_raw_lossy`. The deprecated inert `WritePhase` stays as the 0.24 migration path. `fuzz/`, the benches and the npm packages use none of these.
- **L-11** the five `serde_json::to_value(..).expect` calls are one `Result`-returning helper; the other listed `expect`/`unwrap` sites became `?`, `take_if`, `if let` and `Context`. `output::output_value` keeps its documented `expect` (derived `Serialize` over owned data).
- **B-19** the MDN anchor figure in `.claude/CLAUDE.md` names its vault root (`files/en-us`: 529 reproduces); `embed` is documented as covering markdown images.

## DEC-398: `npm-launcher` runs on every PR and is a required check (2026-11-06)

`npm-launcher` is the only CI job that runs `npm test`, and on Linux it also packs the npm packages and dry-runs publishing. It was not required, so GitHub would have merged a red run: PR #404 turned `severity = "warning"` into a refused config, and only `pi.test.js` noticed.

A required check that never starts stays pending, and the `main` ruleset has no bypass, so requiring the job while `npm-packages.yml` kept its `paths:` filter would have blocked every PR outside the list (4 of the last 60 merged PRs). The filter goes first, and only then do `npm-launcher (ubuntu-latest)`, `(macos-latest)` and `(windows-latest)` join the ruleset. The order matters: reversing it strands any PR the filter skips.

The filter also left gaps: a PR touching only `pi-package/**` or `crates/hyalo-mdlint/**` skipped the job, although `pi.test.js` bundles `pi-package/extensions/hyalo.ts` and the mdlint crate is compiled into the binary it tests.

A summary job that keeps the filter and reports success for skipped paths was rejected: it saves free minutes on a public repository at the cost of more workflow code. It runs in parallel with `test (windows-latest)`. On the merged heads of PRs 399 to 406 it took at most 7.3 minutes and finished at most 1.2 minutes after the rest of CI; other runs on those branches took up to 9.7 minutes and finished up to 3.5 minutes later. Of its last 100 runs 94 passed, and none of the 6 failures looked like a flake. A docs-only PR now waits for it, and a Dependabot npm PR that fails the package metadata check needs fixing by hand before it can merge.

## DEC-399: the readers agree on a shared partial path, and a snapshot answers like disk or says it cannot (2026-11-06) — amends DEC-374, DEC-389, DEC-390

A read of everything since v0.25.1 as one change found places where the pull requests disagreed with each other or the docs with the code. The behaviour decisions:

- **A partial path two notes end in is ambiguous everywhere** (W8). DEC-374 made a bare stem two notes share ambiguous for `find --fields links`, HYALO006, `links fix` and `mv`; the partial path `[[x/note]]` for `a/x/note.md` and `b/x/note.md` (iteration 322, DEC-384) was ambiguous only for `mv` and `backlinks`, while `find` reported no `ambiguous`, HYALO006 said "does not resolve" and `links fix` said "no candidate". `CaseInsensitiveIndex::ambiguous_candidates` now answers for both through `path_suffix_ambiguity` (`lookup_path_suffix`, two or more matches, sorted), so every reader that already asked it follows: `path` stays null, the link stays broken and counted, `ambiguous: true` with sorted `candidates`, "matches N candidates", `ambiguous_links`, identical on disk and under `--index`. It is asked only of a link that resolved to nothing, so an exact path (`x/note.md` at the root) still wins first, as in the catalog. `./`, `../` and `/` targets are never suffix-ambiguous. `mv`'s filename-only `ambiguous_stem_candidates` is unchanged.
- **`new` and `types` ignore a lint severity** (W10). DEC-390 said only the gates refuse an invalid `[lint.rules.X] severity`, but the same diagnostic rode on `schema_invalid`, which also stops the commands that read the schema (iteration 320). The config now keeps the schema half apart (`schema_only_invalid`): the gates (`lint`, `find --strict`, `views run`) and `--validate` still refuse on either, `new` and `types list`/`show` refuse only on an unusable `.hyalo.toml` or `[schema]`. `hyalo config` reports both.
- **`deinit` deletes a `.hyalo.toml` only when it is byte-for-byte what `init` wrote** (W14). DEC-390 kept a config that held more than `dir`, but a `dir`-only file that carried a user comment, or had been reformatted, was still deleted. The test is now the exact text `init` writes for the `dir` the file names (`minimal_toml_dir`): any comment, spacing change, trailing blank line or second key keeps it and says so. A `dir`-only file a user re-typed identically is indistinguishable from ours and goes; that is the price of not adding a flag.
- **`autofixable` follows the findings** (W7). A rule group is autofixable when the rule can fix *and* at least one reported finding still carries a fix, so a note whose only `MD010` finding is a tab in a code block (DEC-382 withholds the fix) reports `false` and the "Preview auto-fixes" hint, which is gated on it, is not offered for something `--fix` fixes 0 times.
- **One refusal for a snapshot** (W9). Whether a run may read a snapshot was three inline checks (format in the hints and `config`, plus code blocks and the `[links] frontmatter` list in the loader). It is now `SnapshotBuild::refusal`, read by the loader, the hints and `hyalo config` from the same header peek (`peek_build`), so `config` and `types` no longer hint a refused `--index-file`. The header's compatibility fields now sit before `attachments`, within the peek of a vault with thousands of attachments; `summary --index` reports the snapshot's `code_blocks` for every settings refusal, and the help names the reasons.
- **A snapshot is refused over the file set too** (W2). DEC-389 promised "answers like disk or is refused", but after adding `b.md` to `.gitignore`, disk returned `[a.md]` and `--index` `[a.md, b.md]` with no warning; the same for `.ignore` and `[scan] include`. The header records the `[scan] include` globs and a stamp (path, size, whole-second mtime; absent is a stamp too) of each ignore source: `.ignore`, `.gitignore` and `.git/info/exclude` of the vault and of every ancestor, git's global excludes file, and the nested `.gitignore`/`.ignore` files the counting walk met (it already noticed them to fall back; it now remembers them). Loading costs one `stat` per stamp (about 35 on a deep path), `create-index`'s no-op guard compares them, a mismatch warns `-q`-proof and answers from disk. The snapshot format is **11**. Stamps are taken **before** the walk reads anything (a `.gitignore` edited during a long build is then seen as changed, not stamped as current), the nested ones the moment the walk meets them. A git worktree (`.git` as a file: its git dir's and the common dir's `info/exclude` are stamped) and a `.jj` checkout take the layout fallback, which now finds nested ignore files with a walk of its own, and reset the remembered stamps first so none leaks from an earlier header (review round R2). The refusal also compares the vault directory and site prefix (R4), and `hyalo config` judges a snapshot under the resolved config, not process globals that are installed later (R1). Not detected, and said so in the CHANGELOG and the docs: a nested ignore file created after the build, and an edit that leaves an ignore file's size unchanged within the second it was stamped.
- **`links fix` identifies an occurrence, not a key** (W11). `emitted_target` was looked up by `(source, line, old_target, new_target)`, which `[[AKA]] [[AKA#S]] [[AKA|x]]` shares across three different writes; the report showed the first for all. The key now carries the plan's ordinal among plans with that key (the planner already consumes them in order, one per link), the applied list is a counted multiset so one unapplied twin does not drop the other, and the "Apply N fixes" hint counts every bucket plain `--apply` writes (case-mismatch, relocation, alias), not only `fixable` plus anchors. The ordinal is `FixPlan::occurrence`, assigned once over every plan in the order the planner receives them (`assign_occurrences`), so the applied list excludes an unapplied, failed or rejected twin by occurrence, never by key alone (review round R10).

The doc and help disagreements fixed with them: `changelog add --help` said it exits non-zero on drift; the CHANGELOG now lists the user-facing changes under `**Breaking:**` (dry-run exit codes, severity refusal, `init`/`deinit`, `new --file`, the snapshot rebuild as one entry naming the final format), the public API diff of `hyalo-core` against 0.25.1, and the `%%` block change; `docs/configuration.md` and the templates describe the DEC-394 scoring and point at `hyalo config --jq .results.snapshot_format_version` instead of a literal version.

## DEC-400: what the protected-region model and the backslash rule cover, stated as they are (2026-11-06) — amends DEC-363, DEC-381, DEC-390

Text only, no behaviour. DEC-381 now says the protected-region model governs the lint prose rules, `lint --fix` and `links auto` and nothing else: `links fix`, `mv`, the link inventory, the heading outline and task scanning do not use it, so `[[x]]` inside `<pre>`, `$$` or inline `<code>` is a link that `links fix --apply` rewrites and a `# x` inside `<pre>` is the title. Changing that is not decided: the reader counts those as links and the writer agrees with the reader (DEC-384), and what counts as a link needs evidence of what Obsidian does. Filed as [[backlog/done/link-inventory-ignores-protected-regions]]. DEC-363 and DEC-390 now say their backslash rule covers file selection, not link targets, where `\` still separates on every platform; the open question is in [[backlog/regression-dogfood-2026-10-05-leftovers]]. Nothing was changed. **Superseded in part by [[decision-log|DEC-402]]** (iteration 329): the reader now honours the protected regions, so the paragraph above no longer describes `links fix`, `mv`, the link inventory, the outline or task scanning; the backlog item is closed.

## DEC-401: `ctrlc` needs SIGINT, SIGTERM and SIGHUP at their default (2026-11-06) — amends DEC-369

DEC-369 says `ctrlc` refuses when SIGINT has a non-default disposition and lists `nohup` among the launchers that ignore it. Both are too narrow: with the `termination` feature hyalo enables, `ctrlc` refuses when any of SIGINT, SIGTERM or SIGHUP is not at its default, and `nohup` ignores SIGHUP, not SIGINT. A background job of a non-interactive shell ignores SIGINT; under job control it does not. Behaviour is unchanged: if the handler cannot be installed the filter runs without cancellation, inside the 3 s deadline.

## DEC-402: the reader honours the protected regions (2026-11-07) — amends DEC-381, DEC-400, DEC-384, DEC-353

**Decision (the owner's, not a verified Obsidian behaviour).** Text in a raw HTML block, a `$$` math block or span, an HTML tag, or the content of a code-like HTML element is not a link, a heading or a task. Before this, `links fix --apply` rewrote `[[x]]` inside `<pre>`, `$$` and `<code>`, and a `# x` inside `<pre>` became the title ([[backlog/done/link-inventory-ignores-protected-regions]], DEC-400). The evidence on Obsidian is thin: there is no official statement, and the forum reports lean towards "not a link" for comment-like markup. This record states it as the owner's decision and does not claim that Obsidian behaves this way; the backlog item's open question stays open as a question about Obsidian, and is closed as a question about hyalo.

**One rule, in the reader.** `BodySyntax::for_reader` builds the protected-region model (DEC-381) and blanks the part the reader does not parse out of the view the scanner hands every consumer (`BodySyntax::reader_line`). The link inventory, `links fix`, `mv` (both go through `LineScanner`, DEC-384), the heading outline, title promotion, task scanning and `read --section` all read that one view, so a link the reader counts is exactly a link the writers rewrite; no writer was changed and no second scanner was added. The blanked set is `ProtectedRegions::opaque_ranges`: raw HTML blocks (CommonMark §4.6 start conditions 1 to 7), `$$` blocks, inline `$$…$$`, HTML tags (their attribute values too) and the content of `code`, `pre`, `kbd`, `samp`, `script`, `style` and `textarea`. It is deliberately smaller than the lint view: the content of `<a>` (scanned, so a `<code>` inside link text is blanked), `<span>` and other inline wrappers, link labels, single-`$` math (`costs $5 and [[x]] for $6` keeps its link), `{{ }}`/`{% %}` macro calls and `^block-id`s stay readable. Frontmatter links are unaffected.

**CommonMark, checked.** A `<div>` block ends at a blank line, so `<div>\n\n[[x]]\n\n</div>` IS a link while `<div>\n[[x]]\n</div>` is not; `<pre>` runs to `</pre>`; `<details>` follows the `<div>` rule. Three corrections to the model came out of comparing it with markdown-it: (1) a closing `</pre>`, `</script>`, `</style>` or `</textarea>` alone on a line starts a condition 7 block, as in cmark, commonmark.js and markdown-it, where the model wrongly excluded it (this also changes what lint treats as an HTML block); (2) inside a raw HTML block a fence marker is HTML text, not a fence, for the reader only: an unbalanced `~~~` in a `<details>` block used to flip fence parity and hide every link to the end of the note (lint keeps the overlay contract that `new` and `with_protected` agree on fences); (3) the explicit anchors of DEC-353 (`<a id>`, `<a name>`, `<hN id>`) are read from a separate markup view (`FileVisitor::on_markup_line`), because the reader view blanks the tags they live in. The review round (PR #411) added four more corrections. (4) A tag is blanked only if it parses under the CommonMark §6.6 grammar (a tag name, then attributes that are a valid name with an optional value, a closing tag with nothing but whitespace): `if a<b see [[x]] and c>d then` and `| a<b | [[x]] c>d |` held three real links that the first version blanked as a tag, since `[[x]]` is not an attribute name. The grammar state crosses lines, so a tag that spans lines meets it too. (5) Inline spans are marked with a control byte, not blanked to spaces: `<b>- [ ] x` and `<span>- [ ] x</span>` became a task through the three spaces left in front of `-`, and `task toggle --all` then exited 1. (6) `%%` inside a raw HTML block is HTML text, like a fence (a `%%` line in `<pre>` swallowed `</pre>` and hid every link to the end of the note). (7) A quoted HTML block ends at an unquoted blank line. A block of one tag alone on a line is not a way to hide text in an `<a>`: `<a href="u">`, `[[x]]`, `</a>` on three lines is a condition 7 block and hidden, which the CHANGELOG now says. Known gap, in the retaining direction: a condition 7 block (one complete tag alone on a line) starts only after a blank line in the model, while CommonMark also starts it after a heading, an indented code block or a closed HTML block (`# T\n<img src=a.png>\n[[x]]` hides `[[x]]` in markdown-it, not here). The model keeps a link there rather than hide a real one.

**`%%`.** The reader's answer is unchanged. The model's `%%` block regions are fed from the reader's own `percent_comment` flags and are not part of the blanked set, so there is no case where the two disagree; none was found.

**Measured.** Snapshot format **12** (a reused v11 entry would keep the old links, headings, tasks and anchors). Against a baseline built from dcf08299, on fresh copies, disk with hints off: `find --fields links`, `--fields properties,title,sections,tasks`, `--broken-links`, `--orphan`, `--dead-end`, `summary`, `tags`, `properties` and `lint` differ on MDN (14 375 files) and the Obsidian Hub (6 520) in **nothing**, and on GitHub Docs (3 710) only in the four broken-anchor flags of DEC-403. Lost links, headings and tasks: 0, 0, 0 in every corpus. That is a statement about the corpora, not a proof: markdown-it finds **no** reported link inside an `html_block` in the baseline output of any of them (0 of 20 975, 73 150 and 75 140 body links), so none holds a form this change affects. The proof is the table test `iteration329_reader_honours_protected_regions` (15 constructs x `find` links/tasks/outline/title on disk and `--index`, `backlinks`, HYALO006, `links fix --apply`, `mv`; it fails without the fix) and a randomized differential against markdown-it (round 1, 4 000 notes of block-level fragments, missed the tag-grammar bug above; round 2, 25 000 notes with stray `<` and `>`, generics, `a < b`, arrows, table cells, blockquoted HTML, multi-line tags and `<code>` in `<a>`, checked in both directions: 0 notes where the reader loses a link markdown-it reads as prose, 614 where it keeps one markdown-it hides, the known gap above; the previous head loses a link in 2 973 of the same 25 000; `%%` is Obsidian's and has no oracle, so it is in the table test). Disk and `--index` are byte-identical on all of those commands outside the documented provenance keys (`source`, `index_format_version`, `code_blocks` of `summary`); an incremental `create-index` equals `--force`. MDN, same session, base against new: `create-index` cold 4.94 s against 4.67 s wall (CPU 12.4 s against 11.1 s), `lint` 8.24 s against 8.00 s, `find --broken-links` 2.76 s against 2.78 s; the load average was above 20 throughout, so differences under about 10 % are noise.

## DEC-403: a heading's `{#custom-id}` is an explicit anchor (2026-11-07) — amends DEC-353

`## Session start hook {#session-start}` (GitHub Docs, kramdown, Pandoc) declares the id `session-start`. `anchor::heading_custom_id` reads it from the reader view of a heading line (an ATX heading of up to three spaces of indentation, ending in `{#id}`, the id free of whitespace and braces) and `ExplicitAnchorScanner` adds it to the explicit anchors of DEC-353, matched byte-for-byte: `#Session-Start` stays broken. It is additive. The outline keeps the heading text exactly as written, braces included, because Obsidian shows `{#id}` literally and a wikilink fragment matches heading text. **The slug is unchanged:** `github_slug("Session start hook {#session-start}")` is still `session-start-hook-session-start`, so a link written against that slug keeps resolving. That is lenient, not exact: the rendered GitHub Docs page replaces the generated id with the custom one, so `#session-start-hook-session-start` is not a working link on the site. Dropping the generated slug would have changed `suggested_fragment`, `links fix`'s anchor repair and every existing resolution for a fix nobody asked for. Measured on GitHub Docs (3 710 files): broken anchors **370 to 366**. Exactly four links stopped being broken, all in `copilot/how-tos/copilot-sdk/` (`features/hooks.md` lines 29 and 34, `hooks/hooks-overview.md` lines 32 and 33), pointing at `session-lifecycle#session-start` and `#session-end`, the two headings in the corpus that carry a custom id; all four are correct links. No other anchor result changed.

## DEC-404: a bulk rewrite is `BulkRewrite`, not `PerDirectory` (2026-11-07) — amends DEC-317, DEC-323

**What was wrong.** DEC-317 says a bulk phase pays the content fsync once per directory instead of once per file. Since iteration 293 (v0.24.0) only `Durability::BulkRewrite` skips the per-file `sync_all` in `stage_replacement`; `Durability::PerDirectory` flushes every file and defers only the directory fence. `mv`/`links fix` (`link_rewrite`) chose `BulkRewrite`; `lint --fix` and `PreparedChangeSet` (`set`/`append`/`remove --glob`, `properties rename`, `tags rename`) chose `PerDirectory`, so they paid the macOS full-device barrier per note again. The Obsidian Hub's `lint --fix` (6 520 files, fresh copy per run, release builds, 3 runs): dcf08299 **38.7 s, 38.7 s, 40.8 s** (load average 4.7 to 9.7), the PATH build d1801b5a **39.0 s, 40.3 s, 39.1 s**, this branch before the fix **39.3 s, 40.2 s, 40.5 s** (load up to 14.6): the same 39 s whatever the load, 79 % CPU and 20 s of system time, which is the signature of a serial barrier and not of contention. The v0.25.1 source of this path is identical to dcf08299's (not timed separately).

**The fix.** `Durability::for_rewrites(count)` is the one threshold (more than 8 candidates is `BulkRewrite`, otherwise `PerFile`) and `lint --fix`, `PreparedChangeSet` and `link_rewrite` all call it. `count` is the candidate set, which is not known to be the number of notes rewritten, so a `BulkRewrite` session counts the replacements it really stages (one counter shared by every worker): the first eight flush their content like a single-file mutation, and only a ninth and later skip the flush. `lint --fix` over a big vault that changes one note, or `set --glob` that matches one, keeps the full guarantee. The commands that take this path are `lint --fix`, `mv` and `links fix --apply` (rewrites), `set`/`append`/`remove --glob`, `properties rename`, `tags rename`, `task toggle`/`set` over several files and `types set --default`. After: **4.8 s, 4.8 s, 5.0 s** at load average 10 to 14, 5.1 s at load average 11 and 4.2 s (median of 3, load average 7) after the review round, and 7.8 s at a load average above 100 (another session was running). DEC-317's 2.35 s was measured on an idle machine; it is not reproduced here, and the number to quote is the measured one. `mv`'s rename session (`execute_batch_mv_with_session`) stays `PerDirectory`: it renames, it does not rewrite content. Tests that fail without the fix: `lint_fix_batches_more_than_eight_files_into_one_shared_per_directory_session` (the observed policy), `a_bulk_change_set_does_not_flush_every_file` and `a_bulk_rewrite_phase_flushes_the_first_eight_notes_it_really_writes` (a `SyncFile` fault fires only where a file is flushed).

**What is given up, stated plainly (PR #411 review).** DEC-317 and the first version of this record said atomicity is untouched. That holds against a reader and against a crash of the *process*: the rename is atomic. It does **not** hold against power loss or a kernel panic before the OS has flushed: `finish()` fsyncs the directories only, so a rename can reach the disk before the content of the file it points at, and on a filesystem that reorders them (XFS, NTFS) the note can be empty afterwards, which running the command again does not repair. A bulk rewrite past the first eight notes is therefore atomic against a process crash and not guaranteed against power loss until the OS has written the data out. The design is unchanged here. The option is filed as [[backlog/done/bulk-rewrite-durability-against-power-loss]]: write every temporary file, flush once, then rename. On macOS `sync_all` is `F_FULLFSYNC`, a whole-device barrier, which is where the time goes.

## DEC-405: CI checks that the fuzz targets compile, and nothing more (2026-11-07)

The owner's rule stands: cargo-fuzz and Miri never run in CI or in a release workflow, because they are slow and unbounded. `fuzz/` is its own workspace, so `--workspace` never builds it and iteration 324's narrowing of the `hyalo-core` API could have broken the targets unseen. It compiles today, on stable (rustc 1.99.1, `cargo check --locked --bins`, no nightly needed, nothing executed). The `quality-gates` job runs exactly that as one step (`cargo check --locked --bins --manifest-path fuzz/Cargo.toml`), with a comment saying it only compiles. If a future `libfuzzer-sys` needs nightly just to type-check, the smallest alternative is to drop the step, not to add a nightly toolchain to CI.

## DEC-406: the graph is resolved on first read, and a named refresh that finds nothing new changes nothing (2026-11-07) — amends DEC-339, DEC-368, DEC-389

Two pieces of repeated work on the `--index` path, removed without changing an answer.

1. **The graph is lazy.** A load, `set_resolution_options` and every `finish_changes` used to rebuild the link graph eagerly, so a normal run built it twice before any command read it and `tags --index` never read it at all. `SnapshotIndex` now holds a `OnceLock<LinkGraph>`: a replaying load leaves it empty, `configure` and a finished change invalidate it, and `link_graph()` resolves it from the entries and the run's options on first use. `RefreshWork::graph_rebuilds` counts resolutions, not invalidations. The persisted graph is still read only on a non-replaying load (`create-index` reuse), as before. An older-format or refused snapshot never reaches a graph build now; it used to pay for one before being thrown away.
2. **A named refresh compares before it replaces.** `refresh_entry_and_links_at` (reached by `backlinks`, `read`, `find --file`, `lint FILE`) rescanned, replaced the entry and called `changed()`, which rebuilds the graph and decodes the whole BM25 section. It now keeps the entry, and does not call `changed()`, when the rescan serialises, by field name, to the same bytes in every field but the BM25 tokens (a first draft used the positional encoding, under which `[t](b.md#x)` and `[t](b.md?x)` encode alike). A loaded entry holds no tokens (the postings do, and reading them back is the decode being avoided), so the tokens are compared only when the entry has them, and otherwise the caller says whether it ranks: `refresh_if_changed_at(…, tokens_matter)` is `true` for a `find` with a PATTERN, for every write (`lint --fix FILE --index` crosses the same bridge and saves the postings) and for every caller outside the named-read bridge, `false` only for the other named reads. With `tokens_matter` and a BM25 section the refresh still happens, exactly as before.

**The one blind spot, stated.** A named read that neither ranks nor writes, on a note edited so that its size, its mtime second, its line count and every property, tag, heading, task and link are unchanged and only prose words differ, keeps the old postings. It is the same-second blind spot DEC-302 already documents for the stale probe; no non-ranking command reads the postings, and a ranking `find` refreshes. An edit that changes anything else is caught: the staleness matrix (an edit, an edit keeping size, an edit keeping size and mtime, a delete, an add; `backlinks`, `read`, `find --file`, `lint FILE`) matches disk, and matches the baseline binary difference for difference.

No snapshot-format bump: no entry's contents changed. Measured on MDN: `tags --index` 3.11M to 0.95M allocations, `backlinks --index` 6.81M to 2.02M, ranked `find --index` 5.81M to 3.66M.

## DEC-407: lint shares one comrak parse among the rules that cannot tell, and MD034 reads only the lines that can hold a URL (2026-11-07)

1. **One comrak parse for the `AstRule`s.** `HyaloLintEngine::lint_body` called `Rule::check`, which is `check_with_ast(doc, None)`, so each AST rule parsed the body again. A first draft passed `Some(ast)` to every rule, as upstream's registry does, and that is **not** the same: rules that implement `check_with_ast` themselves may branch on the option. MD051, MD056 and MD059 do (`None` takes a line-based path, `Some` an AST path), so `lint` lost MD056 findings and their fix, MD059's column went from 2 to 1 and MD051 flagged `[x](#nowhere)`. The engine now holds an allow-list, `AST_SHARING_RULES`: the 26 stock rules that are upstream `AstRule`s (MD001, 002, 004, 005, 007, 009, 011, 014, 018, 022-026, 029, 031-034, 040, 042, 043, 045, 046, 048, 058), whose wrapper runs `check_ast` on the given tree for `Some` and on `Document::parse_ast` for `None`, the same tree. Every other rule gets `None`, exactly as `check` always passed, so a rule added upstream is safe by default. The other 30 stock rules either ignore the parameter (`_ast`) or are the three above, so they gain nothing from sharing and are left alone. The tree is only read: no `AstRule` in `mdbook-lint-rulesets` 0.16.2 mutates it. With fewer than two allow-listed rules enabled nothing is shared; an `AstRule` handed `None` parses for itself, so one rule costs the same either way.
2. **MD034 sees `doc.lines` with the scheme-free lines emptied.** Unchanged from the first draft: upstream MD034 reports only where `http://`, `https://`, `ftp://` or `mailto:` starts, byte for byte, and reads each line on its own, so a line holding none of them cannot produce a violation and emptying it changes no line number or column. Every other rule, and the engine's post-filters, see the original document.

Proof: tests run every registered stock rule on 17 bodies (CRLF, a BOM, a suppression comment, ragged tables, anchors, emphasis-as-heading), the allow-listed ones with the shared tree against `check`, MD034 over the full and the emptied document, and `lint_body` with **every** stock rule enabled against each rule alone (default-off rules included; this test fails if the allow-list is replaced by "every rule"). The corpus differential enables every stock rule too: my own runs used plain `lint`, which lists 50 files and 3 findings per rule and so sampled the output; the review repeated it uncapped (`--limit 0 --max-per-rule 0`, every stock rule, three corpora, disk and `--index`, and `lint --fix` trees) and found it byte-identical to the baseline. The first draft, which shared the tree with every rule, differed there: MD051 0 to 286 and MD056 422 to 0 on GitHub Docs, MD051 5 to 2377 and MD056 15 to 0 on MDN.

## DEC-408: a bulk write phase stages and flushes every note, then renames (2026-11-07) — amends DEC-404, DEC-317, DEC-323

**What was wrong.** DEC-317 and DEC-404 let a bulk phase rename a note before its content was on disk (the first eight flushed, the rest did not, and `finish` fenced the directories only). After power loss or a kernel panic a rename could be on disk without the content, and on XFS or NTFS the note could be empty with the original gone; running the command again does not repair that. The owner's decision, not reopened here: write every temporary file, flush once, rename them all, fence the directories. After power loss every note is whole, the old bytes or the new, never empty; a set of notes may be a mix of old and new.

**The design.** `Durability::BulkRewrite` stages a replacement instead of publishing it. `stage_replacement` verifies the source, writes the sibling temp file, sets its permissions and closes it; `publish_replacement` hands a `Staged { entry, temp: TempPath, tracked, source }` to the session. `WriteSession::finish_staged` then does, in this order: flush every staged file on the rayon pool; one barrier per device; verify each source again and rename (on the pool); fsync the touched directories on the pool and run one barrier per device. It returns a `FinishReport` naming every queued note it did not rename; `finish` is the same call as a `Result`. A `BulkRewrite` session dropped before `finish` renames nothing and its `TempPath`s delete the temp files. `Durability::for_rewrites(count)` is `BulkRewrite` for two or more notes and `PerFile` for one; `BULK_REWRITE_MAX` and the eight-note counter are gone, because one path now gives the guarantee at the cost of one barrier, which is cheaper than the eight full flushes it replaces (a phase of 8 notes, GitHub Docs: 0.20 s to 0.11 s).

**The flush and barrier, per platform** (`rooted/barrier.rs`; each FFI call is a small wrapper with a SAFETY comment; amended by DEC-409).

- macOS: a plain `fsync` per file (0.03 ms a file measured on APFS) and one `fcntl(F_FULLFSYNC)` per device before the first rename, 37 ms on the Hub. Rust's `sync_all` is `F_FULLFSYNC` on every call: 6 500 files took 28.7 s on 8 threads and 39.8 s on 1; `fsync` per file plus one `F_FULLFSYNC` took 0.59 s and 0.74 s. A volume that refuses `F_FULLFSYNC` (`ENOTSUP`, `ENOTTY`, `EINVAL`: SMB, NFS, FAT) keeps the per-file `fsync`, the strongest thing it offers. Relied on: `F_FULLFSYNC` flushes the drive cache for everything fsynced before it, which Apple documents and which cannot be tested here.
- Linux, Windows and other platforms: `sync_all` per file (a Linux `fsync` flushes the device cache for that file; `FlushFileBuffers` on Windows), no volume barrier. There is no unprivileged one on Windows, and `syncfs` on Linux writes out every dirty page of the filesystem and reports errors of unrelated writers (DEC-409). Neither is measured here. Directory-entry durability on Windows was already unavailable.

A vault can span filesystems (a nested mount). The barrier is per `st_dev`: `finish_staged` records the device of each flushed file and runs one barrier for each distinct one, anchored on a directory of that device. Symlinked directories cannot escape the vault root (`Root::check` canonicalises and requires the result inside it), so only a mount inside the root can add a device.

**What the audit found.**

- *A note written twice, or read after it was written.* Real: `lint --fix` writes the frontmatter fix, recaptures the published file through the receipt, then writes the body fix. A staged write is invisible until the rename, so `OwnedPublication::capture_verified` on a staged entry returns a capture that holds the staged bytes and verifies against the old file (`CapturedInput::base`), and the second write replaces the first in the session's map (keyed by path), so a note is renamed once. After the rename the receipt reads the file as before. `mv` finishes its rewrite phase (and so its renames) before it moves or restores anything, and `links fix` makes one plan per file; neither is affected.
- *The lost-update guard.* The window between staging and rename is now the length of the phase. `finish_staged` runs `CapturedInput::verify` (identity, then size and hash of the live bytes against the original's, DEC-409) immediately before each rename; a note that changed is skipped, listed as `Unpublished` with `is_source_conflict()`, and the others are renamed.
- *Failure semantics.* A staging step that fails in a way that says the staged set cannot be trusted (a full disk, a failed write) poisons the session: `finish_staged` renames nothing, every temp file is removed and every queued note is reported as not written. A failure that concerns one note (a `SourceConflict`, `PermissionDenied`, `NotFound`, a read-only volume) does not: that note fails and the others go ahead, as before. A failed flush or barrier renames nothing. A failed rename (or a source that changed) leaves that note as it was and the rest are renamed, so the phase can end as a mix; the report names exactly the notes not written. Callers settle their effects against it (`apply::settle_effects`, `link_rewrite`, `lint --fix`): a queued note that was not renamed becomes `FailedBeforeCommit` (`SourceConflict` or `Io`), a renamed one whose fence failed becomes `CommittedWithFinalizationError`. The exit code is where DEC-409 corrects this record: it is not unchanged by itself, so `lint --fix` takes the claim back out of its listing, totals and exit status.
- *Temp files.* Up to one per rewritten note exist at once (6 429 for the Hub's `lint --fix`, 7 before). They stay beside their note, so the rename is atomic, and are hidden and extension-less (`.hyalo-tmp-XXXXXX`, DEC-409), so a scan, `discover_attachments` and a concurrent hyalo read never list them. Every error path, a dropped session and a signal remove them (DEC-409); SIGKILL and power loss cannot.
- *Open handles.* A staged note is a `TempPath`, a path and no descriptor; the pool holds one descriptor per thread while it flushes. A phase of 1 500 notes keeps the process's descriptor count flat, and `set --glob` and `lint --fix` write 400 notes under `ulimit -n 64`. A receipt (`mv`'s moved files only) still holds one handle, as before.
- *Memory and `$TMPDIR`.* A staged note keeps its paths and a `CapturedInput` reduced to a fingerprint, not its bytes and not a copy of them (DEC-409).
- *Disk space.* A phase now needs room for every rewritten note beside its note at once. Running out of space during staging is a write error, so it takes the path above: nothing is renamed and nothing is left behind.

**Proof, and what it is not.** A test cannot cut power. What is proven is the order, read off the file system at each step through a probe in the session (`rooted/tests.rs`): at the barrier every temp file exists and every note still has its old bytes, no rename comes before the barrier, the fences come last, one barrier runs per device; a fault at the fourth staging step, at a flush, at the barrier and at the third rename leaves the states above and no temp file; an edit made while staged survives; a note written twice is renamed once with the second bytes; 1 500 staged notes hold no descriptor. Each fails under a mutation of the code it guards: 20 of 20 runs fail with the mutation and 20 of 20 pass without it. What is not proven: that `fsync` plus `F_FULLFSYNC`, or `fsync`, or `FlushFileBuffers` put the bytes on stable storage (the platforms' documented contract), the Linux and Windows timings, that the per-file flush is present at all (no test can observe an `fsync`), and behaviour on a filesystem that reorders in ways beyond those contracts.

**Numbers** (release builds, fresh APFS clone per run, median of 5, baseline `cce1c8c8` and head interleaved in one session, load average 7 to 14 so not a quiet machine). Obsidian Hub `lint --fix` (6 429 notes written): **4.12 s to 3.95 s**; MDN `lint --fix` (26 written): 3.89 s to 3.62 s; MDN `set --glob` (14 375 notes): 23.57 s to 18.21 s; a phase of 8 notes (GitHub Docs): 0.20 s to 0.11 s. Peak temp files: Hub `lint --fix` 7 to 6 429, MDN `lint --fix` 0 to 12, the 8-note phase 1 to 8. Trees, JSON, stderr (as a sorted set) and exit codes are identical to the baseline for `lint --fix`, `tags rename`, `properties rename`, `set --glob`, `mv` (the most linked note, renamed) and `links fix --apply --apply-fuzzy` on the Hub, GitHub Docs and MDN (16 cells); `lint` was run with `--limit 0 --max-per-rule 0` and, on the Hub, MD007 off (upstream aborts on it). The `mv` JSON lists its rewrites in a different order from run to run even on one binary, so it is compared as a sorted structure. A binary that skips some renames and reports success is caught by the tree comparison in every cell tried and by nothing else: its JSON is identical.

## DEC-409: signals clean up a phase, the guard keeps a fingerprint, and the flush moves to the pool (2026-11-07) — amends DEC-408

A review of DEC-408 found these. Each is verified and answered.

- **`lint --fix` claimed fixes that were not written.** `settle_effects` corrected the effects report only. `lint --fix` now takes every fix of a note that was queued and not renamed out of `files[].fixed`, `fixes`, `rules_fixed` and `total_fixed`, adds a `FILE` error (`could not write fixes to <note>`) as a write that failed at once always did, and so exits 1. DEC-408's "exit codes unchanged" was wrong for this path until now. `set`/`append`/`remove`/`properties`/`tags`/`task`/`types set --default` go through `PreparedChangeSet`, whose `ApplyReport::failed()` already turns `FailedBeforeCommit` into a `mutation_failure` error and exit 1; `mv` and `links fix` read `PlanOutcome::applied`, which `link_rewrite` sets to false for a note that was not renamed (`mv` then rolls back, `links fix` lists it under `failed`).
- **Ctrl-C, SIGTERM and SIGHUP, and how the process ends.** `hyalo_core::interrupt` hooks the three signals only while a bulk phase has files to protect (a registry of its staged temp files and of the `$TMPDIR` copies of the notes it read), and only a signal whose disposition is the default: an ignored signal (`nohup`, a shell background job, DEC-369) stays ignored and the run completes, as it did on main. On Unix a minimal handler writes the signal number to a pipe and a thread does the work (removing files is not async-signal-safe). On a signal during a phase it removes every temp not yet claimed for its rename and every `$TMPDIR` copy, stops workers that have not started a file, prints `hyalo: interrupted: N note(s) were already written, M staged note(s) were not ...` and then **dies by that signal** (default action restored, signal re-raised), so the parent sees WIFSIGNALED and a shell script stops. The first version exited 130 after cleanup; a shell stops a script only when its child was killed by the signal (SIGINT), not when it exits 130, so a loop of bulk writes ran on after Ctrl-C. A rename that already claimed its file completes: it is atomic. When the registry is empty again the hooks are removed, so a signal outside a phase, after one or before it, takes the default action exactly as on main; a `--jq` worker (DEC-369) polls the shared flag instead, hooks all three signals only if all three are default, and ends in its own cancellation, not in death. The signal also waits for workers that are creating a copy or temp file (they hold an in-flight count and register at once, removing the file if the signal already came), for up to 10 s: a first version waited 0.5 s, and on a loaded macOS CI runner a file creation took longer, so the process died first and left two `$TMPDIR` copies (the lint double-write copy was also unregistered, now fixed). **`$TMPDIR` cleanup on a signal (iteration 333):** the vault is the guarantee (no `.hyalo-tmp-*` file, every note whole); the `$TMPDIR` copies are removed as well, but that is best effort, because a copy being created at the instant of a signal can still escape. The CI failure that prompted iteration 333 (one copy left after SIGTERM, with the `hyalo: interrupted` message printed, so the handler did run) was a receipt: `commit_with_receipt` moved the prepared copy into `OwnedPublication.expected` and dropped its `Scratch`, and `move_no_replace_with_receipt` did the same with the moved note's captured copy, so the file lived on unregistered. `lint --fix` holds a receipt across a frontmatter fix and a batch `mv` one per applied move, so there is no bound of one per worker. The receipt now owns the `Scratch`, declared after the file so the file is deleted before it is unregistered, and the signal test asserts 0 copies again. A second gap closed in the same change: the hooks were released whenever nothing was registered, so a signal while another worker was between creating its copy and registering it took the default action; `flight()` raises its count first, then hooks, and the hooks are released only when nothing is registered and nothing is in flight. `a_signal_waits_for_a_worker_that_is_slow_to_register_its_copy` pins it (fails 10 of 10 with the 0.5 s wait); the signal e2e tests passed 50 of 50 runs with ten busy loops running. An exit handler holds `main` back while a signal is ending the process, and workers do not hook again once it is: without both, a worker that failed on a removed file let the process exit 1 before the signal arrived (about 1 run in 15). The Hub, `lint --fix`: SIGINT at 1.0 s and 2.5 s, SIGTERM at 1.0 s and 2.5 s leave 0 `.hyalo-tmp-*` files and 0 `$TMPDIR` copies, the process shows WIFSIGNALED with the signal, and a diff against the original shows no note changed; a bash loop of three `lint --fix` calls given SIGINT on its process group at 1.5 s stops after the first, as on main. SIGKILL cannot be handled: 5 841 temps stay. They are named `.hyalo-tmp-*` (`interrupt::TEMP_PREFIX`), so `find <vault> -name '.hyalo-tmp-*'` lists exactly them; there is no automatic sweep, because a concurrent phase's temps would be at risk. **Windows** has no signals to re-raise: `ctrlc` hooks Ctrl-C (same cleanup, same message) and the process exits with `STATUS_CONTROL_C_EXIT` (0xC000013A), the status the default action ends with; not tested here.
- **No copy of the original kept in `$TMPDIR`.** `capture` still copies the note, because the callers parse the copy (a stable snapshot) and the non-bulk guard compares against it, so the copy cannot go; it is registered with the signal handler instead, and a staged replacement is reduced to a `Fingerprint { size, hash }` (two SipHash-1-3 streams, 128 bits, over 64 KiB chunks) and the copy is released; the rename-time check streams the live file and compares. Peak `$TMPDIR` entries on the Hub, `lint --fix`: 6 429 to 18 (baseline 20); left after SIGINT at 1.0 s and 2.5 s: 0 (baseline 12 and 7; before the copies were registered, 4 to 7). It cannot detect a deliberately forged collision (not cryptographic; the guard exists against editors and races, and a collision by accident is 2^-128) and does not look at mtime, which a restore can fake and which a hash makes redundant. Identity, referent and every byte of the file are still checked.
- **Directory fences on the pool.** Plain `fsync` per directory on the rayon pool, then one barrier per device, instead of one serial `F_FULLFSYNC` per directory.
- **The flush moved to `finish_staged`.** Every staged file is flushed on the pool before the barrier, on every platform (fsync on macOS and Linux, `FlushFileBuffers` on Windows); the macOS `F_FULLFSYNC` stays one per device and `syncfs` is gone. A Linux `fsync` flushes the device cache for its file, so the guarantee holds without it. The flush is no longer serial per note while staging on Windows. Linux and Windows are unmeasured. macOS: Hub `lint --fix` 4.12 s to 3.95 s against the baseline, MDN `set --glob` 23.57 s to 18.21 s.
- **Smaller.** `FinishReport::into_result` reports unwritten notes and a failed fence together. `entry_key` returns `None` for a name no write could have used and `Settlement::of` then reports the note as `Unknown` (an error, never "written") whenever the report names unwritten notes. The Windows `sync_directory` comment was wrong and is reworded.
- **The 14 notes at SIGINT 1.0 s** were the Obsidian Hub checkout's own uncommitted changes (`git status` lists 14 modified notes before any run); a diff against the original shows 0 changed on head and 1 097 on the baseline, which writes as it goes. No note is renamed before the barrier.

## DEC-410: block-reference anchors stay unchecked, and the backlog item is closed (2026-11-08) — amends DEC-299

**Decision.** `[[Target#^block-id]]` is still never judged: `anchor::is_block_ref` returns early in every anchor check (`anchor.rs:72`, used at the checks around lines 327, 502 and 582), so `find --broken-links`, HYALO008 and `links fix` leave it alone. No block-id index is built. DEC-299 said "backlogged, not rejected"; this closes [[backlog/link-resolution-block-reference-and-slug-anchors]] as `wont-do`. The slug half of DEC-299 needed nothing: `[[Target#section-one]]` against `## Section One` resolves (DEC-268, DEC-309), and `[[Target#nope]]` carries `broken_anchor` and is reported by HYALO008 (checked on a two-note vault).

**Why.** The index would be a new snapshot field (the format is at 12) and a new class of false positive for a gain that measures at zero. On the Obsidian Hub checkout `a56b648b` there are 6 block-reference links: one points at a target file that does not exist (already reported as a broken target), the other five point at ids that exist, so none is a broken block reference. The hyalo knowledgebase has none. Checking `^id` also needs the *target's* block ids at scan time (a link into another note's block), which makes the index larger than a same-file check. The cost is real and no corpus in reach has a finding to show for it.

**If this is reopened.** `protected::trailing_block_id` (`protected.rs:1150`) already recognises a trailing `^id` marker, so the scan would reuse it; the snapshot bump and `--index`/disk parity from DEC-299's list still apply.

**Where.** [[iterations/iteration-337-backlog-sweep]].

## DEC-411: a wikilink's reported `target` drops an authored `.md`, and `links fix` writes the suffix-less form (2026-11-08) — amends DEC-310

**Decision.** `[[sub/note.md]]` reports `target: "sub/note"`, not `"sub/note.md"`. DEC-310's sentence that `target` "still carries the text the author wrote" holds for everything except a trailing `.md` on a wikilink, which `links::parse_wikilink` strips at parse time, and a wikilink fix always writes the suffix-less form (`[[sub/Note.MD]]` becomes `[[sub/note]]`, the rule `links fix` already follows). The "Known exception (DEC-368)" in DEC-310 is now the rule. [[backlog/wikilink-target-does-not-preserve-the-authored-md-suffix]] is closed as `wont-do`.

**Why.** The audit in that item puts the fix at about ten user-visible sites (`find --fields links`, `find --broken-links` text, HYALO006 and HYALO008 messages, five `old_target` constructions in `links fix`, `backlinks`, `mv`'s skipped links, the anchor-fix report) plus a snapshot format bump so that `--index` agrees with a disk scan. `old_target` is also the key `--apply` uses to find the span, so the work touches the writer, not only the display. The gain is a display field: resolution is unaffected, because the stripped stem is what every resolver already reads, and `[[note.md]]` and `[[note]]` already name the same note. A stable, suffix-less `target` is also a simpler contract for a `--jq` consumer than one that depends on how the author typed it.

**Where.** `.claude/CLAUDE.md` and the rule template now state the rule; no help text promised the old behaviour. See [[iterations/iteration-337-backlog-sweep]].

## DEC-412: MD007 does not judge a tab-indented bullet (2026-11-08)

**Decision.** `hyalo-mdlint` hands upstream MD007 a view of the note (`md007_view` in `engine.rs`, the sibling of `md034_view`) in which the leading whitespace of every tab-indented unordered list item is written as spaces totalling the columns upstream's own `parse_list_item` counts there (a space is one, a tab four); the rest of that line, every other line and every terminator stay verbatim. Upstream's list stack therefore sees the indent it computes on the original, and its byte slice is in bounds. Two rules go with the view: MD007 always gets the AST of the ORIGINAL note, shared or parsed for it, whatever else is enabled; and every MD007 finding on a rewritten line is dropped, because its column and fix range come from the longer view line and the upstream fix there drops characters. MD010 still reports the tab, and once the tab is four spaces (MD010's fix) MD007 judges the item on the next run. [[backlog/md007-aborts-lint-on-multibyte-list-text]] is completed.

**The invariant, pinned by tests.** On every line except the tab-indented bullets, MD007's findings and fixes equal upstream's on the original note (`md007_view_changes_no_finding_off_the_rewritten_lines`, `md007_gives_the_same_findings_alone_and_beside_other_rules`, and a table body in `SHARED_AST_BODIES`). The first version of this decision blanked the bullet instead, and claimed the other lines were unaffected. A review of PR #419 showed that false: a blank line is not in MD007's list stack, so the children of a tab-indented bullet were measured one level too shallow (`- a / ␣␣- b / TAB- c / six spaces - d` proposed a fix that made `d` a sibling of `c`; upstream says nothing there), and a blanked line changed how comrak parsed the view when MD007 ran alone, so the same note got different findings alone and beside other rules (the DEC-407 equivalence).

**Why.** Upstream `parse_list_item` (`mdbook-lint-rulesets` 0.16.2, the latest release) counts a leading tab as four columns, then cuts the line with `&line[indent..]`, treating that column count as a byte offset. A tab is one byte, so the cut lands inside the text: on a multibyte character it panics (`start byte index 4 is not a char boundary`; `panic = "abort"` makes that exit 134, outside the 0 / 1 / 2 contract of DEC-307, and the one note takes down every other note's findings), and on ASCII it silently produces a fix that drops the first characters of the item. A space is one byte and one column, so only a tab opens the gap. The Obsidian Hub with MD007 enabled aborted on every binary; it now exits 1 with the rest of its findings (MD007 alone: exit 0, 3 457 warnings over 71 files).

**Alternatives.** Keeping the MD007 finding on a tab-indented bullet would need its fix range rewritten (the view line is longer than the real one by three bytes per tab) and would make MD007's and MD010's fixes collide on every tabbed line, and the upstream fix on such a line drops characters anyway, so those lines stay silent. Blanking the line was the first version (see above). Running each rule under `catch_unwind` is impossible with `panic = "abort"`, and a vendored copy of the rule is a fork to maintain for a one-byte-offset bug. The price of the chosen guard is that MD007 says nothing about a tab-indented bullet itself until MD010's fix runs; MD007 is opt-in and MD010 is default-on, so the tab is never unreported. One residue: the view reads ` \t ` as six columns where CommonMark reads five, so for such a line the view's own parse could differ from the note's, which is why MD007 never uses it.

**Not fixed upstream.** The cause is upstream's and no report has been filed; a fix in `mdbook-lint` would let the view go (the `md007_*` tests pin the behaviour either way).

**Where.** `engine::tab_indented_bullet`, `engine::md007_view` and the `rewritten` filter in `lint_body`; tests `md007_*` in `engine.rs` and `lint_md007_*` in `tests/e2e/lint.rs`. See [[iterations/iteration-337-backlog-sweep]].

## DEC-413: a link that names no note is filed under a key no note can have, so it is never a backlink (2026-11-08) — amends DEC-384

**Decision.** `LinkGraph` files a link that resolves to no note under `missing_key(spelling)`, a key that starts with a NUL byte, the way DEC-384 already files a link that names two notes under `ambiguous_key`. Before, such a link was filed under its raw spelling (`strip_site_prefix(target)`, or `normalize_target` for a relative markdown link), and `backlinks`, `find --fields backlinks`, `--orphan`/`--dead-end` and `summary.orphans`/`dead_ends` look a note up by its own path, so a note whose file name merely equalled that spelling was credited with the link. Two spellings did it: `[[back\slash]]` and `[y](back\slash.md)` for `back\slash.md` (macOS and Linux; the reader reads `\` as a separator, `link_target::resolution_path`, and misses), and `[p](my%20file.md)` for `my%20file.md` (percent-decoded, it misses). `find --fields links` reported `path: null` for all three while `backlinks` listed them. Now they agree: an unresolved link is on no note's backlinks, and a note whose only "inbound" link was one is an orphan.

**Not decided here, and unchanged.** The reader. There is still no literal-backslash resolution: Obsidian refuses `\` in a file name (forum.obsidian.md/t/47492, /t/103977), so a note named `back\slash.md` is reachable by `[[back%5Cslash]]` and by nothing else, and `link_target` was not touched. The spelling stays inside the key (`\0missing:<spelling>`), so the graph has as many keys as before and nothing is lost for a future reader of unresolved links.

**Audit: every reader of a graph key.** One needed the raw key, and the first version of this decision missed it (found in the review of PR #420); the rest did not.

- A note the caller names that `.gitignore`, `.ignore` or git's global excludes keep out of discovery (DEC-342, DEC-301). It is not in the catalog a whole-vault walk builds, so every link to it resolves to nothing there. `backlinks FILE` listed those links only because their raw-spelling key happened to equal the note's path; with the key gone it returned 0, on disk and under `--index`, while `find --file FILE --fields backlinks` kept returning 2. The fix is not to bring the raw key back: `find` folds the named path into the scanned set (disk, `build_scanned_index_with`) or into the snapshot (`--index`, `refresh_named_selection`) before the graph resolves, so the links resolve and are filed under the note's real path, and `backlinks` now takes the same route (`commands/backlinks.rs` passes the named file to `resolve_index_prepared`; `PreparedInvocation::refresh_index` inserts it into the snapshot as it does for `find`). Pinned by `named_ignored_note_keeps_its_backlinks` (`.gitignore` and `.ignore`; disk and `--index`; `backlinks` equals `find --file --fields backlinks`; the snapshot is folded into, not dropped for a rescan).
- The other readers of a single named, ignore-excluded note, measured against 85260414 for both ignore sources, on disk and under `--index`: `find --file F --fields backlinks`, `--orphan` and `--dead-end` are identical, `summary` is identical, `mv --dry-run` of the note updates 0 links on both (its inbound links were never resolvable by `mv`'s catalog; the raw key only made `mv` open the source and rewrite nothing), and `find --files-from` returns the note on disk and not under `--index` on both (DEC-301's batch semantics). No other reader had the gap.
- `backlinks` (`commands/backlinks.rs:93,95`), `find --fields backlinks` and the `--orphan`/`--dead-end` filters that read it (`commands/find/mod.rs:1692`), `--sort backlinks_count` (`find/sort.rs:94,98,173,174`), `summary` orphans and dead ends (`commands/summary.rs:432`): ask for a note's own path, so these are the readers the decision changes, in the one direction the decision names.
- `mv`, single and batch (`link_rewrite.rs:206,220,224,1860,1862`): the graph only chooses which sources to open. Every rewrite is then gated by `catalog::resolve(...) == old_rel` (`LinkResolver::matches_target`, `link_resolve.rs:81`) or, for a frontmatter link, the same resolver plus a textual stem match, and an unresolved link fails that gate. So `mv` never rewrote a link that the graph filed as missing; it opened the source and rewrote nothing. Measured, not argued: `mv --dry-run` of `back\slash.md` and `my%20file.md`, single and batch, is byte-identical on 85260414 and on this change (only `[[back%5Cslash]]` is rewritten). A link that is broken before a move and valid after it is not a link to the moved file, and `mv` leaves it alone as before.
- `all_sources` (`link_graph.rs:287`, used by `summary.rs:416`): reads the sources, not the keys. A note whose only links are broken is still an outbound source, so it is still not an orphan; a plain `continue` for a missing link would have changed that and DEC-318's parity with `find --orphan`.
- `all_targets` (`link_graph.rs:281`): no caller outside tests.
- `rename_path` (`link_graph.rs:400`), `remove_source` (`link_graph.rs:485`), `total_edges` (`link_graph.rs:391`): `rename_path` has no caller outside tests; the others are key-agnostic.
- `links fix`, `links auto` (`commands/links.rs:154` only forwards the graph), HYALO006, `find --broken-links`, `summary.links.broken`: read each entry's links, never the graph keys.
- The snapshot: the graph is written into it, but a read re-resolves the graph from the entries (`index.rs:2387`, "persisted graphs from older binaries are derived data, never resolution authority"; `load_for_reuse` discards it), so the format version stays 12. Checked both ways: a snapshot written by 85260414 and read by this binary, and the reverse, each answers as its reader does.
- Tests that relied on the raw key: 15 unit tests in `link_graph.rs` and one in `commands/journal.rs` queried `backlinks("target")` in a vault that had no `target.md`; each now has the note. No e2e test (2 713) changed except `backslash_filename.rs`, whose inbound link `[[notes/back\slash]]` was one of the unresolved spellings and is now `[[notes/back%5Cslash]]`.

**Measured on corpora (read-only `summary` and `find --fields backlinks --limit 0`, 85260414 against this change).** Obsidian Hub (6 519 notes), GitHub Docs (3 710) and MDN `files/en-us` (14 375): `summary` JSON byte-identical, and every note's backlinks (source and line) identical, so `links.broken`, orphans and dead ends do not move. No real corpus has a note named by an unresolved spelling.

**Where.** `link_graph::missing_key` and the arm of `insert_file_links_with_options` that used the raw spelling; the named-note route in `commands/backlinks.rs` and `PreparedInvocation::refresh_index`; tests `unresolved_link_is_not_a_backlink_of_the_note_it_spells` (core) and `tests/e2e/iteration338_unresolved_backlinks.rs`. See [[iterations/iteration-338-backlinks-unresolved-links]].

## DEC-414: a `create-index` rerun decides "nothing changed" before it decodes the postings, and a no-op no longer re-validates them (2026-11-08) — amends DEC-361, DEC-339

**Decision.** `create-index` asks `early_no_op` (in `commands/create_index.rs`) before it takes the previous snapshot's postings out, builds the new index or resolves the link graph. After the walk, a `stat` of every note and a read of the snapshot's header and entries (the postings stay an undecoded tail of the buffer, DEC-265), it answers yes when and only when the old late check would have: every discovered note has an entry that `reusable_entry` accepts (size, whole-second mtime, the racily-clean rule of DEC-339, tokenizer version and language); the previous entries are those notes and no others; the notes the previous build could not parse are still unparsable (they are re-scanned, a handful at most); and the header still describes the vault (attachments, the `[scan] exclude` list and count, the gitignore count, `SnapshotBuild::refusal` for `[search] code_blocks`, `[links] frontmatter`, `[scan] include` and the ignore-file stamps, and the DEC-368 `tree_moved` probe). Then it returns the same `written: false` result without touching the file. Anything else takes the incremental path as before. The late check is gone: it could only fire where the early one had already answered, and `header_still_describes` is now the one function both paths shared.

**What a no-op no longer does, and what it keeps.** A no-op used to decode the whole BM25 section and run `validate_bm25` (the SEC-3 posting limit, `validate_doc_ids`), `Bm25InvertedIndex::is_current` and `patch_postings`' consistency check on every rerun, and a section that failed any of them became a full rebuild (`rebuilt: true`). The early path does none of that. It keeps one check: `SnapshotIndex::bm25_section_is_well_formed` walks the still-undecoded section as MessagePack (`IgnoredAny`, no allocation, the buffer left for the decode that follows on a miss) and declines when the framing is broken or the file ends early. It sees framing only, so it misses any damage that keeps the framing intact, in both forms a reader reports at first use: a section that then fails to deserialize ("unreadable BM25 section", e.g. a flipped byte inside a field name: `missing field positions`), and one that deserializes but fails `validate_bm25` ("invalid BM25 scoring structure": a document id out of range, a length that disagrees with its postings). A plain rerun leaves both alone; `--force` cures both (corrected after the review of PR #421, which reproduced the first form on a three-note vault).

**Evidence for the correctness question** (MDN's snapshot, 141.8 MB, copies outside the vault so the vault's directory mtimes do not decide the run; base 55f72949 against this change, a plain `create-index` on each damaged copy).

| Damage | Reader before (this change's reader) | base | this change |
|---|---|---|---|
| tail cut by 1 KB | `unreadable BM25 section (… unexpected end of file)` | `rebuilt: true` | `rebuilt: true` |
| tail cut by 10 MB | same | `rebuilt: true` | `rebuilt: true` |
| 16 bytes inverted at 60%, 90%, 98% | `unreadable BM25 section (missing field …)` | `rebuilt: true` | `rebuilt: true` |
| 1 byte inverted at 95% | `unreadable BM25 section (missing field positions)` | `rebuilt: true` | `written: false`, the warning stays |

So the framing check catches every torn file and every multi-byte damage tried, and misses a single flipped byte that leaves the framing valid. What a reader does with a damaged section is the same on both binaries: one stderr warning, then a live scan (the three corrupt-section probes of [[dogfood-results/dogfood-v0220-obsidian-vaults]]). Before this change no message named a cure; `create-index` happened to be one, because the no-op decoded the section as a side effect. Now the three warnings (`unreadable BM25 section`, `invalid BM25 scoring structure`, `too many BM25 postings`) end with "`hyalo create-index --force` rebuilds it", and `--force` is the cure for what the framing check cannot see (it never loads the previous snapshot).

**Cost of the integrity check, measured, and why it stays.** The same vault, interleaved, three early-path variants against base: no check, the framing walk, and the full decode plus validate that base does. Wall median of 5 under load 13 to 22 on a shared machine: base 1.51 s, no check 0.84 s (-44%), framing walk 1.06 s (-30%); user time 0.73 s, 0.27 s, 0.45 s. The full decode (two runs) adds 0.35 s of user time and 190 MB of resident set to the no-check variant (0.27 s and 226 MB to 0.62 s and 417 MB) and takes back most of the saving. The walk costs 0.18 s of user time and no memory and keeps the verdict above the owner's 20% bar, so it stays. A format with a checksum or a stored length would make the check free; this one has neither, and adding one is a snapshot-format bump (every user's index rebuilt) for a failure that needs a damaged file.

**Measured effect** (the table and the verdict are in [[iterations/iteration-339-create-index-early-noop]]). No-op rerun on MDN (14 375 notes), interleaved, order alternating: wall -22.6% (5 runs) and -27.8% (7 runs), user time -41%, peak resident set 525 MB to 226 MB, output byte-identical, snapshot sha256 and mtime unchanged on both binaries. A rerun after one `touch` (the path that still rewrites 141 MB): wall +0.4%, user +2.0%.

**What is left in a no-op.** About 80% of the 0.6 to 0.9 s that remains is two directory walks (the note walk, then the attachment walk: 0.26 to 0.56 s and 0.2 s, by temporary instrumentation), 90 ms is `load_for_reuse` (entries and graph; the postings stay undecoded), 14 ms the per-note `stat` and 17 ms the header and `tree_moved` checks. The next saving is not in this function: one walk that returns notes and attachments together, or reading the snapshot on a second thread while the walks run. Neither was tried.

**Alternatives.** Keeping the late check as a second guard: it can no longer fire, so it would be dead code with no test. Decoding the section (`validate_bm25`) in the early path: costs most of the saving (above). A header field with the section's byte length or a checksum: a format bump, and the write path would have to serialise the postings before the header. Declining the early path when the postings have a semantic problem a reader would warn about: that is the decode again. Walking the attachments only on a hit instead of before the load: the changed-file path would walk twice; as it is both paths walk once, and a changed-file run pays nothing for the move (+0.4% measured).

**Tests.** `tests/e2e/iteration339_create_index_early_noop.rs` (16): the whole result of an unchanged rerun, an mtime that moved at the same size, a size that moved at the same mtime, an added, removed and renamed note, a new attachment, a changed `[scan] exclude` list and `[search] code_blocks`, a note newly hidden by an existing ignore rule, an unparsable note that stays so, is fixed, or is joined by a second, a non-UTF-8 note's warning count, a truncated postings section rebuilt by a plain rerun (the reader's warning before, none after), and `--force`. Core: `bm25_section_is_well_formed_sees_a_torn_tail_and_leaves_the_section_deferred`. Nine mutations of `early_no_op` (the count shortcut, the per-note check, the framing walk, the `[scan] exclude` comparison, `tree_moved`, the attachment comparison, the gitignore count, the invalid-UTF-8 count, the "still unparsable" re-scan): eight each fail a test; dropping the re-scan check does not, because the skip-list comparison in `header_still_describes` catches the same case (the two overlap by design). The tests of iteration 313 (`no_op_*`, `dir_mtime_bump_*`) run through the new path unchanged. `index_incremental::racily_clean_entry_is_rescanned_not_reused` is flaky under load on main too (2 failures in 5 runs on 55f72949 on a busy machine: it needs the first build to finish within a second of the file's write), and passed in the gate run.

**Where.** `commands/create_index.rs` (`early_no_op`, `header_still_describes`, `no_op_outcome`, `Walked`; `reusable_entry` now borrows), `index.rs` (`bm25_section_is_well_formed`, `reused_entry_is_invalid_utf8`, the three warnings). See [[iterations/iteration-339-create-index-early-noop]].

## DEC-415: a note can declare the URL paths that resolve to it, with `[links] redirect_property` (2026-11-08) — supersedes DEC-300, extends DEC-296, DEC-374

**Context.** DEC-300 declined to read a `redirect_from:` list "as a few lines on top of DEC-296's alias map", because the alias map is keyed by bare note name and a redirect value is a site-absolute URL path. [[backlog/done/link-resolution-redirect-property]] kept the question open and asked for the precedence to be written down before any code. Measured on GitHub Docs (`~/devel/docs`, `dir = "content"`, effective `site_prefix` `content`, read-only, main 85260414): 7 406 broken links, 6 082 of them markdown links in 1 569 files, and 5 536 of those 6 082 (91 %) equal a `redirect_from:` value some note declares. `redirect_from` is a list of site-absolute strings in 2 541 of 3 710 notes (about 9 700 values). No value equals the path of a real file. Neither MDN nor the Obsidian Hub uses the property. A further 196 links match only after a version prefix such as `/enterprise-cloud@latest` is stripped; that is product-specific versioning and stays out of scope.

**Decision.**

1. **The setting.** `[links] redirect_property = "<name>"`, a frontmatter property name, **unset by default**, so a vault that does not set it changes by not one byte. There is no CLI flag (the surface stays as it is). `hyalo config` reports it as `results.links.redirect_property` (`null` when unset). An empty or blank name is a config error of the kind DEC-399 gives an invalid `[lint.rules.X] severity`: the setting is ignored and a read that is not a gate warns and answers, but `lint`, `find --strict` and `views run` refuse (exit 1, the diagnostic names the repair) and `hyalo config` reports `malformed: true` with it; `new`, `types` and a plain write are unaffected (review of PR #422). It is process-wide like `[links] aliases` (`discovery::set_link_redirect_property`, installed once after config resolution).
2. **What a note declares.** The value of that top-level frontmatter property, a string or a list of strings (a non-string item and a blank one are skipped), names URL paths that resolve to the note. A value is read exactly as the target of a **site-absolute** markdown or wikilink target: it must start with `/`; it is trimmed, `\` read as `/`, percent-decoded (`link_target::resolution_path`), the configured `site_prefix` is stripped when it leads (`strip_site_prefix_ref`), trailing `/` are dropped, a trailing `.md` is dropped and so is a final `/index` segment (`/billing/x/index` and `/billing/x` are one URL, as `/x/index.md` and `/x` are one file). A link target goes through the same steps, so the link and the value they name meet in one key. A value that carries a `#fragment` or a `?query` is **not** a path declaration and is ignored: `/github/site-policy/github-community-guidelines#bullying-and-harassment` names a section of another page, and stripping the fragment would hand that page to ten notes (23 such values on GitHub Docs). A value with a `..` segment, or one that reduces to nothing, is ignored. Case follows `[links] case_insensitive` exactly as a path lookup does (DEC-267, DEC-315): folded by default, exact bytes under `"false"`.
3. **Only a site-absolute target asks.** A relative markdown link, a bare `[[stem]]` and a `[[sub/note]]` never consult the map: they name a file, not a URL. A wikilink written `[[/old/url]]` is site-absolute and does.
4. **Precedence: last, and a real file always wins.** The map is consulted only for a target that is otherwise unresolved, after the literal path, the `.md` and directory-index forms, the path suffix and the stem and alias steps (DEC-296, DEC-308), in `catalog::resolve`, the one reader. The claim of a note on a path never shadows a file at that path, and an ambiguous or missing result of an earlier step is never rescued by it. `[links] aliases` does not gate it. That rule cuts both ways, and the second way is decided, not accidental (review of PR #422): a file created or moved onto a claimed path takes over the links that resolved through the claim, because a real file wins; an alias under `[links] aliases = true` behaves the same, and `mv` gets no new logic for it. DEC-388's guarantee is that a move never changes what a link it *rewrites* names; a link that names a redirect value is not rewritten (point 8), so what it resolves to can change when a real file lands on the path it names.
5. **A value claimed by two or more notes is ambiguous** (DEC-374, DEC-399), never tie-broken: the link's `path` is `null`, it carries `ambiguous: true` and the sorted vault-relative `candidates`, HYALO006 says "ambiguous markdown link: … matches N candidates", `links fix` lists it under `ambiguous_links`, and it is still counted broken (`find --broken-links`, `summary.links.broken`). `CaseInsensitiveIndex::redirect_ambiguity` is its one definition, asked by `find`, HYALO006 and `links fix` the way they ask `ambiguous_candidates`. One note listing a value twice, or two spellings that fold together, is not a second claimant.
6. **`via: "redirect"`.** A link that resolved only through the map carries `via: "redirect"` beside the existing `via: "alias"` (text mode: `(via redirect)`). Its `kind` stays what the author wrote. It is a real graph edge: `backlinks`, `--orphan`, `--dead-end`, `summary.links` and the `links_count`/`backlinks_count` sorts count it, and its `#fragment` is checked against the declaring note's headings like any other resolved link.
7. **`links fix` rewrites no target for it.** A redirect-resolved link is not broken, so it is in no fix bucket and the fuzzy matcher never sees it (the classifier's `Broken` verdict is overruled by the reader exactly as it is for `[[note?]]`, DEC-384; `--expand-short-form` turns that reader guard off, so the broken-link pass asks the map on its own, review of PR #422). A broken `#fragment` on it still gets the usual anchor repair against the declaring note, because the anchor pass resolves with the step on: `/old/page#success-metrics` becomes `/old/page#6-success-metrics`, the target text untouched. The `site_prefix` plausibility warning of `links fix` ("stripped 0 of N site-absolute links") counts a link the map resolves as plausible.
8. **`mv` does not touch it.** A move resolves with the redirect step off (`ResolutionOptions::redirects = false`), so a link that names a redirect value is not attributed to the moved note and is never rewritten, and the moved note's own `redirect_from` values are data, not links, and are never rewritten. The declaration travels with the note, so a link that resolved through it before the move resolves through it after, at the new path.
9. **The snapshot needs no new field.** The redirect map is built from the entries' `properties`, which the snapshot already stores whole (as it builds the alias map), so `--index` and a disk scan build the same map from the same inputs. A reader never uses a persisted graph (a load re-resolves the graph from the entries under the run's options, DEC-413), and an entry holds raw link targets and raw properties, so nothing a snapshot caches depends on the setting: there is no header field, no refusal, and no format bump (the format stays 12). This is a departure from the first design note, which expected the setting to be recorded and a snapshot built under another value refused like `[links] frontmatter` (DEC-389). That rule exists because an entry's `links` change with the allow-list; they do not change with this setting. The e2e test builds the snapshot under one setting and reads it under another, both ways, and compares with a disk scan.
10. **The site prefix is applied at lookup, not at build.** The map stores each value's form before prefix stripping, and a lookup finds every stored value whose stripped form equals the link's stripped form (the link's own form, and the form with the prefix put back). Building the map therefore needs no site prefix, so the three places that build it (a disk walk, a snapshot load, the graph pass) share one function and one input, and cannot disagree about it.
11. **Typed contracts.** `LinkInfo.via` stays `Option<String>` (its doc names `"redirect"`); the `config()` result gains `links.redirect_property`. The test-only `ts-rs` declarations, the Pi companions and the API fixtures are regenerated and both freshness gates run.

**Measured** (APFS clones of GitHub Docs, one with the setting added to its own `.hyalo.toml`, read-only, base 43b5bab9; the full table is in [[iterations/iteration-340-links-redirect-property]]). Broken links 7 406 to 1 871, of which markdown 6 082 to 547; 5 535 links resolve `via: "redirect"`, 1 is ambiguous, 546 match nothing; 0 previously resolved links change; 237 of the newly resolved carry a `#fragment` no heading of the declaring note matches, so `broken_anchors` goes 366 to 603; orphans 843 to 699. The first read predicted about 30 ambiguous links (8 URL paths with two claimants); it had stripped the `#fragment` from the declared values. With fragment-bearing values ignored (point 2) 29 of those 30 links resolve uniquely to the one note that declares the plain URL, which is the reason for the rule. Obsidian Hub and MDN `summary` and `find --fields links,backlinks` are byte-identical with the setting unset, and `--index` equals disk on the GitHub Docs clone whether the snapshot was built with the setting or without it.

**Not decided, and unchanged.** Version-prefix stripping (`/enterprise-cloud@latest/…`, 196 GitHub Docs links) is product-specific and is not attempted. A legacy `resolve_target` caller without a complete case index (a `--file`-scoped probe with no catalog) does not know the map and keeps its answer; every reader that builds the catalog (all of `find`, `backlinks`, `summary`, `lint`, `links fix`) does. The CLI offers no way to ask `find` for the declared redirects of a note: `hyalo find --property redirect_from` already does.

**Alternatives.** *Reuse the alias map with a path key:* the alias map's lookups are by bare name, its ambiguity rule has a stem arm, and `[links] aliases` gates its resolution; a second map under the same type keeps those apart. *Strip the site prefix when the map is built:* needs the prefix in `maybe_case_index`, the graph builders and the snapshot loader (six signatures) for nothing but a different place to apply it. *Strip a `#fragment` from a value:* gives the same page to every section-redirect (above). *Refuse a snapshot built under another value:* would cost every user of the setting a re-run of `create-index` for no change in any answer. *Resolve in the legacy `resolve_target` too:* its `classify_link` would report a redirect-resolved link as a stem relocation and `links fix` would rewrite it; the catalog is the reader (DEC-384).

**Where.** `case_index.rs` (`insert_redirects`, `lookup_redirect`, `redirect_ambiguity`, `project_renames`), `catalog.rs` (`ResolutionOptions::redirects`, the last arm of `resolve_core`, `resolves_via_redirect`), `discovery.rs` (the process-wide property, `read_aliases`' sibling that reads both declarations, `resolve_link_from_source`), `link_graph.rs` and `index.rs` (the two graph builders), `dispatch.rs` (the two case-index builders), `link_rewrite.rs`/`link_resolve.rs`/`link_fix.rs` (`redirects: false` for writers), `hyalo-mdlint` HYALO006, `config.rs`, `commands/config.rs`, `commands/find/mod.rs`, `types.rs`. See [[iterations/iteration-340-links-redirect-property]].

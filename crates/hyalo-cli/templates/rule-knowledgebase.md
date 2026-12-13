---
paths:
  - "hyalo-knowledgebase/**"
---
Search with `hyalo find` — the same block opens `hyalo find --help`:

```text
FIND 101 -- PATTERN is a query language; structure is a flag:
  hyalo find 'a b'                         # both words (implicit AND), ranked
  hyalo find 'a b OR c'                    # OR binds tighter: a AND (b OR c)
  hyalo find '"a b"~3'                     # in order, at most 3 words apart; '"a b"' = exact
  hyalo find 'config*'                     # prefix over stems: config, configur, ...
  hyalo find -- '-a (b OR c)'              # -term excludes, ( ) groups; a leading - needs --
  hyalo find 'a b' --granularity section   # one hit per section: the paragraph, not the file
  hyalo find 'a' --facet dir --facet tags  # file counts per directory / tag, all matches
  hyalo terms config                       # the dictionary: the stems a prefix expands to
  structure is selected with flags: --title --tag --glob --section --property
```

Prefer `hyalo` CLI for operations on the markdown files under `hyalo-knowledgebase/`:
- **Read the CLI's own help before guessing a flag**: `hyalo -h` lists every command grouped by
  intent, one line each; `hyalo <cmd> -h` is one screen for one command; `hyalo <cmd> --help` is the
  full syntax reference (operators, sort keys, `--fields` values, output shapes, cookbook).
- **Empty result sets are self-documenting**: a `find` that matches nothing echoes the filters it
  applied and hints at the next step (did-you-mean over the values the property really has, and the
  same query with its most selective filter dropped). When the empty query filtered on a property
  regex (`--property 'title~=/DEC-25/'`) whose pattern *does* occur in body prose, the hints lead
  with the equivalent body search (`hyalo find -e 'DEC-25'`) — read them before re-guessing the
  filter, because identifiers that live in `##` headings are never frontmatter titles.
- **Search/filter**: `hyalo find --property status=planned --tag iteration`
- **Body search**: `hyalo find "broken links"`
- **Ranked snippets**: positional searches return `score` and up to 3 `matches` with
  `{line, section, text}`, ordered by distinct query tokens then line number. They share
  BM25 stemming, OR and CJK semantics; phrases must fit on one line. `--section` scopes
  snippets and frontmatter never qualifies. Title-only hits can have `matches: []`.
  Indexed searches read snippet text only for final results, after `--limit`.
- **Query language** (DEC-333): implicit AND; `OR` binds tighter (`a b OR c` = a AND (b OR c));
  `( … )` groups and nests; `-` negates a term, phrase or group; `conf*` expands over **stems**
  (256 most frequent, `-q`-proof warning). There are no field terms (DEC-366): `title:x` or
  `foo:bar` is a plain word — select structure with `--title`, `--section`, `--tag`, `--glob`
  (a `title:x`-shaped word warns once, results or not; DEC-371); `prefix*` and `terms PREFIX`
  fold accents and case like a bare word; unbalanced `(`/`()`/bare `*` exit 1. Terms are stemmed in
  every vault language. Zero results carry `suggestions` (did-you-mean) and a corrected-query
  hint; `hyalo terms [PREFIX]` lists the stemmed dictionary with document counts.
- **Tokenizer v4 and BM25F** (DEC-336–338, iter-304): accents fold (`résumé` = `resume`); an
  identifier (`getUserName`, `get_user_name`) indexes its whole plus its parts, so `user` finds
  it. Title, headings and tags/aliases outweigh body (`[search.weights]`; a tag-only term
  matches); `"a b"~N` allows N extra words (max 64); close terms get a proximity bonus.
- **Find the paragraph** (DEC-334): `hyalo find 'query' --granularity section --limit 5` returns
  one hit per section (`section: {heading, level, line_start, line_end, path}`); follow the read
  hint. A section must hold every positive term itself; `--sort`/`--fields`/`-e` exit 1.
- **See the distribution** (DEC-335): `hyalo find --tag X --facet property:status --facet dir`
  adds `facets` — file counts over the full match set before `--limit` (`tags`, `property:K`,
  `type`, `dir`; missing values under `null`; 50 buckets max with `truncated`).
- **Title regex**: `hyalo find --property 'title~=link'`
- **Inspect config**: `hyalo config` — shows effective dir, config path, hints, format, site_prefix,
  the `[links.auto]` auto-link settings, and the confidence floor `links fix --apply-fuzzy`
  applies (`links.fuzzy_min_confidence` in text, `results.links_fuzzy_min_confidence` in JSON).
  `--raw` adds the file's text; `results.malformed` /
  `results.parse_error` flag a config that exists but does not parse.
  JSON uses the standard envelope: `hyalo config --jq '.results.dir'`
- **`results` key conventions**: the envelope owns `total`; inside `results`, `total` always means
  "items the command considered", so a count of findings gets its own name (`lint` →
  `.results.violations`, `links auto` → `.results.matched`). Top-level `results` keys are always
  present — `0`, `false`, `[]` and `null` included — so `.results.dry_run` is `false`, not
  missing, on any non-dry-run mutation; only per-item records inside arrays omit optional keys.
  Every mutating command whose `results` is an object reports `dry_run` (the `apply`-style
  generators — `madr`, `okf`, `changelog` — and batch `mv` also keep their older `apply`/`applied`
  key, which is always its exact inverse). `skipped_count` is reported by the bulk-mutation family
  only — `set`, `remove`, `append`, `properties rename`, `tags rename` — because a single-target
  command has no scanned-but-unchanged set. `task toggle`/`task set` return an array of per-task
  records with no top-level object: their dry-run records carry `old_status`, applied records do
  not. `init`/`deinit` and `create-index`/`drop-index` write config/index rather than notes and are
  outside this contract. `init`/`deinit` still answer `--format json` (and `--jq`) with their own
  minimal envelope — `results.command`, `results.root`, `results.actions[]` of
  `{action, target, detail?}`, plus a hoisted top-level `dir` for `init` — but stay text when
  merely piped, because their summary is a progress report, not a result set.
- **Config discovery**: `.hyalo.toml` is read from the current directory, or from the nearest
  parent whose configured vault contains it — running from inside the vault keeps the config.
- **`init`/`deinit` follow `--dir` too**: a vault at or below the current directory leaves the
  project root at CWD (`init` records `dir` relative to it, `deinit` cleans CWD); a `--dir` naming
  a tree *outside* CWD moves the whole operation into that tree — `init` writes its `.hyalo.toml`
  there with `dir = "."`, `deinit` removes that tree's integration files and never CWD's. Both
  lead their summary with a `target <path>` line whenever the root is not CWD.
- **`--dir` is a vault, not a config**: `--dir <configured-vault>` keeps `.hyalo.toml` in effect
  (the flag is just redundant); `--dir <other-tree>` switches to that tree's own `.hyalo.toml` — or
  built-in defaults — and says so on stderr. A `.hyalo.toml` that fails to parse blocks every
  mutating command (its preview included: `--dry-run`, or `links fix` without `--apply`) **and every gate command**
  (`lint`, `find --strict`, `views run`) with exit 1; other reads continue on defaults, with a `-q`-proof warning.
- **A project-local `dir` must stay at-or-below the config directory**: an absolute `dir` or one
  whose `..` components net above where `.hyalo.toml` lives refuses *every* command (reads
  included) with a `-q`-proof error naming the file and value — `hyalo config` still reports it
  (`dir_out_of_bounds`) rather than being refused. Pass `--dir` explicitly if that wider scope is
  genuinely intended; an in-bounds relative `dir`, including a bounded `sub/../kb` round-trip, is
  unaffected.
- **`[scan] exclude` is the vault-wide exclusion knob** (DEC-277, iter-265):
  `[scan] exclude = ["Templates/**"]` in `.hyalo.toml` drops matching files at discovery, so
  every command — `find`, `summary`, `tags`, `properties`, `lint`, `links *`, `mv`,
  `backlinks`, `create-index`, `views`, `types`, `okf`, `madr` — and every `--index` read
  sees the same vault. The narrower per-feature lists (`[lint] ignore`, `[okf] ignore`,
  `[schema] exempt`) still apply within what survives. An explicitly named excluded file
  (`--file Templates/x.md`) is **refused**, naming the glob, rather than silently skipped.
  `hyalo config` reports the effective list as `results.scan.exclude`.
- **Ignore files are honoured like Git** (DEC-342, amended iter-314: `.gitignore`, `.ignore`, `.git/info/exclude`, global excludes) —
  `.gitignore` only inside a git repository (a `.git` directory at or above the vault), like
  ripgrep; `.ignore` applies either way: an ignored note is absent from every
  unscoped read and counted under `summary`'s `results.files.excluded`; a path you name
  (`--file`, positional, `--files-from`) is still returned under every `--fields`.
- **Unusable files are summarised, not spelled out** (DEC-278, iter-265): a file whose YAML
  frontmatter will not parse is skipped and counted, and the run ends with one stderr line —
  `warning: skipped N files with unparsable frontmatter (run hyalo lint --rule HYALO005 for
  details)`. `-q` silences it; `[scan] verbose_skips = true` or `RUST_LOG=hyalo=debug` restores
  the per-file YAML excerpts. A note holding invalid UTF-8 is still listed — read lossily and kept
  out of full-text search — and summarised as `N files contain invalid UTF-8` (DEC-370); a named
  write to one with a non-UTF-8 frontmatter exits 1. `summary` accounts for them: `Files: 75 (28 skipped, 0 excluded)`
  in text, `results.files.skipped` / `results.files.excluded` in JSON, with per-directory
  attribution under `results.files.directories[].skipped`.
- **A broken `.hyalo.toml` fails a gate** (DEC-279, iter-265): `lint`, `find --strict` and
  `views run` exit 1 when the config does not parse, because a caller acts on their exit code
  and a verdict computed without the config's `[lint] ignore` and schemas is not the vault's.
  An unloadable `[schema]` alone refuses the same three gates, plain `lint` included (DEC-362,
  iter-314). Every other read, and a plain write without `--validate`, still answers/proceeds,
  with the `-q`-proof warning.
- **Hints marked `[writes]`** (`=>` prefix in text, `"writes": true` in JSON) modify the vault or
  `.hyalo.toml`; `->` hints are read-only and safe to run unattended. A hint with no command
  (JSON `"cmd": ""`) is advice and prints as `note:`; there is nothing to run.
- **Read frontmatter/metadata**: `hyalo find --file <path>`, `hyalo properties`, `hyalo tags`
- **`--index` reaches the bare group** (iter-266): `hyalo properties --index` and
  `hyalo tags --index` are accepted just like `hyalo properties summary --index`, so every
  reading command takes the flag the same way.
- **Renames touch only what changed** (iter-266): `properties rename --from rating --to score`
  rewrites the key token where it stands — same position in the block, same value bytes
  (quoting, spacing, comments, list indentation), and an empty `rating:` becomes an empty
  `score:`, never `score: null`. `tags rename --from music --to audio` renames the parent
  **and its whole subtree** (`music/genres` → `audio/genres`, DEC-282), proceeds when only
  children exist, and never matches `musical` — the match needs a `/` boundary.
  `results.renamed_tags` lists every tag actually renamed with its file count.
- **A `type:` may be a string, a `[[Wikilink]]`, or a one-element list of either**
  (DEC-281): `type: ["[[Authors]]"]`, `type: "[[Authors]]"` and `type: Authors` all bind to
  the `Authors` schema, so `types set Authors …` applies and `set --validate` refuses a
  violating value (exit 1, `--dry-run` included). A multi-element list names no type and
  `lint` reports it. `types set --required K` auto-declares K's constraint with the type
  **inferred from the vault's existing values** for K, not a hardcoded `string`.
- **`summary` keys properties by name** (iter-266): a property with more than one type across
  the vault is ONE row reading `published (103: 79 datetime, 24 date)`, so
  `.results.properties | length` equals `hyalo properties --count`.
- **`read --frontmatter` is byte-exact**: text mode echoes the block between its `---` fences
  verbatim (no YAML re-serialization); JSON keeps the parsed map and adds `frontmatter_raw`.
- **`find` results are compact by default**: every item carries `file`, `modified`, `size`
  (bytes), `lines`, `title`, `properties` and `tags`. `sections`, `tasks`, `links`, `backlinks`
  and `properties-typed` come only from `--fields` (or `--fields all`) — or automatically from the
  filter that implies them (`--section`, `--task`, `--broken-links`, `--orphan`, `--dead-end`,
  `--sort links_count|backlinks_count`). `title` is promoted out of `properties`, so read it as
  `.results[].title`, not `.results[].properties.title`.
- **`title` is promoted in three steps** (DEC-283, iter-267): a scalar frontmatter `title`, else
  the first H1 (with any `<!-- … -->` comment stripped, iter-274), else the **filename stem** — Obsidian's own fallback, so a vault whose notes carry
  no `title` property still sorts and filters usefully instead of reporting `title: (none)`.
  `title_source` (`property` | `h1` | `filename`) rides along with `title` and says which step
  answered, so a consumer can tell an authored title from a derived one. `--title`,
  `--property 'title~=…'` and `--sort title` all read the promoted value; test the raw
  frontmatter key with `--property title` / `--property '!title'`.
- **`--sort title` collates, it does not compare bytes** (iter-274): the key folds case and
  skips leading punctuation, so `apple` sorts before `Zebra` and a `{% data … %}` title sorts
  among its alphabetical peers instead of after `z`.
- **Sort direction is uniform** (DEC-273, iter-264): every `--sort` key orders ascending and
  `--reverse` inverts it, so `--sort backlinks_count --reverse` is "most linked first" just as
  `--sort modified --reverse` is "newest first". `score` alone ranks best-match-first. A file
  whose sort property is missing or null always sorts last, in both directions.
- **Null, empty list and absent are three different things** (DEC-274, iter-264): `!K` is absent,
  `K=null` is present with a YAML null (`~`, `null`, an empty value), `K=[]` is present and an
  empty list; `K!=null` / `K!=[]` are their present-and-not forms. `aliases: [null]` matches none
  of them. Ordering ops are typed — numbers compare numerically (`rating>=6` matches
  `rating: "7"`), ISO dates by date, plain strings as text, and a value of any other kind never
  matches, so `last>=2023-09-01` skips `last: "[[2022-04]]"`.
- **The regex operator is `~=`, never `=~`** (DEC-276, iter-264): `K=~/pat/` is a hard error
  naming `~=` (it used to be read as equality against the literal `~/pat/`, which matched every
  YAML null). An empty pattern (`K~=`, `K~=//`) and an empty selection (`--fields ''`) are errors
  too — all exit 1. iter-274 extends the family: an **empty operand** (`K=`, `K>=`, `K>`), a
  **second `=`** (`a=b=c`) and an empty filter name (`=b`) are errors too, instead of matching
  nothing in silence. Use `K` for presence, `K=null` for a YAML null, `!K` for absence, and
  `K~=/a=b/` for a value that genuinely contains `=`.
- **Exit codes are 0 / 1 / 2** (DEC-307, iter-274): **0** the command answered (a dry run and a
  zero-result query have both answered — drift and findings live in the payload, not the exit
  code, unless a `--strict`-style flag was passed); **1** every hyalo-own user error — a bad
  `--sort` key, an unparseable `--glob`, an unreadable `--files-from` list, an unknown
  `init --profile`, `create-index --output` into a missing directory, `find a b`,
  `deinit --dir <nonexistent>`, a broken `.hyalo.toml` under a gate command — all rendered
  through the standard error envelope, so `--format json` stays parseable; **2** clap usage
  errors and internal errors. `okf index`, `changelog release`/`add` and `madr toc` without `--apply` exit 0 and
  report drift as `results.changed`.
- **`find`'s `results` is always the array of files**, whichever way the file list was supplied
  (`--file`, `--glob`, `--files-from`, or a full scan), so `.results[0]` always works. The
  `files_missing` / `files_skipped_non_md` / `files_skipped_outside_vault` counters are top-level
  envelope keys beside `total` and `hints`, present on every `find` and zero when `--files-from`
  was not used. In JSON, `--fields properties-typed` lands under `properties_typed`; both
  spellings are accepted on the flag.
- **`--fields` is an exact projection**: without it you get the seven default keys above; with it
  you get exactly the fields you named plus `file`, the one key that is never dropped. So
  `--fields title` returns `{file, title}` and `--fields size,lines` returns
  `{file, size, lines}` — `modified`/`size`/`lines` are ordinary members of the default set, not
  structural. `--fields file` means "just the paths"; a filter still adds what it needs on top; a
  view's pinned `fields` behaves like an explicit `--fields`, and a CLI `--fields` replaces the pin.
- **A non-string `title` still works**: any scalar promotes, stringified as written — `title: 42`
  → `"42"`, `title: 2026-08-30` → `"2026-08-30"`, `title: true` → `"true"` — and the typed value
  stays under `--fields properties-typed`. A list or map `title` cannot promote: the item's `title`
  falls back to the first H1 and the raw value stays in `properties.title`, with `HYALO007`
  reporting it.
- **Check `size`/`lines` before reading**: both appear on `find` items and on `read` results, so a
  large file can be taken in slices — `hyalo read <path> --lines 1:80` or `--section "Heading"` —
  instead of whole.
- **Read content/sections**: `hyalo read <path>` or `hyalo read <path> --section "Heading"`
- **Mutate frontmatter**: `hyalo set`, `hyalo remove`, `hyalo append`
- **Auto-link**: `hyalo links auto --first-only --exclude-target-glob 'templates/*' --dry-run`
  previews; swap `--dry-run` for `--apply` to write.
  Persist the noisy-title exclusions instead of retyping them: `[links.auto] exclude_titles = [...]`,
  `exclude_target_globs = [...]`, `first_only = true` in `.hyalo.toml`. Flags extend those lists
  rather than replacing them, and a run whose config exclusions removed candidates reports
  `config_excluded_titles` plus the `config_excluded_mentions` those titles accounted for.
  `--no-first-only` forces first-only OFF for one run when the config persists
  `first_only = true`. When a candidate title looks noisy — an ordinary English word,
  or unusually frequent (>= 25 matches and >= 2.5% of the run, which also catches non-English
  titles) — it is **held back** rather than proposed (DEC-286, iter-267), listed under
  `results.default_excluded_titles` with `default_excluded_mentions`, and named in a stderr
  `note:` with its count, share and the `--exclude-title` flag that reproduces the choice.
  Setting `[links.auto] exclude_titles` hands the decision to your own list and the built-in
  stop-list steps aside entirely; `--no-warn-common-titles` /
  `[links.auto] warn_common_titles = false` switches off both the exclusion and the note and
  proposes every candidate again.
  Inert everywhere, including across a wrapped line: frontmatter, code/HTML-comment spans,
  existing `[[wikilinks]]`/`[markdown](links)`, ANY well-formed `[...]` bracket span (not just
  real links — covers CommonMark reference links, and also undefined bracketed mentions like
  style-guide placeholders or PR area tags, since inserting `[[target]]` touching or inside an
  unrelated bracket produces nested bracket soup hyalo's own resolver misreads), bare URLs,
  Liquid/Jinja expressions, and raw HTML tags. When the matched text differs from
  the emitted target — including only by case — `--apply` writes `[[target|matched text]]`
  instead of silently rewriting the prose to the bare target.
- **Move/rename (single file)**: `hyalo mv old.md --to new.md --dry-run` previews; without
  `--dry-run` a single-file move applies immediately (rewrites links across the vault)
- **Move/rename (batch)**: `hyalo mv --glob 'iterations/*.md' --property status=completed --to iterations/done/` (dry-run by default; add `--apply` to commit; builds link graph once for all files; use `--on-conflict=skip` to skip collisions)
- **`mv` destinations resolve like sources** (DEC-304, iter-273): a CWD-relative destination
  carrying the configured vault dir works from the project root — with `dir = "kb"`,
  `hyalo mv kb/a.md kb/sub/a.md` lands at `kb/sub/a.md`, not `kb/kb/sub/a.md`. All four
  destination forms (positional `DEST`, `--to <file>`, `--to <dir>/`, batch) behave the same,
  and a `--to dir/` whose directory does not exist says so instead of suggesting `dir/.md`.
  `--on-conflict` takes `error` (default) or `skip` and nothing else — an unknown policy is a
  usage error (DEC-305) — and `skip` works in single-file mode too: the source stays put and is
  reported under `skipped` at exit 0. Batch `mv` runs the split-frontmatter-link sweep once for
  the whole batch and reports each move's own `moves[].frontmatter_links_skipped` (DEC-306).
- **Create new file from schema**: `hyalo new --type <name> --file <vault-relative-path>` (scaffold a skeleton; then run `hyalo lint --file <path>` to see what to fill in; add `--index` to patch an existing `.hyalo-index` in place so subsequent `--index` queries see the new file without a full rebuild). `--dry-run` prints the scaffold and writes nothing — not even the parent directory (DEC-285, iter-267). Placeholders are deliberately un-fillable: a required `string` gets `TBD`, a required `number`/`date`/`datetime`/`boolean` with no schema `default` is written **empty** (`rating:`), which lint reports as `required property must not be empty`; a schema `default` (including `$today`) is emitted verbatim. `new` takes no `--property`: it writes only what the schema declares, so chain `hyalo new --type <name> --file <path> && hyalo set <path> --property k=v` to set anything else
- **A named path is a promise** (DEC-301, iter-273): a `--file` or positional path whose YAML
  frontmatter will not parse fails the run (exit 1, the diagnostic in `cause`, a
  `lint --rule HYALO005` hint) instead of returning an empty result set; a `--files-from` list
  keeps batch semantics and counts it at exit 0. With `--index`, a named path the snapshot has
  never seen is read from disk for that run, so a note created since the last `create-index` is
  never invisible; a path in neither place — or deleted since the snapshot was built
  (DEC-371) — is `file not found`, exit 1. `--file`/`--glob`
  now keep `broken_anchor` and `suggested_fragment`, so the four ways of selecting one file
  return identical link JSON. And `lint --rule X` reports rule X only — a frontmatter parse
  error is HYALO005's finding and is otherwise a counted skip.
- **Lint markdown + frontmatter**: `hyalo lint`, `hyalo lint --strict` (promotes the schema's missing-`type` and undeclared-property warnings and HYALO003/004/006/007/008 to errors (a HYALO rule keeps an explicitly configured severity)), `hyalo lint --rule HYALO001 --detailed`, `hyalo lint --fix --dry-run`, `hyalo lint --fix`
- **`SCHEMA` is a selectable rule** (iter-274): `hyalo lint --rule SCHEMA` (or `--rule-prefix
  SCHEMA`) runs the frontmatter/schema pass alone — the id its findings are already reported
  under, and the one `summary`'s schema hint points at. `lint-rules list`/`show` carry a
  `SCHEMA` row marked `configurable: false`: its severity comes from the schema, so change it
  with `hyalo types set`, not `lint-rules set`. `lint --fix` JSON also reports
  `rules_fixed: {rule: n}` beside `rules_fired`.
- **An empty `--files-from` list warns** (iter-274): examining nothing still exits 0, so a
  gate whose upstream command produced no paths says so on stderr — `-q` does not silence it.
  "No input" and "no findings" must not look alike.
- **Diff-aware lint (CI)**: `git diff --name-only origin/main...HEAD | hyalo lint --files-from -` — scope any command to a caller-supplied file list; non-.md paths and deleted files are silently skipped (counters in JSON envelope). Three-dot `origin/main...HEAD` (merge-base) keeps a stale branch scoped to files it changed. A path named explicitly — positionally, with `--file`, or through `--files-from` — is linted **even when `[lint] ignore` matches it** (DEC-284, iter-267), which is what a diff gate wants; `--glob` and the bare vault sweep still honour the ignore list, so select paths with `--glob` when you want it applied
- **Gate broken links (HYALO006)**: `hyalo lint --rule HYALO006` flags wikilinks/markdown links that point at a non-existent vault file (link TARGET only — broken `#heading` anchors are not checked here); `hyalo lint --strict` promotes it to an error so CI fails on a broken link. Resolution is vault-wide even under `--files-from`, so a diff-scoped file linking to an untouched-but-existing file is not a false positive.
- **Out-of-vault targets**: a link resolving above the scanned directory (`../../CONTRIBUTING.md`) is flagged `out_of_vault` rather than broken — `hyalo links` counts it under `out_of_vault`, `hyalo summary` under `links.out_of_vault`, and `find --broken-links` skips a file whose only unresolved link escapes the vault.
- **Detect broken heading anchors**: `hyalo find --broken-links` reports a `[[Foo#Section]]` / `[t](foo.md#Section)` whose target file exists but whose `#Section` heading does not, as a `broken_anchor` category distinct from a broken target (never both on one link). A fragment matches either the raw heading text (case-insensitive, Obsidian style) or the rendered GitHub slug — `#sub-section` matches `### Sub Section`, with `-1`/`-2` suffixes for repeated headings. Same-file fragments (`[b](#nope)`, `[[#nope]]`) are checked against the file's own headings and reported with `target: ""`; `^block-id` refs are skipped. Rebuild the index (`hyalo create-index`) after upgrading to pick up anchor data on the `--index` path. `find --fields links` (no `--broken-links` filter) always inventories same-file anchors, resolvable or not — `broken_anchor` is the verdict field, not a presence filter. A heading carrying a template expression (`## {% data variables.x %}`, `{{ y }}`, `${z}`) renders to an anchor hyalo cannot compute, so no anchor into that file is ever reported broken — same marker set `links fix` uses to leave templated destinations alone. A fragment also resolves against an explicit HTML anchor in the target — `<a id="x">`, `<a name="x">`, `<h1 id="x">`…`<h6 id="x">` — matched byte-for-byte (case-sensitive) against the id/name value, not just an ATX heading (DEC-353); HYALO008 and `links fix` take the same combined check.
- **Link kinds (iter-261/262)**: every entry in `find --fields links` carries `kind` —
  `wikilink` | `embed` (`![[…]]` or a markdown image `![alt](…)`) | `markdown` | `frontmatter` (a `[[wikilink]]` in a YAML
  frontmatter value) | `external` (any `scheme:` URI: `https:`, `obsidian://`, `mailto:`,
  `file://`) | `attachment` (resolved to a non-`.md` vault file — an image, a PDF, an Obsidian
  `.base`). `external` and `attachment` links are never broken: they stay out of
  `find --broken-links`, `summary.links.broken` and HYALO006, and are not graph edges for
  `--orphan`/`--dead-end`. Text mode prints the kind after the arrow unless it is `wikilink`.
  `![alt](img.png)` is inventoried as an `embed` (DEC-297, iter-272) so a missing image
  surfaces, and a same-file anchor keeps its syntax: `[text](#frag)` is `kind: "markdown"` with
  its link text, `[[#H]]` stays `wikilink`.
- **Frontmatter wikilinks are graph edges** (DEC-269, iter-262): a `[[wikilink]]` in **any**
  frontmatter value — `categories: ["[[Books]]"]`, `type: "[[Author]]"`, a nested map, quoted
  or bare — counts for `backlinks`, `find --orphan`/`--dead-end`/`--broken-links`,
  `summary.links`, HYALO006 and the `--sort links_count|backlinks_count` keys, and `mv`
  rewrites it in place preserving the quoting. Each entry carries `kind: "frontmatter"`, the
  `property` it came from, and its frontmatter line. `[links] frontmatter = false` in
  `.hyalo.toml` narrows the scan back to `related`/`depends-on`/`supersedes`/`superseded-by`;
  `[links] frontmatter_properties = [...]` names your own list. `hyalo config` reports both
  under `links.frontmatter` / `links.frontmatter_properties`.
- **`set` on a list property** (DEC-270, iter-262): `set K=<scalar>` on a property that holds a
  list replaces it — `set` means replace — and says so on stderr, with the affected files under
  `list_collapsed` in JSON. Use `hyalo append` when the list should stay a list.
- **A bare `[[alias]]` is broken, and `links fix` repairs it** (DEC-308, amends DEC-296,
  iter-275): Obsidian does **not** resolve a hand-typed `[[Leah]]` — aliases feed its link
  *suggester*, which writes `[[Leah Ferguson|Leah]]` — so `[links] aliases` defaults to
  **false** and such a link counts in `summary.links.broken`, `--broken-links` and HYALO006.
  Its entry still carries `via: "alias"` (text mode prints `(unresolved) (via alias)`), which
  marks it *broken but exactly fixable*: `links fix` plans the suggester's own rewrite in its
  `alias_fixes` / `alias_fix_plans` bucket — strategy `Alias`, confidence 1.0, written by plain
  `--apply`, never routed through fuzzy. An existing label survives (`[[Leah|boss]]` →
  `[[Leah Ferguson|boss]]`); an embed or markdown form rewrites the target only.
  `[links] aliases = true` (for vaults running the Alias Linker plugin) restores iteration
  272's resolution: `[[Leah]]` resolves to the declaring note, matched case-folded, with a
  filename or path always winning. In **either** mode an *ambiguous stem* is never tie-broken
  by an alias, and an alias claimed by two notes is ambiguous — reported with its `candidates`
  under `links fix` and named by HYALO006 ("ambiguous wikilink … matches 2 candidates").
  `hyalo config --jq '.results.links.aliases'` reports the effective mode.
- **An ambiguous link says so** (DEC-374, iter-319): a bare `[[stem]]` that names two or more
  notes, or an alias two notes claim, resolves to none of them; its `find --fields links` record
  carries `ambiguous: true` and `candidates` (sorted, vault-relative, identical on a disk scan
  and under `--index`), and neither key appears on any other link. Text mode prints
  `(ambiguous: a/note.md, b/note.md)` in place of `(unresolved)`. A partial path two notes end in
  (`[[x/note]]` for `a/x/note.md` and `b/x/note.md`) is ambiguous the same way, in every command
  (iter-327, DEC-399; an exact path that names a file wins first). It is still **broken** — `path`
  stays `null`, so `find --broken-links`, `summary.links.broken` and HYALO006 count it exactly as
  before — but the remedy is to write `[[sub/note]]`, not to create a note. `mv`'s
  `skipped_ambiguous`, HYALO006's "matches N candidates" and `links fix`'s `ambiguous_links` read
  the same computation (`CaseInsensitiveIndex::ambiguity`), `[links] aliases` never changes
  whether an ambiguous stem is reported, and a root-level note still wins a bare stem on a read
  (`mv` stays stricter and refuses to guess). Ambiguous links:
  `hyalo find --fields links --limit 0 --jq '.results[] as $f | $f.links[] | select(.ambiguous) | "\($f.file):\(.line) \(.target) \(.candidates | join(", "))"'`.
- **A note can declare the URLs that resolve to it** (DEC-415, iter-340): with
  `[links] redirect_property = "redirect_from"` (unset by default, no flag) a site-absolute link
  (`[x](/old/url)`, `[[/old/url]]`) that no file, directory index or stem answers resolves to the
  note listing that path under the property (a string or a list). The `site_prefix`, trailing `/`,
  `.md` and a final `/index` are dropped from value and link alike, case folds as `[links]
  case_insensitive` says, and a value with a `#fragment` is ignored. A real file at the path always
  wins (a file created or moved onto a claimed path takes over its links); a path two notes list
  is ambiguous (`ambiguous: true`, `candidates`, still broken, HYALO006 "matches N candidates").
  The link carries `via: "redirect"` and is a graph edge; `links fix` rewrites no target for it
  (a broken `#fragment` still gets the usual anchor repair against the declaring note) and `mv`
  leaves it alone; `--index` builds the map from the properties it holds, so changing the setting
  needs no rebuild. A blank name is a config error like a bad lint severity: the gates refuse and
  `hyalo config` says `malformed`. `hyalo config --jq '.results.links.redirect_property'`
  reports it.
- **Resolution folds case everywhere** (DEC-267): `[[AidenLx]]` resolves to `People/aidenlx.md`
  on every platform, not only on a case-insensitive filesystem. Opt out with
  `[links] case_insensitive = "false"`; `links fix --case-insensitive` now only suppresses the
  cosmetic `link-case-mismatch` rewrite plans. `hyalo config --jq '.results.links.case_insensitive'`
  reports the effective mode (`auto` | `true` | `false`). `false` switches off hyalo's own
  case-folding index, but the *literal* path probe that runs first is the filesystem's: on a
  case-insensitive volume (macOS and Windows by default) `[[AidenLx]]` still opens
  `People/aidenlx.md`. The reported `path` is then **the link's own spelling**, not the
  canonical on-disk one (DEC-315, iter-276 — the iteration-274 outcome claimed the opposite):
  `false` means exact bytes, and hyalo does not re-read the directory to canonicalise what the
  OS already opened. `hyalo config` prints a note when `false` is set on a case-insensitive
  filesystem. Exact-match resolution is therefore only guaranteed on a case-sensitive
  filesystem.
- **Case plans never touch a `site_prefix` link, and a rewrite keeps its form** (DEC-295,
  iter-271): a site-absolute link carrying the configured `site_prefix`
  (`/en-US/docs/Web/CSS/Guides/Anchor_positioning`) is written in the *site's* URL convention,
  which the on-disk folder casing does not govern — no `link-case-mismatch` plan is produced for
  it. Broken site-absolute links are still fixed. For every strategy, the rewrite keeps the
  incoming form: a directory link stays a directory link (trailing slash included), an authored
  `.md` stays `.md`, and neither `/index` nor `.md` is appended to a form that lacked it.
- **`lint` respects code blocks and markdownlint-disable comments** (iter-271, DEC-294): a rule
  that lints prose does not fire inside a fenced (``` / `~~~`) or indented code block or an HTML
  comment. The exceptions are the rules whose subject IS the block — MD031/MD040/MD046/MD048
  (the fence), MD047 (the final newline) and MD010 (a hard tab in a sample is a real problem,
  as markdownlint also holds). MD031 additionally stays quiet at the opener of a fence that
  never closes. Silence a region the standard way:
  `<!-- markdownlint-disable no-hard-tabs -->` … `<!-- markdownlint-enable no-hard-tabs -->`,
  plus `-disable-line`, `-disable-next-line`, `-disable-file` and `-enable-file`, taking rule
  ids or aliases; with no ids a directive covers every rule, HYALO ones included.
- **Frontmatter follows YAML 1.2 core** (DEC-350, iter-310): `01234` is the integer 1234, the
  plain words `NaN`/`Infinity` stay strings (only `.nan`/`.inf` keep their string fallback), and
  `set` keeps its old quoting except that `---`, `...` and `0X1F` are now quoted.
- **Frontmatter closes only at column 0** (DEC-293, iter-271): an indented `  ---` inside a
  block scalar is content, not a delimiter — it used to truncate the block, dropping every key
  after it and letting the next `set` overwrite the body. A block that never closes at column 0
  is reported as unclosed (`HYALO005`). `set`/`append` also never emit a block scalar containing
  a `---`/`...` line: such a value is written double-quoted so it round-trips.
- **`mv` guards ambiguous links wherever they live** (iter-271, completed in iter-275): a bare
  `related: "[[a]]"` whose stem matches two files is skipped and listed in `skipped_ambiguous`
  with the `property` it came from, exactly as a body `[[a]]` is — for **every** directory
  layout, not only when the moved file sits at the vault root. The moved file's own body
  self-links go through the same guard and are marked `self: true`. `--allow-ambiguous`
  rewrites them all. Text mode prints the `property` and the `self` marker.
- **`mv` destinations name what you typed** (iter-275, extends DEC-304): an absolute path
  inside the vault is accepted (with the source's "prefer relative" note), and `--to .`,
  `--to ./` and `--to <vault-dir>/` all mean the **vault root**. A batch dry run lists
  destination collisions under `collisions: [{source, destination}]` and still plans every
  non-colliding move; `--apply` still refuses. Batch JSON carries `total_files_updated` /
  `total_links_updated`, the keys single-file mode uses.
- **Attachments resolve like Obsidian**: `![[img.png]]` matches a unique basename anywhere in
  the vault, `![[sub/img.png]]` also resolves against the source folder, and
  `[[Templates/Bases/Books.base]]` resolves by path. `links fix` never matches across an
  explicit extension (DEC-266), so a broken `Companies.base` is unfixable rather than rewritten
  into `Company Template.md`.
- **Anchor suggestions** (DEC-268): a broken `#fragment` that is the prefix of exactly one
  heading in the target file carries `suggested_fragment` with the full heading text (the GFM slug for a markdown link) —
  `[[decision-log#DEC-068]]` → `DEC-068: Snapshot index format`. Reported, never auto-applied;
  an ambiguous prefix suggests nothing, and a fragment covering the *whole* heading is
  suggested (iter-275).
- **Anchors fold `-`, `_` and a space on resolution** (DEC-309, iter-275): `#Browser_compatibility`
  resolves to `## Browser compatibility` — the two conventions differ by one byte and no two
  real headings differ only in their separator. MDN's broken-anchor count fell from 10 929 to
  529. A **nested heading path** `[[note#Heading One#Sub Two]]` resolves by walking the outline
  (DEC-311): the second segment must sit *under* the first, so `[[note#Heading One#Elsewhere]]`
  is still a broken anchor when `Elsewhere` lives under a different heading.
- **A wikilink target is trimmed, and `.` segments are dropped** (DEC-310, iter-275):
  `[[ a ]]`, `[[a ]]`, `[[a #Heading]]` and `[[./a]]` all resolve to `a.md` and report
  `path: "a.md"`. `target` still carries what the author wrote, except that a wikilink drops an
  authored `.md` (`[[sub/note.md]]` reports `target: "sub/note"`, and `links fix` writes the
  suffix-less form, DEC-411); `mv` rewrites the trimmed form.
- **Locate a broken link**: every entry in `find --fields links` carries `line`, the 1-based source line — the same one `lint` (HYALO006) and `backlinks` report — and links are listed in document order. Text output renders it as `line 12: "target" → "path"`. For a `file:line` list an editor can jump to: `hyalo find --broken-links --limit 0 --jq '.results[] as $f | $f.links[] | select(((.kind == "external" or .kind == "attachment") | not) and ((.path == null and (.out_of_vault | not)) or .broken_anchor)) | "\($f.file):\(.line) \(.target)#\(.fragment // "")"'` (the `out_of_vault` exclusion matters: an out-of-vault link also has `path: null` but is not itself broken, and can appear alongside a genuinely broken link in the same file's listing)
- **Gate broken anchors in CI**: `hyalo lint --rule HYALO008 --strict` checks heading fragments on resolved targets, including same-file and configured frontmatter links. HYALO008 is enabled as a warning by default; rule configuration and explicit severity overrides apply. HYALO006 remains target-only. Scoped lint keeps vault-wide target context. `hyalo find --broken-links --strict` remains a combined target/anchor gate. Summary counts broken targets and broken anchors separately, including when both occur in the vault.
- **Review numbered-heading repairs**: `hyalo links fix --dry-run` proposes `#success-metrics` → `#6-success-metrics` only when removing a leading decimal section number identifies one eligible heading. The preview includes source line, fragments, and heading; ambiguous or unsupported cases carry a deferral reason. Ordinary `links fix --apply` writes safe target and anchor repairs together. `--apply-fuzzy` additionally enables eligible fuzzy file-target repairs; broader fuzzy anchor guesses remain advisory. Broken counts describe the pre-apply scan; anchor plans and apply outcomes are separate from file-target repairs. Source spans and target headings are revalidated before writing.
- **Resolve explicit hidden targets**: Markdown paths such as `.gitignore` and `.github/workflows/lint.yml` resolve by bounded in-vault existence checks without adding hidden files to document discovery or bare-name, alias, or fuzzy candidates. This includes hidden paths omitted by scan exclusions or gitignore; nonhidden excluded targets keep their existing policy. Hidden Markdown existence does not admit its headings into scanned context. Vault containment and escaping-symlink checks still apply.
- **Manage lint rules**: `hyalo lint-rules list`, `hyalo lint-rules show <ID>`, `hyalo lint-rules set <ID> --enabled false`, `hyalo lint-rules set <ID> --severity warn`

- **The index says when it is stale** (DEC-302/DEC-303, iter-273): when the directory-mtime
  probe finds nothing, hyalo compares each indexed file's recorded mtime against disk and names
  the first drift in `index older than vault (<file> changed on disk …)` — this is what catches
  an in-place overwrite, which moves no directory's mtime. It costs one `stat` per indexed file
  (~0.03 s over MDN's 14,375) and only runs on a vault the cheap probe called clean. The blind
  spot is **up to ~2 s** (whole-second mtimes plus a one-second tolerance), not one second. A snapshot also records how
  many files `[scan] exclude` dropped when it was built, so `summary --index` reports the same
  `excluded` figure as a disk scan (change the patterns and it is ignored — rebuild).
- **`create-index` is incremental; reads repair in memory** (DEC-339, iter-304): unchanged
  files (size + mtime) are reused, the rest re-scanned (`reused`/`refreshed`/`removed`/`rebuilt`);
  `--force` rebuilds from scratch and never loads the old snapshot first. An `--index` read
  re-scans drifted files in memory with a `-q`-proof note and never writes the snapshot.
  A rerun that changed nothing at all — same entry count, frontmatter-skip list,
  `scan_excluded`/`scan_exclude`/`gitignore_dropped` and attachments, *and* a clean
  directory-mtime probe (a dirty one, even `mkdir x; rmdir x`, forces a real write so
  `created_at` cannot fall permanently behind the vault; only a bump of the index's own
  directory that coincides with the index file's mtime, re-stamped after the publishing
  rename, is excused — DEC-368) — leaves the snapshot file
  untouched and reports `written: false` (iter-313, amended in review). Only a snapshot of the
  current format is read (`hyalo config --jq .results.snapshot_format_version`
  names it) — an older or newer one is refused with a `-q`-proof warning, and so is one built
  under a different `[search] code_blocks`, `[links] frontmatter` or `[scan] include` than the
  config, or whose ignore files (`.gitignore`, `.ignore`, `.git/info/exclude`, git's global
  excludes, the nested ones the build met, in a git worktree or `.jj` checkout too) changed or appeared since, or for another vault or site prefix, all read from the header
  (never forcing BM25's lazy decode) and answered from disk instead (DEC-360, DEC-389, DEC-399);
  `hyalo config` and the hints refuse it for the same reasons. A nested ignore file created after
  the build, and an edit within the build's own second, go unnoticed. `summary --index` reports
  `index_format_version`, `code_blocks` (omitted for a snapshot of another format) and `source`
  ("index" or "disk") even on a refused snapshot, rather than `index_format_version: null`.
- **Result caps are visible in JSON, not just text** (UX-5, iter-313): any command whose
  `results` is a bare array (`find`, `properties`, `tags`, `terms`, `task toggle`/`task
  set`) carries `truncated: true` whenever `--limit` (or the default 50-item cap) cut it
  short of `total`, omitted — never `false` — otherwise; a command whose `results` is an
  object instead (`backlinks`, `lint`, `summary`) never carries it. `--jq`/`--count` already
  lift the default cap on their own (an explicit `--limit` still caps even under them), so
  `truncated` mainly matters under plain `--format json` — pass `--limit 0` there for the
  full set.

- **Suppression comments are scope-correct and typo-loud** (iter-276):
  `markdownlint-disable-next-line` protects the line *after* the comment and never its own — a
  *trailing* directive no longer makes its heading invisible to prose rules — and no autofix may
  insert a blank line between the directive and the line it guards. A fenced block indented
  inside a list item (a 4-space ```` ``` ```` under `1.`, a bullet, a blockquoted list) is code,
  so MD009/011/012/019/022/023/034/042 stay silent there. An unknown rule id or alias in a
  directive warns (`-q`-proof) instead of suppressing nothing. `--max-per-rule 0` means
  unlimited. MD010's `code_blocks` option is deliberately not exposed (DEC-316) — silence a
  tab-laden page with `<!-- markdownlint-disable no-hard-tabs -->`.
- **The reader skips raw HTML, `$$` math and code-like elements** (iter-329, DEC-402, the
  owner's decision — Obsidian documents none of it): `[[x]]`, `[x](y.md)`, a `# heading` or a
  `- [ ] task` inside a raw HTML block (`<pre>`, or a `<div>`/`<details>` up to the next blank
  line), a `$$` block or span, an HTML tag's attributes, or `<code>`/`<pre>`/`<kbd>`/`<samp>`/
  `<script>`/`<style>`/`<textarea>` content is not a link, heading or task, for `find`,
  `backlinks`, `summary`, HYALO006, `links fix`, `mv`, the title and `read --section` alike —
  one view, so the writers rewrite exactly what the reader reports. `<div>`, blank line,
  `[[x]]` is still a link; `<a>`/`<span>` content written inline (a tag alone on its line after a blank line is an HTML
  block, so `<a href="u">`, `[[x]]`, `</a>` on three lines hide the link), link labels, single-`$` math, macros,
  `%%` comments and frontmatter links read as before. A heading ending in `{#custom-id}` also
  declares that id as an anchor (case-sensitive; the heading text is unchanged, DEC-403).
- **Autofix and `links auto` leave content alone** (iter-321): prose rules, `lint --fix` and
  `links auto` share one model of what is not prose — raw HTML blocks, HTML tags and attribute
  values, the text of `<a>`/`<code>`/`<pre>`, `$$`/`$` math, `{{ }}`/`{% %}` macro calls,
  `^block-id`s, code spans (which never cross a list item). MD034 flags prose URLs only, MD010
  reports a tab in code but never rewrites it, MD022/MD031 do not fix inside a block quote, two
  fixes meeting at one offset are a reported conflict, `--fix-rule` rejects an unknown id, and
  `links auto`/`links fix` write `[[x\|alias]]` inside a table row.
- **A schema typo is a config error** (iter-276): an unknown key under `[schema]`,
  `[schema.types.<t>]`, or the wrong nesting `[schema.<t>]`, is refused with the same
  "unknown field `x`, expected one of …" diagnostic `[scan]` gives. `hyalo config` reports
  `malformed: true` and `schema_error`; `lint`, `find --strict` and `set --validate` refuse per
  DEC-290. A mis-nested `[schema.note]` is answered with the `hyalo types set note` command that
  creates it properly.
- **`required` is presence, not type** (DEC-312, iter-276): `required = ["title"]` means present
  and not vacuous — a YAML null or an empty list `[]` fails, an empty string `""` passes;
  `title: 2024` passes `lint` and `set --validate`. Declare
  `[schema.types.<t>.properties.title] type = "string"` to require a string. `set` has no form
  that writes a YAML null (DEC-314) — `hyalo remove --property K` takes the key out; `set --help`
  documents the whole scalar coercion table.
- **The snapshot says which format it is** (iter-276): an index written by an older binary is
  refused with a warning naming both versions and the run falls back to disk. `hyalo config`
  reports `snapshot_format_version` (what this binary writes); `summary --index` reports the
  snapshot's own `index_format_version`. `--index-file <unreadable>` exits 1 with an error
  envelope — a *named* path is a promise (DEC-301) — while a missing in-vault `.hyalo-index`
  under bare `--index` still falls back to disk, with a `-q`-proof warning.
- **A bare path is vault-relative, and says when that surprises** (iter-276, BUG-21): running
  from `kb/sub/` with both `kb/a.md` and `kb/sub/a.md` present, `set a.md` still acts on the
  vault-root file (DEC-304 stays) but now warns (`-q`-proof) naming both candidates and the one
  it used. `mv --to ../deep/` reports "path contains `..`" exactly like the source check.
- **Frontmatter fences round-trip byte for byte** (DEC-293 amended, iter-276): `--- ` with
  trailing whitespace **opens** frontmatter, matching the closer and YAML, so `set` never
  prepends a second block above an existing one; and both fences keep their own trailing bytes
  through `set`/`append`/`remove`. A JSON-mode write against an unparsable file is a single
  envelope with the YAML diagnostic in `cause` — no bare `error:` line ahead of it.
- **Small write-side truths** (iter-276): `tags rename` keeps a flow-style `tags: [a, b]` in flow
  style (and a block list's own indentation); `1. [ ]`, `2) [x]` and `-  [ ]` are tasks for
  `--fields tasks`, `summary` and `task toggle`; bulk `set`/`append`/`remove` carry
  `skipped_detail` (`{file, reason}` with `unchanged` or `unparsable`), so a same-value write is
  distinguishable from a refusal; and `summary`'s near-duplicate-value warning needs a real
  similarity and at least ten files carrying the property before it speaks.
- **A bulk write stages, flushes once, then renames** (DEC-408, iter-331; amends DEC-317, DEC-404):
  `lint --fix`, `mv`, `links fix --apply`, `set`/`append`/`remove --glob`, `properties rename` and
  `tags rename`, `task` over several files and `types set --default` write every replacement to a
  hidden sibling temp file (`.hyalo-tmp-*`), flush them all with one barrier per device (macOS: `fsync`
  per file plus one `F_FULLFSYNC` per device; Linux and Windows: `fsync`/`FlushFileBuffers` per file), and
  only then rename them and fence the directories. After power loss every note is whole, old or
  new, never empty; a phase may end as a mix. A note edited since it was read, or whose rename
  failed, stays as it was and is reported; a full disk renames nothing. The phase needs room for
  every rewritten note at once, and Ctrl-C and SIGTERM remove the unrenamed temp files and then die by that
  signal (so a calling script stops), while a kill leaves them beside the notes.
  The Obsidian Hub's `lint --fix` takes about 4 s (39 s with a full flush per file). A phase
  past a few hundred files reports progress on stderr; `-q` silences it. A single-file mutation
  keeps the per-file path.
- **One graph, one answer** (DEC-318, iter-277): `summary.orphans`/`summary.dead_ends` and
  `find --orphan`/`find --dead-end` share one edge predicate. An external URI, a same-file
  anchor and any target with an explicit non-`.md` extension are not note-graph edges —
  including a *broken* `![[missing.png]]`, which resolution could never have matched to a
  note anyway. It is still a broken link and still reported by `find --broken-links`.
- **A contested fuzzy match is damped, not applied** (DEC-319, iter-277): when a fuzzy
  winner beats its runner-up by only a narrow margin its confidence is scaled down below the
  0.8 floor, so it is listed in `fuzzy_fixes` for review instead of written by
  `--apply-fuzzy`. Every `fuzzy_fixes` entry — below-floor ones included — carries
  `emitted_target`, and `links fix`'s `broken_anchors` is now always the count
  `find --broken-links` computes rather than 0 whenever a target was broken. A winner the
  scorer rates as an **exact** match (1.0) is exempt from the damping (iter-279) — a perfect
  match is not a guess; a genuine 1.0-vs-1.0 tie is still declined outright.
- **A near-neighbour stem is a scorer problem** (DEC-324, iter-279): DEC-319's margin cannot
  reach a wrong candidate whose runner-up is absent or far away, so three signals tighten the
  *basename* score instead. `CatMuse` tokenises as `["cat", "muse"]` (camelCase is a word
  boundary), so `[[Cat]]` is a name missing a word rather than a typo. A token pair must clear
  the 0.85 floor on plain **Jaro** — Jaro-Winkler's shared-prefix bonus may sharpen a match but
  never create one, so `paulbricman` no longer matches `paultreanor` — unless one token is a
  prefix of the other (`get` in `getting`; DEC-326 says how much of a prefix that takes). And a
  token left entirely unmatched costs its share
  of the two names' characters, so `obsidian-floating-toc-plugin` against
  `obsidian-plugin-toc` falls from 0.857 to 0.694. The charge is the basename's alone: a
  directory reorganisation renames whole levels by design. Consequence to know: a basename that
  **gains a whole word** now scores below the floor (`decision-log` → `decision-log-archive` is
  0.607) — it is still reported, and `--min-confidence 0.5` applies it.
- **The candidacy gate reads a stem the same way** (DEC-325, iter-280): before a candidate is
  scored at all it has to clear `--threshold` on a cheap Jaro-Winkler prefilter, and that
  prefilter used to compare the raw, case-sensitive stems — so a pair the scorer rates 1.0
  never reached it (`my-long-note` / `MyLongNote` is 0.53 raw, `html-parser` / `HTMLParser`
  0.45). Both sides are now normalised first: split into words (camelCase included),
  lowercased, rejoined with `-`. `[[my-long-note]]` therefore fixes to `MyLongNote.md` at 1.0.
  A plain lowercase-hyphen slug is its own key byte for byte, so a documentation corpus is
  untouched — GitHub Docs and MDN produce byte-identical `links fix` output, at the same wall
  time. DEC-326 (iter-281) closed the exposed `[[Mathjax]]` → `mathpad.md` false match:
  a basename prefix must exceed twice its leftover in the shorter token. Directory overlap
  uses its own looser rule (DEC-329, iter-282): the prefix must outweigh the leftover, so
  `management`/`managing` qualifies. Both features retain the 0.85 Jaro-Winkler floor.
  The SAML directory relocation returns from 0.795 to 0.804, above the default apply floor;
  basename `Mathjax`/`mathpad` stays closed.
- **Hints keep `--site-prefix`** (iter-277): a `--site-prefix` given on the CLI is threaded
  into every hint, like `--dir`, `--format` and `--index-file`, so the follow-up answers the
  same question. `hyalo config` reports `site_prefix_source`, and `links fix` says
  "derived from the directory name" when the prefix that stripped nothing was never set.
- **Read-side polish** (iter-277): `find --broken-links --format text` prints only each
  file's broken links (JSON keeps the full inventory); CommonMark autolinks
  (`<https://…>`, `<obsidian://…>`) are inventoried as `external`; `K!=V` tests a *value*,
  so a file lacking K entirely does not match — use `!K` for absence; and
  `summary --index` reports the same `skipped` count as a disk scan (snapshots written by an
  older format are refused, so rebuild an older index; `hyalo config` reports the current
  `snapshot_format_version`).
- **Link-kind histogram and missing images** (iter-277, G6): the whole external/attachment
  picture in one query, no new flag —
  `hyalo find --fields links --limit 0 --jq '[.results[].links[].kind] | group_by(.) | map({kind: .[0], n: length})'`
  counts every link by kind (`wikilink`, `embed`, `markdown`, `frontmatter`, `external`,
  `attachment`), and
  `hyalo find --fields links --limit 0 --jq '.results[] as $f | $f.links[] | select(.kind == "embed" and .path == null) | "\($f.file):\(.line) \(.target)"'`
  lists every image or embed that resolves to nothing, as `file:line target`.
- **Anchor fix writes the right fragment form** (DEC-351, iter-311): a wikilink anchor fix gets
  the heading TEXT (`[[note#3. Deploy Steps]]`), a markdown anchor fix keeps the GFM slug
  (`note.md#3-deploy-steps`) — Obsidian only matches a wikilink fragment against heading text.
  `links fix` and `find --broken-links` share one anchor-suggestion chooser, a deferred anchor
  fix carries that `suggested_fragment`, and the `Fixable:` text line prints link plus anchor fixes and spells out the split (`Fixable: 5 (0 links + 5 anchor repairs)`; JSON `fixable` stays the link bucket, DEC-376).
- **`mv` and `links fix` write what the reader reads** (DEC-384, DEC-385, iter-322): one split of
  a target into path, `?query`, `#fragment` and `|alias`. `mv` rewrites only the path portion
  (`[[note?x=1]]` -> `[[moved?x=1]]`, a frontmatter `[[./note]]` or `[[sub]]` too); `[[./x]]`/`[[../x]]` are
  relative to the source folder, so moving a note re-aims its own; a link naming two notes is
  listed by `mv`, never a backlink; a `?` in a note name is part of the name (DEC-387); `[[x/note]]` matches a path suffix; an alias fix writes
  `[[sub/Target#Second|AKA]]` in body and frontmatter. `links fix` text lists the case-mismatch,
  relocation and alias fixes plain `--apply` also writes beside `Fixable:`.
- **`mv` rewrites bare attachment/embed links too** (DEC-352, iter-311): `[img](img.png)`,
  `![embed](img.png)` and `[cfg](.gitignore)` are rebased on a cross-directory move exactly
  like the `.md` sibling, when they resolve to a real file. The vault-wide bare-attachment
  read-side fallback (`find`, `links fix`) is unchanged — that is genuine Obsidian semantics.
- **Wikilink resolution folds Unicode composition** (DEC-354, iter-311): `[[Café NFD]]`
  (precomposed) resolves a file named with decomposed accents and vice versa, matching
  Obsidian; `mv`/`links fix` propose no rewrite for a target differing only in composition.
- **A site-absolute bare `/` resolves to the vault root** (iter-311): `[x](/)` resolves to
  `index.md` when it exists, consistent with `/dir` resolving to `dir/index.md`.
- **`links fix`'s text rendering shows the truthful write** (BUG-17, iter-311): case-mismatch,
  relocation, fuzzy and certain-fix text lines show `emitted_target`, not the vault-relative
  `new_target` a wikilink write never puts on disk verbatim (a wikilink always drops `.md`).
- **`--apply-fuzzy` without `--apply` never claims a write** (iter-311): `fuzzy_applied` is
  `false` on every dry run; the text distinguishes "never opted in — pass --apply-fuzzy" from
  "opted in but this is a dry run — pass --apply". A `[[<placeholder>]]` angle-bracket target
  joins the `templated` bucket, never offered as a fuzzy candidate.

Fall back to Edit for body prose changes, Write for new files, and Read when
hyalo doesn't cover the operation (e.g., reading raw markdown for rewriting).

Output format auto-detects (text on terminals, json when piped); pass `--format text`
or `--format json` to override. Run `hyalo <command> --help` if unsure.

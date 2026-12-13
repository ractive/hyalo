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
- **Follow the hints**: `->` hints are read-only and safe to run; a `=>` hint marked `[writes]`
  (JSON `"writes": true`) modifies the vault or `.hyalo.toml`. A hint with no command prints as
  `note:`. An empty `find` echoes the filters it applied and suggests the next query (did-you-mean
  values, the query with its most selective filter dropped, a body search when a property regex
  matched nothing but the text occurs in prose) — read it before re-guessing.
- **Search/filter**: `hyalo find --property status=planned --tag iteration`
- **Body search**: `hyalo find "broken links"`; ranked results carry `score` and up to 3
  `matches` (`{line, section, text}`). There are no field terms: `title:x` is a plain word, so
  select structure with `--title`, `--section`, `--tag`, `--glob`, `--property`.
- **Title regex**: `hyalo find --property 'title~=link'`
- **Property operators**: the regex operator is `~=` (`=~` is an error); `!K` is absent,
  `K=null` is present with a YAML null, `K=[]` is present and an empty list, and `K!=V` does not
  match a file that lacks K. An empty operand (`K=`, `K>=`), a second `=` (`a=b=c`) and an empty
  pattern exit 1 instead of matching nothing; write `K~=/a=b/` for a value containing `=`.
- **Read frontmatter/metadata**: `hyalo find --file <path>`, `hyalo properties`, `hyalo tags`
- **Read content/sections**: `hyalo read <path>`, `hyalo read <path> --section "Heading"`, or
  `--lines 1:80` for a slice; `find` items carry `size` and `lines`, so check them before reading
  a large file whole.
- **`find` output**: each item carries `file`, `modified`, `size`, `lines`, `title`,
  `properties` and `tags`; `--fields` is an exact projection (only the named fields plus `file`).
  `title` is promoted out of `properties` — frontmatter `title`, else the first H1, else the
  filename stem — so read `.results[].title`. Results stop at 50 items by default and carry
  `truncated: true` when cut; pass `--limit 0` for the full set.
- **Mutate frontmatter**: `hyalo set`, `hyalo remove`, `hyalo append`. `set K=<scalar>` on a
  property holding a list replaces the list — use `append` to keep it a list.
- **Create new file from schema**: `hyalo new --type <name> --file <vault-relative-path>`, then
  `hyalo lint --file <path>` to see what to fill in. Required values the schema gives no default
  for are written as un-fillable placeholders (`TBD`, or empty) that lint reports. `new` takes no
  `--property`: chain `hyalo set <path> --property k=v` for anything else.
- **Move/rename**: always `hyalo mv`, never `mv` or `git mv`, so links across the vault are
  rewritten. Single file: `hyalo mv old.md --to new.md --dry-run` previews; without `--dry-run`
  it applies immediately. Batch: `hyalo mv --glob 'iterations/*.md' --property status=completed --to iterations/done/`
  is a dry run until `--apply`. A link `mv` cannot attribute (a bare `[[stem]]` two files share)
  is left alone and listed under `skipped_ambiguous`.
- **Renames across the vault**: `hyalo properties rename --from K --to K2` and
  `hyalo tags rename --from music --to audio` (renames the tag and its whole `music/…` subtree).
- **Broken links**: `hyalo find --broken-links` reports broken targets and, separately, broken
  `#heading` anchors. External URIs and links to non-`.md` files that exist are never broken; a
  link resolving above the vault is `out_of_vault`, not broken. For a `file:line` list an editor can jump to: `hyalo find --broken-links --limit 0 --jq '.results[] as $f | $f.links[] | select(((.kind == "external" or .kind == "attachment") | not) and ((.path == null and (.out_of_vault | not)) or .broken_anchor)) | "\($f.file):\(.line) \(.target)#\(.fragment // "")"'`
- **Link resolution surprises**: resolution folds case (`[links] case_insensitive` opts out). A
  bare `[[alias]]` naming another note's `aliases:` entry is **broken** by default, as in
  Obsidian, and `links fix` rewrites it to `[[Note|alias]]`. A bare `[[stem]]` that names two
  notes is ambiguous: still broken, reported with `ambiguous: true` and `candidates`, and the
  remedy is a path (`[[sub/note]]`), not a new note. A `[[wikilink]]` in any frontmatter value is
  a graph edge and `mv` rewrites it. Links, headings and tasks inside raw HTML blocks, `$$` math
  and `<code>`/`<pre>` content do not count. Ambiguous links:
  `hyalo find --fields links --limit 0 --jq '.results[] as $f | $f.links[] | select(.ambiguous) | "\($f.file):\(.line) \(.target) \(.candidates | join(", "))"'`.
  Images and embeds that resolve to nothing:
  `hyalo find --fields links --limit 0 --jq '.results[] as $f | $f.links[] | select(.kind == "embed" and .path == null) | "\($f.file):\(.line) \(.target)"'`
- **Repair links**: `hyalo links fix --dry-run` previews; `--apply` writes the certain fixes
  (case, relocation, alias, numbered-heading anchors); fuzzy guesses need `--apply-fuzzy` too
  and are not written below the confidence floor (0.8; `hyalo config` reports it) unless
  `--min-confidence <0.0-1.0>` or `[links] fuzzy_min_confidence` lowers it.
- **Auto-link**: `hyalo links auto --first-only --exclude-target-glob 'templates/*' --dry-run`
  previews; swap `--dry-run` for `--apply` to write. Titles that are common words or unusually
  frequent are held back and listed under `results.default_excluded_titles`; persist your own
  exclusions in `[links.auto]` (`exclude_titles`, `exclude_target_globs`, `first_only`) in
  `.hyalo.toml`.
- **Lint markdown + frontmatter**: `hyalo lint`, `hyalo lint --strict` (promotes the schema's missing-`type` and undeclared-property warnings and HYALO003/004/006/007/008 to errors (a HYALO rule keeps an explicitly configured severity)), `hyalo lint --rule HYALO001 --detailed`, `hyalo lint --fix --dry-run`, `hyalo lint --fix`.
  `hyalo lint --rule SCHEMA` runs the frontmatter/schema pass alone. HYALO006 gates broken link
  targets, HYALO008 broken anchors. Prose rules do not fire inside code blocks or HTML comments;
  silence a region with `<!-- markdownlint-disable <rule> -->` … `<!-- markdownlint-enable <rule> -->`.
- **Diff-aware lint (CI)**: `git diff --name-only origin/main...HEAD | hyalo lint --files-from -`.
  A path named explicitly (positional, `--file`, `--files-from`) is linted even when
  `[lint] ignore` matches it; `--glob` and a bare sweep honour the ignore list. An empty
  `--files-from` list warns and exits 0.
- **Manage lint rules**: `hyalo lint-rules list`, `hyalo lint-rules show <ID>`, `hyalo lint-rules set <ID> --enabled false`, `hyalo lint-rules set <ID> --severity warn`
- **Schemas**: `hyalo types list`, `hyalo types show <name>`, `hyalo types set <name> --required title,date`.
  `required` means present and not null or `[]` — it does not check the type; declare
  `type = "string"` on the property for that. An unknown key under `[schema]` is a config error.
- **Inspect config**: `hyalo config` shows the effective dir, config path, hints, format and
  link settings; `--raw` adds the file's text; `results.malformed` flags a config that exists but
  does not parse. JSON uses the standard envelope: `hyalo config --jq '.results.dir'`
- **Config that bites**: `.hyalo.toml` is read from the current directory or the nearest parent
  whose vault contains it. A `.hyalo.toml` that fails to parse blocks every mutating command and
  every gate (`lint`, `find --strict`, `views run`) with exit 1; other reads continue on defaults
  with a warning. `[scan] exclude = ["Templates/**"]` hides matching files from every command, and
  naming an excluded file is refused. `.gitignore` (inside a git repository) and `.ignore` are
  honoured; a path you name is still returned.
- **A bare path is vault-relative**, even when you run from a subdirectory of the vault; hyalo
  warns when a file of that name also exists relative to the current directory.
- **Exit codes**: 0 the command answered (a dry run and a zero-result query both answered — the
  findings are in the payload); 1 a user error, rendered as a JSON error envelope under
  `--format json`, or a gate's verdict (`lint` when errors remain, `find --strict` when results
  exist); 2 a usage error or an internal error. A `--file` or
  positional path whose frontmatter will not parse, or that does not exist, exits 1 (a
  `--files-from` list counts it and exits 0).
- **Index**: `hyalo create-index` writes an incremental snapshot; `--index` reads it, re-scans
  drifted files in memory and warns when it is stale. A snapshot of another format version, or
  built under different search/link/scan settings, is refused with a warning and the run reads
  from disk — rebuild with `create-index`.
- **Frontmatter closes only on a `---` at column 0**; a block that never closes there is
  reported as unclosed (`HYALO005`). A file whose frontmatter will not parse is skipped and
  counted (`hyalo lint --rule HYALO005` lists them).

Fall back to Edit for body prose changes, Write for new files, and Read when
hyalo doesn't cover the operation (e.g., reading raw markdown for rewriting).

Output format auto-detects (text on terminals, json when piped); pass `--format text`
or `--format json` to override. Run `hyalo <command> --help` if unsure.

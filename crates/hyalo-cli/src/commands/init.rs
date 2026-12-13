#![allow(clippy::missing_errors_doc)]
use anyhow::{Context, Result};
use serde::Serialize;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use toml::Value as TomlValue;

mod codex;
mod jev_assets;
mod pi_manifest;
pub use codex::CodexMode;

// ---------------------------------------------------------------------------
// Embedded skill content
// ---------------------------------------------------------------------------

const SKILL_CONTENT: &str = include_str!("../../templates/skill-hyalo.md");
const TIDY_SKILL_CONTENT: &str = include_str!("../../templates/skill-hyalo-tidy.md");
const RULE_TEMPLATE: &str = include_str!("../../templates/rule-knowledgebase.md");

// The top-level `pi-package/` directory — the same layout `pi install
// git:github.com/ractive/hyalo` consumes — is the canonical source for the pi
// integration (iter-237). It used to be embedded here directly via
// `include_str!("../../../../pi-package/...")`, but `cargo package` builds
// the crate's verify tarball with only the crate directory on disk, so a
// `include_str!` reaching outside `crates/hyalo-cli/` fails the tarball build
// with "No such file or directory" — this broke the `hyalo-cli` 0.21.0
// crates.io publish on 2026-08-29 (`cargo publish` failed at the verify
// step). The fix vendors byte-identical copies under
// `crates/hyalo-cli/templates/pi/`, embedded from there instead. The
// `check-pi-package-sync` xtask gate (`just sync-pi-package` to fix drift)
// fails CI if the vendored copies ever diverge from `pi-package/`, so this
// is a second file, not a second source of truth. See DEC-250 in the
// knowledgebase for the discussion of alternatives considered.
const PI_SKILL_CONTENT: &str = include_str!("../../templates/pi/skills/hyalo/SKILL.md");
const PI_TIDY_SKILL_CONTENT: &str = include_str!("../../templates/pi/skills/hyalo-tidy/SKILL.md");
const PI_EXTENSION_CONTENT: &str = include_str!("../../templates/pi/extensions/hyalo.ts");
const PI_API_RUNTIME_CONTENT: &str = include_str!("../../templates/pi/lib/hyalo-api.js");
const PI_API_DECLARATION_CONTENT: &str = include_str!("../../templates/pi/lib/hyalo-api.d.ts");
const PI_PACKAGE_JSON_CONTENT: &str = include_str!("../../templates/pi/package.json");

const PI_INSTALL_HINT: &str = "tip: to get extension and skill updates automatically, install the pi package instead: pi install git:github.com/ractive/hyalo";

const CLAUDE_MD_HINT: &str = "Use `hyalo` CLI for the markdown knowledgebase operations it covers (search, frontmatter, tags, tasks, links, moves, lint, new notes from a schema type with `hyalo new`). Use Read, Edit and Write directly for body prose changes, other new files, and anything hyalo does not cover.\n\
Examples: `hyalo find --property status=planned --format text`, `hyalo find \"search text\"`, `hyalo find --property 'title~=pattern'`.\n\
Run `hyalo --help` for usage. Use `--format text` for compact LLM-friendly output.";

const SECTION_START: &str = "<!-- hyalo:start -->";
const SECTION_END: &str = "<!-- hyalo:end -->";

/// The `.claude/CLAUDE.md` pointer line for an active profile, or `None` for a
/// profile with no specific reminder. Each line nudges the agent toward the
/// profile's drift-check / conformance workflow.
fn profile_pointer_line(profile: &str) -> Option<&'static str> {
    match profile {
        "okf" => Some(
            "OKF vault: run `hyalo okf index --dry-run` to check index drift and \
             `hyalo lint` for §9 conformance.",
        ),
        "madr" => Some(
            "MADR vault: run `hyalo madr toc --dry-run` to check the ADR table drift and \
             `hyalo lint` for ADR conformance.",
        ),
        "skills" => Some(
            "Skills vault: run `hyalo lint` to validate SKILL.md files (name/description \
             rules, `.claude/skills/` is reachable via `[scan] include`).",
        ),
        "changelog" => Some(
            "Changelog vault: use `hyalo changelog add`/`release` to edit CHANGELOG.md and \
             `hyalo lint` to check Keep-a-Changelog grammar.",
        ),
        _ => None,
    }
}

/// Read the active `[lint] profiles` list from a written `.hyalo.toml` (empty
/// on any read/parse failure), in declaration order.
fn active_profiles_from_config(toml_path: &Path) -> Vec<String> {
    let Ok(raw) = fs::read_to_string(toml_path) else {
        return Vec::new();
    };
    let Ok(val) = toml::from_str::<toml::Value>(&raw) else {
        return Vec::new();
    };
    val.get("lint")
        .and_then(|l| l.get("profiles"))
        .and_then(|p| p.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

/// Common documentation directory names to scan for when no `--dir` is given.
const CANDIDATE_DIRS: &[&str] = &["docs", "knowledgebase", "wiki", "notes", "content", "pages"];

// ---------------------------------------------------------------------------
// Structured report
// ---------------------------------------------------------------------------

/// One filesystem action an `init`/`deinit` run took — or deliberately did not.
///
/// Named `Step` rather than `Action` only because a struct may not carry a
/// field named after itself (`clippy::struct_field_names`); the serialized
/// field stays `action`, and the list stays `actions`.
#[derive(Debug, Clone, Serialize)]
pub struct Step {
    /// What happened: `created`, `updated`, `unchanged`, `removed`, `skipped`
    /// or `warning`.
    action: &'static str,
    /// The file or directory, relative to [`Report::root`], exactly as the
    /// text summary prints it.
    target: String,
    /// Why, when the verb alone does not say it (`already exists`,
    /// `not found`, `stripped managed section`, …).
    #[serde(skip_serializing_if = "Option::is_none")]
    detail: Option<String>,
}

/// What an `init`/`deinit` run did, rendered either as the human summary or as
/// the `--format json` body (DEC-262).
///
/// Both commands write config and integration files rather than notes, so they
/// stay outside the mutation-envelope contract (DEC-257) — but they are no
/// longer text-only: an agent that asks for `--format json` now gets this
/// structure instead of a summary it cannot parse.
#[derive(Debug, Clone, Serialize)]
pub struct Report {
    /// `"init"` or `"deinit"`.
    command: &'static str,
    /// Absolute path of the directory holding the `.hyalo.toml` and the
    /// `.claude`/`.pi`/`.agents` integration files this run touched.
    root: String,
    /// The `dir = "…"` value written to `.hyalo.toml` (`init` only).
    #[serde(skip_serializing_if = "Option::is_none")]
    dir: Option<String>,
    /// Every action, in the order the run performed them.
    actions: Vec<Step>,
    /// Trailing advice that is not about one specific file (currently only the
    /// pi install hint).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<String>,
    /// Whether `root` is not the process CWD, because `--dir` named a tree
    /// outside it. The text rendering then leads with a `target` line so the
    /// summary can never be misread as one about CWD (DEC-261).
    #[serde(skip_serializing)]
    external_root: bool,
    /// Effects discovered after publication but before a caller could append
    /// its normal action, including durability failures and partial directory
    /// preparation.
    #[serde(skip_serializing)]
    observed_failures: Vec<crate::commands::apply::PathEffect>,
}

impl Report {
    fn new(command: &'static str, scope: &Scope, dir: Option<String>) -> Self {
        Self {
            command,
            root: scope.root.display().to_string(),
            dir,
            actions: Vec::new(),
            notes: Vec::new(),
            external_root: scope.external,
            observed_failures: Vec::new(),
        }
    }

    /// Record an action whose verb says everything (`created  .hyalo.toml`).
    fn push(&mut self, action: &'static str, target: impl Into<String>) {
        self.actions.push(Step {
            action,
            target: target.into(),
            detail: None,
        });
    }

    /// Record an action that needs a parenthesised reason.
    fn push_detail(
        &mut self,
        action: &'static str,
        target: impl Into<String>,
        detail: impl Into<String>,
    ) {
        self.actions.push(Step {
            action,
            target: target.into(),
            detail: Some(detail.into()),
        });
    }

    /// The human summary — one line per action, in order.
    #[must_use]
    pub fn to_text(&self) -> String {
        let mut out = String::new();
        // A run whose root is not CWD says so first: without it the body reads
        // exactly like a run against the current directory, which is how a
        // `--dir`-scoped `deinit` used to look while deleting the wrong tree.
        if self.external_root {
            let _ = writeln!(out, "target   {}", self.root);
        }
        for action in &self.actions {
            match &action.detail {
                Some(detail) => {
                    let _ = writeln!(out, "{}  {}  ({detail})", action.action, action.target);
                }
                None => {
                    let _ = writeln!(out, "{}  {}", action.action, action.target);
                }
            }
        }
        for note in &self.notes {
            let _ = writeln!(out, "\n{note}");
        }
        out.trim_end().to_owned()
    }

    pub(crate) fn effects(&self) -> crate::commands::apply::ApplyReport {
        use crate::commands::apply::{ApplyReport, EffectState, IndexDisposition, PathEffect};
        let mut paths: Vec<_> = self
            .actions
            .iter()
            .filter(|step| matches!(step.action, "created" | "updated" | "removed" | "unchanged"))
            .map(|step| PathEffect {
                file: Path::new(&self.root)
                    .join(&step.target)
                    .display()
                    .to_string(),
                state: if step.action == "unchanged" {
                    EffectState::Unchanged
                } else {
                    EffectState::Committed
                },
                error: None,
                category: None,
            })
            .collect();
        paths.extend(self.observed_failures.clone());
        ApplyReport {
            paths,
            index: IndexDisposition::NotUsed,
            index_error: None,
        }
    }

    /// The `--format json` body. Serialization of a plain struct of owned
    /// strings cannot fail; an empty object is returned instead of panicking.
    #[must_use]
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::to_value(self)
            .unwrap_or_else(|_| serde_json::Value::Object(serde_json::Map::new()))
    }
}

// ---------------------------------------------------------------------------
// `--dir` scoping
// ---------------------------------------------------------------------------

/// Where an `init`/`deinit` run puts — or looks for — a project's hyalo files.
///
/// `--dir` names the *vault*; the vault decides the *root* (the directory that
/// holds `.hyalo.toml` and the `.claude`/`.pi` integration files):
///
/// - vault at or below CWD (`--dir docs`, `--dir /repo/docs` from `/repo`, or
///   no `--dir` at all) → root stays CWD, `dir` is written CWD-relative;
/// - vault outside CWD (`--dir /elsewhere/vault`, `--dir ../sibling`) → the
///   root moves into that tree and `dir` becomes `"."`.
///
/// This is what keeps `init` from writing a config it would refuse to read on
/// the next run (a project-local `.hyalo.toml` may not set an absolute `dir`,
/// nor one that escapes its own directory — iter-221/243), and what stops a
/// `--dir`-scoped `deinit` from deleting CWD's integration files. See DEC-261.
struct Scope {
    /// Directory holding `.hyalo.toml` and the integration files.
    root: PathBuf,
    /// Value for the `dir` key — always relative to [`Self::root`].
    dir_value: String,
    /// True when [`Self::root`] is not CWD.
    external: bool,
}

fn resolve_scope(dir: Option<&str>, cwd: &Path) -> Scope {
    let Some(raw) = dir else {
        return Scope {
            root: cwd.to_path_buf(),
            dir_value: auto_detect_dir(cwd),
            external: false,
        };
    };
    let requested = {
        let p = Path::new(raw);
        if p.is_absolute() {
            p.to_path_buf()
        } else {
            cwd.join(p)
        }
    };
    match relative_within(cwd, &requested) {
        Some(rel) => Scope {
            root: cwd.to_path_buf(),
            dir_value: rel,
            external: false,
        },
        None => Scope {
            root: requested,
            dir_value: ".".to_owned(),
            external: true,
        },
    }
}

/// `target` expressed relative to `base` with forward slashes, or `None` when
/// it does not lie at or below `base`.
///
/// Both sides go through [`real_path`] first, so a target that only *looks*
/// outside (an absolute spelling of a subdirectory, `sub/../kb`, a `/tmp`
/// symlink into `/private/tmp` on macOS) is still recognised as inside — and a
/// symlink that genuinely points out of the tree is recognised as outside.
fn relative_within(base: &Path, target: &Path) -> Option<String> {
    let target_real = real_path(target);
    let rel = target_real.strip_prefix(real_path(base)).ok()?;
    let parts: Vec<String> = rel
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    Some(if parts.is_empty() {
        ".".to_owned()
    } else {
        parts.join("/")
    })
}

/// Canonicalize as much of `path` as exists on disk, keeping the rest verbatim.
///
/// Plain `canonicalize` is not enough here: `init --dir docs` names a directory
/// that usually does not exist yet, and comparing a canonicalized CWD against a
/// merely-lexical target would misfile every `/tmp`-rooted vault on macOS
/// (`/tmp` is a symlink to `/private/tmp`). Canonicalizing the deepest existing
/// ancestor puts both sides in the same spelling.
fn real_path(path: &Path) -> PathBuf {
    let normalized = normalize_lexically(path);
    let mut suffix: Vec<std::ffi::OsString> = Vec::new();
    let mut current = normalized.clone();
    loop {
        if let Ok(canonical) = dunce::canonicalize(&current) {
            let mut out = canonical;
            for part in suffix.iter().rev() {
                out.push(part);
            }
            return out;
        }
        let (Some(name), Some(parent)) = (
            current.file_name().map(std::ffi::OsStr::to_os_string),
            current.parent().map(Path::to_path_buf),
        ) else {
            return normalized;
        };
        if parent.as_os_str().is_empty() {
            return normalized;
        }
        suffix.push(name);
        current = parent;
    }
}

/// Resolve `.` and `..` components without touching the filesystem.
fn normalize_lexically(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for comp in path.components() {
        match comp {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                if !out.pop() {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    if out.as_os_str().is_empty() {
        PathBuf::from(".")
    } else {
        out
    }
}

// ---------------------------------------------------------------------------
// Public command entry point
// ---------------------------------------------------------------------------

/// Initialize hyalo configuration and optional Claude Code, Codex, and pi integrations.
///
/// - `dir`: explicit value for the `dir` key in `.hyalo.toml`; when `None` the
///   function auto-detects a common doc directory.
/// - `claude`: when `true`, also installs the hyalo and hyalo-tidy skills and
///   writes a managed section to `.claude/CLAUDE.md`.
/// - `pi`: when `true`, also installs the hyalo and hyalo-tidy skills for pi,
///   the hyalo extension, and a package.json.
/// - `codex`: project skills or guidance for a separately installed plugin.
///
/// When `dir` names a tree outside CWD, the whole run moves into that tree
/// (see [`Scope`]) instead of writing a CWD-local config pointing at it.
pub fn run_init(
    dir: Option<&str>,
    claude: bool,
    pi: bool,
    profile: Option<&str>,
    codex: CodexMode,
) -> Result<Report> {
    let cwd = std::env::current_dir().context("failed to determine current working directory")?;
    run_init_observed(dir, claude, pi, profile, &cwd, codex).map_err(|failure| failure.error)
}

#[derive(Debug)]
pub(crate) struct ReportError {
    pub(crate) report: Box<Report>,
    pub(crate) error: anyhow::Error,
}

#[derive(Debug)]
struct ObservedInstallationError {
    detail: String,
    effects: Vec<crate::commands::apply::PathEffect>,
}

impl std::fmt::Display for ObservedInstallationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.detail)
    }
}

impl std::error::Error for ObservedInstallationError {}

fn retain_observed_installation_error(report: &mut Report, error: &anyhow::Error) {
    if let Some(observed) = error.downcast_ref::<ObservedInstallationError>() {
        report.observed_failures.extend(observed.effects.clone());
    }
}

pub(crate) fn run_init_observed(
    dir: Option<&str>,
    claude: bool,
    pi: bool,
    profile: Option<&str>,
    cwd: &Path,
    codex: CodexMode,
) -> std::result::Result<Report, ReportError> {
    initialize_observed(dir, claude, pi, profile, cwd, codex)
}

#[cfg(test)]
fn run_init_in(
    dir: Option<&str>,
    claude: bool,
    pi: bool,
    profile: Option<&str>,
    cwd: &Path,
) -> Result<Report> {
    initialize_observed(dir, claude, pi, profile, cwd, CodexMode::None)
        .map_err(|failure| failure.error)
}

fn initialize_observed(
    dir: Option<&str>,
    claude: bool,
    pi: bool,
    profile: Option<&str>,
    cwd: &Path,
    codex: CodexMode,
) -> std::result::Result<Report, ReportError> {
    // Resolve, once, both the value written as `dir` and the root everything
    // else is written under (DEC-261). `dir_value` is always root-relative, so
    // the config this run writes is one the next run can actually read.
    let scope = resolve_scope(dir, cwd);
    let dir_explicit = dir.is_some();
    let dir_value = scope.dir_value.clone();
    let mut report = Report::new("init", &scope, Some(dir_value.clone()));
    let root = scope.root.as_path();

    let result = (|| -> Result<()> {
        // Resolve the profile up front so an unknown name errors before any files
        // are written.
        let profile = match profile {
            Some(name) => Some(crate::commands::profiles::lookup(name)?),
            None => None,
        };

        if codex != CodexMode::None {
            codex::preflight(root)?;
        }

        if root.is_file() {
            anyhow::bail!("--dir path '{}' is a file, not a directory", root.display());
        }
        if root.exists() {
            preflight_installation_manifest(root, claude, pi, profile, codex)?;
            // A-9: refuse a config that does not parse before anything is
            // created, so the refusal leaves the tree as it found it.
            if dir_explicit
                && let Ok(text) = fs::read_to_string(root.join(".hyalo.toml"))
                && let Err(error) = text.parse::<toml_edit::DocumentMut>()
            {
                return Err(unparsable_config(&root.join(".hyalo.toml"), &error));
            }
        }
        let pi_manifest = pi
            .then(|| pi_manifest::prepare(root, &dir_value))
            .transpose()?;
        let mut jev_plans = Vec::new();
        if claude {
            jev_plans.push(jev_assets::prepare(root, ".claude/skills/hyalo-tidy")?);
        }
        if codex == CodexMode::Local {
            jev_plans.push(jev_assets::prepare(root, ".agents/skills/hyalo-tidy")?);
        }
        // A vault outside CWD becomes its own project root, so create the tree
        // itself before writing `.hyalo.toml` into it.
        if scope.external && !root.exists() {
            fs::create_dir_all(root)
                .with_context(|| format!("failed to create directory {}", root.display()))?;
            report.push("created", format!("{}/", root.display()));
        }

        // Create the vault directory if it doesn't exist and --dir was explicit.
        // Skip "." since the root directory always exists by now.
        if dir_explicit && dir_value != "." {
            let target = root.join(&dir_value);
            if target.is_file() {
                anyhow::bail!(
                    "--dir path '{}' is a file, not a directory",
                    target.display()
                );
            }
            if !target.exists() {
                ensure_installation_dir(root, &target, &mut report)
                    .with_context(|| format!("failed to create directory {}", target.display()))?;
                report.push("created", format!("{dir_value}/"));
            }
        }

        // ------------------------------------------------------------------
        // Step 1: create or update .hyalo.toml
        // ------------------------------------------------------------------
        let toml_path = root.join(".hyalo.toml");
        let toml_source = capture_installation(root, &toml_path)?;
        let toml_existed = toml_source.is_some();
        if toml_existed && !dir_explicit {
            report.push_detail("skipped", ".hyalo.toml", "already exists");
        } else {
            let toml_content = if toml_existed {
                // Read and parse the existing file; update only the `dir` key so
                // that other user config (format, hints, site_prefix …) — and any
                // hand-written comments / key order — are preserved. Editing via
                // `toml_edit::DocumentMut` keeps decor intact, which matters for
                // idempotency when a profile merge (also comment-preserving) runs
                // next.
                let existing_raw = String::from_utf8(
                    toml_source
                        .as_ref()
                        .context("captured config source missing")?
                        .bytes()?,
                )
                .with_context(|| format!("failed to read {}", toml_path.display()))?;
                // A-9 (DEC-390): a config that does not parse is the user's
                // work in progress, not ours to replace; `init --profile` and
                // every other command already refuse it.
                let mut doc = existing_raw
                    .parse::<toml_edit::DocumentMut>()
                    .map_err(|error| unparsable_config(&toml_path, &error))?;
                doc["dir"] = toml_edit::value(dir_value.clone());
                doc.to_string()
            } else {
                minimal_toml_dir(&dir_value)
            };
            // A-14: byte-identical content is not a write.
            let unchanged = toml_source
                .as_ref()
                .map(hyalo_core::rooted::CapturedInput::bytes)
                .transpose()?
                .is_some_and(|bytes| bytes == toml_content.as_bytes());
            if !unchanged {
                publish_captured_installation(
                    root,
                    &toml_path,
                    toml_source,
                    toml_content.as_bytes(),
                )
                .with_context(|| format!("failed to write {}", toml_path.display()))?;
            }
            if unchanged {
                report.push_detail("unchanged", ".hyalo.toml", format!("dir = \"{dir_value}\""));
            } else if toml_existed {
                report.push_detail("updated", ".hyalo.toml", format!("dir = \"{dir_value}\""));
            } else {
                report.push_detail("created", ".hyalo.toml", format!("dir = \"{dir_value}\""));
            }
        }

        // ------------------------------------------------------------------
        // Profile: deep-merge the embedded config fragment into .hyalo.toml.
        // Upsert semantics — composable with other profiles, idempotent on re-run.
        // ------------------------------------------------------------------
        if let Some(profile) = profile {
            let profile_source = capture_installation(root, &toml_path)?
                .context("profile config disappeared before transformation")?;
            let existing_raw = String::from_utf8(profile_source.bytes()?)
                .with_context(|| format!("failed to read {}", toml_path.display()))?;
            let (merged, conflicts) = crate::commands::profiles::merge_into_config_with_conflicts(
                &existing_raw,
                profile.toml_fragment,
            )
            .with_context(|| format!("failed to apply profile '{}'", profile.name))?;
            // Re-running `init --profile <p>` on an already-merged config is a no-op:
            // report "unchanged" rather than "updated" so the summary doesn't imply
            // a write that never happened (idempotent-init polish).
            let profile_unchanged = merged == existing_raw;
            if !profile_unchanged {
                publish_captured_installation(
                    root,
                    &toml_path,
                    Some(profile_source),
                    merged.as_bytes(),
                )
                .with_context(|| format!("failed to write {}", toml_path.display()))?;
            }
            // Surface any scalar value the profile overwrote so nothing changes
            // silently. Arrays never shrink (they union), so only scalars conflict.
            for conflict in &conflicts {
                crate::warn::warn(conflict.line(profile.name));
            }
            if profile_unchanged {
                report.push_detail(
                    "unchanged",
                    ".hyalo.toml",
                    format!("'{}' profile already applied", profile.name),
                );
            } else {
                report.push_detail(
                    "updated",
                    ".hyalo.toml",
                    format!("merged '{}' profile", profile.name),
                );
            }

            // Changelog profile: when the vault dir is a subdirectory and the repo
            // root holds the `CHANGELOG.md` (the common layout that hit
            // user-event-service), point `[changelog] path` at it so
            // `changelog add`/`release` and `lint --profile changelog` reach the
            // root file without `--dir .` gymnastics. Only write the key when it is
            // not already set (idempotent, never clobbers a user override) and the
            // root file actually exists but the vault-local one does not.
            if profile.name == "changelog" && dir_value != "." {
                let root_changelog = root.join("CHANGELOG.md");
                let vault_changelog = root.join(&dir_value).join("CHANGELOG.md");
                if root_changelog.is_file() && !vault_changelog.is_file() {
                    let changelog_source = capture_installation(root, &toml_path)?
                        .context("profile config disappeared before changelog transformation")?;
                    let existing_raw = String::from_utf8(changelog_source.bytes()?)
                        .with_context(|| format!("failed to read {}", toml_path.display()))?;
                    if let Ok(mut doc) = existing_raw.parse::<toml_edit::DocumentMut>() {
                        let already_set =
                            doc.get("changelog").and_then(|c| c.get("path")).is_some();
                        if !already_set {
                            // `[changelog] path` is resolved relative to the config
                            // file's directory (where `.hyalo.toml` lives — the repo
                            // root here), NOT the vault `dir`. The root `CHANGELOG.md`
                            // sits right beside `.hyalo.toml`, so the config-dir-
                            // relative path is simply `CHANGELOG.md` (which differs
                            // from the default `dir/CHANGELOG.md` and thus points at
                            // the root file).
                            let changelog_tbl = doc["changelog"].or_insert(toml_edit::table());
                            if let Some(tbl) = changelog_tbl.as_table_mut() {
                                tbl.set_implicit(false);
                                tbl["path"] = toml_edit::value("CHANGELOG.md");
                            }
                            publish_captured_installation(
                                root,
                                &toml_path,
                                Some(changelog_source),
                                doc.to_string().as_bytes(),
                            )
                            .with_context(|| format!("failed to write {}", toml_path.display()))?;
                            report.push_detail(
                                "updated",
                                ".hyalo.toml",
                                "[changelog] path = \"CHANGELOG.md\"",
                            );
                        }
                    }
                }
            }
        }

        if codex != CodexMode::None {
            codex::install(root, codex, &mut report)?;
        }

        if !claude && !pi {
            for plan in jev_plans {
                plan.publish(root, &mut report)?;
            }
            return Ok(());
        }

        // ------------------------------------------------------------------
        // Claude Code integration steps
        // ------------------------------------------------------------------
        if claude {
            // Step 2: write (overwrite) .claude/skills/hyalo/SKILL.md
            let skill_path = root
                .join(".claude")
                .join("skills")
                .join("hyalo")
                .join("SKILL.md");
            let skill_existed = skill_path.exists();
            let skill_dir = skill_path
                .parent()
                .context("skill path has no parent directory")?;
            ensure_installation_dir(root, skill_dir, &mut report)
                .with_context(|| format!("failed to create directory {}", skill_dir.display()))?;
            let skill_bytes = parameterize_template(SKILL_CONTENT, &dir_value);
            let skill_same = already_installed(&skill_path, skill_bytes.as_bytes());
            if !skill_same {
                publish_installation(root, &skill_path, skill_bytes.as_bytes())
                    .with_context(|| format!("failed to write {}", skill_path.display()))?;
            }
            if skill_same {
                report.push("unchanged", ".claude/skills/hyalo/SKILL.md");
            } else if skill_existed {
                report.push("updated", ".claude/skills/hyalo/SKILL.md");
            } else {
                report.push("created", ".claude/skills/hyalo/SKILL.md");
            }

            // Step 3: write (overwrite) .claude/skills/hyalo-tidy/SKILL.md
            let tidy_skill_path = root
                .join(".claude")
                .join("skills")
                .join("hyalo-tidy")
                .join("SKILL.md");
            let tidy_skill_existed = tidy_skill_path.exists();
            let tidy_skill_dir = tidy_skill_path
                .parent()
                .context("tidy skill path has no parent directory")?;
            ensure_installation_dir(root, tidy_skill_dir, &mut report).with_context(|| {
                format!("failed to create directory {}", tidy_skill_dir.display())
            })?;
            let tidy_bytes = parameterize_template(TIDY_SKILL_CONTENT, &dir_value);
            let tidy_same = already_installed(&tidy_skill_path, tidy_bytes.as_bytes());
            if !tidy_same {
                publish_installation(root, &tidy_skill_path, tidy_bytes.as_bytes())
                    .with_context(|| format!("failed to write {}", tidy_skill_path.display()))?;
            }
            if tidy_same {
                report.push("unchanged", ".claude/skills/hyalo-tidy/SKILL.md");
            } else if tidy_skill_existed {
                report.push("updated", ".claude/skills/hyalo-tidy/SKILL.md");
            } else {
                report.push("created", ".claude/skills/hyalo-tidy/SKILL.md");
            }

            // Step 4: write (overwrite) .claude/rules/knowledgebase.md
            let rules_path = root.join(".claude").join("rules").join("knowledgebase.md");
            let rules_existed = rules_path.exists();
            let rules_dir = rules_path
                .parent()
                .context("rules path has no parent directory")?;
            ensure_installation_dir(root, rules_dir, &mut report)
                .with_context(|| format!("failed to create directory {}", rules_dir.display()))?;
            let rule_content = parameterize_rule(RULE_TEMPLATE, &dir_value);
            let rules_same = already_installed(&rules_path, rule_content.as_bytes());
            if !rules_same {
                publish_installation(root, &rules_path, rule_content.as_bytes())
                    .with_context(|| format!("failed to write {}", rules_path.display()))?;
            }
            if rules_same {
                report.push("unchanged", ".claude/rules/knowledgebase.md");
            } else if rules_existed {
                report.push("updated", ".claude/rules/knowledgebase.md");
            } else {
                report.push("created", ".claude/rules/knowledgebase.md");
            }

            // Step 5: upsert the hyalo managed section in .claude/CLAUDE.md.
            // Append one profile-specific pointer line per *active* profile (read
            // from the merged `[lint] profiles` in `.hyalo.toml`), so a vault with
            // several profiles carries a drift-check reminder for each — and the
            // lines survive across `init --profile` runs because they are rebuilt
            // from the config each time, not just from the current `--profile`.
            let claude_md_path = root.join(".claude").join("CLAUDE.md");
            let managed_section = {
                let active = active_profiles_from_config(&toml_path);
                let mut body = String::from(CLAUDE_MD_HINT);
                for pointer in active.iter().filter_map(|p| profile_pointer_line(p)) {
                    body.push('\n');
                    body.push_str(pointer);
                }
                format!("{SECTION_START}\n{body}\n{SECTION_END}")
            };
            let claude_source = capture_installation(root, &claude_md_path)?;
            if let Some(claude_source) = claude_source {
                let existing = String::from_utf8(claude_source.bytes()?)
                    .with_context(|| format!("failed to read {}", claude_md_path.display()))?;
                let (new_content, action) = upsert_managed_section(&existing, &managed_section);
                if new_content == existing {
                    report.push_detail("unchanged", ".claude/CLAUDE.md", "managed section current");
                } else {
                    if action == "replaced managed section" {
                        // The block is regenerated from the template on every
                        // run, so a hand edit inside the markers does not
                        // survive. Say so instead of overwriting in silence.
                        crate::warn::warn(
                            ".claude/CLAUDE.md: the managed section differed from the \
                             installed template and was replaced; keep your own text \
                             outside the hyalo:start / hyalo:end markers",
                        );
                    }
                    publish_captured_installation(
                        root,
                        &claude_md_path,
                        Some(claude_source),
                        new_content.as_bytes(),
                    )
                    .with_context(|| format!("failed to write {}", claude_md_path.display()))?;
                    report.push_detail("updated", ".claude/CLAUDE.md", action);
                }
            } else {
                // Create the file and any parent directories.
                let claude_dir = claude_md_path
                    .parent()
                    .context("CLAUDE.md path has no parent directory")?;
                ensure_installation_dir(root, claude_dir, &mut report).with_context(|| {
                    format!("failed to create directory {}", claude_dir.display())
                })?;
                let content = format!("{managed_section}\n");
                publish_installation(root, &claude_md_path, content.as_bytes())
                    .with_context(|| format!("failed to write {}", claude_md_path.display()))?;
                report.push_detail("created", ".claude/CLAUDE.md", "with managed section");
            }

            // Step 6: install any profile-specific skills (e.g. `okf`).
            if let Some(profile) = profile {
                for (skill_dir, skill_body) in profile.skills {
                    let profile_skill_path = root
                        .join(".claude")
                        .join("skills")
                        .join(skill_dir)
                        .join("SKILL.md");
                    let existed = profile_skill_path.exists();
                    let parent = profile_skill_path
                        .parent()
                        .context("profile skill path has no parent directory")?;
                    ensure_installation_dir(root, parent, &mut report).with_context(|| {
                        format!("failed to create directory {}", parent.display())
                    })?;
                    let same = already_installed(&profile_skill_path, skill_body.as_bytes());
                    if !same {
                        publish_installation(root, &profile_skill_path, skill_body.as_bytes())
                            .with_context(|| {
                                format!("failed to write {}", profile_skill_path.display())
                            })?;
                    }
                    let verb = if same {
                        "unchanged"
                    } else if existed {
                        "updated"
                    } else {
                        "created"
                    };
                    report.push(verb, format!(".claude/skills/{skill_dir}/SKILL.md"));
                }
            }
        }

        if let Some(plan) = pi_manifest {
            plan.publish(root, &mut report)?;
        }

        for plan in jev_plans {
            plan.publish(root, &mut report)?;
        }

        Ok(())
    })();
    match result {
        Ok(()) => Ok(report),
        Err(error) => {
            retain_observed_installation_error(&mut report, &error);
            Err(ReportError {
                report: Box::new(report),
                error,
            })
        }
    }
}

/// Validate every selected integration artifact before the first write. A
/// symlink at the artifact or any existing parent is never followed.
fn preflight_installation_manifest(
    root: &Path,
    claude: bool,
    pi: bool,
    profile: Option<&crate::commands::profiles::Profile>,
    codex: CodexMode,
) -> Result<()> {
    let mut artifacts = vec![PathBuf::from(".hyalo.toml")];
    if claude {
        jev_assets::preflight_removal(root, ".claude/skills/hyalo-tidy")?;
        artifacts.extend([
            PathBuf::from(".claude/skills/hyalo/SKILL.md"),
            PathBuf::from(".claude/skills/hyalo-tidy/SKILL.md"),
            PathBuf::from(".claude/rules/knowledgebase.md"),
            PathBuf::from(".claude/CLAUDE.md"),
        ]);
        if let Some(profile) = profile {
            artifacts.extend(
                profile
                    .skills
                    .iter()
                    .map(|(name, _)| PathBuf::from(".claude/skills").join(name).join("SKILL.md")),
            );
        }
    }
    if pi {
        artifacts.extend([
            PathBuf::from(".pi/skills/hyalo/SKILL.md"),
            PathBuf::from(".pi/skills/hyalo-tidy/SKILL.md"),
            PathBuf::from(".pi/skills/hyalo-tidy/references/jev.md"),
            PathBuf::from(".pi/skills/hyalo-tidy/scripts/jev.mjs"),
            PathBuf::from(".pi/extensions/hyalo.ts"),
            PathBuf::from(".pi/lib/hyalo-api.js"),
            PathBuf::from(".pi/lib/hyalo-api.d.ts"),
            PathBuf::from(".pi/lib/package.json"),
            PathBuf::from(".pi/package.json"),
            PathBuf::from(pi_manifest::RECEIPT),
        ]);
    }
    for artifact in artifacts {
        let mut cursor = root.to_path_buf();
        for component in artifact.components() {
            cursor.push(component.as_os_str());
            match fs::symlink_metadata(&cursor) {
                Ok(metadata) if metadata.file_type().is_symlink() => anyhow::bail!(
                    "refusing installation artifact through symlink: {}",
                    cursor.display()
                ),
                Ok(metadata) if cursor != root.join(&artifact) && !metadata.is_dir() => {
                    anyhow::bail!(
                        "installation artifact parent is not a directory: {}",
                        cursor.display()
                    )
                }
                Ok(metadata) if cursor == root.join(&artifact) && !metadata.is_file() => {
                    anyhow::bail!(
                        "installation artifact is not a regular file: {}",
                        cursor.display()
                    )
                }
                Ok(_) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => break,
                Err(error) => return Err(error.into()),
            }
        }
    }
    if codex != CodexMode::None {
        codex::preflight(root)?;
    }
    Ok(())
}

pub(super) fn capture_installation(
    root: &Path,
    path: &Path,
) -> Result<Option<hyalo_core::rooted::CapturedInput>> {
    use hyalo_core::rooted::{InstallationRoot, RelativeName};
    let installation = InstallationRoot::new(root)?;
    let relative = path
        .strip_prefix(root)
        .with_context(|| format!("artifact is outside installation root: {}", path.display()))?;
    let name = RelativeName::new(relative)?;
    match installation.capture(&name) {
        Ok(captured) => Ok(Some(captured)),
        Err(error)
            if error
                .downcast_ref::<std::io::Error>()
                .is_some_and(|io| io.kind() == std::io::ErrorKind::NotFound) =>
        {
            Ok(None)
        }
        Err(error) => Err(error),
    }
}

fn committed_installation_effects(
    effect: &hyalo_core::rooted::CommitEffect,
    error: Option<&str>,
) -> Vec<crate::commands::apply::PathEffect> {
    use crate::commands::apply::{EffectFailure, EffectState, PathEffect};
    effect
        .entries()
        .iter()
        .map(|entry| PathEffect {
            file: entry.path().display().to_string(),
            state: if error.is_some() {
                EffectState::CommittedWithFinalizationError
            } else {
                EffectState::Committed
            },
            error: error.map(str::to_owned),
            category: error.as_ref().map(|_| EffectFailure::Finalization),
        })
        .collect()
}

fn publish_installation(root: &Path, path: &Path, bytes: &[u8]) -> Result<()> {
    let source = capture_installation(root, path)?;
    publish_captured_installation(root, path, source, bytes)
}

pub(super) fn publish_captured_installation(
    root: &Path,
    path: &Path,
    source: Option<hyalo_core::rooted::CapturedInput>,
    bytes: &[u8],
) -> Result<()> {
    publish_captured_installation_with_session(
        root,
        path,
        source,
        bytes,
        hyalo_core::rooted::WriteSession::new(hyalo_core::rooted::Durability::PerFile),
    )
}

fn publish_captured_installation_with_session(
    root: &Path,
    path: &Path,
    source: Option<hyalo_core::rooted::CapturedInput>,
    bytes: &[u8],
    mut session: hyalo_core::rooted::WriteSession,
) -> Result<()> {
    use hyalo_core::rooted::{InstallationRoot, RelativeName};
    let installation = InstallationRoot::new(root)?;
    let relative = path
        .strip_prefix(root)
        .with_context(|| format!("artifact is outside installation root: {}", path.display()))?;
    let name = RelativeName::new(relative)?;
    let effect = match source {
        Some(captured) => captured.prepare(bytes, &session)?.commit(&mut session)?,
        None => installation
            .destination(name)?
            .create(bytes, &mut session)?,
    };
    if let Some(error) = effect.finalization_error() {
        return Err(ObservedInstallationError {
            detail: format!("artifact committed but finalization failed: {error}"),
            effects: committed_installation_effects(&effect, Some(error)),
        }
        .into());
    }
    if let Err(error) = session.finish() {
        let error_text = error.to_string();
        return Err(ObservedInstallationError {
            detail: format!("artifact committed but finalization failed: {error}"),
            effects: committed_installation_effects(&effect, Some(&error_text)),
        }
        .into());
    }
    Ok(())
}

fn ensure_installation_dir(root: &Path, target: &Path, report: &mut Report) -> Result<()> {
    use hyalo_core::rooted::{Durability, InstallationRoot, RelativeName, WriteSession};
    let installation = InstallationRoot::new(root)?;
    let relative = target.strip_prefix(root).with_context(|| {
        format!(
            "directory is outside installation root: {}",
            target.display()
        )
    })?;
    let mut current = PathBuf::new();
    let mut session = WriteSession::new(Durability::PerDirectory);
    let mut committed = Vec::new();
    for component in relative.components() {
        current.push(component.as_os_str());
        match fs::symlink_metadata(root.join(&current)) {
            Ok(metadata) => anyhow::ensure!(
                metadata.is_dir() && !metadata.file_type().is_symlink(),
                "installation parent is not a regular directory: {}",
                current.display()
            ),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                let name = match RelativeName::new(&current) {
                    Ok(name) => name,
                    Err(error) => {
                        return Err(ObservedInstallationError {
                            detail: error.to_string(),
                            effects: committed,
                        }
                        .into());
                    }
                };
                let effect = match installation.create_directory(&name, &mut session) {
                    Ok(effect) => effect,
                    Err(error) => {
                        return Err(ObservedInstallationError {
                            detail: error.to_string(),
                            effects: committed,
                        }
                        .into());
                    }
                };
                committed.extend(committed_installation_effects(&effect, None));
                if let Some(error) = effect.finalization_error() {
                    for item in &mut committed {
                        if item.file == root.join(&current).display().to_string() {
                            item.state =
                                crate::commands::apply::EffectState::CommittedWithFinalizationError;
                            item.error = Some(error.to_owned());
                            item.category =
                                Some(crate::commands::apply::EffectFailure::Finalization);
                        }
                    }
                    return Err(ObservedInstallationError {
                        detail: format!("directory created but finalization failed: {error}"),
                        effects: committed,
                    }
                    .into());
                }
            }
            Err(error) => {
                return Err(ObservedInstallationError {
                    detail: error.to_string(),
                    effects: committed,
                }
                .into());
            }
        }
    }
    if let Err(error) = session.finish() {
        for item in &mut committed {
            item.state = crate::commands::apply::EffectState::CommittedWithFinalizationError;
            item.error = Some(error.to_string());
            item.category = Some(crate::commands::apply::EffectFailure::Finalization);
        }
        return Err(ObservedInstallationError {
            detail: format!("directory finalization failed: {error}"),
            effects: committed,
        }
        .into());
    }
    report.observed_failures.extend(committed);
    Ok(())
}

// ---------------------------------------------------------------------------
// Deinit command
// ---------------------------------------------------------------------------

/// Remove hyalo configuration and Claude Code / pi integration artifacts.
///
/// `dir` is the global `--dir` value. It is honoured exactly as `init` honours
/// it (see [`Scope`]): a vault at or below CWD leaves the root at CWD, while a
/// vault outside CWD moves the whole removal into that tree. Before iter-257
/// `--dir` was ignored here, so `hyalo --dir /elsewhere deinit` deleted CWD's
/// `.hyalo.toml` and `.claude` integration files instead — DEC-261.
pub fn run_deinit(dir: Option<&str>) -> Result<Report> {
    let cwd = std::env::current_dir().context("failed to determine current working directory")?;
    run_deinit_observed(dir, &cwd).map_err(|failure| failure.error)
}

pub(crate) fn run_deinit_observed(
    dir: Option<&str>,
    cwd: &Path,
) -> std::result::Result<Report, ReportError> {
    deinitialize_observed(dir, cwd)
}

#[cfg(test)]
fn run_deinit_in(dir: Option<&str>, cwd: &Path) -> Result<Report> {
    deinitialize_observed(dir, cwd).map_err(|failure| failure.error)
}

/// The refusal for a `.hyalo.toml` that does not parse (A-9, DEC-390).
fn unparsable_config(path: &Path, error: &toml_edit::TomlError) -> anyhow::Error {
    hyalo_core::user_error_with(
        format!("{} does not parse; init left it untouched", path.display()),
        Some("fix the TOML error, or delete the file to start over".to_owned()),
        Some(error.to_string()),
    )
}

fn deinitialize_observed(
    dir: Option<&str>,
    cwd: &Path,
) -> std::result::Result<Report, ReportError> {
    let scope = resolve_scope(dir, cwd);
    let mut report = Report::new("deinit", &scope, None);
    let root = scope.root.as_path();
    let result = (|| -> Result<()> {
        // `deinit` removes integration files, never the vault itself, so the vault
        // value resolved here only decides *which tree* is the target.
        // iter-274 (UX-18): a `--dir` naming a directory that does not exist used
        // to report a tidy list of "skipped (not found)" lines and exit 0 — which
        // reads as "already clean" for a path that was simply mistyped. Checked on
        // the *named* directory rather than on the resolved scope root, because a
        // relative `--dir sub/nope` keeps the project root at CWD (which does
        // exist) and would otherwise slip through.
        if let Some(raw) = dir {
            let named = {
                let p = Path::new(raw);
                if p.is_absolute() {
                    p.to_path_buf()
                } else {
                    cwd.join(p)
                }
            };
            if !named.is_dir() {
                return Err(hyalo_core::user_error_with(
                format!("target directory does not exist: {raw}"),
                Some(
                    "pass --dir with a path that exists, or omit it to clean the current directory"
                        .to_owned(),
                ),
                None,
            ));
            }
        }
        preflight_installation_manifest(root, true, true, None, CodexMode::None)?;
        for profile in crate::commands::profiles::PROFILES {
            preflight_installation_manifest(root, true, false, Some(profile), CodexMode::None)?;
        }
        codex::preflight_removal(root)?;
        codex::remove(root, &mut report)?;

        // Step 1: Remove .claude/skills/hyalo/SKILL.md and parent dir if empty.
        let skill_path = root
            .join(".claude")
            .join("skills")
            .join("hyalo")
            .join("SKILL.md");
        remove_artifact(
            root,
            &skill_path,
            ".claude/skills/hyalo/SKILL.md",
            &mut report,
        )?;
        let skill_dir = skill_path
            .parent()
            .context("skill path has no parent directory")?;
        remove_dir_if_empty(skill_dir, ".claude/skills/hyalo/", &mut report)?;

        // Step 2: Remove .claude/skills/hyalo-tidy/SKILL.md and parent dir if empty.
        jev_assets::remove(root, ".claude/skills/hyalo-tidy", &mut report)?;
        let tidy_skill_path = root
            .join(".claude")
            .join("skills")
            .join("hyalo-tidy")
            .join("SKILL.md");
        remove_artifact(
            root,
            &tidy_skill_path,
            ".claude/skills/hyalo-tidy/SKILL.md",
            &mut report,
        )?;
        let tidy_skill_dir = tidy_skill_path
            .parent()
            .context("tidy skill path has no parent directory")?;
        remove_dir_if_empty(tidy_skill_dir, ".claude/skills/hyalo-tidy/", &mut report)?;

        // Step 2b: Remove profile skills (e.g. `okf`) and their parent dirs if empty.
        for profile in crate::commands::profiles::PROFILES {
            for (skill_dir, _body) in profile.skills {
                let profile_skill_path = root
                    .join(".claude")
                    .join("skills")
                    .join(skill_dir)
                    .join("SKILL.md");
                let label = format!(".claude/skills/{skill_dir}/SKILL.md");
                remove_artifact(root, &profile_skill_path, &label, &mut report)?;
                if let Some(parent) = profile_skill_path.parent() {
                    remove_dir_if_empty(
                        parent,
                        &format!(".claude/skills/{skill_dir}/"),
                        &mut report,
                    )?;
                }
            }
        }

        // Step 3: Remove .claude/rules/knowledgebase.md and parent dir if empty.
        let rules_path = root.join(".claude").join("rules").join("knowledgebase.md");
        remove_artifact(
            root,
            &rules_path,
            ".claude/rules/knowledgebase.md",
            &mut report,
        )?;
        let rules_dir = rules_path
            .parent()
            .context("rules path has no parent directory")?;
        remove_dir_if_empty(rules_dir, ".claude/rules/", &mut report)?;

        // Step 4: Remove .claude/skills/ if empty.
        let all_skills_dir = root.join(".claude").join("skills");
        remove_dir_if_empty(&all_skills_dir, ".claude/skills/", &mut report)?;

        // Step 5: Strip the managed section from .claude/CLAUDE.md.
        let claude_md_path = root.join(".claude").join("CLAUDE.md");
        if let Some(claude_source) = capture_installation(root, &claude_md_path)? {
            let content = String::from_utf8(claude_source.bytes()?)
                .with_context(|| format!("failed to read {}", claude_md_path.display()))?;
            let (stripped, was_stripped) = strip_managed_section(&content);
            if was_stripped {
                if stripped.is_empty() {
                    remove_captured_installation_artifact(root, &claude_md_path, claude_source)?;
                    report.push_detail("removed", ".claude/CLAUDE.md", "empty after stripping");
                } else {
                    publish_captured_installation(
                        root,
                        &claude_md_path,
                        Some(claude_source),
                        stripped.as_bytes(),
                    )
                    .with_context(|| format!("failed to write {}", claude_md_path.display()))?;
                    report.push_detail("updated", ".claude/CLAUDE.md", "stripped managed section");
                }
            } else {
                report.push_detail("skipped", ".claude/CLAUDE.md", "no managed section");
            }
        } else {
            report.push_detail("skipped", ".claude/CLAUDE.md", "not found");
        }

        // Clean up .claude/ itself if now empty.
        let claude_dir = root.join(".claude");
        remove_dir_if_empty(&claude_dir, ".claude/", &mut report)?;

        pi_manifest::remove(root, &mut report)?;

        // Only empty directories are cleaned after ownership-aware removal.
        for relative in [
            ".pi/skills/hyalo",
            ".pi/skills/hyalo-tidy/references",
            ".pi/skills/hyalo-tidy/scripts",
            ".pi/skills/hyalo-tidy",
            ".pi/skills",
            ".pi/extensions",
            ".pi/lib",
        ] {
            remove_dir_if_empty(&root.join(relative), relative, &mut report)?;
        }

        // Remove .pi/ if empty.
        let pi_dir = root.join(".pi");
        remove_dir_if_empty(&pi_dir, ".pi/", &mut report)?;

        // Step 7: Remove .hyalo.toml — only when it is the file `init` wrote.
        // L-7 (DEC-390): a config that carries anything beyond `dir` (a schema,
        // views, lint rules, a profile) is the user's work, and deleting it
        // took all of that with it; one that does not parse is kept as well.
        // W14 (iter-327): so is a `dir`-only config a user added a comment or
        // reformatted — only the exact bytes `minimal_toml_dir` writes go.
        let toml_path = root.join(".hyalo.toml");
        // R7: any read failure other than "not there" (a stray non-UTF-8 byte,
        // a permission error) keeps the file: it cannot be shown to be ours.
        let keep_reason = match fs::read_to_string(&toml_path) {
            Ok(text) => (!written_by_init(&text)).then_some(
                "is not exactly what `init` wrote (settings beyond `dir`, or edited); delete it yourself if you want it gone",
            ),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(_) => Some(
                "could not be read as UTF-8 text; kept, delete it yourself if you want it gone",
            ),
        };
        if let Some(reason) = keep_reason {
            report.push_detail("skipped", ".hyalo.toml", reason);
        } else {
            remove_artifact(root, &toml_path, ".hyalo.toml", &mut report)?;
        }

        Ok(())
    })();
    match result {
        Ok(()) => Ok(report),
        Err(error) => {
            retain_observed_installation_error(&mut report, &error);
            Err(ReportError {
                report: Box::new(report),
                error,
            })
        }
    }
}

/// Remove `path` if it exists and record the outcome on `report`.
/// Returns `Ok(true)` if the file was actually removed.
fn remove_artifact(root: &Path, path: &Path, label: &str, report: &mut Report) -> Result<bool> {
    match fs::symlink_metadata(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            report.push_detail("skipped", label, "not found");
            Ok(false)
        }
        Err(e) => Err(e).with_context(|| format!("failed to inspect {}", path.display())),
        Ok(_) => {
            remove_installation_artifact(root, path)
                .with_context(|| format!("failed to remove {}", path.display()))?;
            report.push("removed", label);
            Ok(true)
        }
    }
}

fn remove_installation_artifact(root: &Path, path: &Path) -> Result<()> {
    let source = capture_installation(root, path)?
        .with_context(|| format!("installation artifact disappeared: {}", path.display()))?;
    remove_captured_installation_artifact(root, path, source)
}

pub(super) fn remove_captured_installation_artifact(
    _root: &Path,
    _path: &Path,
    source: hyalo_core::rooted::CapturedInput,
) -> Result<()> {
    use hyalo_core::rooted::{Durability, WriteSession};
    let mut session = WriteSession::new(Durability::PerFile);
    let effect = source.remove(&mut session)?;
    if let Some(error) = effect.finalization_error() {
        return Err(ObservedInstallationError {
            detail: format!("artifact removed but finalization failed: {error}"),
            effects: committed_installation_effects(&effect, Some(error)),
        }
        .into());
    }
    if let Err(error) = session.finish() {
        let error_text = error.to_string();
        return Err(ObservedInstallationError {
            detail: format!("artifact removed but finalization failed: {error}"),
            effects: committed_installation_effects(&effect, Some(&error_text)),
        }
        .into());
    }
    Ok(())
}

/// Remove `dir` if it exists and is empty. Records an action only if removed.
fn remove_dir_if_empty(dir: &Path, label: &str, report: &mut Report) -> Result<()> {
    if dir.is_dir() {
        let is_empty = fs::read_dir(dir)
            .with_context(|| format!("failed to read directory {}", dir.display()))?
            .next()
            .is_none();
        if is_empty {
            fs::remove_dir(dir)
                .with_context(|| format!("failed to remove directory {}", dir.display()))?;
            report.push("removed", label);
        }
    }
    Ok(())
}

/// Remove the first valid `<!-- hyalo:start -->`..`<!-- hyalo:end -->` pair
/// (inclusive) found at or after 0-based line `from_line`, if any.
///
/// The end marker is searched only strictly after the start marker (and
/// both only at or after `from_line`), so a stray `<!-- hyalo:end -->`
/// mention in prose can't be mistaken for a pair's closer. Returns `None`
/// when no valid pair exists in that range, leaving `content` conceptually
/// unchanged (callers that need the identical `String` back, not just "no
/// change happened", check `None` themselves — see `strip_managed_section`).
///
/// `from_line` lets a caller that just spliced in a fresh section skip past
/// it when collapsing any *further* stale pairs, without re-matching the
/// pair it just wrote (`upsert_managed_section`).
fn strip_one_managed_section_from(content: &str, from_line: usize) -> Option<String> {
    // `split_inclusive('\n')` keeps each line's original terminator attached
    // (a `\r\n` line's `\r` rides along with its `\n`), unlike `.lines()`
    // which discards terminators entirely. Rebuilding from `.lines()` output
    // always re-joined with a bare `\n`, silently rewriting a CRLF host file
    // to LF outside the managed region too — this preserves it byte for byte.
    let lines: Vec<&str> = content.split_inclusive('\n').collect();
    let start_idx = lines
        .iter()
        .enumerate()
        .skip(from_line)
        .find(|(_, l)| l.contains(SECTION_START))
        .map(|(i, _)| i)?;
    let end_idx = lines
        .iter()
        .enumerate()
        .skip(start_idx + 1)
        .find(|(_, l)| l.contains(SECTION_END))
        .map(|(i, _)| i)?;

    let mut result = String::new();
    for line in &lines[..start_idx] {
        result.push_str(line);
    }
    for line in &lines[end_idx + 1..] {
        result.push_str(line);
    }
    // Trim trailing blank lines that were separating the section, then
    // restore a single trailing terminator matching the file's own style.
    let trimmed = result.trim_end_matches(['\r', '\n']);
    Some(if trimmed.is_empty() {
        String::new()
    } else {
        format!("{trimmed}{}", dominant_line_ending(content))
    })
}

/// Detect whether `content` predominantly uses CRLF or LF line endings, so
/// text spliced into it can match the file's existing style instead of
/// introducing a mix of terminators.
///
/// Counts occurrences rather than inspecting just the first line ending, so
/// a single stray terminator early in an otherwise-consistent file doesn't
/// flip the verdict.
fn dominant_line_ending(content: &str) -> &'static str {
    let crlf = content.matches("\r\n").count();
    let lone_lf = content.matches('\n').count().saturating_sub(crlf);
    if crlf > lone_lf { "\r\n" } else { "\n" }
}

/// Rewrite `text`'s `\n` line endings to `ending`. `text` is always built in
/// memory with plain `\n`; when it's about to be spliced into CRLF content
/// this converts it first so the inserted block doesn't mix terminators with
/// its surroundings.
fn with_line_ending<'a>(text: &'a str, ending: &str) -> std::borrow::Cow<'a, str> {
    if ending == "\n" {
        std::borrow::Cow::Borrowed(text)
    } else {
        std::borrow::Cow::Owned(text.replace('\n', ending))
    }
}

/// Remove EVERY valid managed-section pair from `content`, not just the
/// first. Returns `(new_content, pairs_removed)`.
///
/// Finding 3 (review round on PR #254, following F3-2): a file that already
/// carries two complete pairs — the exact legacy-corruption state F3-2 was
/// about, where a pre-fix `init --claude` appended a duplicate section next
/// to a stray-marker-confused original — used to have `deinit` strip only
/// the *first* pair and report "stripped managed section" with exit 0,
/// silently leaving the second pair (and its content) behind. Looping here
/// makes that claim actually true: `deinit` (via [`strip_managed_section`])
/// now removes every pair before reporting success.
fn strip_all_managed_sections(content: &str) -> (String, usize) {
    let mut current = content.to_owned();
    let mut removed = 0usize;
    while let Some(next) = strip_one_managed_section_from(&current, 0) {
        current = next;
        removed += 1;
    }
    (current, removed)
}

/// Remove lines between `<!-- hyalo:start -->` and `<!-- hyalo:end -->`
/// (inclusive), for every pair present. Returns `(new_content, was_stripped)`
/// where `was_stripped` is `true` if at least one pair was removed.
fn strip_managed_section(content: &str) -> (String, bool) {
    let (stripped, removed) = strip_all_managed_sections(content);
    (stripped, removed > 0)
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Produce a minimal valid TOML string containing only `dir = "<value>"`.
///
/// Uses the `toml` crate to correctly escape the value (handles Unicode,
/// backslashes, double-quotes) rather than relying on Rust's `{:?}` debug
/// format which produces `\u{NNNN}` — invalid TOML escape sequences.
fn minimal_toml_dir(dir_value: &str) -> String {
    let table =
        toml::map::Map::from_iter([("dir".to_owned(), TomlValue::String(dir_value.to_owned()))]);
    toml::to_string(&table).unwrap_or_else(|_| {
        // Fallback: manual escaping of backslash and double-quote only.
        format!(
            "dir = \"{}\"\n",
            dir_value.replace('\\', "\\\\").replace('"', "\\\"")
        )
    })
}

/// Whether `text` is byte-for-byte the `dir`-only config `init` writes.
fn written_by_init(text: &str) -> bool {
    text.parse::<toml_edit::DocumentMut>()
        .ok()
        .and_then(|doc| doc.get("dir")?.as_str().map(minimal_toml_dir))
        .is_some_and(|written| written == text)
}

/// Recursively count `.md` files under `dir`.
///
/// Uses `DirEntry::file_type()` instead of `Path::is_dir()` to avoid following
/// symlinks, which could cause infinite loops on circular symlink structures.
fn count_md_files_recursive(dir: &Path) -> usize {
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };
    let mut count = 0;
    for entry in entries.flatten() {
        let is_real_dir = entry
            .file_type()
            .is_ok_and(|ft| ft.is_dir() && !ft.is_symlink());
        if is_real_dir {
            count += count_md_files_recursive(&entry.path());
        } else if entry
            .path()
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("md"))
        {
            count += 1;
        }
    }
    count
}

/// Returns `true` if the directory name is an exact candidate match or
/// contains a candidate substring (case-insensitive).
fn is_fuzzy_candidate(dir_name: &str) -> bool {
    let lower = dir_name.to_ascii_lowercase();
    CANDIDATE_DIRS.iter().any(|c| lower.contains(*c))
}

/// Scan CWD for the candidate or root dir that has the most `.md` files (recursive).
/// Falls back to `"."` if none found.
///
/// Exact candidate names (e.g. `docs`) are tried first. Then all non-hidden
/// subdirectories whose names *contain* a candidate substring (e.g.
/// `my-knowledgebase`) are also considered, so common naming variants are
/// auto-detected without an explicit `--dir` flag.
fn auto_detect_dir(cwd: &Path) -> String {
    let mut best_dir: Option<String> = None;
    let mut best_count = 0usize;

    // 1. Exact candidate matches.
    for candidate in CANDIDATE_DIRS {
        let candidate_path = cwd.join(candidate);
        if candidate_path.is_dir() {
            let count = count_md_files_recursive(&candidate_path);
            if count > best_count {
                best_count = count;
                best_dir = Some((*candidate).to_owned());
            }
        }
    }

    // 2. Fuzzy matches: non-hidden subdirectories whose names contain a
    //    candidate substring but are not themselves exact candidates.
    if let Ok(entries) = fs::read_dir(cwd) {
        for entry in entries.flatten() {
            let Ok(ft) = entry.file_type() else { continue };
            if !ft.is_dir() || ft.is_symlink() {
                continue;
            }
            let path = entry.path();
            let dir_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            // Skip hidden dirs and exact candidates (already handled above).
            if dir_name.starts_with('.') || CANDIDATE_DIRS.contains(&dir_name) {
                continue;
            }
            if is_fuzzy_candidate(dir_name) {
                let count = count_md_files_recursive(&path);
                if count > best_count {
                    best_count = count;
                    best_dir = Some(dir_name.to_owned());
                }
            }
        }
    }

    // 3. Also consider root "." — but only count .md files that are NOT inside
    //    a candidate directory, so we compare apples to apples.
    let root_count = count_md_root_only(cwd);
    if root_count > best_count {
        return ".".to_owned();
    }

    best_dir.unwrap_or_else(|| ".".to_owned())
}

/// Count `.md` files directly in `dir` and in non-candidate subdirectories (recursive).
///
/// Excludes:
/// - Exact candidate directories (e.g. `docs`, `wiki`) — counted separately.
/// - Fuzzy-matched directories (e.g. `my-knowledgebase`) — also counted separately.
/// - Hidden directories (names starting with `.`, e.g. `.git`, `.claude`).
///
/// This keeps root-level `.md` count independent so the comparison in
/// `auto_detect_dir` is apples-to-apples.
fn count_md_root_only(dir: &Path) -> usize {
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };
    let mut count = 0;
    for entry in entries.flatten() {
        let is_real_dir = entry
            .file_type()
            .is_ok_and(|ft| ft.is_dir() && !ft.is_symlink());
        if is_real_dir {
            let path = entry.path();
            let dir_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            // Skip hidden directories and any directory that auto_detect_dir
            // would consider as a candidate (exact or fuzzy).
            if !dir_name.starts_with('.') && !is_fuzzy_candidate(dir_name) {
                count += count_md_files_recursive(&path);
            }
        } else if entry
            .path()
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("md"))
        {
            count += 1;
        }
    }
    count
}

/// The sentinel string used in all templates to represent the docs directory.
/// Occurrences are replaced at install time with the user's actual vault directory.
const DIR_SENTINEL: &str = "hyalo-knowledgebase";

/// Replace all occurrences of `hyalo-knowledgebase` in `template` with `dir`.
///
/// Path separators in `dir` are normalised to `/` (Windows compatibility).
/// Double-quotes in `dir` are escaped so substituted values remain valid inside
/// YAML double-quoted scalars and shell strings.
fn parameterize_template(template: &str, dir: &str) -> String {
    let normalised = dir.replace('\\', "/");
    // Strip trailing slashes to avoid double-slash artifacts like `vault//**`
    // when the sentinel appears before `/` in templates.
    let trimmed = normalised.trim_end_matches('/');
    // Preserve "." for root-dir configs; an empty string would break paths.
    let clean = if trimmed.is_empty() { "." } else { trimmed };
    let escaped = clean.replace('"', "\\\"");
    template.replace(DIR_SENTINEL, &escaped)
}

/// Replace the `hyalo-knowledgebase/**` path glob in the rule template with
/// `{dir}/**` so the rule targets the actual vault directory.
///
/// Asserts that the sentinel glob is present so template drift is caught early.
fn parameterize_rule(template: &str, dir: &str) -> String {
    let sentinel_glob = format!("{DIR_SENTINEL}/**");
    // The sentinel must be present; its absence means the template was changed
    // without updating this function — a programming error.
    assert!(
        template.contains(&sentinel_glob),
        "rule template does not contain the expected sentinel {sentinel_glob:?}"
    );
    // parameterize_template replaces `hyalo-knowledgebase` with `dir`, leaving
    // the `/**` suffix intact — so the glob path is correctly rewritten.
    parameterize_template(template, dir)
}

/// Append `line` to `content`, separated by a blank line. Strips trailing newlines from
/// `content` first, then adds `\n\n` (blank-line separator) before `line` and a final `\n`.
fn append_line_to_file_content(content: &str, line: &str) -> String {
    let ending = dominant_line_ending(content);
    // Trim both `\r` and `\n`, not just `\n` — trimming `\n` alone on a CRLF
    // file leaves a stray trailing `\r` that then gets stranded mid-file.
    let mut result = content.trim_end_matches(['\r', '\n']).to_owned();
    result.push_str(ending);
    result.push_str(ending);
    result.push_str(&with_line_ending(line, ending));
    result.push_str(ending);
    result
}

/// Replace the hyalo managed section in `content`, or append it if absent.
///
/// Returns `(updated_content, action_description)` where `action_description` is a
/// short human-readable string describing what was done.
///
/// The replacement logic (in priority order):
/// 1. If both `<!-- hyalo:start -->` and `<!-- hyalo:end -->` markers are present,
///    replace everything between them (inclusive) with `section`.
/// 2. If only the start marker is present (no matching end marker), treat as absent.
/// 3. Otherwise, append `section` separated by a blank line.
fn upsert_managed_section(content: &str, section: &str) -> (String, &'static str) {
    // See `strip_one_managed_section_from`: `split_inclusive('\n')` keeps each
    // line's original terminator so lines outside the managed region are
    // reproduced byte for byte, even on a CRLF host file.
    let lines: Vec<&str> = content.split_inclusive('\n').collect();

    // Find the start marker, then search for the end marker only *after* it —
    // mirroring `strip_managed_section`'s anchoring. Searching for the end
    // marker globally (the previous behavior) let a stray `<!-- hyalo:end -->`
    // mentioned in prose *before* the real managed section win the match: the
    // `s < e` guard below would then fail even though a valid pair exists
    // further down, and the function would append a duplicate section instead
    // of replacing the real one (F3-2, deep-analysis-3-2026-08-23.md).
    let start_idx = lines.iter().position(|l| l.contains(SECTION_START));
    let end_idx = start_idx.and_then(|s| {
        lines
            .iter()
            .skip(s + 1)
            .position(|l| l.contains(SECTION_END))
            .map(|rel| s + 1 + rel)
    });

    if let (Some(s), Some(e)) = (start_idx, end_idx) {
        // Both markers present in correct order — replace from start to end (inclusive).
        let line_ending = dominant_line_ending(content);
        let mut result = String::new();
        for line in &lines[..s] {
            result.push_str(line);
        }
        // `section` is always built in memory with plain `\n`; convert it to
        // the host file's terminator before splicing so the managed region
        // doesn't mix line-ending styles with the rest of the file.
        result.push_str(&with_line_ending(section, line_ending));
        result.push_str(line_ending);
        for line in &lines[e + 1..] {
            result.push_str(line);
        }

        // Collapse any FURTHER complete pairs into nothing, so a file that
        // already carried two+ pairs (the exact legacy-corruption state
        // F3-2 itself could produce pre-fix) converges to exactly one
        // up-to-date section instead of leaving stale ones behind (Finding
        // 3, review round on PR #254). The search starts right after the
        // fresh section we just spliced in — `section`'s own line count —
        // so it can never mistake the pair we just wrote for a stale one;
        // everything before that boundary is untouched by the removal, so
        // the boundary stays valid across repeated calls as the tail
        // shrinks.
        let search_from = s + section.lines().count();
        while let Some(next) = strip_one_managed_section_from(&result, search_from) {
            result = next;
        }

        return (result, "replaced managed section");
    }

    // Only start marker without end: treat as absent (fall through).
    // No markers found — append.
    let appended = append_line_to_file_content(content, section);
    (appended, "appended managed section")
}

/// Whether `path` already holds exactly `bytes`, so a re-run reports
/// `unchanged` instead of claiming an update (iter-320). A read error counts as
/// "not the same": the write that follows reports the real failure.
fn already_installed(path: &Path, bytes: &[u8]) -> bool {
    std::fs::read(path).is_ok_and(|on_disk| on_disk == bytes)
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn append_adds_blank_line_separator() {
        let content = "# Existing\n\nSome content.\n";
        let result = append_line_to_file_content(content, "New hint");
        assert_eq!(result, "# Existing\n\nSome content.\n\nNew hint\n");
    }

    #[test]
    fn append_handles_trailing_newlines() {
        let content = "# Existing\n\n";
        let result = append_line_to_file_content(content, "New hint");
        assert_eq!(result, "# Existing\n\nNew hint\n");
    }

    #[test]
    fn append_handles_empty_content() {
        // Empty content: trim_end_matches('\n') leaves "", then we add \n + \n + hint + \n
        let result = append_line_to_file_content("", "New hint");
        assert_eq!(result, "\n\nNew hint\n");
    }

    #[test]
    fn count_md_files_recursive_counts_nested() {
        let tmp = tempfile::TempDir::new().unwrap();
        assert_eq!(count_md_files_recursive(tmp.path()), 0);

        fs::write(tmp.path().join("top.md"), "# Top").unwrap();
        let sub = tmp.path().join("sub");
        fs::create_dir_all(&sub).unwrap();
        fs::write(sub.join("nested.md"), "# Nested").unwrap();
        fs::write(sub.join("not.txt"), "text").unwrap();

        assert_eq!(count_md_files_recursive(tmp.path()), 2);
    }

    #[test]
    fn auto_detect_dir_falls_back_to_dot() {
        let tmp = tempfile::TempDir::new().unwrap();
        let result = auto_detect_dir(tmp.path());
        assert_eq!(result, ".");
    }

    #[test]
    fn auto_detect_dir_picks_most_md_files() {
        let tmp = tempfile::TempDir::new().unwrap();

        // docs: 1 md file
        fs::create_dir_all(tmp.path().join("docs")).unwrap();
        fs::write(tmp.path().join("docs").join("a.md"), "# A").unwrap();

        // knowledgebase: 3 md files (2 nested)
        fs::create_dir_all(tmp.path().join("knowledgebase").join("sub")).unwrap();
        fs::write(tmp.path().join("knowledgebase").join("b.md"), "# B").unwrap();
        fs::write(
            tmp.path().join("knowledgebase").join("sub").join("c.md"),
            "# C",
        )
        .unwrap();
        fs::write(
            tmp.path().join("knowledgebase").join("sub").join("d.md"),
            "# D",
        )
        .unwrap();

        let result = auto_detect_dir(tmp.path());
        assert_eq!(result, "knowledgebase");
    }

    #[test]
    fn auto_detect_dir_finds_docs() {
        let tmp = tempfile::TempDir::new().unwrap();
        fs::create_dir_all(tmp.path().join("docs")).unwrap();
        fs::write(tmp.path().join("docs").join("note.md"), "# Hello").unwrap();
        let result = auto_detect_dir(tmp.path());
        assert_eq!(result, "docs");
    }

    #[test]
    fn auto_detect_dir_skips_empty_candidate() {
        let tmp = tempfile::TempDir::new().unwrap();
        // docs exists but is empty — should fall through to knowledgebase
        fs::create_dir_all(tmp.path().join("docs")).unwrap();
        fs::create_dir_all(tmp.path().join("knowledgebase")).unwrap();
        fs::write(tmp.path().join("knowledgebase").join("note.md"), "# Hello").unwrap();
        let result = auto_detect_dir(tmp.path());
        assert_eq!(result, "knowledgebase");
    }

    #[test]
    fn auto_detect_dir_falls_back_to_dot_when_root_has_most() {
        let tmp = tempfile::TempDir::new().unwrap();
        // docs: 1 md file
        fs::create_dir_all(tmp.path().join("docs")).unwrap();
        fs::write(tmp.path().join("docs").join("a.md"), "# A").unwrap();
        // root (excluding candidate dirs): 2 md files → root wins
        fs::write(tmp.path().join("x.md"), "# X").unwrap();
        fs::write(tmp.path().join("y.md"), "# Y").unwrap();
        let result = auto_detect_dir(tmp.path());
        assert_eq!(result, ".");
    }

    #[test]
    fn auto_detect_dir_fuzzy_matches_containing_candidate_substring() {
        let tmp = tempfile::TempDir::new().unwrap();
        // "my-knowledgebase" contains "knowledgebase" → should be auto-detected
        fs::create_dir_all(tmp.path().join("my-knowledgebase")).unwrap();
        fs::write(tmp.path().join("my-knowledgebase").join("a.md"), "# A").unwrap();
        let result = auto_detect_dir(tmp.path());
        assert_eq!(result, "my-knowledgebase");
    }

    #[test]
    fn auto_detect_dir_fuzzy_matches_project_wiki() {
        let tmp = tempfile::TempDir::new().unwrap();
        fs::create_dir_all(tmp.path().join("project-wiki")).unwrap();
        fs::write(
            tmp.path().join("project-wiki").join("readme.md"),
            "# Readme",
        )
        .unwrap();
        let result = auto_detect_dir(tmp.path());
        assert_eq!(result, "project-wiki");
    }

    #[test]
    fn auto_detect_dir_fuzzy_does_not_double_count_in_root() {
        let tmp = tempfile::TempDir::new().unwrap();
        // "my-knowledgebase" contains "knowledgebase" — 2 md files
        fs::create_dir_all(tmp.path().join("my-knowledgebase")).unwrap();
        fs::write(tmp.path().join("my-knowledgebase").join("a.md"), "# A").unwrap();
        fs::write(tmp.path().join("my-knowledgebase").join("b.md"), "# B").unwrap();
        // root-level md files (should NOT include the fuzzy dir's files)
        fs::write(tmp.path().join("readme.md"), "# Root").unwrap();
        let result = auto_detect_dir(tmp.path());
        // fuzzy dir has 2, root-only has 1 → fuzzy dir wins
        assert_eq!(result, "my-knowledgebase");
    }

    #[test]
    fn auto_detect_dir_exact_candidate_beats_fuzzy_with_fewer_files() {
        let tmp = tempfile::TempDir::new().unwrap();
        // exact "docs" with 2 md files
        fs::create_dir_all(tmp.path().join("docs")).unwrap();
        fs::write(tmp.path().join("docs").join("a.md"), "# A").unwrap();
        fs::write(tmp.path().join("docs").join("b.md"), "# B").unwrap();
        // fuzzy "my-docs" with 1 md file
        fs::create_dir_all(tmp.path().join("my-docs")).unwrap();
        fs::write(tmp.path().join("my-docs").join("c.md"), "# C").unwrap();
        let result = auto_detect_dir(tmp.path());
        assert_eq!(result, "docs");
    }

    #[test]
    fn parameterize_template_replaces_sentinel() {
        let template = "Use hyalo-knowledgebase for all docs in hyalo-knowledgebase/\n";
        let result = parameterize_template(template, "my-docs");
        assert_eq!(result, "Use my-docs for all docs in my-docs/\n");
        assert!(!result.contains("hyalo-knowledgebase"));
    }

    #[test]
    fn parameterize_template_normalises_windows_backslashes() {
        let template = "git log -- \"hyalo-knowledgebase/\"\n";
        let result = parameterize_template(template, "my\\notes");
        assert!(result.contains("my/notes"));
        assert!(!result.contains('\\'));
    }

    #[test]
    fn parameterize_template_escapes_double_quotes() {
        let template = "path: hyalo-knowledgebase\n";
        let result = parameterize_template(template, "my\"notes");
        assert!(result.contains("my\\\"notes"));
    }

    #[test]
    fn parameterize_template_strips_trailing_slash() {
        let template = "git log -- \"hyalo-knowledgebase/\" | head\n";
        let result = parameterize_template(template, "vault/");
        // Should produce "vault/" not "vault//"
        assert!(result.contains("\"vault/\""));
        assert!(!result.contains("//"));
    }

    #[test]
    fn parameterize_template_trailing_slash_only_becomes_dot() {
        let template = "hyalo-knowledgebase/**";
        let result = parameterize_template(template, "/");
        // "/" trimmed to "" → falls back to "."
        assert_eq!(result, "./**");
    }

    #[test]
    fn parameterize_rule_replaces_path() {
        let template = "---\npaths:\n  - \"hyalo-knowledgebase/**\"\n---\nContent here.\n";
        let result = parameterize_rule(template, "docs");
        assert!(result.contains("\"docs/**\""));
        assert!(!result.contains("hyalo-knowledgebase"));
    }

    #[test]
    fn parameterize_rule_with_dot_dir() {
        let template = "---\npaths:\n  - \"hyalo-knowledgebase/**\"\n---\n";
        let result = parameterize_rule(template, ".");
        assert!(result.contains("\"./**\""));
    }

    #[test]
    fn parameterize_rule_normalises_windows_backslashes() {
        let template = "---\npaths:\n  - \"hyalo-knowledgebase/**\"\n---\n";
        let result = parameterize_rule(template, "my\\notes");
        // Backslashes must become forward slashes.
        assert!(result.contains("my/notes/**"));
        assert!(!result.contains('\\'));
    }

    #[test]
    fn parameterize_rule_escapes_double_quotes_in_dir() {
        let template = "---\npaths:\n  - \"hyalo-knowledgebase/**\"\n---\n";
        // A dir name containing a double-quote (unusual but must not corrupt YAML).
        let result = parameterize_rule(template, "my\"notes");
        assert!(result.contains("my\\\"notes/**"));
    }

    #[test]
    fn count_md_root_only_skips_hidden_dirs() {
        let tmp = tempfile::TempDir::new().unwrap();

        // .claude/ with md files — should be skipped
        let claude_dir = tmp.path().join(".claude");
        fs::create_dir_all(&claude_dir).unwrap();
        fs::write(claude_dir.join("CLAUDE.md"), "# Hidden").unwrap();
        fs::write(claude_dir.join("SKILL.md"), "# Skill").unwrap();

        // Visible non-candidate dir with md files — should be counted
        let other_dir = tmp.path().join("other");
        fs::create_dir_all(&other_dir).unwrap();
        fs::write(other_dir.join("note.md"), "# Note").unwrap();

        // Root-level md file — should be counted
        fs::write(tmp.path().join("readme.md"), "# Root").unwrap();

        let count = count_md_root_only(tmp.path());
        // readme.md (1) + other/note.md (1) = 2; .claude/*.md are excluded
        assert_eq!(count, 2);
    }

    // ---------------------------------------------------------------------------
    // upsert_managed_section tests
    // ---------------------------------------------------------------------------

    fn make_section() -> String {
        format!("{SECTION_START}\n{CLAUDE_MD_HINT}\n{SECTION_END}")
    }

    #[test]
    fn upsert_managed_section_appends_when_absent() {
        let content = "# Existing\n\nSome content.\n";
        let section = make_section();
        let (result, action) = upsert_managed_section(content, &section);
        assert_eq!(action, "appended managed section");
        assert!(
            result.contains("Some content."),
            "original content preserved"
        );
        assert!(result.contains(SECTION_START), "start marker present");
        assert!(result.contains(SECTION_END), "end marker present");
        assert!(result.contains(CLAUDE_MD_HINT), "hint content present");
        // Verify the section appears after the original content.
        let orig_pos = result.find("Some content.").unwrap();
        let section_pos = result.find(SECTION_START).unwrap();
        assert!(
            section_pos > orig_pos,
            "section appended after original content"
        );
    }

    #[test]
    fn upsert_managed_section_replaces_existing_markers() {
        let section = make_section();
        let old_content =
            format!("# Before\n\n{SECTION_START}\nold hint text\n{SECTION_END}\n\n# After\n");
        let (result, action) = upsert_managed_section(&old_content, &section);
        assert_eq!(action, "replaced managed section");
        assert!(
            result.contains("# Before"),
            "content before markers preserved"
        );
        assert!(
            result.contains("# After"),
            "content after markers preserved"
        );
        assert!(result.contains(CLAUDE_MD_HINT), "new hint content present");
        assert!(!result.contains("old hint text"), "old hint text replaced");
        // Verify only one copy of start/end markers.
        assert_eq!(result.matches(SECTION_START).count(), 1);
        assert_eq!(result.matches(SECTION_END).count(), 1);
    }

    #[test]
    fn upsert_managed_section_preserves_surrounding_content() {
        let section = make_section();
        let before = "# Top\n\nFirst paragraph.\n\n";
        let after = "\n\n# Bottom\n\nLast paragraph.\n";
        let old_content = format!("{before}{SECTION_START}\nstale\n{SECTION_END}{after}");
        let (result, _action) = upsert_managed_section(&old_content, &section);
        assert!(
            result.starts_with("# Top\n"),
            "leading content preserved exactly"
        );
        assert!(
            result.contains("First paragraph."),
            "first paragraph preserved"
        );
        assert!(
            result.contains("Last paragraph."),
            "last paragraph preserved"
        );
        assert!(!result.contains("stale"), "stale content replaced");
    }

    #[test]
    fn upsert_managed_section_replace_preserves_crlf_outside_region() {
        // A host CLAUDE.md checked out or hand-edited with CRLF line endings
        // must keep every byte outside the managed region exactly as is —
        // the old `.lines()` + `\n` rebuild silently rewrote the whole file
        // to LF, not just the spliced-in section.
        let section = make_section();
        let old_content = format!(
            "# Before\r\n\r\n{SECTION_START}\r\nold hint text\r\n{SECTION_END}\r\n\r\n# After\r\n"
        );
        let (result, action) = upsert_managed_section(&old_content, &section);
        assert_eq!(action, "replaced managed section");
        assert!(
            result.starts_with("# Before\r\n\r\n"),
            "leading CRLF content preserved byte for byte: {result:?}"
        );
        assert!(
            result.ends_with("\r\n\r\n# After\r\n"),
            "trailing CRLF content preserved byte for byte: {result:?}"
        );
        // The inserted section is itself converted to the host's CRLF style,
        // so look for the CRLF form of the hint, not the in-memory LF one.
        assert!(
            result.contains(&CLAUDE_MD_HINT.replace('\n', "\r\n")),
            "new hint content present, converted to CRLF: {result:?}"
        );
        assert!(!result.contains("old hint text"), "old hint text replaced");
        assert!(
            !has_lone_lf(&result),
            "must not introduce a bare LF into a CRLF file: {result:?}"
        );
    }

    #[test]
    fn upsert_managed_section_append_uses_crlf_when_host_is_crlf() {
        // No markers yet: the appended section (and its separating blank
        // lines) must match the host file's own CRLF style rather than
        // introducing bare `\n`.
        let content = "# Existing\r\n\r\nSome content.\r\n";
        let section = make_section();
        let (result, action) = upsert_managed_section(content, &section);
        assert_eq!(action, "appended managed section");
        assert!(
            result.starts_with("# Existing\r\n\r\nSome content.\r\n"),
            "original CRLF content preserved byte for byte: {result:?}"
        );
        assert!(result.contains(SECTION_START) && result.contains(SECTION_END));
        // No lone `\n` (a `\n` not immediately preceded by `\r`) anywhere in
        // the result.
        assert!(
            !has_lone_lf(&result),
            "must not introduce a bare LF into a CRLF file: {result:?}"
        );
    }

    #[test]
    fn strip_one_managed_section_from_preserves_crlf_outside_region() {
        let content = format!(
            "# Before\r\n\r\n{SECTION_START}\r\nstale hint\r\n{SECTION_END}\r\n\r\n# After\r\n"
        );
        let result = strip_one_managed_section_from(&content, 0).expect("pair found");
        assert!(
            result.starts_with("# Before\r\n\r\n"),
            "leading CRLF content preserved: {result:?}"
        );
        assert!(
            result.ends_with("# After\r\n"),
            "trailing CRLF content preserved: {result:?}"
        );
        assert!(!result.contains("stale hint"));
        assert!(
            !has_lone_lf(&result),
            "must not introduce a bare LF into a CRLF file: {result:?}"
        );
    }

    #[test]
    fn append_line_to_file_content_uses_crlf_when_host_is_crlf() {
        let content = "# Existing\r\n\r\nSome content.\r\n";
        let result = append_line_to_file_content(content, "New hint");
        assert_eq!(
            result, "# Existing\r\n\r\nSome content.\r\n\r\nNew hint\r\n",
            "{result:?}"
        );
    }

    /// `true` if `s` contains a `\n` not immediately preceded by `\r`.
    fn has_lone_lf(s: &str) -> bool {
        let bytes = s.as_bytes();
        bytes
            .iter()
            .enumerate()
            .any(|(i, &b)| b == b'\n' && (i == 0 || bytes[i - 1] != b'\r'))
    }

    #[test]
    fn upsert_managed_section_ignores_stray_end_marker_before_real_section() {
        // A stray mention of the end marker in prose *before* the real
        // managed section (F3-2 repro) must not be mistaken for the closer
        // of a phantom pair — the real START..END pair further down must
        // still be found and replaced in place, not appended as a duplicate.
        let section = make_section();
        let content =
            format!("# T\nstray {SECTION_END} here\n\n{SECTION_START}\nOLD\n{SECTION_END}\ntail\n");
        let (result, action) = upsert_managed_section(&content, &section);
        assert_eq!(action, "replaced managed section");
        assert!(result.contains("stray"), "prose before start preserved");
        assert!(result.contains("tail"), "prose after end preserved");
        assert!(!result.contains("OLD"), "old managed content replaced");
        assert!(result.contains(CLAUDE_MD_HINT), "new hint content present");
        // Exactly one managed section — the stray mention plus the real
        // pair must not produce two.
        assert_eq!(result.matches(SECTION_START).count(), 1);
        // SECTION_END appears once as the real closer of the new section;
        // the stray "stray <!-- hyalo:end --> here" line before it is
        // preserved verbatim (it's just prose the user wrote) so this
        // matches twice total — once as the stray mention, once as the
        // real closer.
        assert_eq!(result.matches(SECTION_END).count(), 2);

        // Round-trip through strip (what `deinit` calls) must remove
        // exactly the real managed section and leave the stray mention and
        // surrounding prose intact — no orphaned duplicate.
        let (stripped, was_stripped) = strip_managed_section(&result);
        assert!(was_stripped, "deinit finds and strips the managed section");
        assert!(stripped.contains("stray"), "stray prose still present");
        assert!(stripped.contains("tail"), "trailing prose still present");
        assert!(
            !stripped.contains(CLAUDE_MD_HINT),
            "managed hint content fully removed, no orphan"
        );
    }

    #[test]
    fn strip_managed_section_removes_both_pairs_of_a_two_pair_file() {
        // Finding 3 (review round on PR #254): a file that already carries
        // TWO complete pairs (the exact legacy-corruption state F3-2 fixed
        // upsert's production of) must have `deinit` remove BOTH, not just
        // the first — and only then may it claim success.
        let content = format!(
            "# Before\n\n{SECTION_START}\nfirst\n{SECTION_END}\n\nbetween\n\n{SECTION_START}\nsecond\n{SECTION_END}\n\n# After\n"
        );
        let (stripped, was_stripped) = strip_managed_section(&content);
        assert!(was_stripped, "at least one pair was removed");
        assert!(
            !stripped.contains(SECTION_START) && !stripped.contains(SECTION_END),
            "no marker of either pair may remain: {stripped:?}"
        );
        assert!(!stripped.contains("first"), "first pair's content removed");
        assert!(
            !stripped.contains("second"),
            "second pair's content removed"
        );
        assert!(stripped.contains("# Before"), "leading prose preserved");
        assert!(
            stripped.contains("between"),
            "prose between pairs preserved"
        );
        assert!(stripped.contains("# After"), "trailing prose preserved");
    }

    #[test]
    fn upsert_managed_section_converges_two_pair_file_to_exactly_one() {
        // Finding 3 (review round on PR #254): `init --claude` on a file
        // that already carries two complete pairs must collapse them to
        // exactly one up-to-date section, not touch only the first and
        // leave the second stale forever.
        let section = make_section();
        let content = format!(
            "# Before\n\n{SECTION_START}\nfirst (stale)\n{SECTION_END}\n\nbetween\n\n{SECTION_START}\nsecond (also stale)\n{SECTION_END}\n\n# After\n"
        );
        let (result, action) = upsert_managed_section(&content, &section);
        assert_eq!(action, "replaced managed section");
        assert_eq!(
            result.matches(SECTION_START).count(),
            1,
            "exactly one start marker survives: {result:?}"
        );
        assert_eq!(
            result.matches(SECTION_END).count(),
            1,
            "exactly one end marker survives: {result:?}"
        );
        assert!(!result.contains("first (stale)"), "first stale pair gone");
        assert!(
            !result.contains("second (also stale)"),
            "second stale pair gone"
        );
        assert!(result.contains(CLAUDE_MD_HINT), "fresh content present");
        assert!(result.contains("# Before"), "leading prose preserved");
        assert!(result.contains("between"), "prose between pairs preserved");
        assert!(result.contains("# After"), "trailing prose preserved");

        // And a subsequent `deinit` must remove the converged section
        // cleanly, with no orphan left over.
        let (stripped, was_stripped) = strip_managed_section(&result);
        assert!(was_stripped);
        assert!(!stripped.contains(CLAUDE_MD_HINT));
        assert!(!stripped.contains(SECTION_START));
        assert!(!stripped.contains(SECTION_END));
    }

    #[test]
    fn upsert_managed_section_handles_missing_end_marker() {
        // Only the start marker, no end — treat as absent and append.
        let section = make_section();
        let content = format!("# Existing\n\n{SECTION_START}\norphaned start\n");
        let (result, action) = upsert_managed_section(&content, &section);
        assert_eq!(action, "appended managed section");
        // The fresh section is appended at the end.
        assert!(result.contains(SECTION_END), "end marker now present");
        assert!(result.contains(CLAUDE_MD_HINT), "hint content present");
    }

    #[test]
    fn auto_detect_dir_ignores_hidden_dirs_in_root_count() {
        let tmp = tempfile::TempDir::new().unwrap();

        // docs: 1 md file
        fs::create_dir_all(tmp.path().join("docs")).unwrap();
        fs::write(tmp.path().join("docs").join("a.md"), "# A").unwrap();

        // .claude: 3 md files — must NOT make root win
        let claude_dir = tmp.path().join(".claude");
        fs::create_dir_all(&claude_dir).unwrap();
        fs::write(claude_dir.join("CLAUDE.md"), "#").unwrap();
        fs::write(claude_dir.join("SKILL.md"), "#").unwrap();
        fs::write(claude_dir.join("RULE.md"), "#").unwrap();

        // Without the fix, root count would be 3 (from .claude) > 1 (docs) → "."
        // With the fix, root count is 0 → docs wins.
        let result = auto_detect_dir(tmp.path());
        assert_eq!(result, "docs");
    }

    #[test]
    fn run_init_okf_profile_merges_config() {
        let tmp = tempfile::TempDir::new().unwrap();
        let out = run_init_in(Some("."), false, false, Some("okf"), tmp.path())
            .unwrap()
            .to_text();
        assert!(out.contains("merged 'okf' profile"), "summary: {out}");

        let content = fs::read_to_string(tmp.path().join(".hyalo.toml")).unwrap();
        let parsed: toml::Table = toml::from_str(&content).unwrap();
        assert_eq!(parsed.get("site_prefix").and_then(|v| v.as_str()), Some(""));
        assert_eq!(
            parsed
                .get("validate_on_write")
                .and_then(toml::Value::as_bool),
            Some(true)
        );
        // dir key from the standard init flow is preserved alongside the merge.
        assert_eq!(parsed.get("dir").and_then(|v| v.as_str()), Some("."));
    }

    #[test]
    fn run_init_okf_profile_claude_installs_skill() {
        let tmp = tempfile::TempDir::new().unwrap();
        let out = run_init_in(Some("."), true, false, Some("okf"), tmp.path())
            .unwrap()
            .to_text();
        assert!(
            out.contains("created  .claude/skills/okf/SKILL.md"),
            "{out}"
        );
        let skill_path = tmp
            .path()
            .join(".claude")
            .join("skills")
            .join("okf")
            .join("SKILL.md");
        assert!(skill_path.exists(), "okf skill installed");
        let body = fs::read_to_string(&skill_path).unwrap();
        assert!(body.contains("Open Knowledge Format"));
    }

    #[test]
    fn run_init_unknown_profile_errors_before_writing() {
        let tmp = tempfile::TempDir::new().unwrap();
        let err = run_init_in(Some("."), false, false, Some("bogus"), tmp.path()).unwrap_err();
        assert!(err.to_string().contains("unknown profile 'bogus'"));
        // No .hyalo.toml written — the profile is validated up front.
        assert!(!tmp.path().join(".hyalo.toml").exists());
    }

    #[test]
    fn run_init_okf_profile_idempotent_on_rerun() {
        let tmp = tempfile::TempDir::new().unwrap();
        run_init_in(Some("."), false, false, Some("okf"), tmp.path()).unwrap();
        let first = fs::read_to_string(tmp.path().join(".hyalo.toml")).unwrap();
        run_init_in(Some("."), false, false, Some("okf"), tmp.path()).unwrap();
        let second = fs::read_to_string(tmp.path().join(".hyalo.toml")).unwrap();
        assert_eq!(first, second, "re-running the profile must be idempotent");
    }

    #[test]
    fn run_init_okf_profile_rerun_reports_unchanged() {
        let tmp = tempfile::TempDir::new().unwrap();
        run_init_in(Some("."), false, false, Some("okf"), tmp.path()).unwrap();
        // A second run makes no change → the summary should say "unchanged",
        // not "updated".
        let out = run_init_in(Some("."), false, false, Some("okf"), tmp.path())
            .unwrap()
            .to_text();
        assert!(
            out.contains("unchanged  .hyalo.toml  ('okf' profile already applied)"),
            "re-run summary should report unchanged: {out}"
        );
        assert!(
            !out.contains("merged 'okf' profile"),
            "must not claim a merge write happened: {out}"
        );
    }

    #[test]
    fn run_deinit_removes_okf_skill() {
        let tmp = tempfile::TempDir::new().unwrap();
        run_init_in(Some("."), true, false, Some("okf"), tmp.path()).unwrap();
        let out = run_deinit_in(None, tmp.path()).unwrap().to_text();
        assert!(
            out.contains("removed  .claude/skills/okf/SKILL.md"),
            "{out}"
        );
        assert!(
            !tmp.path()
                .join(".claude")
                .join("skills")
                .join("okf")
                .join("SKILL.md")
                .exists()
        );
    }

    #[test]
    fn run_init_overwrites_skills_on_rerun() {
        let tmp = tempfile::TempDir::new().unwrap();

        // First run
        let out1 = run_init_in(Some("docs"), true, false, None, tmp.path())
            .unwrap()
            .to_text();
        assert!(out1.contains("created  .claude/skills/hyalo/SKILL.md"));
        assert!(out1.contains("created  .claude/skills/hyalo-tidy/SKILL.md"));
        assert!(out1.contains("created  .claude/rules/knowledgebase.md"));

        // Second run with nothing changed — "unchanged", never "created" or
        // a claimed update (iter-320).
        let out2 = run_init_in(Some("docs"), true, false, None, tmp.path())
            .unwrap()
            .to_text();
        assert!(out2.contains("unchanged  .claude/skills/hyalo/SKILL.md"));
        assert!(out2.contains("unchanged  .claude/skills/hyalo-tidy/SKILL.md"));
        assert!(out2.contains("unchanged  .claude/rules/knowledgebase.md"));

        // A stale copy is overwritten and reported as updated.
        let skill = tmp.path().join(".claude/skills/hyalo/SKILL.md");
        fs::write(&skill, "stale\n").unwrap();
        let out3 = run_init_in(Some("docs"), true, false, None, tmp.path())
            .unwrap()
            .to_text();
        assert!(out3.contains("updated  .claude/skills/hyalo/SKILL.md"));
        assert!(out3.contains("unchanged  .claude/skills/hyalo-tidy/SKILL.md"));
    }

    #[test]
    fn written_by_init_is_exactly_the_dir_only_config() {
        assert!(written_by_init(&minimal_toml_dir(".")));
        assert!(written_by_init(&minimal_toml_dir("kb \\ \"x\"")));
        for edited in [
            "# note\ndir = \".\"\n",
            "dir = \".\" # note\n",
            "dir  = \".\"\n",
            "dir = \".\"\n\n",
            "dir = \".\"\nformat = \"text\"\n",
            "dir = 3\n",
            "dir = \".\"\n[broken",
        ] {
            assert!(!written_by_init(edited), "{edited:?}");
        }
    }

    #[test]
    fn run_init_updates_toml_when_dir_explicit() {
        let tmp = tempfile::TempDir::new().unwrap();

        // Create initial .hyalo.toml
        fs::write(tmp.path().join(".hyalo.toml"), "dir = \"old\"\n").unwrap();

        let out = run_init_in(Some("newdir"), false, false, None, tmp.path())
            .unwrap()
            .to_text();
        assert!(out.contains(".hyalo.toml"));

        let content = fs::read_to_string(tmp.path().join(".hyalo.toml")).unwrap();
        // toml::to_string serialises the value; just verify the key is updated.
        assert!(content.contains("dir = \"newdir\""));
    }

    #[test]
    fn run_init_preserves_other_toml_keys_when_updating_dir() {
        let tmp = tempfile::TempDir::new().unwrap();

        // Existing config with extra keys beyond `dir`.
        fs::write(
            tmp.path().join(".hyalo.toml"),
            "dir = \"old\"\nformat = \"text\"\nhints = true\n",
        )
        .unwrap();

        run_init_in(Some("newdir"), false, false, None, tmp.path()).unwrap();

        let content = fs::read_to_string(tmp.path().join(".hyalo.toml")).unwrap();
        // dir updated, other keys preserved.
        assert!(content.contains("dir = \"newdir\""));
        assert!(content.contains("format = \"text\""));
        assert!(content.contains("hints = true"));
    }

    #[test]
    fn run_init_skips_toml_when_exists_and_no_explicit_dir() {
        let tmp = tempfile::TempDir::new().unwrap();

        fs::write(tmp.path().join(".hyalo.toml"), "dir = \"old\"\n").unwrap();

        let out = run_init_in(None, false, false, None, tmp.path())
            .unwrap()
            .to_text();
        assert!(out.contains("skipped  .hyalo.toml"));

        // Content unchanged
        let content = fs::read_to_string(tmp.path().join(".hyalo.toml")).unwrap();
        assert_eq!(content, "dir = \"old\"\n");
    }

    #[test]
    fn run_init_rule_uses_detected_dir() {
        let tmp = tempfile::TempDir::new().unwrap();

        run_init_in(Some("my-notes"), true, false, None, tmp.path()).unwrap();

        let rule_content = fs::read_to_string(
            tmp.path()
                .join(".claude")
                .join("rules")
                .join("knowledgebase.md"),
        )
        .unwrap();
        assert!(rule_content.contains("my-notes/**"));
        assert!(!rule_content.contains("hyalo-knowledgebase/**"));
    }

    #[test]
    fn run_init_rule_names_the_vault_dir_in_its_prose() {
        // The rule file lives in `.claude/rules/`, so "this directory" names
        // nothing: the sentence that scopes the rule has to carry the vault dir.
        let tmp = tempfile::TempDir::new().unwrap();

        run_init_in(Some("my-notes"), true, false, None, tmp.path()).unwrap();

        let rule_content = fs::read_to_string(
            tmp.path()
                .join(".claude")
                .join("rules")
                .join("knowledgebase.md"),
        )
        .unwrap();
        assert!(rule_content.contains("the markdown files under `my-notes/`"));
        assert!(!rule_content.contains("in this directory"));
        assert!(!rule_content.contains("hyalo-knowledgebase"));
    }

    #[test]
    fn upsert_managed_section_inverted_markers_treated_as_absent() {
        // End marker appears before start marker (malformed file) — must not
        // produce garbled output; instead treat as absent and append.
        let section = make_section();
        let content = format!("# File\n\n{SECTION_END}\nsome text\n{SECTION_START}\n# After\n");
        let (result, action) = upsert_managed_section(&content, &section);
        assert_eq!(
            action, "appended managed section",
            "inverted markers fall through to append"
        );
        // Original content preserved and new section appended at the end.
        assert!(result.contains("# File"), "leading content preserved");
        assert!(result.contains("# After"), "trailing content preserved");
        assert!(result.contains(CLAUDE_MD_HINT), "hint content present");
        // The section must appear after the original content.
        let orig_pos = result.find("# After").unwrap();
        let section_pos = result.find(CLAUDE_MD_HINT).unwrap();
        assert!(
            section_pos > orig_pos,
            "appended section follows original content"
        );
    }

    #[test]
    fn minimal_toml_dir_produces_valid_toml_for_unicode() {
        // A directory name with a non-ASCII character.
        let output = minimal_toml_dir("my\u{1F4C1}notes");
        // Must parse back as valid TOML with the correct value.
        let parsed: toml::Table = toml::from_str(&output).expect("must be valid TOML");
        assert_eq!(
            parsed.get("dir").and_then(|v| v.as_str()),
            Some("my\u{1F4C1}notes"),
            "unicode round-trips correctly"
        );
    }

    #[test]
    fn minimal_toml_dir_produces_valid_toml_for_backslash() {
        // Windows-style path — backslashes must be escaped in TOML strings.
        let output = minimal_toml_dir("C:\\Users\\me\\notes");
        let parsed: toml::Table = toml::from_str(&output).expect("must be valid TOML");
        assert_eq!(
            parsed.get("dir").and_then(|v| v.as_str()),
            Some("C:\\Users\\me\\notes"),
            "backslashes round-trip correctly"
        );
    }

    #[test]
    #[cfg(unix)]
    fn count_md_files_recursive_does_not_follow_symlinks() {
        use std::os::unix::fs::symlink;

        let tmp = tempfile::TempDir::new().unwrap();
        let real_dir = tmp.path().join("real");
        fs::create_dir_all(&real_dir).unwrap();
        fs::write(real_dir.join("a.md"), "# A").unwrap();

        // Create a symlink that points back to the parent — a cycle.
        let link = real_dir.join("loop");
        symlink(tmp.path(), &link).unwrap();

        // Without the fix this would overflow the stack. With the fix it
        // completes and counts only the one real file.
        let count = count_md_files_recursive(tmp.path());
        assert_eq!(count, 1, "only the real file counted, symlink loop ignored");
    }

    #[test]
    fn run_init_creates_missing_dir_when_explicit() {
        let tmp = tempfile::TempDir::new().unwrap();
        let out = run_init_in(Some("my-new-docs"), false, false, None, tmp.path())
            .unwrap()
            .to_text();
        assert!(
            out.contains("created  my-new-docs/"),
            "summary mentions created dir"
        );
        assert!(
            tmp.path().join("my-new-docs").is_dir(),
            "directory was created"
        );
    }

    #[test]
    fn run_init_does_not_create_dir_when_auto_detected() {
        let tmp = tempfile::TempDir::new().unwrap();
        // No --dir flag, auto-detection falls back to "."
        let out = run_init_in(None, false, false, None, tmp.path())
            .unwrap()
            .to_text();
        // No directory creation line — only the .hyalo.toml line.
        // The dir creation line always ends with "/" so check for that form.
        assert!(
            !out.contains("created  ./"),
            "no directory creation line for auto-detected"
        );
    }

    #[test]
    fn run_init_refuses_malformed_toml_and_leaves_it_untouched() {
        // .hyalo.toml is not valid TOML (A-9, DEC-390).
        let tmp = tempfile::TempDir::new().unwrap();
        let original = "# my config\ndir = \"x\"\n[schema.types.note]\nrequired = [\"title\"\n";
        fs::write(tmp.path().join(".hyalo.toml"), original).unwrap();

        let Err(error) = run_init_in(Some("docs"), false, false, None, tmp.path()) else {
            panic!("init must refuse a config that does not parse")
        };
        assert!(format!("{error:#}").contains("does not parse"), "{error:#}");
        assert_eq!(
            fs::read_to_string(tmp.path().join(".hyalo.toml")).unwrap(),
            original
        );
    }

    #[test]
    fn run_init_same_dir_twice_reports_unchanged() {
        let tmp = tempfile::TempDir::new().unwrap();
        run_init_in(Some("docs"), false, false, None, tmp.path()).unwrap();
        let out = run_init_in(Some("docs"), false, false, None, tmp.path())
            .unwrap()
            .to_text();
        assert!(out.contains("unchanged  .hyalo.toml"), "{out}");
    }

    // ---------------------------------------------------------------------------
    // strip_managed_section tests
    // ---------------------------------------------------------------------------

    #[test]
    fn strip_managed_section_removes_markers() {
        let content = format!("{SECTION_START}\nsome hint\n{SECTION_END}\n");
        let (result, stripped) = strip_managed_section(&content);
        assert!(stripped, "should report stripped");
        assert!(result.is_empty(), "content should be empty after stripping");
    }

    #[test]
    fn strip_managed_section_preserves_surrounding() {
        let content = format!("# Before\n\n{SECTION_START}\nhint\n{SECTION_END}\n\n# After\n");
        let (result, stripped) = strip_managed_section(&content);
        assert!(stripped, "should report stripped");
        assert!(result.contains("# Before"), "before content preserved");
        assert!(result.contains("# After"), "after content preserved");
        assert!(!result.contains(SECTION_START), "start marker removed");
        assert!(!result.contains(SECTION_END), "end marker removed");
        assert!(!result.contains("hint"), "managed content removed");
    }

    #[test]
    fn strip_managed_section_returns_false_when_no_markers() {
        let content = "# Just a normal file\n\nNo managed section here.\n";
        let (result, stripped) = strip_managed_section(content);
        assert!(!stripped, "should not report stripped");
        assert_eq!(result, content, "content unchanged");
    }

    #[test]
    fn strip_managed_section_handles_only_managed_content() {
        // File contains only the managed section — result should be empty.
        let content = format!("{SECTION_START}\nhint text\n{SECTION_END}\n");
        let (result, stripped) = strip_managed_section(&content);
        assert!(stripped, "should report stripped");
        assert!(
            result.is_empty(),
            "nothing left after stripping entire content"
        );
    }

    // ---------------------------------------------------------------------------
    // run_deinit integration tests
    // ---------------------------------------------------------------------------

    #[test]
    fn run_deinit_removes_all_artifacts() {
        let tmp = tempfile::TempDir::new().unwrap();

        // Set up all artifacts that init --claude would create.
        run_init_in(Some("docs"), true, false, None, tmp.path()).unwrap();

        let out = run_deinit_in(None, tmp.path()).unwrap().to_text();

        assert!(out.contains("removed  .claude/skills/hyalo/SKILL.md"));
        assert!(out.contains("removed  .claude/skills/hyalo-tidy/SKILL.md"));
        assert!(out.contains("removed  .claude/rules/knowledgebase.md"));
        assert!(
            out.contains("removed  .claude/CLAUDE.md  (empty after stripping)")
                || out.contains("updated  .claude/CLAUDE.md  (stripped managed section)")
        );
        assert!(out.contains("removed  .hyalo.toml"));

        // Verify files are gone.
        assert!(!tmp.path().join(".hyalo.toml").exists());
        assert!(
            !tmp.path()
                .join(".claude")
                .join("skills")
                .join("hyalo")
                .join("SKILL.md")
                .exists()
        );
        assert!(
            !tmp.path()
                .join(".claude")
                .join("skills")
                .join("hyalo-tidy")
                .join("SKILL.md")
                .exists()
        );
        assert!(
            !tmp.path()
                .join(".claude")
                .join("rules")
                .join("knowledgebase.md")
                .exists()
        );
    }

    #[test]
    fn run_deinit_idempotent() {
        let tmp = tempfile::TempDir::new().unwrap();

        // First run with artifacts present.
        run_init_in(Some("docs"), true, false, None, tmp.path()).unwrap();
        run_deinit_in(None, tmp.path()).unwrap();

        // Second run — no artifacts; must not error and must say "skipped".
        let out = run_deinit_in(None, tmp.path()).unwrap().to_text();
        assert!(out.contains("skipped  .claude/skills/hyalo/SKILL.md  (not found)"));
        assert!(out.contains("skipped  .claude/skills/hyalo-tidy/SKILL.md  (not found)"));
        assert!(out.contains("skipped  .claude/rules/knowledgebase.md  (not found)"));
        assert!(out.contains("skipped  .hyalo.toml  (not found)"));
    }

    #[test]
    fn run_deinit_preserves_non_managed_claude_md() {
        let tmp = tempfile::TempDir::new().unwrap();

        // Create .claude/CLAUDE.md with user content plus the managed section.
        let claude_dir = tmp.path().join(".claude");
        fs::create_dir_all(&claude_dir).unwrap();
        let content = format!(
            "# My custom instructions\n\nDo not delete me.\n\n{SECTION_START}\nhint\n{SECTION_END}\n"
        );
        fs::write(claude_dir.join("CLAUDE.md"), &content).unwrap();

        let out = run_deinit_in(None, tmp.path()).unwrap().to_text();
        assert!(out.contains("updated  .claude/CLAUDE.md  (stripped managed section)"));

        let remaining = fs::read_to_string(claude_dir.join("CLAUDE.md")).unwrap();
        assert!(
            remaining.contains("My custom instructions"),
            "user content preserved"
        );
        assert!(
            remaining.contains("Do not delete me."),
            "user content preserved"
        );
        assert!(
            !remaining.contains(SECTION_START),
            "managed section removed"
        );
        assert!(!remaining.contains(SECTION_END), "managed section removed");
    }

    // -----------------------------------------------------------------
    // `--dir` scoping (iter-257, DEC-261)
    // -----------------------------------------------------------------

    #[test]
    fn scope_without_dir_stays_in_cwd() {
        let tmp = tempfile::TempDir::new().unwrap();
        let scope = resolve_scope(None, tmp.path());
        assert_eq!(scope.root, tmp.path());
        assert!(!scope.external);
    }

    #[test]
    fn scope_relative_dir_stays_in_cwd() {
        let tmp = tempfile::TempDir::new().unwrap();
        for (arg, expected) in [
            (".", "."),
            ("docs", "docs"),
            ("docs/", "docs"),
            ("sub/../kb", "kb"),
            ("./notes", "notes"),
        ] {
            let scope = resolve_scope(Some(arg), tmp.path());
            assert_eq!(scope.dir_value, expected, "--dir {arg}");
            assert_eq!(scope.root, tmp.path(), "--dir {arg}");
            assert!(!scope.external, "--dir {arg}");
        }
    }

    #[test]
    fn scope_absolute_dir_under_cwd_is_relativized() {
        let tmp = tempfile::TempDir::new().unwrap();
        let docs = tmp.path().join("docs");
        let scope = resolve_scope(Some(docs.to_str().unwrap()), tmp.path());
        assert_eq!(scope.dir_value, "docs");
        assert_eq!(scope.root, tmp.path());
        assert!(!scope.external);
    }

    #[test]
    fn scope_dir_outside_cwd_moves_the_root() {
        let tmp = tempfile::TempDir::new().unwrap();
        let cwd = tmp.path().join("project");
        let vault = tmp.path().join("vault");
        fs::create_dir_all(&cwd).unwrap();
        fs::create_dir_all(&vault).unwrap();

        for arg in [vault.to_str().unwrap(), "../vault"] {
            let scope = resolve_scope(Some(arg), &cwd);
            assert!(scope.external, "--dir {arg}");
            assert_eq!(scope.dir_value, ".", "--dir {arg}");
            assert_eq!(
                real_path(&scope.root),
                real_path(&vault),
                "--dir {arg} roots at the named tree"
            );
        }
    }

    #[test]
    fn normalize_lexically_collapses_dot_segments() {
        assert_eq!(
            normalize_lexically(Path::new("a/./b/../c")),
            Path::new("a/c")
        );
        assert_eq!(normalize_lexically(Path::new("./")), Path::new("."));
    }

    #[test]
    fn init_dir_outside_cwd_writes_into_that_tree() {
        let tmp = tempfile::TempDir::new().unwrap();
        let cwd = tmp.path().join("project");
        let vault = tmp.path().join("vault");
        fs::create_dir_all(&cwd).unwrap();

        let out = run_init_in(Some(vault.to_str().unwrap()), false, false, None, &cwd)
            .unwrap()
            .to_text();
        assert!(
            !cwd.join(".hyalo.toml").exists(),
            "CWD keeps no config: {out}"
        );
        let written = fs::read_to_string(vault.join(".hyalo.toml")).unwrap();
        assert!(written.contains(r#"dir = ".""#), "config: {written}");
        assert!(out.starts_with("target   "), "summary: {out}");
    }

    #[test]
    fn deinit_dir_outside_cwd_does_not_touch_cwd() {
        let tmp = tempfile::TempDir::new().unwrap();
        let cwd = tmp.path().join("project");
        let other = tmp.path().join("other");
        fs::create_dir_all(&cwd).unwrap();
        fs::create_dir_all(&other).unwrap();
        run_init_in(Some("."), true, false, None, &cwd).unwrap();
        run_init_in(Some("."), true, false, None, &other).unwrap();

        let out = run_deinit_in(Some(other.to_str().unwrap()), &cwd)
            .unwrap()
            .to_text();
        assert!(cwd.join(".hyalo.toml").exists(), "CWD untouched: {out}");
        assert!(
            cwd.join(".claude").join("CLAUDE.md").exists(),
            "CWD untouched: {out}"
        );
        assert!(!other.join(".hyalo.toml").exists(), "target cleaned: {out}");
    }

    #[test]
    fn report_json_carries_actions() {
        let tmp = tempfile::TempDir::new().unwrap();
        let report = run_init_in(Some("docs"), false, false, None, tmp.path()).unwrap();
        let json = report.to_json();
        assert_eq!(json["command"], "init");
        assert_eq!(json["dir"], "docs");
        let actions = json["actions"].as_array().unwrap();
        assert!(
            actions
                .iter()
                .any(|a| a["action"] == "created" && a["target"] == ".hyalo.toml"),
            "json: {json}"
        );
    }

    #[test]
    fn successful_claude_init_reports_created_installation_directories() {
        let root = tempfile::tempdir().unwrap();
        let report =
            run_init_observed(Some("."), true, false, None, root.path(), CodexMode::None).unwrap();
        let effects = report.effects();
        for directory in [
            ".claude",
            ".claude/skills",
            ".claude/skills/hyalo",
            ".claude/skills/hyalo-tidy",
            ".claude/rules",
        ] {
            let expected = dunce::canonicalize(root.path().join(directory)).unwrap();
            assert!(
                effects.paths.iter().any(|effect| {
                    effect.state == crate::commands::apply::EffectState::Committed
                        && dunce::canonicalize(&effect.file).ok().as_deref()
                            == Some(expected.as_path())
                }),
                "missing directory effect for {directory}: {:?}",
                effects.paths
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn claude_and_pi_symlink_manifests_refuse_before_any_artifact_change() {
        use std::os::unix::fs::symlink;
        for escaping_name in [".claude", ".pi"] {
            let root = tempfile::tempdir().unwrap();
            let outside = tempfile::tempdir().unwrap();
            let config = root.path().join(".hyalo.toml");
            let original = b"# preserve\ndir = \".\"\n";
            fs::write(&config, original).unwrap();
            fs::write(outside.path().join("sentinel"), b"external").unwrap();
            symlink(outside.path(), root.path().join(escaping_name)).unwrap();

            let error = run_init_in(Some("."), true, true, None, root.path()).unwrap_err();
            assert!(error.to_string().contains("symlink"));
            assert_eq!(fs::read(&config).unwrap(), original);
            assert_eq!(
                fs::read(outside.path().join("sentinel")).unwrap(),
                b"external"
            );
            assert_eq!(fs::read_dir(outside.path()).unwrap().count(), 1);
        }
    }

    #[cfg(unix)]
    #[test]
    fn init_runtime_failure_returns_every_prior_artifact_effect() {
        use std::os::unix::fs::PermissionsExt;
        let root = tempfile::tempdir().unwrap();
        let blocked = root.path().join(".pi/lib");
        fs::create_dir_all(&blocked).unwrap();
        let original_mode = fs::metadata(&blocked).unwrap().permissions().mode();
        fs::set_permissions(&blocked, fs::Permissions::from_mode(0o555)).unwrap();
        let result = run_init_observed(Some("."), false, true, None, root.path(), CodexMode::None);
        fs::set_permissions(&blocked, fs::Permissions::from_mode(original_mode)).unwrap();
        let failure = result.expect_err("read-only late manifest parent must fail");
        assert!(failure.report.effects().paths.len() >= 3);
        assert!(failure.report.effects().paths.iter().all(|effect| matches!(
            effect.state,
            crate::commands::apply::EffectState::Committed
                | crate::commands::apply::EffectState::Unchanged
        )));
        assert!(root.path().join(".hyalo.toml").exists());
    }

    #[test]
    fn init_manifest_rejects_nonregular_leaf_before_any_effect() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir_all(root.path().join(".pi/package.json")).unwrap();
        let failure = run_init_observed(Some("."), false, true, None, root.path(), CodexMode::None)
            .unwrap_err();
        assert!(failure.error.to_string().contains("not a regular file"));
        assert!(!root.path().join(".hyalo.toml").exists());
        assert!(
            failure.report.effects().paths.is_empty(),
            "expected empty, got {:?}",
            failure.report.effects().paths
        );
    }

    #[test]
    fn deinit_manifest_rejects_nonregular_leaf_before_removing_anything() {
        let root = tempfile::tempdir().unwrap();
        run_init_observed(Some("."), false, true, None, root.path(), CodexMode::None).unwrap();
        fs::remove_file(root.path().join(".pi/package.json")).unwrap();
        fs::create_dir(root.path().join(".pi/package.json")).unwrap();
        let preserved = root.path().join(".pi/skills/hyalo/SKILL.md");
        let before = fs::read(&preserved).unwrap();
        let failure = run_deinit_observed(Some("."), root.path()).unwrap_err();
        assert!(failure.error.to_string().contains("not a regular file"));
        assert_eq!(fs::read(&preserved).unwrap(), before);
        assert!(
            failure.report.effects().paths.is_empty(),
            "expected empty, got {:?}",
            failure.report.effects().paths
        );
    }

    #[test]
    fn installation_finalization_failure_retains_committed_artifact_effect() {
        use hyalo_core::rooted::{Durability, FaultPoint, WriteSession};
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("artifact.txt");
        let error = publish_captured_installation_with_session(
            root.path(),
            &path,
            None,
            b"committed",
            WriteSession::with_fault(Durability::PerFile, FaultPoint::Finalize),
        )
        .unwrap_err();
        assert_eq!(fs::read(&path).unwrap(), b"committed");
        let observed = error.downcast_ref::<ObservedInstallationError>().unwrap();
        assert_eq!(observed.effects.len(), 1);
        assert_eq!(
            observed.effects[0].state,
            crate::commands::apply::EffectState::CommittedWithFinalizationError
        );
    }

    #[test]
    fn captured_installation_transform_refuses_intervening_editor_bytes() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("AGENTS.md");
        fs::write(&path, b"user before\nmanaged\n").unwrap();
        let source = capture_installation(root.path(), &path).unwrap().unwrap();
        fs::write(&path, b"user EDITED\nmanaged\n").unwrap();
        let error = publish_captured_installation(
            root.path(),
            &path,
            Some(source),
            b"user before\nreplacement\n",
        )
        .unwrap_err();
        assert!(
            error
                .downcast_ref::<hyalo_core::rooted::SourceConflict>()
                .is_some(),
            "{error:#}"
        );
        assert_eq!(fs::read(&path).unwrap(), b"user EDITED\nmanaged\n");
    }
}

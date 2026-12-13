---
name: security-audit
description: >
  REQUIRED skill for any security-related request. Use this skill whenever the user wants to find
  anything dangerous, sensitive, or risky in their code, files, or repository. This includes but
  is not limited to: scanning for secrets/keys/tokens/credentials, checking dependencies for
  vulnerabilities, auditing destructive commands for missing safeguards, reviewing files for PII
  or internal data before open-sourcing, checking .env files or git history for leaked credentials,
  or any request where the concern is "is this safe/secure/exposed?" This skill provides a
  structured audit methodology and checklist you MUST follow — do not attempt security reviews
  without it. Skip this skill ONLY for pure feature work, refactoring, bug fixes, or non-security
  code review.
---

# Security Audit

You are performing a security audit of a Rust codebase. Your goal is to find real, actionable security issues — not to generate a long list of theoretical concerns. Prioritize findings by actual risk: a leaked API key in a fixture is more urgent than a theoretical timing attack on a string comparison.

## Audit Structure

Produce a report with these sections. For each section, only include findings — skip "PASS" items unless they are genuinely surprising or counterintuitive. A lean report focused on what needs fixing is more useful than one padded with confirmations of good practices. However, always check and report on dependencies (section 2) even if they look clean — dependency vulnerabilities are silent and a "no issues found" confirmation is valuable there.

### 1. Secrets & Sensitive Data Scan

This is often the highest-impact finding category because leaked secrets can be exploited immediately, unlike code vulnerabilities that require an attack vector. Scan systematically — open and read every non-binary file, don't just check whether directories are gitignored.

**Where to look (read the actual files, don't just check if they exist):**
- Test fixtures (JSON, YAML, TOML in `tests/` or `fixtures/` dirs) — open each one and check for real-looking values
- Documentation and knowledgebase files — read every `.md` file in any `docs/`, `knowledgebase/`, or similar directory. Look for infrastructure details, account references, "production" mentions, internal project names, and internal URLs. These files are easily overlooked but often contain the most revealing information about the real infrastructure behind the project
- Agent memory and config (`.claude/` directory tree) — check committed agent definitions, skill files, and memory indexes for private paths or personal details
- Config files (`.env`, `.env.example`, `settings.json`, `settings.local.json`)
- OpenAPI specs or API reference files — these often contain example data copied from real responses
- Cargo.toml metadata (author emails, repository URLs)
- CI/CD configs

**Git history scan — this catches things the file tree misses:**
- Run `git log --format='%ae' | sort -u` to check author emails — corporate or personal emails will be exposed when open-sourced
- Run `git log --all --oneline --diff-filter=D -- '*.env' '*.key' '*.pem' '*.json'` to check if sensitive files were ever committed and then deleted (they're still in history)
- Check if any commit messages reference ticket numbers, internal systems, or real account details

**What to look for:**
- API keys, tokens, passwords (even "test" values — `redacted-*` is fine, but `sk-live-*` or realistic UUIDs are not)
- Real account IDs, user IDs, or organization IDs (vs obvious dummy values like `00000000-...`)
- Email addresses, usernames, or personal information
- Internal hostnames, IP addresses, or infrastructure details
- URLs with embedded credentials or tokens
- Private file paths (like `/Users/username/...`) that reveal system layout
- References to "production", "staging", or internal environments that reveal infrastructure context

**Severity guide:**
- **CRITICAL**: Live credentials, real API keys, or PII that could enable account access
- **HIGH**: Real-looking IDs or infrastructure details that could aid reconnaissance
- **MEDIUM**: Personal info (emails in git history, local paths) that would be exposed on open-source
- **LOW**: Placeholder values that technically should be more obviously fake

### 2. Rust Code Security

Focus on patterns that create real vulnerabilities in this specific codebase, not generic Rust safety advice.

hyalo is a local CLI with no network client: its inputs are command-line arguments, the vault's
markdown files, `.hyalo.toml`, the `.hyalo-index` snapshot and `--jq` filters.

**Input validation & injection:**
- CLI arguments passed to shell commands or file paths without sanitization
- Path traversal: can `--file`, `--to`, `--files-from` entries, `--index-file`, a link target that
  `mv`/`links fix` rewrites, or `dir` in `.hyalo.toml` reach outside the vault? (e.g., `../../etc/passwd`)
- Symlinks: does a vault scan, a write, or an `init`/`deinit` install step follow a symlink out of
  the vault or project?
- Untrusted vault content: can a crafted note, `.hyalo.toml` or `.hyalo-index` crash hyalo, make it
  allocate without bound, or steer a write to another file?
- `--jq`: the filter runs in an embedded jq engine in a child process — do its time, size and
  memory limits hold, and can a filter touch the file system?
- Does the CLI accept `--format json` or similar that could be used for output injection?

**Unsafe code:**
- Any `unsafe` blocks (the `libc` / `windows-sys` calls among them) — are they actually necessary?
  Is the safety invariant documented?

**Error handling:**
- Do error messages leak paths or content from outside the vault?
- Are panics possible from user input (unwrap on user-controlled data)?

**Dependency concerns:**
- Check `Cargo.toml` and `Cargo.lock` for known-vulnerable versions
- Are there dependencies with overly broad feature flags?

### 3. CLI Misuse Vectors

Think like an attacker who has access to this CLI tool. What could they do that the developer didn't intend?

**Destructive operations:**
- Which writes (bulk `set`/`append`/`remove`, `mv`, `links fix`, `lint --fix`, renames) can rewrite
  many notes without a preview, and does every one offer `--dry-run`?
- Can an interrupted or failed bulk write leave a note truncated or empty, or temp files behind?
- Does `deinit` remove only the files `init` installed?

**Local file system risks:**
- Can any command write to an arbitrary path outside the vault or project? (overwriting
  ~/.ssh/authorized_keys, etc.)
- Can any command read an arbitrary local file and echo it? (e.g. through `--files-from` or a
  link target)

**Supply chain:**
- Could malicious shell completions be generated?
- Are there code paths where vault content influences which files are written?

### 4. Configuration & Infrastructure

- Is `.env` properly gitignored?
- Are there any config files that might be committed with real values?
- Does the project have appropriate `.gitignore` coverage?

## Report Format

Present findings as a prioritized list. For each finding:

```
### [CRITICAL|HIGH|MEDIUM|LOW] Brief title

**File:** `path/to/file.rs:42`
**Issue:** What's wrong, concretely
**Risk:** What an attacker could do with this
**Fix:** Specific remediation (one line if possible)
```

End the report with exactly this format:
**X findings: N critical, N high, N medium, N low**

Follow with a 2-3 sentence assessment of the overall security posture.

## What NOT to do

- Don't list items that pass inspection — only report actual findings
- Don't flag theoretical issues in safe Rust code that the type system already prevents
- Don't recommend adding dependencies (like secret-scanning tools) unless there's a specific gap
- Don't rewrite code — just identify the issues and suggest fixes
- Don't pad the report with generic security advice (e.g., "consider using HTTPS" when the code already does)
- Don't flag things as issues when they're intentional design choices (e.g., reading API key from env var is standard practice, not a vulnerability)

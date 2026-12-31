# Repository Agent Rules

## Workspace & Language

- Configure the repository root as a virtual Cargo workspace (`resolver = "3"`, `edition = "2024"`, always targeting the latest Rust `stable` toolchain with no pinned MSRV).
- Place all first-party Rust domain crates under `crates/dm-*`. Keep the Tauri desktop adapter in `src-tauri/` and the SvelteKit/TypeScript frontend in `src/`.
- Declare shared dependency versions centrally under `[workspace.dependencies]` in the root `Cargo.toml` and inherit them with `workspace = true` in member crates.
- Enforce `[workspace.lints.rust]` `unsafe_code = "forbid"` across the workspace.
- Write all repository code, comments, documentation, and commit messages in English. Converse with the user in Korean.

## Architecture Boundaries

Keep business logic out of the GUI adapter layer:

- `crates/dm-*` owns core domain logic: DLsite API (`dm-api`), archive extraction (`dm-archive`), diagnostic logging and privacy sanitization (`dm-audit`), credential storage (`dm-credentials`), downloads (`dm-download`), background jobs (`dm-jobs`), library management (`dm-library`), and SQLite persistence (`dm-storage`).
- `src-tauri/` is a thin adapter between the frontend and Rust core. Tauri command handlers should validate inputs, manage command/operation context and job lifecycle, call core services, emit progress/events, and translate results or errors into UI DTOs. Never place archive extraction, metadata parsing, storage queries, or library business logic directly inside Tauri handlers.
- `src/` handles UI, presentation state, user interaction, and a shared IPC/plugin error boundary.
- Long-running operations run through `dm-jobs` with progress reporting, cancellation, and structured errors.

## Rust & Frontend Workflow

- Use `cargo clippy --workspace --all-targets -- -D warnings` instead of `cargo check` for Rust validation.
- Before adding or bumping a Rust crate, run `cargo search <crate>` to verify the latest available version.
- When specifying crate versions in `Cargo.toml`:
  - If the crate is `>= 1.0.0`, specify only the major version.
  - If the crate is `< 1.0.0`, specify only the major and minor version.
- Use the modern Rust module layout:
  - prefer `foo.rs` with sibling files under `foo/`
  - do not add `mod.rs`
- Frontend tooling uses `pnpm` with SvelteKit, TypeScript, Tailwind CSS, and Vitest (`pnpm check`, `pnpm test`, `pnpm build`).

## Implementation Philosophy

This codebase prefers hard cutovers and structural simplicity over incremental migration.

When implementing changes, follow these rules:

1. Prefer replacing old paths entirely over preserving backward compatibility (except persisted user data; see **User Data & Database Compatibility** below).
2. Do not keep legacy code, compatibility shims, adapters, fallbacks, aliases, or dual paths unless explicitly required.
3. If a new design is chosen, remove the old design completely rather than wiring both together.
4. Simplicity means fewer moving parts:
   - fewer layers
   - fewer abstractions
   - fewer branches
   - fewer configuration modes
   - fewer indirections
5. Do not introduce abstractions for hypothetical future use.
6. Local duplication is preferable to premature abstraction when it keeps the design more obvious.
7. During refactors, temporary breakage is acceptable. Do not preserve bad structure just to keep tests or compilation passing at every intermediate step.
8. The final result should be a clean end state, not a transitional architecture.
9. If forced to choose between:
   - keeping old behavior through extra indirection, or
   - performing a hard cutover with a smaller and clearer design,
     choose the hard cutover.
10. When in doubt, delete more and keep less.
11. Do not introduce heuristics unless they are truly unavoidable for the problem being solved.
12. If a heuristic is unavoidable, it must be explicitly justified in the implementation and reported clearly when the task is finished.

## Explicit Anti-Patterns

Avoid these unless explicitly requested:

- compatibility layers
- wrapper-on-wrapper structures
- preserving old and new flows at the same time
- migration scaffolding left in production code past its grace window
- feature flags used only to avoid removing old code
- generic abstractions that are only used once
- interfaces/traits created without multiple real implementations
- configuration added to support legacy behavior
- heuristic behavior where deterministic rules or explicit contracts would work

## Refactor Rule

If the existing structure fights the new design, do not bend the new design around the old one.
Delete the obsolete structure and reshape the code around the new design directly.

## User Data & Database Compatibility

`dlsite-manager` is a desktop application with real users. Code-level hard cutovers do not authorize breaking or losing persisted user data (SQLite databases, downloaded works, custom tags, hidden-work state, settings, or sessions).

- Keep database schema and persisted-format changes backward compatible for existing users through tested SQLite migrations.
- When a hard cutover of a database schema or persisted format is genuinely necessary, enforce at least a **one-release grace period**:
  1. Ship the new schema/format first with an automatic migration path from the old schema/format so existing users upgrade cleanly.
  2. Remove the old schema/format path only in the following release (or later), after users have had a release window to migrate.
- Never silently drop or corrupt user data. Any irreversible reset requires explicit maintainer approval and a prominent warning in the release notes.

## Security, Privacy, and Diagnostic Logging

- Never log, persist in diagnostic bundles, or expose raw credentials, passwords, session cookies, auth tokens, proxy credentials, or unsanitized user secrets.
- Route diagnostic logging through `dm-audit` using schema-approved safe fields and privacy redaction (`dm-audit/src/privacy.rs`). Do not dump unfiltered dependency logs or raw sensitive error payloads into support exports.
- Archive extraction (`dm-archive`) must strictly validate and reject unsafe entry paths (traversal, absolute paths, drive prefixes, or unsafe decoded names) before writing anything to disk.
- Do not weaken TLS verification, CSP/security boundaries, or updater signature checks.

## Project Continuity (`docs/`)

This project is developed across repeated agent sessions. Preserving design intent and history is part of the work.

- Before non-trivial changes, inspect relevant files under `docs/`:
  - `docs/todo.md` — current priorities, known gaps, and next steps.
  - `docs/designs/` — architecture, storage, IPC, diagnostic, and feature designs.
  - `docs/work-log.md` — append-only history of previous work.
  - `docs/releases/` — user-facing release notes.
- After completing a coherent unit of work, append a concise, factual entry to `docs/work-log.md` (append-only; do not rewrite prior entries unless fixing factual errors). Record files/modules touched, validation commands run, failed attempts that revealed constraints, and any unperformed checks.
- Update `docs/todo.md` when next steps change, and update or add design notes under `docs/designs/` when architecture, storage layout, IPC/job contracts, or security/platform behavior changes.
- Keep commits scoped by logical unit (separate mechanical/config changes, dependency updates, and refactors/features).

## Release Process & Release Notes

### Writing Release Notes

Write release notes in `docs/releases/<version>.md`. Use `docs/releases/4.1.0.md` and `docs/releases/4.1.2.md` as style references:

- Use each user-facing feature or fix name as a `##` section heading.
- Describe concisely, from the user's perspective, what they can do or what changed.
- Omit implementation details, internal crate/module names, and filler prose.
- Keep the `## Known issues` section present and current.
- If upgrading from older versions carries breaking user impact, lead with a `## BREAKING CHANGES` section containing a `> [!WARNING]` block and step-by-step user instructions.

### Versioning, Tagging, and Publishing

- Bump all three app version files together and keep `Cargo.lock` synchronized:
  - `src-tauri/tauri.conf.json`
  - `package.json`
  - `src-tauri/Cargo.toml`
  - `Cargo.lock` (root `dlsite-manager` package entry)
- Keep `main` and `release` branches synchronized before tagging. Tags must match `v<major>.<minor>.<patch>` (stable) or `v<major>.<minor>.<patch>-rc.<n>` (prerelease) and point to a commit reachable from `origin/release` (enforced by `.github/workflows/release.yml`).
- `.github/workflows/release.yml` builds macOS, Windows, and Linux artifacts, generates `latest.json`, and creates a draft GitHub release (for stable tags) with a placeholder body (`"Automated unsigned build artifacts for dlsite-manager <version>."`).
- When publishing a release, replacing the placeholder body is mandatory:
  ```sh
  gh release edit <tag> --notes-file docs/releases/<version>.md
  ```
- Verify all uploaded assets, SHA-256 checksums, updater `.sig` files, `latest.json`, and the published GitHub release body match before announcing.

## Post-Edit Verification

After finishing code edits, run the applicable checks:

- Rust:
  - `cargo fmt --all --check`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo test --locked --workspace`
- Frontend:
  - `pnpm check`
  - `pnpm test`
  - `pnpm build`
- **Visual and behavioral verification (required for GUI/app changes)**:
  - Because `dlsite-manager` is a desktop GUI app, passing tests and builds is not enough.
  - Launch the actual application (or built app) against an isolated/temporary data profile—never against live accounts or real user databases—and verify that the main screens render properly and affected flows behave as expected.
  - Capture screenshots or run automated UI/browser verification where available, and report what was exercised along with screenshot paths or observations.

## Reporting Expectations

When finishing a task, explicitly report:

1. what old code paths were deleted
2. what compatibility mechanisms were intentionally not preserved (and any user-data compatibility intentionally retained)
3. what branching or indirection was removed
4. why the final structure is simpler
5. validation performed (including visual/behavioral verification) and any known remaining issues

A change is considered simpler if it reduces one or more of:

- number of concepts
- number of code paths
- number of indirections
- number of public entry points
- number of configuration options
- number of types involved in the feature

Do not introduce interfaces/traits unless there are multiple concrete implementations that already exist or are required now.
Never leave both the old path and the new path alive at the same time unless explicitly required (such as a one-release user-data migration window).

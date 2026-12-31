# Work Log

## 2026-05-12

- Prepared `v3.2.1` to replace the damaged macOS `v3.2.0` artifact. Investigation showed the `v3.2.0` DMG checksum was valid, but the bundled app failed `codesign --verify --deep --strict` and Gatekeeper with `code has no resources but signature indicates they must be present`; the executable had only linker/ad-hoc signing and the app bundle resources were not sealed. Added `bundle.macOS.signingIdentity = "-"` so Tauri ad-hoc signs both the executable and app bundle before creating DMG/updater artifacts, and bumped all app/crate versions to `3.2.1`. Validation: `cargo fmt --all`, `cargo check --workspace`, `pnpm check`, signed `pnpm tauri build`, mounted `target/release/bundle/dmg/dlsite-manager_3.2.1_aarch64.dmg`, and verified the untouched app inside with `codesign --verify --deep --strict --verbose=4`. `spctl` still rejects the ad-hoc signed app because it is not Developer ID signed/notarized; that is expected until Apple signing credentials are configured.
- Prepared `v3.2.0` as the first updater-capable release. Bumped `package.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`, all workspace crate manifests, and `Cargo.lock` from `3.1.0` to `3.2.0`. Validation: `cargo fmt --all`, release workflow YAML parse, `cargo check --workspace`, `pnpm check`, `pnpm build`, `git diff --check`, and `TAURI_SIGNING_PRIVATE_KEY="$(cat ~/.tauri/dlsite-manager.key)" TAURI_SIGNING_PRIVATE_KEY_PASSWORD="" pnpm tauri build` passed; the local build produced `dlsite-manager_3.2.0_aarch64.dmg`, `dlsite-manager.app.tar.gz`, and `dlsite-manager.app.tar.gz.sig`.
- Added manual-only Tauri updater support. The app now registers updater/process plugins, grants frontend updater/restart permissions, configures GitHub Releases `latest.json` as the static update endpoint, and exposes a Settings/About `Check for Updates` action that downloads, installs, and relaunches only when the user presses it. Generated the updater signing key outside the repo at `~/.tauri/dlsite-manager.key`, committed only the public key, and updated the release workflow to require `TAURI_SIGNING_PRIVATE_KEY`, sign updater artifacts, upload `.sig` files, and generate `latest.json`. Added `docs/designs/2026-05-12.01-manual-auto-update.md`. Validation: `cargo fmt --all`, release workflow YAML parse, `cargo check -p dlsite-manager`, `pnpm check`, `pnpm build`, and `TAURI_SIGNING_PRIVATE_KEY="$(cat ~/.tauri/dlsite-manager.key)" TAURI_SIGNING_PRIVATE_KEY_PASSWORD="" pnpm tauri build` passed and produced `dlsite-manager.app.tar.gz.sig`. A first local Tauri build using only `TAURI_SIGNING_PRIVATE_KEY_PATH` failed because the bundler required `TAURI_SIGNING_PRIVATE_KEY` content; the design note records that constraint.
- Prepared `v3.1.0` release metadata on the `release` branch. Bumped the app-facing versions in `package.json`, `src-tauri/tauri.conf.json`, and `src-tauri/Cargo.toml`, kept workspace crate versions and `Cargo.lock` aligned at `3.1.0`, and verified the release workflow version guard against `v3.1.0`. Validation: `cargo check --workspace`, `pnpm check`, and `git diff --check` passed.
- Fixed the release workflow publish job after the first `v3.1.0` tag run built macOS and Windows artifacts successfully but failed at `gh release` because the publish job had no repository context. The workflow now sets `GH_REPO` explicitly for GitHub CLI release commands. Validation: workflow YAML parsed with Ruby and `git diff --check` passed.
- Replaced the stale Windows-only manual GitHub Actions workflow with a tag-driven `Release` workflow. The new workflow validates SemVer tags, requires the tagged commit to be reachable from `origin/release`, verifies `src-tauri/tauri.conf.json`, `package.json`, and `src-tauri/Cargo.toml` versions match the tag, builds unsigned Tauri bundles on macOS and Windows, generates platform checksum files, uploads workflow artifacts, and creates prereleases for `-rc` tags or draft releases for final tags. Added `docs/todos/2026-05-12.00.automate-release-artifacts-with-github-actions.md` for the release automation plan. Validation: workflow YAML parsed with Ruby, local version guard script passed for `v3.0.0`, `pnpm tauri build` produced the macOS `.dmg`, `pnpm check`, and `git diff --check` passed. Windows runner and GitHub release publication still need validation on the first pushed release tag.
- Removed the Library toolbar's separate `Scan Local` button now that account sync runs local folder scan/hydration after successful remote sync. The Tauri command remains available for support/testing, but the frontend now presents Sync as the single refresh action. Updated the unified product-list design note. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Integrated local-only library scanning into the account sync job. `start_account_sync` now records whether a local scan is planned, performs a best-effort scan/hydration of configured library folders after successful DLsite account sync, returns structured local-scan output on the job, and keeps explicit `Scan Local` using the same audit detail shape. Updated the background-job and unified product-list design notes to preserve the app-level orchestration boundary. Validation: `cargo fmt --all`, `cargo check -p dlsite-manager`, `cargo test -p dlsite-manager`, `cargo check --workspace`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Improved support diagnostics for failed jobs and audit logs. `dm-library` now exposes safe support messages/details for nested DLsite API and download errors, including API/download error kinds, HTTP status, redacted endpoints, safe body snippets, byte counts, and local paths where relevant. Tauri job failures now copy those details into job `errorDetails`, so audit entries no longer collapse download failures to only `dlsite api error`. Download state and bulk failure records now use the same support-oriented messages. Validation: `cargo fmt --all`, targeted `cargo test -p dm-library support_ -- --nocapture`, `cargo check -p dlsite-manager`, `cargo test -p dm-library`, `cargo test -p dlsite-manager`, `cargo check --workspace`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.

## 2026-05-11

- Created `docs/todos/2026-05-11.01.refactor-frontend-into-reusable-components.md` to track the frontend refactor plan. The plan splits the current all-in-one Svelte page into pure model/utils extraction, shared shell/overlay components, Library components, secondary page components, and later Tauri/state cleanup, with behavior-preserving validation rules. Validation: documentation-only change; `git diff --check` passed.
- Fixed the Library control shell rounded corners by clipping only the sticky controls wrapper. This prevents square child panel backgrounds from drawing over the rounded top edge while keeping the Library page-scroll behavior intact. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Added explicit ellipsis handling inside Library filter chips. Filter labels now render in a truncating span, and maker counts stay fixed so long maker/account names do not overflow their chip. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Reworked the expanded Library filter layout after the viewport-height sticky control model proved unreachable at the top of the page. The sticky region is now only the compact search/action shell; expanded filters flow below it as normal page content, so page scrolling can always reach the bottom of large maker lists. Updated the unified product-list design note. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Capped the sticky Library controls to the viewport height so very large expanded filter sets can scroll inside the controls block. The Library action row remains pinned at the bottom of that controls block while the product list keeps the page-level scroll model. Updated the unified product-list design note. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Changed Library scrolling so the workspace page scrolls instead of the product table, with the search/filter/action controls sticky at the top of the Library scroll area. Top spacing now belongs to the Library header rather than the scroll container, so the sticky controls do not leave a gap while scrolling. This keeps large expanded maker filter lists reachable while preserving separate inner scrolling on Downloads/Activity pages. Updated the unified product-list design note. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Removed the Library maker-facet cap. The Tauri command no longer hard-codes a 24-maker request, and storage now returns every matching maker facet while still ignoring selected maker filters for facet generation. Added a storage regression test with 30 distinct makers. Validation: `cargo fmt --all`, `cargo test -p dm-storage product_filter_facets_return_all_matching_makers`, `cargo check -p dlsite-manager`, `pnpm check`, `pnpm build`, and `git diff --check` passed. Not committed per user request.
- Changed the Library filter panel to start collapsed by default, keeping the initial Library view focused on search and page actions until filters are explicitly expanded. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Not committed per user request.
- Moved Library action buttons into a dedicated full-width command row below the search/filter controls. Reload/Sync sit on the left, and Scan Local/Bulk Download sit on the right, so actions no longer occupy a sparse side column. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Not committed per user request.
- Normalized visible action/filter label casing across the Library, Accounts, Settings, and product action menu UI. Command buttons now use Title Case consistently, while non-command status/body text remains sentence-style. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Not committed per user request.
- Changed Library product sorting to use latest purchase as the default and reordered the selector to Latest purchase, Published, Title. The storage/Tauri default sort also now falls back to latest purchase when omitted, and the affected storage ordering test was updated for that behavior. Validation: `cargo fmt --all`, `cargo test -p dm-storage`, `cargo check -p dlsite-manager`, `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Added per-product DLsite page actions. Library rows now include a `DLsite` button, and product detail panels include an `Open on DLsite` link; both use the existing opener plugin and the generic `home/work/=/product_id/{workId}.html` URL, which was checked against home, maniax, and soft redirects. Validation: `pnpm check`, `pnpm build`, and `git diff -- src/routes/+page.svelte` passed. Did not restart or stop the already-running dev process per user preference.
- Added About-panel external buttons for GitHub and DLsite, using the existing Tauri opener plugin `openUrl` path so links open in the system browser instead of navigating the app webview. Validation: `pnpm check`, `pnpm build`, and `git diff -- src/routes/+page.svelte` passed. Did not restart or stop the already-running dev process per user preference.
- Split Settings/About into a standalone panel below the storage-path settings form, removing the internal divider approach while keeping the Settings page full-width and scrollable. Validation: `pnpm check`, `pnpm build`, and `git diff -- src/routes/+page.svelte` passed. Did not restart or stop the already-running dev process per user preference.
- Let the Settings panel fill the workspace width by removing its fixed 760px cap and preserving min-width constraints for path fields. Validation: `pnpm check`, `pnpm build`, and `git diff -- src/routes/+page.svelte` passed. Did not restart or stop the already-running dev process per user preference.
- Raised the toast stack above all modal/dialog layers so copy/status notifications stay visible and dismissible while product detail or other dialogs are open. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Removed the separate product-detail `Copy title` button. The detail title itself is now a styled copy target with title-variant hover text, keeping the modal header cleaner while preserving keyboard focus behavior. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Tightened product detail label/value spacing by overriding global button height inside detail fields and using a consistent row gap for credit rows. This removes invisible 38px button-height padding that made Identity and Credits spacing inconsistent. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Stabilized the product detail modal layout. The detail body now uses explicit summary/metadata columns with natural-height sections instead of stretched grid rows, and detail label/value fields use stacked cells for denser, more predictable wrapping across viewport sizes. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Added a first product detail view without adding duplicated persistent detail storage. `dm-storage` now assembles a read-only `ProductDetail` projection from existing cached work columns, parsed title/maker variants, parsed credits/tags from `works.raw_json`, owners, dates, content size, and durable download state; `dm-library` and Tauri expose it as `get_product_detail`; and the Library UI opens a dark detail modal from each title. The internal/debug `Cached fields` section was removed from the UI and DTO. Updated the unified product-list design note and v3 readiness tracker. Validation: `cargo fmt --all`, targeted `cargo test -p dm-storage product_detail_assembles_cached_metadata_without_new_storage`, `cargo test -p dm-storage`, `cargo check -p dlsite-manager`, `pnpm check`, `pnpm build`, `cargo check --workspace`, `cargo test -p dlsite-manager`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Added a raw `content/works` discovery probe in `dm-api` for exact response-shape checks. `DlsiteClient` now exposes raw works-batch probing, and `probe_works` can print raw top-level keys plus serial/license-like key and literal searches with `DMSITE_API_PROBE_WORKS_RAW=1`. Live probing `VJ01001165` showed no serial-related fields or literals in the exact `POST /api/v3/content/works` JSON; serial detection remains tied to download resolution / serial-page probing. Validation: `cargo fmt --all`, `cargo check -p dm-api --examples`, and `DMSITE_API_TEST_BATCH_WORK_IDS='VJ01001165' DMSITE_API_PROBE_WORKS_RAW=1 cargo run -p dm-api --example probe_works` passed.
- Added serial-information file creation after successful downloads. `dm-library` now writes DLsite `DownloadPlan.serial_numbers` to an app-owned `dlsite-manager-serial.txt` in the staged work directory during finalization, before moving the work into the library. Serial values are not stored in SQLite, audit logs, job logs, or frontend state; the writer avoids overwriting non-app product files by using numbered fallbacks. Updated the download boundary design note and v3 release readiness tracker. Validation: `cargo fmt --all`, targeted `cargo test -p dm-library serial`, targeted `cargo test -p dm-library downloads_owned_work_and_records_local_path`, `cargo test -p dm-library`, `cargo check -p dlsite-manager`, `pnpm check`, `cargo test -p dlsite-manager`, `cargo check --workspace`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Added first-cut account removal. `dm-storage` deletes account rows transactionally and relies on SQLite cascades for ownership/sync history while preserving global work cache and download records; `dm-library` deletes the app-local saved credential before removing the account; Tauri exposes `remove_account` with audit logging; and the Accounts UI now enables Remove behind an in-app danger confirmation, disabled only during an active sync for that account. Updated the unified product-list design note and v3 release readiness tracker. Validation: `cargo fmt --all`, targeted account removal tests in `dm-storage` and `dm-library`, `cargo test -p dm-storage`, `cargo test -p dm-library`, `cargo check -p dlsite-manager`, `pnpm check`, `cargo test -p dlsite-manager`, `cargo check --workspace`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Added first-cut local-only product scan/import. `dm-library` scans direct library-root child folders, detects exactly one DLsite work ID, skips ambiguous/no-ID/existing-download folders, creates local placeholder works when needed, and records imported folders as manual downloaded state. `dm-storage` includes downloaded local-only rows in the default Library query with a synthetic `Local` owner while preserving synced metadata and excluding local-only rows from account-specific filters. Tauri exposes `scan_local_work_downloads` with audit details, and the Library toolbar has a `Scan local` action. Updated the unified product-list design note and v3 release readiness tracker. Validation: `cargo fmt --all`, targeted local import tests in `dm-storage` and `dm-library`, `cargo test -p dm-storage`, `cargo test -p dm-library`, `cargo check -p dlsite-manager`, `pnpm check`, `cargo test -p dlsite-manager`, `cargo check --workspace`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Added deterministic DLsite work-ID detection as the foundation for local-only scan/import. `dm-library` now detects `RJ`/`VJ`/`BJ` IDs in flexible folder names with 6-8 digit length checks, ASCII-alphanumeric boundaries, lowercase normalization, duplicate removal, path filename helpers, and ambiguous multi-ID handling through `detect_unique_work_id_in_path`. Updated the unified product-list design note and v3 release readiness tracker. Validation: `cargo fmt --all`, targeted `cargo test -p dm-library detects_work_ids`, targeted `cargo test -p dm-library work_id_detection`, targeted `cargo test -p dm-library detects_unique_work_id_from_path_file_name`, `cargo test -p dm-library`, `cargo check --workspace`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Added manual downloaded-state marking for existing library folders. `dm-library` now records a selected existing directory under the configured library root as a downloaded work without moving files, Tauri exposes `mark_work_downloaded` with audit logging, and the Library row menu can mark a not-downloaded/failed/cancelled work as downloaded through the existing directory picker while patching the row in place. Updated the download boundary design note and v3 release readiness tracker. Validation: `cargo fmt --all`, targeted `cargo test -p dm-library mark`, targeted `cargo test -p dm-library manual_download`, `cargo test -p dm-library`, `pnpm check`, `cargo check -p dlsite-manager`, `pnpm build`, `cargo check --workspace`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Added visible app version/about metadata for v3 support reports. Settings now shows runtime Tauri metadata for application name, app version, identifier, and Tauri framework version through the existing core app API, without adding a custom backend command. Updated the v3 release readiness tracker. Validation: `pnpm check`, `pnpm build`, `cargo check -p dlsite-manager`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Added invalid DLsite download-response hardening for the v3 release readiness plan. `dm-download` now rejects HTML `Content-Type` during first-byte metadata probing and rejects an HTML-looking first response chunk before it can be written to resumable staging, preventing DLsite error pages from being persisted as successful archives. Updated the download boundary design note and marked the first release-readiness criterion complete. Validation: `cargo fmt --all`, targeted `cargo test -p dm-download rejects_html`, targeted `cargo test -p dm-download detects_html_download_body`, `cargo test -p dm-download` including the env-enabled live fixture, `cargo test -p dm-library`, and `cargo check --workspace` passed. Did not restart or stop the already-running dev process per user preference.
- Refreshed v3 milestone tracking after the main rewrite pieces landed. The local rewrite TODO now marks API, download/archive, storage, library orchestration, jobs, audit, and first GUI/download paths complete while leaving local-only management, manual downloaded marking, tags/hidden/detail/version, and release validation open. Updated GitHub PR #37 and the public `v3 rewrite` milestone description to remove stale OS-keychain and missing-download wording, and commented on #31/#11 as covered by the draft PR but intentionally left open until preview confirmation/release. Validation: documentation/tracking-only change; `git diff --check` passed.
- Fixed download cancellation getting stuck in `Cancelling`. `dm-library` now forwards the job cancellation token into the lower-level `dm-download` token for the full download call, and `dm-download` uses cancellation-aware waits around metadata probing plus stream open/read operations so stalled reads can return `Cancelled` promptly while preserving staging files. Added regression tests for cancellation without progress events and pending stream reads. Updated the background-job design note. Validation: `cargo fmt --all`, targeted `cargo test -p dm-download cancellation_interrupts_pending_stream_read`, targeted `cargo test -p dm-library download_cancellation_reaches_download_source_without_progress`, `cargo test -p dm-download`, `cargo test -p dm-library`, `cargo test -p dlsite-manager`, and `cargo check --workspace` passed. The full `dm-download` test run included the env-enabled live fixture. Did not restart or stop the already-running dev process per user preference.
- Fixed stale active download detail text in the queue/activity UI. Active `workDownload` and `bulkWorkDownload` jobs now derive their detail line from the current job phase/progress instead of reusing the latest log message, so `Resolving download files` no longer sticks through downloading/decompressing/finalizing states. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Fixed the Downloads queue scroll pane layout. The queue list now uses a flex column with fixed-height rows, preventing a single active download row from stretching across the remaining panel height and appearing at the bottom of the viewport. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Added a dedicated Downloads navigation page between Library and Accounts. The page is a live queue view only: it filters existing job snapshots to active `workDownload` and `bulkWorkDownload` jobs, shows current/queued/running counts, progress, timestamps, and cancel controls, while finished history, failures, cancellations, and bulk planning stay in Activity/audit logs. Updated design notes to preserve that split. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Replaced the remaining destructive `window.confirm` calls with an in-app confirmation dialog for re-download and delete-download actions. The dialog uses the same dark modal style, Escape/backdrop/close cancellation, and a danger-styled confirm action; no native `window.alert`/`window.confirm` calls remain in the frontend/Tauri code searched. Validation: `pnpm check`, `pnpm build`, `rg -n "window\\.confirm|window\\.alert|confirm\\(|alert\\(" src/routes/+page.svelte src-tauri/src/lib.rs || true`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Replaced the bulk-download preview `window.alert`/`window.confirm` calls with an in-app modal dialog. The modal shows product counts, skipped downloaded/queued counts, expected total bytes, warnings for unchecked products, a no-op notice state, and Escape/backdrop/close handling so the confirmation is visible inside the Tauri webview. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Switched bulk-download preview sizing from exact download-plan probing to cached DLsite `content_size`. `dm-api` now models `content_size` and preserves unknown `content/works` fields through `Work.extra`; `dm-storage` exposes cached `content_size_bytes` on product rows; `dm-library` bulk preview sums cached sizes and marks older rows without that field as unknown instead of logging in and opening ranged download streams during planning. Added `dm-api`'s sanitized `probe_works` example and updated design notes. Validation: `cargo run -p dm-api --example probe_works`, `cargo test -p dm-api --lib`, targeted `cargo test -p dm-storage product_list_includes_content_size_from_raw_json`, targeted `cargo test -p dm-library bulk_download_preview_reports_expected_bytes`, `cargo test -p dm-storage`, `cargo test -p dm-library`, `cargo check -p dlsite-manager`, `cargo check --workspace`, `cargo check -p dm-api --examples`, `pnpm check`, `pnpm build`, and `git diff --check` passed. `cargo test -p dm-api` was also tried and the env-enabled live serial fixture still failed with DLsite returning HTTP 302 for the pinned serial page. Did not restart or stop the already-running dev process per user preference.
- Added progress tracking for bulk-download planning. `dm-library` now emits preview progress while selecting works and probing each planned work, Tauri runs `preview_bulk_work_download` internally as a visible `bulkWorkDownloadPreview` Activity job, and the Library button reflects planning progress such as `Planning N/M` while preserving the existing confirmation flow. Updated download/background-job design notes. Validation: `cargo fmt --all`, targeted `cargo test -p dm-library bulk_download_preview_reports_progress`, `cargo check -p dlsite-manager`, `cargo test -p dm-library`, `cargo test -p dlsite-manager`, `cargo check --workspace`, `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Renamed the Library toolbar bulk action label from `Download results` to `Bulk Download`. Validation: `pnpm check` and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Stopped download completion and delete-download flows from reloading the whole Library product list and losing visible list context. The cause was terminal `workDownload`/`bulkWorkDownload` job events and `delete_work_download` success calling `loadProducts()`, which replaced the product array from page zero. The frontend now patches affected rows in place from job/command results, while `dm-library`/Tauri bulk job output includes per-work success records with local paths so bulk completion can update rows without a full reload. Updated the unified product-list design note. Validation: `cargo fmt --all`, `cargo test -p dm-library`, `cargo test -p dlsite-manager`, `cargo check --workspace`, `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Added process-local active download reservations so overlapping single/bulk download requests cannot claim the same work twice. Bulk preview and queueing now treat already-downloaded and already-queued/downloading matches as no-op skips, report both skip counts in the confirmation/audit/job metadata, and pass only currently reserved work IDs into `dm-library`; duplicate single-work requests create a short no-op job instead of starting another transfer. The Library bulk button no longer globally blocks while another bulk job is active, because overlap is handled per work ID. `dm-library` bulk download/preview can now be constrained to explicit work IDs. Updated download/background-job design notes. Validation: targeted `cargo test -p dm-library bulk_download_limits_to_supplied_work_ids`, `cargo test -p dlsite-manager download_reservations`, `cargo check -p dlsite-manager`, `cargo test -p dm-library`, `cargo test -p dlsite-manager`, `cargo check --workspace`, `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Added a bulk-download preview before queueing downloads. `dm-library` can now select the same filtered bulk work set, resolve each DLsite download plan, probe first-byte stream metadata for expected sizes, and return selected/checked/skipped counts plus expected bytes without writing files. Tauri exposes `preview_bulk_work_download`, audits preview success/failure, and the Library button now shows a planning state plus a confirmation alert with product count and expected total bytes before starting `bulkWorkDownload`. Updated download/background-job design notes. Validation: `cargo fmt --all`, `cargo test -p dm-library`, `cargo test -p dlsite-manager`, `cargo check -p dlsite-manager`, `cargo check --workspace`, `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Added first-cut bulk download for the Library results. `dm-library` now owns sequential cache-query bulk download orchestration over the existing single-work downloader, skips already-downloaded works by default, records per-work failures while continuing later works, and reports structured summaries. Tauri exposes a thin `bulkWorkDownload` job command with audit details, and the Library toolbar adds a confirmed `Download results` action for the current filters/search/sort. Updated download/background-job design notes. Validation: `cargo fmt --all`, `cargo test -p dm-library`, `cargo test -p dlsite-manager`, `cargo check -p dlsite-manager`, `pnpm check`, and `pnpm build` passed. Did not restart or stop the already-running dev process per user preference.
- Hid per-file metadata probing from visible work-download status. Tauri now ignores `dm-download::DownloadPhase::ProbingMetadata` for work-download job phases so split downloads no longer flash `Checking file` between aggregate `Downloading N%` updates; the frontend also defensively avoids the old `Checking file` label for any stale `probingDownload` snapshot. Updated the background-job design note. Validation: `cargo fmt --all`, `cargo test -p dlsite-manager`, `cargo check --workspace`, `cargo test -p dm-download`, `pnpm check`, `pnpm build`, and `git diff --check` passed. The env-enabled `dm-download` live test also ran and passed. Did not restart or stop the already-running dev process per user preference.
- Fixed work-download progress for multi-file/split products and decompression visibility. `dm-download` now probes all planned files before streaming, emits aggregate work-level byte progress across all files, and emits `Unpacking` before recognized archive extraction; the frontend renders that phase as `Decompressing` in both Activity and row actions. Updated download/background-job design notes. Validation: `cargo fmt --all`, `cargo test -p dm-download`, `cargo test -p dm-library`, `cargo test -p dlsite-manager`, `cargo check --workspace`, `pnpm check`, `pnpm build`, and `git diff --check` passed. The env-enabled `dm-download` live test also ran and passed. Did not restart or stop the already-running dev process per user preference.
- Fixed Activity panel scrolling. The Activity view now uses a bounded grid, Jobs and Audit panels are flex columns, and the Jobs/Audit lists scroll independently inside their panels instead of stretching the whole screen. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Removed the account editor enabled checkbox. New accounts now default to enabled, while edits preserve an existing account's enabled/disabled state; source availability remains controlled by the row-level enabled/disabled action. Cleaned up the now-unused checkbox CSS. Validation: `cargo fmt --all`, `cargo test -p dlsite-manager`, `cargo check -p dlsite-manager`, `pnpm check`, and `pnpm build` passed. Did not restart or stop the already-running dev process per user preference.
- Removed the GUI remember-password option. Account save commands now always save/update credentials through the app-local vault, the Accounts form only exposes account enabled/disabled as a checkbox, and the credential design note records that remembered credentials are mandatory in the GUI. Validation: `cargo fmt --all`, `cargo test -p dlsite-manager`, `cargo check -p dlsite-manager`, `pnpm check`, and `pnpm build` passed. Did not restart or stop the already-running dev process per user preference.
- Replaced the native keychain credential path with an OS-free app-local vault. `dm-credentials` now stores remembered passwords in a caller-selected JSON vault file with private Unix file/directory permissions and deterministic local tests; platform keychain dependencies and the env-gated native keychain test were removed. Tauri initializes the vault at `app_data_dir/credentials/vault.json`, and account DTOs report `Credential: Saved` only when the current vault can actually load the referenced password. Updated credential design notes and the rewrite milestone TODO to record the app-local vault policy. Existing accounts from the keychain-backed experiment may need their credential updated once. Validation: `cargo fmt --all`, `cargo test -p dm-credentials`, `cargo test -p dm-library`, `cargo test -p dlsite-manager`, `cargo check --workspace`, `pnpm check`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Added a file-backed audit log first cut. New `dm-audit` writes sanitized append-only `audit-YYYY-MM-DD.jsonl` files under Tauri's app log directory, while Tauri initializes JSON runtime tracing through `tracing`, `tracing-subscriber`, and `tracing-appender`. The Tauri layer records key operation queue/success/failure/cancel outcomes, exposes audit event/list/open-log-dir commands, and Activity now shows recent audit events plus an Open folder action. Added the audit log design note. Validation: `cargo fmt --all`, `cargo test -p dm-audit`, `cargo check -p dlsite-manager`, `cargo test -p dlsite-manager`, `cargo check --workspace`, `pnpm check`, `pnpm build`, `pnpm tauri build --debug`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Added single-work download lifecycle row actions. `dm-storage` can clear a work download record transactionally; `dm-library` can safely delete downloaded/staging paths under configured roots and supports staged re-download replacement; Tauri exposes `delete_work_download` and `start_work_download.replace_existing`; the Library row menu now offers archive-only download, confirmed re-download, and confirmed delete download. Updated the download boundary design note. Validation: `cargo fmt --all`, `cargo test -p dm-storage product_list_includes_download_state`, `cargo test -p dm-library`, `cargo check -p dlsite-manager`, `pnpm check`, `pnpm build`, `pnpm tauri build --debug`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Replaced frontend direct opener use for downloaded works with a guarded Tauri command. `open_work_download` now accepts a work ID, reads the persisted download path from storage, validates the resolved path under configured library/staging roots, and opens it from Rust via the native opener; the frontend no longer needs `opener:allow-open-path`. Updated the download boundary design note. Validation: `cargo fmt --all`, `cargo test -p dlsite-manager path_root_check`, `cargo check -p dlsite-manager`, `pnpm check`, `pnpm build`, `pnpm tauri build --debug`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Granted the Tauri opener capability needed by the Library row `Open` action. `src-tauri/capabilities/default.json` now includes `opener:allow-open-path` so downloaded local work folders can be opened through `@tauri-apps/plugin-opener`. Validation: `cargo check -p dlsite-manager`, `pnpm tauri build --debug`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Stabilized the Library list during active downloads. Tauri now coalesces high-volume work-download byte progress into roughly one frontend job event per second while keeping phase/terminal updates immediate; the Library scroll container now uses a content-independent flex basis, stable scrollbar gutter, and disabled scroll anchoring on rows. Updated the background-job design note with the one-second download progress cadence. Validation: `cargo fmt --all`, `cargo test -p dlsite-manager work_download_progress_throttle`, `cargo check -p dlsite-manager`, `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Added tooltip help and known DLsite work-type labels for Library classification chips. The frontend now expands codes such as `SLN` to readable labels like `Simulation`, assigns the correct product-family tone, and gives age chips hover help. `dm-storage` also recognizes additional exact DLsite work-type codes when grouping cached products, with `SLN` covered by the game filter. Validation: `cargo fmt --all`, `cargo test -p dm-storage`, `cargo check -p dlsite-manager`, `pnpm check`, `pnpm build`, `cargo test -p dm-library`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Replaced native browser help for Library classification chips with an app-styled tooltip and rewrote the copy to lead with human product vocabulary, e.g. `Utility: Utility tool or app. DLsite code TOL.` Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Reclassified DLsite voice comic (`VCM`) as part of the image/comic product filter while giving it a dedicated sky-blue card/chip tone in the Library UI. Validation: `cargo fmt --all`, `cargo test -p dm-storage`, `cargo check -p dlsite-manager`, `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Added the first single-work GUI download path. `dm-storage` now persists per-work download state, `dm-library` selects an enabled owning account and moves successful downloads from staging to the library folder, Tauri exposes a `workDownload` job, and Library row actions now start downloads, show active progress, retry failed/cancelled rows, and open downloaded paths. `dm-download` now reuses already-finalized files when their expected size matches, improving retry/resume behavior. Validation: `cargo fmt --all`, `cargo test -p dm-storage`, `cargo test -p dm-library`, `cargo test -p dm-download --lib`, `cargo check -p dlsite-manager`, `cargo check --workspace`, `pnpm check`, `pnpm build`, and `git diff --check` passed. `cargo test -p dm-download` was also run and its env-enabled live test failed with DLsite returning HTTP 302 for the pinned serial page; the crate unit tests passed. Did not restart or stop the already-running dev process per user preference.
- Re-ran `cargo test -p dm-download` after the live download fixture env was updated to a currently downloadable non-serial work. The full crate test suite, including the env-enabled live download test, passed. No code changes.

## 2026-05-10

- Created `docs/todos/2026-05-10.00.add-generic-background-job-system.md` to track the proposed generic background job system. The plan covers a `dm-jobs` crate, cooperative cancellation, snapshots, bounded logs, generic Tauri job commands/events, account-sync migration, frontend job state, observability rules, and later download/archive integration. Validation: documentation-only change; inspected the generated TODO content, no code validation run.
- Added `docs/designs/2026-05-10.00-background-job-system.md` and the first `crates/dm-jobs` implementation. `dm-jobs` now owns process-local job lifecycle state, snapshots, generic events, bounded logs, cooperative cancellation, and finished-job cleanup without depending on DLsite/storage/Tauri code. `dm-library` now reuses the shared cancellation token through a public re-export. Validation: `cargo fmt --all`, `cargo test -p dm-jobs -p dm-library`, `cargo test --workspace`, `cargo check --workspace`, and `git diff --check` passed. The workspace test run included env-enabled live tests.
- Wired account sync through the generic background job system. `src-tauri` now owns a `JobManager`, forwards `dm-job-event`, exposes job start/list/get/cancel/log/clear commands, and starts account sync jobs that call `dm-library` with job progress and cancellation. The Products UI now queues sync jobs, renders active/recent job activity, supports cancellation, and refreshes account/product cache views when sync jobs finish. Validation: `cargo fmt --all`, `cargo test --workspace`, `cargo check --workspace`, `pnpm check`, `pnpm build`, `pnpm tauri dev`, and `git diff --check` passed. The workspace test run included env-enabled live tests.
- Fixed account sync handling for DLsite `content/works` subset responses. `dm-library` now treats missing work-detail rows as placeholder cached works keyed by the purchased work ID instead of failing the whole sync with `MissingWorkDetails`; sync reports include `missing_detail_count`, and Tauri job output/logs surface the count. Updated the product-list design note to record the placeholder behavior. Validation: `cargo fmt --all`, `cargo test -p dm-library -p dm-storage -p dm-jobs`, `cargo check --workspace`, `pnpm check`, and `git diff --check` passed.
- Added age-category filtering to the cached product list. `dm-storage` now supports optional filters for DLsite `all`, `r15`, and `r18` age categories, the Tauri list-products DTO forwards the filter, and the Products toolbar has an explicit `Any age` unfiltered state plus `All ages`, `R-15`, and `R-18` category filters. Validation: `cargo fmt --all`, `cargo test -p dm-storage`, `cargo check -p dlsite-manager`, `cargo check --workspace`, `pnpm check`, `pnpm build`, `pnpm tauri dev`, and `git diff --check` passed.
- Split the first GUI into dedicated Products, Accounts, Activity, and Settings views while keeping the existing CSS styling approach. Products now uses the full workspace width for the cached library list, Accounts owns source/account management, and Activity owns background job status/cancellation. Updated the unified product-list design note to reflect the dedicated screens. Validation: `pnpm check`, `pnpm build`, `cargo check -p dlsite-manager`, `pnpm tauri dev`, and `git diff --check` passed. The first Tauri smoke attempt found a stale repo-local dev process holding port 1420; stopping it and rerunning succeeded.
- Converted the current CSS-only GUI to a dark default theme. The Svelte page now uses neutral dark surfaces, muted text, green-accented primary actions/focus states, dark form controls, and dark product/account/job rows. The design note records that Tailwind migration remains a later separate slice. Validation: `cargo check -p dlsite-manager`, `pnpm check`, `pnpm build`, `pnpm tauri dev`, and `git diff --check` passed.
- Moved Activity out of the main sidebar navigation group and pinned it to the bottom utility area of the menu. The product-list view is now labeled Library, and the Reload/Sync actions remain scoped to that Library page. The design note now records Library, Accounts, and Settings as the main group with Activity separated for job/status monitoring. Validation: `cargo check -p dlsite-manager`, `pnpm check`, `pnpm build`, `pnpm tauri dev`, and `git diff --check` passed.
- Removed the global workspace-header action button area so page controls are no longer detached from their content. Library now keeps Search, Reload, and Sync in the library toolbar; Accounts keeps New/Reload/Sync controls in account panels; Activity keeps Reload/Clear in its job panel; Settings keeps Reload in the settings panel. Updated the product-list design note to record local page controls. Validation: `cargo check -p dlsite-manager`, `pnpm check`, `pnpm build`, `pnpm tauri dev`, and `git diff --check` passed. The Tauri smoke first found a stale repo-local dev process on port 1420; stopping it and rerunning succeeded.
- Captured the agreed Library product-card redesign in `docs/designs/2026-05-10.01-library-product-card.md`. The design keeps maker and source-credit rows together in one metadata block, groups v3 `raw_json.tags` credits by role (`CV`, `Illust`, `Scenario`, `Creator`, `Music`, `Other`), reserves chips for classification/status, and defers functional download/serial actions until the backend exposes those states. Validation: documentation-only design capture; no code validation run.
- Extended the Library product-card design with color semantics. The left belt and type chip are product-type only; audio/voice is yellow, video is pink, games are purple/violet, CG/manga/PDF/reading material is green, and unknown/other is gray. Age chips are separate dimmed green/yellow/red for all-ages/R-15/R-18. Validation: documentation-only design update; no code validation run.
- Implemented the first Library product-card redesign. `dm-storage` now derives grouped source-credit metadata from cached v3 `raw_json.tags`, Tauri forwards the groups to the frontend, and the Library list renders square thumbnails, product-type belts/chips, age chips, copyable work IDs, maker/credit rows with native hover tooltips, owner tags, and disabled placeholder row actions for the later download-status slice. Validation: `cargo fmt --all`, `cargo test -p dm-storage`, `cargo check -p dlsite-manager`, `pnpm check`, `pnpm build`, `cargo test --workspace`, `git diff --check`, and `pnpm tauri dev` smoke passed; the smoke was stopped after the app launched.
- Tightened the Library product-card metadata grid spacing. The maker/credit rows now use responsive CSS variables for metadata column gaps, label width, and label/value gaps so the grid compacts at narrower widths without changing the data contract. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed.
- Constrained the Library product-card metadata block width after wide-screen review showed the second credit column drifting too far right. The maker/source-credit grid now stays left-aligned with a responsive max width on large screens and falls back to full width on narrower layouts. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed.
- Replaced the inline page status line with a frontend toast stack. Success/info/error feedback now appears as fixed bottom-right popup notifications with auto-dismiss, manual dismiss, and alert semantics for errors; sync-all sequencing no longer depends on a rendered error string. Validation: `pnpm check`, `pnpm build`, `git diff --check`, and `pnpm tauri dev` smoke passed. The first smoke attempt found a stale repo-local dev process on port 1420; stopping it and rerunning succeeded.
- Replaced the toast close button text with an icon-only SVG close control while preserving the accessible dismiss label. Validation: `pnpm check` and `pnpm build` passed.
- Added explicit labels for Library product-card tag and ownership rows. Type/age chips now live under a `Tags` field, account-owner chips live under an `Owned by` field, and these labeled chip rows are vertically centered with a slightly wider shared label column for responsive layouts. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed.
- Constrained Library scrolling to the product list area and stabilized product-row layout. The app shell now uses a fixed viewport grid, the Library panel is a flex column, toolbar/count header stay fixed in the panel, the product table owns vertical scrolling, and product cards use equal row heights with clipped metadata so rows do not overlap when labeled fields grow. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Made product-card credit rendering deterministic. `dm-storage` now sorts credit tags, folds unknown `*_by` source-credit classes into `Other`, and the Library UI always renders the full known credit field set (`Maker`, `CV`, `Illust`, `Scenario`, `Creator`, `Music`, `Other`) with muted `-` placeholders for missing values. Updated the product-card design note to record the fixed field contract. Validation: `cargo test -p dm-storage`, `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Made Library product-card credit fields copyable. Non-missing credit rows are accessible buttons that copy the displayed value to the clipboard and emit the existing toast notification; missing `-` rows stay disabled. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Redesigned the Accounts screen as source management. The account list is now primary, with summary counts, selected-row styling, explicit enabled/disabled pills, sync/credential/last-sync metadata, and a secondary add/edit detail panel. Updated the unified product-list/account design note. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Reshaped account source rows into taller cards matching the account-management sketch. The enabled/disabled state is now a top-left toggle badge, identity sits as the left block, sync metadata renders as a right-side label/value stack, and row actions are limited to sync/cancel until account removal is designed. Updated the account design note. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Tightened account source rows after visual review showed the taller card layout felt sparse and disconnected. Account rows now use a compact shared grid with smaller type, a row-level enabled toggle, identity, three metadata cells, and a right-aligned sync action. Updated the account design note. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Realigned account source rows to the clarified target layout: enabled/disabled toggle on its own top line, identity on the left, metadata as a right-side label/value stack, and actions below the metadata. Added row actions for sync/cancel, update credential via the existing account editor, and a disabled Remove placeholder until account deletion is implemented. Updated the account design note. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Improved Settings path management. The settings UI now explains library vs download staging semantics, defaults the download staging folder to the system Downloads directory when unset, and uses Tauri's dialog plugin for directory selection. Updated the storage design note and Tauri dialog capability. Validation: `cargo fmt --all`, `pnpm check`, `cargo check -p dlsite-manager`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Hid missing-detail placeholder works from the Library product list while preserving their cache and ownership rows. `dm-storage` now filters `raw_json.detail_status = "missing_from_content_works"` from product list queries, and `dm-library` tests keep the sync report/cache behavior while expecting only detailed products in the visible list. Updated the unified product-list design note. Validation: `cargo fmt --all`, `cargo test -p dm-storage`, `cargo test -p dm-library`, `cargo check -p dlsite-manager`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Switched cached Library product images from DLsite `work_files.sam` to `work_files.main`. `dm-api` already parsed both values; `dm-library` now stores the main image URL in `thumbnail_url`, with a regression assertion in the account sync test. Validation: `cargo fmt --all`, `cargo test -p dm-library`, `cargo check -p dlsite-manager`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Added a Library product image preview. Product thumbnails with image URLs are now clickable buttons that open a large modal preview using the cached main image, with title/work ID context, backdrop close, close icon, and Escape handling. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Hardened the Library product query contract for later bulk actions. `dm-storage` now supports a storage-backed product type group filter (`audio`, `video`, `game`, `image`, `other`) and searches cached DLsite tag/credit names from `works.raw_json.tags` in addition to work ID, title, and maker. Tauri forwards the new filter, and the Library toolbar exposes an `Any type` selector. Updated the unified product-list design note. Validation: `cargo fmt --all`, `cargo test -p dm-storage`, `cargo test -p dm-library`, `cargo check -p dlsite-manager`, `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Started the frontend refactor with a behavior-preserving model extraction. Moved frontend DTO/view types from `src/routes/+page.svelte` to `src/lib/model/types.ts` and static URLs/filter/product-type metadata to `src/lib/model/constants.ts`; the page now imports those modules while retaining state, markup, and helpers for the next slices. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Continued frontend Phase 1 by moving generic formatting helpers into `src/lib/utils/format.ts`: byte labels, bulk expected-byte labels, text variant labels, detail placeholders/dates, download status labels, nullable strings, error messages, and app-info display values. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Continued frontend Phase 1 by moving product-domain helpers into `src/lib/utils/products.ts`: DLsite product-type mapping/fallbacks, age labels/tooltips, credit-field rows, credit tooltip text, and detail tag filtering. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Continued frontend Phase 1 by moving pure account display helpers into `src/lib/utils/accounts.ts`: login, credential, enabled, last-sync labels, and enabled/credentialed counts. Job-aware account status/count helpers remain local for the next job utility slice. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Continued frontend Phase 1 by moving pure job/audit/download-queue helpers into `src/lib/utils/jobs.ts`: job upserts, status/phase labels, progress text, output/metadata parsing, bulk-download result parsing, active detail text, audit labels, and queue progress helpers. Stateful selectors that depend on page-owned arrays remain local for the later component/controller split. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Started frontend Phase 2 by extracting `src/lib/components/ToastStack.svelte`. Toast state and timers remain in `+page.svelte`, while notification markup and scoped styles now live in a reusable component. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Continued frontend Phase 2 by extracting `src/lib/components/ConfirmationDialog.svelte`. Generic confirmation state remains in `+page.svelte`, while overlay markup/buttons/styles are now reusable and scoped. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Added a small frontend UI primitive layer under `src/lib/components/ui`: `Button.svelte`, `TextInput.svelte`, and `Field.svelte`. Applied these primitives to the Settings page controls only, keeping page-specific buttons local until their owning components are extracted. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Recorded owner confirmation that implemented v3 functionality is good. Updated GitHub PR #37 and the public `v3 rewrite` milestone description to reflect confirmed implemented features; closed confirmed issues #4, #11, #30, #31, #32, and #33 with implementation notes. Left #35 open for the PR merge/release path and left #18/#19/#20/#21/#22 open for tags/hidden/search/category follow-up or explicit deferral. Validation: tracking-only change; `git diff --check` passed.

## 2026-05-09

- Captured the unified multi-account product-list design in `docs/designs/2026-05-09.00-unified-product-list-and-accounts.md`. The design treats DLsite accounts as ownership sources under one virtual library, keeps list rendering cache-backed, defers serial/session-sensitive storage, and sets the next implementation slice for account/work ownership storage plus a `dm-library` orchestration crate. Validation: documentation-only change; no code validation run.
- Added `crates/dm-credentials` for remembered account passwords outside SQLite. The crate defines credential references, a `CredentialStore` trait, a native OS credential-store implementation through `keyring-core` plus target-native store crates, an in-memory test implementation, and an optional env-gated native keychain test. Updated the unified product-list design and milestone TODO so account rows store only non-secret `credential_ref` values. Validation: `cargo fmt --all`, `cargo test -p dm-credentials`, `cargo tree -p dm-credentials --depth 2`, and `cargo check --workspace` passed.
- Added the unified product-list storage cache in `dm-storage`: migrations for `accounts`, `works`, `account_works`, and `sync_runs`; transactional repository APIs for account metadata, sync commits/failures, and cached list queries; and tests for account CRUD, rollback, duplicate ownership collapse, disabled-account filtering, stale ownership, failed sync records, search, and sort. Updated storage/product-list design notes and the milestone TODO. Validation: `cargo fmt --all`, `cargo test -p dm-storage`, and `cargo check --workspace` passed.
- Added `crates/dm-library` as the first account/product-list orchestration layer. It wraps `dm-storage` and `dm-credentials` for account save/list/password-reference behavior, exposes cached product-list queries, defines cancellable/progress-emitting sync requests, maps `dm-api` purchases/works into storage cache rows, records sync success/failure/cancellation, and provides a `DlsiteSyncSource` adapter. `dm-storage` also gained explicit cancelled sync-run recording. Validation: `cargo fmt --all`, `cargo test -p dm-storage -p dm-library`, `cargo tree -p dm-library --depth 2`, `cargo check --workspace`, and `git diff --check` passed.
- Added the first account/product Tauri integration. `src-tauri` now initializes `dm-library` with native `dm-credentials` when available, falls back to in-memory credentials if native storage is unavailable, exposes thin settings/account/product/sync commands, and emits sync progress events. The Svelte page now defaults to Products, shows cached unified products, includes account source management, and keeps settings as a secondary view. Validation: `cargo check -p dlsite-manager`, `cargo test -p dm-storage -p dm-library`, `cargo check --workspace`, `pnpm check`, `pnpm build`, `pnpm tauri dev`, and `git diff --check` passed.

## 2026-05-07

- Created `docs/todos/2026-05-07.00.set-up-rewrite-milestones.md` to track the staged rewrite plan: DLsite API v3 crate, download/decompression crate boundary, SQLite storage crate, and final Tauri GUI integration. Validation: inspected generated TODO content; no code validation run because this was documentation-only planning.
- Captured the agreed first-slice API crate design in `docs/designs/2026-05-07.00-dlsite-api-v3-surface.md`. The design keeps `dm-api` v3-first, owns auth/session and authenticated byte streams, delays split/download manifest contracts until live behavior is observed, and requires env-gated live tests. Validation: documentation-only change; no code validation run.
- Added the initial `crates/dm-api` Rust crate and root Cargo workspace with resolver `3`. The crate now covers v3 login/session import/export, content count, sales, works lookup with auto chunking, conservative download redirect resolution, authenticated direct download streams, a raw download probe, env-gated live tests, and `crates/dm-api/.env.example`. Live DTO handling was adjusted for observed nullable `regist_date`, `genre_ids`, and `tags`. Added `/target` to `.gitignore`. Validation: `cargo fmt --all`, `cargo test -p dm-api`, and `cargo test --workspace` passed.
- Updated `docs/todos/2026-05-07.00.set-up-rewrite-milestones.md` to `Partially Taken`, marking the API env/test harness criterion complete while leaving full download API discovery, download/decompression, storage, and GUI milestones open. Validation: documentation-only TODO update after the workspace tests had passed.
- Updated `dm-api` to model `content/count` metadata: `production`, `page_limit`, and `concurrency`. The client now caches `page_limit` as the `content/works` batch limit during session validation and explicit count calls, while retaining header/body batch-limit fallback detection. Validation: `cargo fmt --all` and `cargo test -p dm-api` passed, including env-enabled live tests.
- Strengthened `dm-api` download and live-test coverage using pinned direct, split, and serial-required work IDs. Added `DownloadProbe`, explicit byte ranges for safe one-byte stream checks, manual redirect following for direct download streams, raw GET probing for redirect pages, and diagnostics for rejected live `content/works` chunks. Observed that split redirects can use `/home/download/split`, direct stream URLs can redirect again before the archive response, and `content/works` may return a subset of requested IDs. Fixed one malformed control sequence in the local ignored `.env` batch fixture. Validation: `cargo fmt --all` and `cargo test -p dm-api` passed with env-enabled live tests and the 1223-ID batch fixture.
- Probed split and serial-required follow-up pages and added typed parsing helpers in `dm-api`. Split pages now parse numbered part stream requests from `/home/download/=/number/{N}/product_id/{WORK_ID}.html`; serial-required pages now parse the normal direct download link from `/home/download/=/product_id/{WORK_ID}.html`. Added `crates/dm-api/examples/probe_download.rs` as a sanitized live probe tool. Validation: `cargo fmt --all`, `cargo test -p dm-api`, and `cargo run -p dm-api --example probe_download` passed.
- Added serial-number extraction for serial-required pages. `dm-api` now parses the observed `シリアル番号` table into `SerialNumber` label/value pairs and redacts serial values in `Debug`; the sanitized probe example reports counts and labels without printing serial values. Validation: `cargo fmt --all`, `cargo test -p dm-api`, and `cargo run -p dm-api --example probe_download | rg 'case=serial|serial numbers=|serial redacted values=|serial download url='` passed.
- Added unified `DownloadPlan` generation to `dm-api`. The plan normalizes direct, split, and serial-required downloads into `DownloadFile` entries plus optional serial-number metadata; serial-required works use the same `Direct` file kind as normal direct works. Optional serial-page probing treats an observed HTTP 500 for non-serial works as no serial page. Validation: `cargo fmt --all`, `cargo test -p dm-api`, and `cargo run -p dm-api --example probe_download | rg 'case=|download plan:|plan file|serial labels=|serial values='` passed.
- Strengthened download proof around the unified `DownloadPlan` surface. Live tests now open every planned file as an authenticated first-byte ranged stream and assert that bytes are returned, covering the pinned direct, split, and serial-required cases. The sanitized probe example now prints per-plan stream status, content length, content range, and first-chunk status. Validation: `cargo fmt --all`, `cargo test -p dm-api`, and `cargo run -p dm-api --example probe_download | rg 'case=|download plan:|plan file|plan stream|plan first_chunk|serial labels=|serial values='` passed.
- Inspected the legacy download and extraction implementation in `../dlsite-manager` read-only and documented the rewrite boundary in `docs/designs/2026-05-07.01-download-and-archive-boundary.md`. Added workspace crates `crates/dm-download` and `crates/dm-archive`; `dm-archive` now classifies single ZIP and legacy first-EXE split archive sets with unit tests, while `dm-download` contains initial job request, progress, cancellation, error, and stream metadata helper types. Observed v3 final stream URLs expose a `/file/{filename}/` segment and ranged responses expose total size through `Content-Range`. Validation: `cargo fmt --all`, `cargo test -p dm-download -p dm-archive`, `cargo run -p dm-api --example probe_download | rg 'case=|plan stream|plan first_chunk|download plan:'`, and `cargo test --workspace` passed, including env-enabled `dm-api` live tests.
- Added the first `dm-download` stream-to-file writer. The writer stages files under `.dm-download`, resumes from existing staging files, retries ranged streams from the current byte offset, validates filenames before joining paths, refuses finalized-target overwrites, preserves staging files on cancellation, and exposes a `DlsiteDownloadSource` adapter over `dm-api` streams. Validation: `cargo fmt --all`, `cargo test -p dm-download`, and `cargo test --workspace` passed.
- Added `dm-download` plan-level orchestration. `download_work_files` now verifies the work ID against `dm-api::DownloadPlan`, probes each planned file for final URL and `Content-Range` metadata, derives filenames/sizes, and downloads files under `{target_root}/{work_id}` through the staged writer. Validation: `cargo fmt --all`, `cargo test -p dm-download`, and `cargo test --workspace` passed.
- Added env-gated live verification for `dm-download` and documented required values in `crates/dm-download/.env.example`. The live test downloads one pinned work through `download_work_files` into a temporary directory after checking probed total size against `DMSITE_DOWNLOAD_TEST_MAX_TOTAL_BYTES`. Validation: `cargo fmt --all`, `cargo test -p dm-download`, `DMSITE_DOWNLOAD_TEST_LIVE=1 DMSITE_DOWNLOAD_TEST_MAX_TOTAL_BYTES=1000000 cargo test -p dm-download --test live -- --nocapture`, and `cargo test --workspace` passed.
- Updated `dm-api` optional serial-page probing after live validation observed HTTP 302 for a non-serial direct work where HTTP 500 had previously been observed. Optional serial probing now treats both 500 and 3xx as no serial page for already-direct downloads. Validation included the workspace test run above.
- Added deterministic ZIP extraction to `dm-archive` for `SingleZip` plans. Extraction now uses a generated staging directory, rejects unsafe archive entry paths, optionally flattens one wrapper directory, refuses output overwrites, removes source ZIPs by default, and cleans staging directories on success/error. Validation: `cargo fmt --all`, `cargo test -p dm-archive`, and `cargo test --workspace` passed.
- Wired `dm-download` archive handoff for `UnpackPolicy::UnpackWhenRecognized`. Completed downloads now call `dm-archive` for supported `SingleZip` sets, while `KeepArchives` and currently unsupported legacy split-RAR sets remain untouched. Validation: `cargo fmt --all`, `cargo test -p dm-download`, and `cargo test --workspace` passed.
- Added repo-local real-download tooling for manual live artifact inspection. `.dlsite-downloads/` is now gitignored, and `crates/dm-download/examples/download_work.rs` downloads one or more env-configured works there with a per-work size guard and optional unpacking. Observed `DMSITE_DOWNLOAD_WORK_ID=RJ296395` returned HTTP 402 Payment Required for the authenticated account; overriding to the pinned serial work `VJ01001165` downloaded `VJ01001165.zip` at 167,790 bytes under `.dlsite-downloads`. Validation: `cargo fmt --all`, `cargo check -p dm-download --example download_work`, `DMSITE_DOWNLOAD_WORK_ID=VJ01001165 DMSITE_DOWNLOAD_MAX_TOTAL_BYTES=1000000 DMSITE_DOWNLOAD_UNPACK=0 cargo run -p dm-download --example download_work`, and `git check-ignore -v .dlsite-downloads/VJ01001165/VJ01001165.zip` passed.
- Added legacy split-RAR extraction through `unrar-ng = 0.7.6`, after checking current crate availability with `cargo search`/`cargo info`. `dm-archive` now handles `LegacySplitRar` by temporarily renaming the first `.exe` part to `.rar`, validating listed entry paths, extracting through staging, restoring the first part on error, and removing source parts after success. `dm-download` now hands `LegacySplitRar` plans to `dm-archive` for `UnpackWhenRecognized`, and `crates/dm-archive/.env.example` documents an env-gated real split-RAR fixture test. Validation: `cargo fmt --all`, `cargo test -p dm-archive`, and `cargo test -p dm-download` passed.
- Updated direct Rust dependencies after checking current crate versions: `reqwest 0.13.3`, `reqwest_cookie_store 0.10.0`, `cookie_store 0.22.1`, `thiserror 2.0.18`, `tokio 1.52.2`, `zip 2.4.2`, and related direct dependencies. `reqwest` now enables explicit `form` and `query` features required by 0.13. Validation: `cargo check --workspace`, `cargo test -p dm-api`, `cargo test -p dm-download`, and `cargo test -p dm-archive` passed, including env-enabled `dm-api` and `dm-download` live tests.
- Verified the replacement real download fixture `RJ257630`. With `DMSITE_DOWNLOAD_MAX_TOTAL_BYTES=262144000` and `DMSITE_DOWNLOAD_UNPACK=1`, the example downloaded `RJ257630.zip` at 166.86 MiB into `.dlsite-downloads/RJ257630`, extracted two top-level items, and removed the ZIP source archive. `RJ296365` is not a reliable fixture because DLsite can refuse it after a download limit is reached despite account rights. Validation: `git check-ignore -v .dlsite-downloads/RJ257630` confirmed the payload directory is ignored.
- Verified the real split-RAR fixture `RJ01105050`. Ignored local `.env` files now use `RJ01105050` for the split API/download/archive fixture settings; `dm-download` downloaded `RJ01105050.part1.exe` at 3,221,225,472 bytes and `RJ01105050.part2.rar` at 256,810,543 bytes into `.dlsite-downloads/RJ01105050` with unpack disabled so the fixture remains reusable. Adjusted the archive live test to resolve relative fixture paths from the repo root. Validation: `cargo run -p dm-download --example download_work`, `git check-ignore -v .dlsite-downloads/RJ01105050/RJ01105050.part1.exe .dlsite-downloads/RJ01105050/RJ01105050.part2.rar`, and `cargo test -p dm-archive --test live_legacy_split_rar -- --nocapture` passed.
- Added the first small `dm-storage` cut. The crate uses SQLite through `sqlx 0.9.0-alpha.1` with SQLx embedded migrations, opens file-backed or in-memory databases, and exposes a `WriteTransaction` wrapper so future write APIs have an explicit transaction boundary. No domain tables were added; schema should grow only with feature work. Validation: `cargo test -p dm-storage` and `cargo test --workspace` passed.
- Added the first GUI-facing settings slice. `dm-storage` now has an `app_settings` migration plus transactional get/save APIs for library and download roots; Tauri initializes storage in the app data directory and exposes thin `get_settings`/`save_settings` commands; the Svelte start page is now a compact settings screen. Added `@types/node` and removed the stale Vite `@ts-expect-error` so frontend typecheck is warning-free. Validation: `cargo test -p dm-storage`, `cargo check -p dlsite-manager`, `pnpm check`, `pnpm build`, and `cargo test --workspace` passed.

## 2026-05-12

- Clarified remaining v3 GitHub tracking after owner confirmation. Closed #22 because click-to-copy plus paste into Library search is accepted as sufficient; kept #19 open because its body tracks searchable/excludable local-only or `Not Owned` metadata, not generic cached tag search. Updated PR #37, the public `v3 rewrite` milestone, and local v3 TODO trackers to remove stale click-to-search wording. Validation: tracking/documentation-only change; `git diff --check` passed.
- Recorded owner confirmation that the first v3 preview packaging/release validation path has been exercised and works well. Updated local v3 TODO trackers, PR #37, and the public `v3 rewrite` milestone so packaging validation is no longer listed as a preview blocker. Validation: tracking/documentation-only change; `git diff --check` passed.
- Prepared the first v3 release-candidate metadata as `3.0.0-rc.1`. Updated `package.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`, internal crate manifests, and `Cargo.lock`; also replaced scaffold package metadata with the project description and author. Marked the v3 readiness and rewrite milestone TODOs complete with #18/#19/#20/#21 deferred beyond RC1, removed those follow-up issues from the public `v3 rewrite` milestone, and updated PR #37/milestone text. Validation: `cargo check --workspace`, `pnpm check`, `pnpm tauri build`, and `git diff --check` passed. The build produced `target/release/bundle/macos/dlsite-manager.app` and `target/release/bundle/dmg/dlsite-manager_3.0.0-rc.1_aarch64.dmg`.
- Published the GitHub prerelease `v3.0.0-rc.1` from the pushed `rework/v3` branch and attached the macOS DMG artifact. The release is marked as a prerelease and documents confirmed validation plus #18/#19/#20/#21 deferrals. Validation: `gh release create` completed and returned the release URL.
- Implemented app-owned custom tags for products. `dm-storage` now has a `work_custom_tags` migration, transactional replacement writes, custom tag facets, search/include/exclude query filters, and product/detail projections; `dm-library` exposes a thin update method; Tauri exposes `set_product_custom_tags` plus updated list/bulk query DTOs; and the Library/detail UI can add/remove/copy custom tags, display them on rows, and include/exclude them from filters. Updated the unified product-list design note and local TODO trackers. Validation so far: `cargo fmt --all`, targeted `cargo test -p dm-storage product_custom_tags_are_searchable_filterable_and_excludable`, `cargo test -p dm-storage`, `cargo check -p dlsite-manager`, and `pnpm check` passed. Did not restart or stop the already-running dev process per user preference.
- Reused the existing product chip styling for custom tags in the product detail panel and reduced the remove icon sizing/padding so custom tags align with other chips. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Applied semantic color theming to Library age/type filter chips. Age filters now use muted all-ages/R-15/R-18 tones, and work-type filters reuse the existing audio/video/game/image/other palette from product rows while keeping the neutral `Any` controls unchanged. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Dimmed inactive Library age/type filter chips so unselected semantic options stay subdued while active and hover states remain readable. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Removed the read-only DLsite metadata `Tags` section from the product detail modal and rearranged the modal stacks so Identity/Credits/Dates are on the left while Ownership/Download/Custom Tags are on the right. Removed the now-unused frontend detail-tag helper. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Added work ID context to product-related toast messages. Copy actions, custom-tag edits, single-product download queue/delete/mark actions, and cancellation requests now include the related work ID when available. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.
- Updated public v3 tracking for confirmed custom-tag functionality. PR #37 and the `v3 rewrite` milestone now list custom product tags as implemented, #18 was assigned to the milestone and closed, and #19 was left open with a clarifying comment because it tracks automatic local-only / Not Owned metadata rather than user-defined custom tags. Validation: GitHub state verified with `gh pr view`, `gh issue view`, and `gh api` milestone checks.
- Implemented storage-backed local-only/not-owned source filtering. `ProductListQuery` now accepts `owned` and `localOnly` source groups, search terms such as `local` / `not owned` match local-only rows, bulk download requests use the same source filter, and the Library UI shows a `Local Only` system chip plus Source filter controls. Updated the unified product-list design note and local TODO trackers; public PR/issue tracking is intentionally deferred until user confirmation. Tightened two `dm-library` assertions to locate downloaded rows by work ID instead of assuming sort order. Validation: `cargo fmt --all`, targeted `cargo test -p dm-storage product_list_filters_and_searches_local_only_source`, `cargo test -p dm-storage`, `cargo test -p dm-library`, `cargo test -p dlsite-manager`, `cargo check -p dlsite-manager`, `cargo check --workspace`, `pnpm check`, `pnpm build`, and `git diff --check` passed.
- Fixed optional DLsite serial-page probing for non-serial direct downloads that now return HTTP 404 from `/home/serial/...`. `dm-api` now treats 404 like the previously observed 500/3xx absent-serial cases, so direct download planning can continue to the normal stream URL. Validation: `cargo fmt --all`, `cargo test -p dm-api detects_absent_optional_serial_page_statuses`, and `DMSITE_API_TEST_LIVE=0 cargo test -p dm-api` passed. A live env-enabled `cargo test -p dm-api` also surfaced separate API drift for the pinned serial-required fixture: `/home/serial/=/product_id/VJ01001165.html` returned 302 where the live test expects a parseable serial page.
- Set the initial document background in `src/app.html` to the app dark base color before Svelte component CSS loads, reducing white first-paint flicker when opening a new Tauri window. Validation: `pnpm check` and `pnpm build` passed.
- Fixed Activity page list layout so sparse job/audit rows stay content-height instead of stretching to fill their scroll panels. Confirmed completed jobs remain in Activity intentionally as recent job history until the user clicks `Clear`; the Downloads page remains scoped to active download jobs only. Validation: `pnpm check` and `pnpm build` passed.
- Updated public v3 tracking for confirmed simplified product categories. Closed #21 with an implementation note and updated PR #37 so #21 is listed under confirmed functionality and `Resolves #21` instead of the deferred list. Validation: `gh issue view 21 --json number,state,title,url` and `gh pr view 37 --json body --jq .body | rg -n "#21|Deferred|Confirmed functionality|Resolves"` confirmed the GitHub state.
- Adjusted generated GitHub wording to avoid third-person owner phrasing. PR #37 now uses first-person/neutral confirmation wording, and the generated #18 closing comment says the behavior was confirmed in-app. Validation: `gh pr view 37 --json body --jq .body | rg -n "project owner|product owner|manually confirmed|Manual packaging|I have manually"` and `gh api repos/AcrylicShrimp/dlsite-manager/issues/18/comments --jq '.[] | select(.id == 4423259761) | .body'` confirmed the updated text.
- Scanned all 23 closed GitHub issues directly via the API for `project owner`, `product owner`, owner-confirmation, and `confirmed by` wording. The only remaining hits are #10 comments using `product owners` to mean people who own DLsite products, including one old user-authored discussion comment and one external reply, so no v3-generated tracking text needed changes. Validation: closed-issue body/comment API scan completed.
- Removed the verbose release-candidate/build-artifact paragraph from PR #37 so the PR body stays focused on implemented scope, confirmed functionality, deferrals, and related issues. Validation: `gh pr view 37 --json body --jq .body | rg -n "Release candidate|Tauri build produced|Manual packaging|3\\.0\\.0-rc\\.1"` now only matches the deferred-version heading.
- Updated final v3 PR/issue tracking. Closed #20 and moved it from deferred to confirmed/resolved in PR #37, while #19 remains open with an explicit deferral comment and is still listed as deferred in the PR. The public `v3 rewrite` milestone now only has #35 open until PR merge/release. Validation: `gh issue view 20 --json number,title,state,url`, `gh issue view 19 --json number,title,state,url,comments --jq '{number,title,state,url,latestComment: .comments[-1].body}'`, `gh pr view 37 --json body --jq .body | rg -n "#19|#20|Deferred|Confirmed functionality|Related issues|Resolves"`, and `gh issue list --milestone "v3 rewrite" --state open --json number,title,url --limit 100`.
- Prepared final `3.0.0` release metadata after PR #37 was merged. Bumped package, Tauri, Rust crate, and lockfile versions from `3.0.0-rc.1` to `3.0.0`; validated the merged release branch with `cargo fmt --all`, `cargo check --workspace`, `DMSITE_API_TEST_LIVE=0 DMSITE_DOWNLOAD_TEST_LIVE=0 cargo test --workspace`, `pnpm check`, `pnpm build`, and `pnpm tauri build`. The Tauri build produced `target/release/bundle/macos/dlsite-manager.app` and `target/release/bundle/dmg/dlsite-manager_3.0.0_aarch64.dmg`.
- Published the final `v3.0.0` GitHub release from `main`, attached `dlsite-manager_3.0.0_aarch64.dmg`, and marked it as the latest non-prerelease release. #35 is closed, and the `v3 rewrite` milestone is closed with #19/#8/#9 recorded as deferred outside the milestone. Validation: `gh release view v3.0.0 --json tagName,url,isDraft,isPrerelease,name,publishedAt,targetCommitish,assets`, `gh issue view 35 --json number,title,state,url`, and `gh api repos/AcrylicShrimp/dlsite-manager/milestones/3` confirmed the published release and closed tracking state.
- Corrected the final v3 tracking swap: #19 is handled by searchable custom tags and is closed/resolved, while #20 remains open and deferred as the hidden-product workflow. Updated PR #37, the `v3.0.0` release notes, and the closed `v3 rewrite` milestone description to reflect that state. Validation: `gh pr view 37 --json body --jq .body | rg -n "#19|#20|Deferred|Confirmed|Related issues|Resolves"`, `gh release view v3.0.0 --json body --jq .body | rg -n "#19|#20|Deferred"`, `gh api repos/AcrylicShrimp/dlsite-manager/milestones/3 --jq '.description' | rg -n "#19|#20|Deferred|3\\.0\\.0"`, and issue views for #19/#20 confirmed the corrected tracking.
- Replaced the scaffold README with a v3-focused project README and added downscaled public screenshots under `docs/assets/readme/` for Library, product detail, Downloads, Accounts, Settings, and Activity. Temporarily spoofed the Activity log path for screenshot capture, then restored the frontend to display the real audit log directory. Validation: `git diff --check` passed.
- Reframed the README from release/rewrite-focused wording to product-oriented wording. The README now opens with what the app is for, core library/download/account/local/audit workflows, and user-facing scope before contributor architecture details. Validation: `git diff --check` passed.
- Moved README screenshots out of a standalone table and into the relevant workflow sections. Library, product details, Downloads, Accounts, Settings, and Activity now each introduce their screenshot before the section text. Validation: `git diff --check` passed.
- Added public DLsite product metadata hydration for local-only scans. `dm-api` now exposes `public_work(s)` for `www.dlsite.com/home/api/=/product.json`, `dm-library` maps public metadata into cached works with synthesized tags/credits and content size, `dm-storage` can transactionally import local downloads while upserting hydrated metadata, and the Tauri/Library scan path reports metadata update/missing counts. Existing local placeholders can be upgraded by running Scan Local again while account sync/download authority remains on Play v3 APIs. Updated the API and unified product-list design notes. Validation: `cargo fmt --all`, `cargo check -p dm-api`, `cargo check -p dm-library`, `cargo check -p dlsite-manager`, `pnpm check`, targeted public-product live probe `DMSITE_API_PUBLIC_PRODUCT_TEST_LIVE=1 DMSITE_API_TEST_PUBLIC_WORK_ID=RJ01553954 cargo test -p dm-api --test live live_public_product_metadata -- --nocapture`, `cargo test -p dm-api`, `cargo test -p dm-storage`, `cargo test -p dm-library`, `cargo test -p dlsite-manager`, `pnpm build`, and `git diff --check` passed. Did not restart or stop the already-running dev process per user preference.

## 2026-05-26

- Created `docs/todos/2026-05-26.00.add-library-pagination-for-issue-40.md` on branch `fix/issue-40-library-pagination` to track issue #40 Library pagination. A fresh-context review found no blockers and the plan was tightened to explicitly cover invalid-page clamping on reload and zero-result range labels. Validation: documentation-only planning change; no build/test run yet.
- Implemented Library pagination for issue #40. The frontend now requests 100-product pages with offset, resets pagination on search/filter/sort changes, preserves and clamps the current page for reload/account-sync refreshes, shows visible range text, and renders previous/next page controls without changing bulk-download all-matching behavior. Updated the unified product-list design note and completed the pagination TODO. Validation: `pnpm check`, `pnpm build`, `curl -I http://127.0.0.1:1420/`, and `git diff --check` passed. Browser visual smoke was attempted, but no in-app browser backend was available in this session.
- Re-ran the Browser visual smoke after switching to the Codex app session where Browser backends were available. The Library pagination header and disabled Previous/Next controls rendered without overlap at the default desktop viewport and at a 390px narrow viewport. Plain-browser visual testing is layout-only for this Tauri app because frontend `invoke` calls require the Tauri runtime. Validation: Browser screenshots inspected through the Browser plugin; no source changes were needed.

## 2026-05-27

- Merged PR #41 through GitHub, cherry-picked the pagination changes onto the long-lived `release` branch, and prepared `v3.2.2` release metadata across `package.json`, `src-tauri/tauri.conf.json`, Rust crate manifests, and `Cargo.lock`. Validation so far: `cargo check --workspace` and `pnpm check` passed. Local `pnpm tauri build` produced the macOS app, DMG, and updater tarball, then stopped at updater signature generation because `TAURI_SIGNING_PRIVATE_KEY` is not set locally; the existing GitHub Release workflow requires that secret and the previous `v3.2.1` workflow run completed successfully with it.

## 2026-08-12

- Added a minimal Storybook 10.5.7 component workbench using `@storybook/sveltekit` and the accessibility addon. Extracted shared theme/reset/focus tokens to `src/lib/styles/theme.css`, added Storybook stories for Button, Field/TextInput, ToastStack, and ConfirmationDialog plus a component-foundations overview, and added hover/focus interaction polish to shared buttons and inputs. Documented the workbench boundary in `docs/designs/2026-08-12.00-frontend-component-workbench.md` and updated the frontend refactor tracker. Validation: `pnpm check`, `pnpm build`, and `pnpm build-storybook` passed; Browser inspection covered the overview, destructive confirmation, and mixed toast states at the default desktop viewport plus the overview at 390px with no horizontal overflow. `git diff --check` passed after documentation updates.
- Extracted the reusable frontend shell into `AppShell.svelte`, `SidebarNav.svelte`, and `WorkspaceHeader.svelte`; the route still owns active view state and all feature/Tauri workflows. Added interactive shell and header stories and refined the navigation/title hierarchy with compact icons and semantic selected state. Browser QA verified view switching and `aria-current` at desktop size, then found a 390px intrinsic-grid overflow caused by the horizontally scrollable top navigation; changing the mobile shell track to `minmax(0, 1fr)` and giving the sidebar a zero minimum width fixed workspace clipping while keeping all five views reachable. Validation: `pnpm check`, `pnpm build`, `pnpm build-storybook`, Browser desktop/390px inspection, and `git diff --check` passed.
- Started the Library component split by extracting `src/lib/features/library/ProductCard.svelte`. The card owns only presentation and explicit interaction callbacks while detail loading, clipboard, external links, downloads, tooltips, and menu positioning stay page-owned. Moved local-only helpers into `utils/products.ts`, extended the shared Button with explicit responsive-width and `aria-expanded` support, and added owned/local/downloaded/downloading Product Card stories with synthetic fixtures. Browser QA at desktop and 390px verified semantic controls and interaction callbacks, and exposed pre-existing clipping of owner/action rows below 980px; increasing the responsive card height and making the two-row footer content-height fixed it. Validation: `pnpm check`, `pnpm build`, `pnpm build-storybook`, Browser state/interaction inspection, and `git diff --check` passed.
- Extracted the Library sticky search/action shell into `src/lib/features/library/LibraryControls.svelte` using the shared Button and TextInput primitives. The route retains search, sync, reload, and bulk-download orchestration while the component owns bound search presentation, accessible filter disclosure, and responsive action layout. Added ready, expanded-filter, and busy Storybook states; Browser QA verified search/reset/filter interactions, disabled states, and desktop/390px layouts with no horizontal overflow or console errors. Validation: `pnpm check`, `pnpm build`, `pnpm build-storybook`, Browser inspection, and `git diff --check` passed.
- Extracted `src/lib/features/library/LibraryFilters.svelte` for sort/account/source/age/type/maker/custom-tag presentation while leaving selection mutations and cache reloads in the route. Added deterministic default/active Storybook states with long labels and interactive multi-state custom tags. Browser QA verified active/excluded styling, callback-driven changes, and desktop/390px layouts without horizontal overflow or console errors; a malformed full-page capture was identified as a Browser screenshot artifact by comparing normal viewport capture and DOM bounds. Validation: `pnpm check`, `pnpm build`, `pnpm build-storybook`, Browser inspection, and `git diff --check` passed.
- Extracted `src/lib/features/library/ProductActionMenu.svelte`. The menu derives visible actions from download status and exposes explicit callbacks while route code retains viewport positioning, confirmations, file selection, and download mutations. Added not-downloaded/downloaded/failed/busy stories; Browser QA verified menu semantics, action sets, disabled states, click/Escape callbacks, danger treatment, and 390px placement without overflow or console errors. Validation: `pnpm check`, `pnpm build`, `pnpm build-storybook`, Browser inspection, and `git diff --check` passed.
- Extracted `src/lib/features/library/ProductImagePreview.svelte` with dialog semantics, synthetic-image stories, title-derived alternative text, and explicit close intent. Route code retains only preview selection state. Browser QA verified 960x640 contain sizing, long-title truncation, close-button/backdrop/Escape callbacks, desktop and 390px panel bounds, and no overflow or console errors. Validation: `pnpm check`, `pnpm build`, `pnpm build-storybook`, Browser inspection, and `git diff --check` passed.
- Completed the shared overlay slice by extracting `src/lib/components/BulkDownloadDialog.svelte`. Backend planning and resolver lifecycle stay page-owned; the component owns confirm/notice dialog roles, expected-byte formatting, plan warnings, and responsive actions. Added confirmation, partial-failure, and no-op notice stories. Browser QA verified summary projection, dialog/alertdialog semantics, start/cancel/Escape/backdrop callbacks, and 390px bounds/action layout without overflow or console errors. Validation: `pnpm check`, `pnpm build`, `pnpm build-storybook`, Browser inspection, and `git diff --check` passed.
- Extracted `src/lib/features/library/ProductDetailDialog.svelte`, reducing `+page.svelte` from 3,988 to 3,271 lines. The component owns detail formatting/layout and bound custom-tag entry while the route retains fetching, clipboard, opener, preview, and persistence effects. Added downloaded/owned, local-only/sparse, and failed-download stories. Browser QA verified six detail sections, ownership/missing/error projections, copy/preview/tag/remove/Escape callbacks, 980px two-column layout, and 390px single-column inner scrolling without overflow or console errors. Validation: `pnpm check`, `pnpm build`, `pnpm build-storybook`, Browser inspection, and `git diff --check` passed.
- Completed Library Phase 3 with `src/lib/features/library/LibraryView.svelte`, reducing `+page.svelte` further to 3,176 lines. The component composes controls, filters, pagination, loading/empty states, and product cards while the route supplies cache/job projections and all effects. Added populated, filters-open, loading, and empty stories. Browser QA verified search/filter/page/detail callbacks, disabled loading controls, zero-result copy, desktop composition, and 390px panel/card bounds without overflow or console errors. Validation: `pnpm check`, `pnpm build`, `pnpm build-storybook`, Browser inspection, and `git diff --check` passed.
- Started Phase 4 by extracting `src/lib/features/downloads/DownloadsView.svelte` and `DownloadQueueRow.svelte`, reducing `+page.svelte` to 2,913 lines. The route still selects active download jobs and derives product-aware titles/details; the components own the queue summary, loading/empty states, progress rows, cancellation controls, and responsive presentation. Added active/loading/empty view stories plus a failed-row story. Browser QA verified queue counts, progress, cancel callbacks, cancelling-state disablement, terminal failure presentation, desktop layout, and 390px single-column rows without horizontal overflow. Validation: `pnpm check`, `pnpm build`, `pnpm build-storybook`, Browser inspection, and `git diff --check` passed.
- Continued Phase 4 by extracting `src/lib/features/accounts/AccountsView.svelte`, `AccountSourceRow.svelte`, and `AccountEditor.svelte`, reducing `+page.svelte` to 2,404 lines. The route retains account persistence, removal confirmations, job lookup, and sync effects; the components own source summary/list/editor presentation and reuse shared form controls. Added populated/loading/empty view stories, selected/syncing/disabled row stories, and new/editing/saving editor stories. Browser QA verified selection, form binding/submission, sync cancellation, disabled states, desktop two-column composition, and 390px stacked panels without horizontal overflow. Validation: `pnpm check`, `pnpm build`, `pnpm build-storybook`, Browser inspection, and `git diff --check` passed.
- Continued Phase 4 by extracting `src/lib/features/activity/ActivityView.svelte`, `JobList.svelte`, and `AuditLogList.svelte`, reducing `+page.svelte` to 2,115 lines. The route retains recent-item selectors and account-aware job projections; the components own Jobs/Audit panel composition, loading/empty states, status tones, cancellation controls, and list scrolling. Added populated/loading/empty and missing-log-directory stories. Browser QA verified job-list internal scrolling, status/outcome colors, cancel callbacks, unavailable-folder disablement, desktop panel proportions, and 390px document-flow panels; the narrow check caught intrinsic text-column overflow, fixed with explicit zero minimum widths. Validation: `pnpm check`, `pnpm build`, `pnpm build-storybook`, Browser inspection, and `git diff --check` passed.
- Completed Phase 4 by extracting `src/lib/features/settings/SettingsView.svelte`, reducing `+page.svelte` to 1,890 lines and leaving its scoped CSS only for document sizing and the page-owned chip tooltip. Directory dialogs, persistence, default-path lookup, and external links remain route-owned; the component owns storage guidance, bound path fields, busy states, About metadata, and responsive layout through shared UI primitives. Added ready/loading/saving stories. Browser QA verified default-path and save callbacks, full busy-state disablement, desktop density, and 390px stacked controls with long paths/identifier contained. Validation: `pnpm check`, `pnpm build`, `pnpm build-storybook`, Browser inspection, and `git diff --check` passed.
- Added a thin typed application-command boundary in `src/lib/api/tauri.ts` and replaced all 23 direct `invoke` calls in `+page.svelte` with named wrappers. Command names, request envelopes, list/download query shapes, and command-specific response contracts are now centralized without hiding route-owned loading, error, or long-running job behavior. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Storybook/browser validation was not rerun because this slice has no component or visual changes; Rust validation was not needed because backend DTOs and command contracts were unchanged.
- Added `src/lib/api/native.ts` as the narrow adapter for Tauri app metadata, job events, system paths, directory dialogs, and URL opening. `+page.svelte` and the display-component tree no longer import `@tauri-apps` packages directly, while error policy and job-event consequences remain visible in route orchestration. Validation: `pnpm check`, `pnpm build`, `rg -n "@tauri-apps" src/routes src/lib/features src/lib/components`, and `git diff --check` passed; the search intentionally returned no matches. Storybook/browser and Rust validation were not rerun because neither UI output nor backend contracts changed.
- Completed Phase 5 with `src/lib/controllers/job-controller.svelte.ts`. The controller owns reactive job snapshots/loading/messages plus native event subscription and merge behavior, while `+page.svelte` explicitly retains terminal-job consequences across Accounts, Library, Downloads, and Audit. Other single-consumer feature state remains route-owned to avoid speculative controller layers. `+page.svelte` is now 1,790 lines, down from more than 6,000 at the start of the tracked refactor. Validation: `pnpm check`, `pnpm build`, and `git diff --check` passed. Storybook/browser and Rust validation were not rerun because this state-only extraction changes neither component output nor backend contracts.
- Fixed the Library filter-button visual regression introduced when scoped page CSS stopped reaching the extracted `LibraryFilters.svelte` component. Restored the local solid border, rounded corners, flex alignment, pointer cursor, transitions, and focus-visible outline so native browser bevel styling no longer leaks through. Validation: `pnpm check`, `pnpm build`, `pnpm build-storybook`, `git diff --check`, and Browser inspection of the active-selection story passed; computed button styles reported a 1px solid border and 6px radius with the semantic active/filter colors intact.
- Fixed clipped Maker/CV and other Product Card credit text by replacing the `font` shorthand that reset the intended 12px/1.2 typography with a font-family-only inheritance. Added a Japanese Credits story covering Japanese Maker, CV, illustration, and scenario values. Validation: `pnpm check`, `pnpm build`, `pnpm build-storybook`, Browser inspection, and `git diff --check` passed; measured credit rows retained a 12px font, 14.4px line height, and 15px row/value boxes with no bounding-box overflow.
- Merged the long-lived `release` branch into `main`, restoring the `3.2.2` version line, updater/process plugins, signed updater artifact configuration, macOS bundle signing, and release workflow while preserving the componentized frontend. Reimplemented manual update orchestration behind `src/lib/api/native.ts`, added the reusable `UpdatePanel.svelte`, integrated it into `SettingsView.svelte`, and added isolated and full-view Storybook states for checking, downloading, and installing. Browser QA verified the button interaction, busy semantics, desktop integration, and 390px layout without horizontal overflow or console errors. Validation: `cargo fmt --all -- --check`, `cargo check --workspace`, live-disabled `cargo test --workspace`, `pnpm check`, `pnpm build`, `pnpm build-storybook`, `pnpm tauri build --no-bundle`, and `git diff --check` passed. A signed bundle build was not rerun because it requires the external `TAURI_SIGNING_PRIVATE_KEY` secret.

## 2026-08-13

- Started two-factor (TOTP) login support and added the live probe needed to pin its contract. `dm-api` gained `DlsiteClient::raw_login_probe`, which performs the same credential POST as `login` but returns the raw response instead of continuing the post-login redirect chain, and `crates/dm-api/examples/probe_login.rs` walks the resulting redirect chain and reports each page's forms, form-control names/attributes, and two-factor keyword hits while redacting passwords and account-identifying field values. Added `/.dlsite-probe/` to `.gitignore`; the probe's optional `DMSITE_API_PROBE_LOGIN_BODY_LIMIT` / `DMSITE_API_PROBE_LOGIN_OUT_DIR` knobs are documented in the example's own header rather than in `.env.example`, which lists only the variables a live run cannot start without. Created `docs/todos/2026-08-13.00.add-two-factor-login.md`. Observed while probing that DLsite has no public two-factor contract: the login form exposes only `login_id`/`password`/`_token`/`remember`, `login.dlsite.com/assets/login/js/app.bundle.js` contains no two-factor identifier, and `/login/*` is a catch-all redirecting to `/auth/*` where guessable paths return 404, so the challenge page must be captured from a real two-factor-enabled account before the flow can be implemented. Also observed that a wrong-credential POST returns 302 back to `/login` rather than a 200, so the eventual `begin_login` must classify the challenge by redirect target rather than by POST status. Validation: `cargo fmt --all`, `cargo check -p dm-api --example probe_login`, `DMSITE_API_TEST_LIVE=0 DMSITE_API_PUBLIC_PRODUCT_TEST_LIVE=0 cargo test -p dm-api`, a live smoke run of `cargo run -p dm-api --example probe_login` with deliberately invalid credentials (correctly reported the login form and its controls), and `git check-ignore -v .dlsite-probe/` passed. The two-factor challenge path itself is still unverified because no two-factor-enabled account was available in this session.
- Captured the live DLsite two-factor contract with the new probe and implemented the flow end to end. Observed: the credential POST returns 302 to `https://login.dlsite.com/login/two-factor`; the challenge form posts to `.../login/two-factor?user=self` with `_token` (per-session Laravel CSRF), `otp` (the verification code), an unchecked `save_id`, and a `recaptcha_token` that reCAPTCHA v3 fills in the browser. `dm-api` gained `LoginOutcome`, `TwoFactorChallenge` (Debug hides field values), `begin_login`, `complete_two_factor`, and a `finish_login` extracted from `login`; the challenge form is replayed as rendered with `otp` filled in, and a rejected code is detected structurally by landing back on the challenge rather than by matching DLsite's wording. `dm-credentials` gained `CredentialRef::account_session`; `dm-library` gained `DlsiteAuthSource`, `TwoFactorPrompt`, and a single `authenticate_account` helper that restores a stored session, falls back to a password login, prompts for a code up to three times, persists the session, and serializes logins per account through a `tokio::sync::Mutex` so concurrent jobs raise only one dialog. Stored sessions are dropped on account removal and when a login name or password changes. `src-tauri` emits `dm-two-factor-request` / `dm-two-factor-closed`, waits on a oneshot against job cancellation and a five-minute timeout, and exposes `submit_two_factor_code` / `cancel_two_factor`; the frontend queues requests and shows the new `src/lib/components/TwoFactorDialog.svelte`. Codes are never logged or audited. Added `docs/designs/2026-08-13.00-two-factor-login.md`. Validation: `cargo fmt --all`, `cargo test -p dm-api` (20 unit tests including four new challenge-parsing tests built from the captured HTML), `cargo test -p dm-library` (38 tests including six new two-factor tests covering prompt success, re-prompt after rejection, cancellation, missing prompt, stored-session reuse, and session invalidation on password change), `cargo test -p dm-credentials`, `cargo clippy` on those crates (no new warning categories), `svelte-check` (0 errors), and `vite build` passed. `src-tauri` could NOT be compiled in this session: this Linux machine has no GTK/WebKit development packages, so `glib-sys` and `gobject-sys` fail their build scripts and `pkg-config` reports `glib-2.0` missing. Only `rustfmt` parsing was verified for `src-tauri/src/lib.rs`. Two things remain unverified against a live account: whether DLsite enforces the reCAPTCHA v3 token, which is submitted empty because a plain HTTP client cannot produce one, and the end-to-end dialog behaviour.

## 2026-08-22

- Merged `main` into `feat/2fa` and addressed the PR #45 review. Verified each point against the code first: `LibraryError::TwoFactorCancelled` reported `two_factor_cancelled`, which `dm_jobs::JobFailure::is_cancelled` (exact `cancelled` match) does not recognize, so a cancelled prompt finished the job as Failed; `authenticate_account` awaited the per-account login lock without a cancellation token; and the session cookie was saved unconditionally. The frontend points were also accurate — `main` had landed the `src/lib/api` boundary, `ui/` controls, and Storybook, while the branch called `invoke`/`listen` directly from `+page.svelte`.
- Job lifecycle: `TwoFactorPrompt::request_code` now returns a `TwoFactorPromptResponse` (`Code`/`Cancelled`/`TimedOut`) instead of `Option<String>`, so the two non-answers stay distinct. Dismissing the dialog or cancelling the job maps to `TwoFactorCancelled`, whose `failure_code` is now the plain `cancelled` that `dm-jobs` treats as cancellation, while `support_details` keeps `failureKind: "two_factor_cancelled"` for the UI; an expired prompt maps to the new `TwoFactorTimedOut` and still fails. `authenticate_account` takes the request's cancellation token, checks it up front, and waits for the login lock through `acquire_login_lock`, which races the lock against a 200ms cancellation poll — `dm_jobs::CancellationToken` is an `AtomicBool` flag rather than a future, so waiting on it means polling.
- Session policy: the resulting session cookie is now persisted only when the account remembers its password (an account with no `credential_ref`), and any session stored before that setting changed is deleted on the next login. Chose the review's first option over a separate user-facing setting; `SaveAccountCommandRequest` hard-codes `remember_password: true`, so no app path changes behavior today and only the library-level hole closes.
- Frontend: added `submitTwoFactorCode`/`cancelTwoFactor` to `src/lib/api/tauri.ts` and `listenToTwoFactorRequests`/`listenToTwoFactorClosures` to `src/lib/api/native.ts`, so `+page.svelte` no longer imports `@tauri-apps` or calls `invoke` for two-factor. Rebuilt `TwoFactorDialog.svelte` on `ui/Button`, `ui/Field`, and `ui/TextInput`, matching `BulkDownloadDialog.svelte` for the layer/backdrop/close/Escape pattern; extended `TextInput` with `inputmode` and `maxlength` for the one-time-code field. The dropped `autofocus` is replaced by an effect that focuses the field when a request opens, since the dialog appears on the job's schedule rather than a user gesture. Added `src/stories/TwoFactorDialog.stories.ts` with initial-prompt, rejected-code, submitting, and 390px narrow-viewport cases.
- Merge conflicts were limited to `docs/work-log.md` and `src/routes/+page.svelte`; the latter resolved to `main`'s componentized markup plus the two-factor additions, confirmed by diffing the result against `o/main` so only two-factor lines remain.
- Validation: `cargo fmt --all`, `cargo test -p dm-api -p dm-library` (67 tests, up from the reviewer's 58), `cargo test --workspace --exclude dlsite-manager`, `cargo clippy -p dm-library -p dm-api --all-targets` (no new warning categories; the two `too many arguments` hits are the pre-existing `insert_sync_run` and `download_work_inner`), `pnpm check` (0 errors, 0 warnings), `pnpm build`, and `pnpm build-storybook` passed. New tests cover the cancelled prompt reporting the `cancelled` failure code, the timed-out prompt failing, a job queued on the login lock aborting on cancel without reaching the prompt, and the session being stored or withheld per the remember setting. `src-tauri` still could NOT be compiled: this Linux machine has no GTK/WebKit development packages and `gdk-sys` fails its build script, so `src-tauri/src/lib.rs` was only verified with `rustfmt --check`. Browser QA of the reworked dialog was not run for the same reason.
- Merged `main` into the `feat/appimage` branch (PR #44) and reconciled the AppImage release job with the updater signing pipeline that `main` restored. The only conflict was `.github/workflows/release.yml`; the signing-key precondition in `prepare`, `.sig` collection, per-platform `SHA256SUMS`, and `latest.json` generation are all preserved, and the Linux matrix entry, Linux system dependencies, `--bundles appimage`, and the Wayland repack step are layered on top. Three review findings from #44 are addressed: a dedicated step now signs the AppImage with `pnpm tauri signer sign` after the repack (the bundler signature is generated before the repack and no longer matches the shipped artifact); it is a separate step rather than a tail of the repack so the AppImage stays signed on the path where the repack exits early because no bundled libwayland-client was found. `linux-x86_64` is published in the `latest.json` platform map so Linux gets in-app updates, and `linuxdeploy-plugin-appimage` is pinned to the immutable `1-alpha-20250213-1` tag with a `sha256sum --check` gate before it is made executable, instead of being run straight from the mutable `continuous` release under `contents: write`. Validation: the workflow YAML parses, every `run:` block passes `bash -n`, both embedded `node` heredocs pass `node --check`, the `latest.json` generator was executed against a simulated `dist/release` and emitted all three platform entries, `tauri signer sign <file>` was confirmed locally to write `<file>.sig` and to read the key/password from the environment, and the pinned plugin asset was downloaded and hashed to produce the recorded checksum. The Linux release job itself was not executed: it needs the Linux runner and the `TAURI_SIGNING_PRIVATE_KEY` secret, so a CI run on the release tag is still required before merge.

## 2026-08-23

- Added `.github/workflows/ci.yml` covering format, lint, and automated tests on `push` to `main`/`release`, on pull requests, and on manual dispatch. The `format` job runs `cargo fmt --all --check`; the `rust` job installs the Tauri Linux system dependencies, restores the Swatinem Rust cache, then runs `cargo clippy --workspace --all-targets -- -D warnings` followed by `cargo test --workspace`; the `frontend` job runs `pnpm install --frozen-lockfile` and `pnpm check`. Frontend lint/format tooling (ESLint/Prettier) was intentionally not introduced, so the frontend gate is svelte-check only. Live network/fixture tests remain opt-in through their `DMSITE_*` environment variables and self-skip in CI.
- Made `-D warnings` achievable: allowed `clippy::result_large_err` once through `[workspace.lints.clippy]` (45 sites; the error enums intentionally carry rich context) with `[lints] workspace = true` added to every member manifest, annotated the two 8-argument private helpers `download_work_inner` and `insert_sync_run` with `#[allow(clippy::too_many_arguments)]`, and fixed six small lints (`manual_map` and two `cloned_ref_to_slice_refs` in `crates/dm-library`, two `useless_vec` in `crates/dm-download` tests, one `needless_borrow` in the `download_work` example). No behavior changed.
- Validation: `cargo fmt --all --check`, `cargo clippy --workspace --exclude dlsite-manager --all-targets -- -D warnings`, `cargo test --workspace --exclude dlsite-manager` (all live tests skipped), and `pnpm check` passed. The `dlsite-manager` (src-tauri) crate could not be linted or tested locally because the GTK/WebKit system libraries are missing and this session has no sudo; CI installs them, so the first CI run is the real check for that crate.

## 2026-09-05

- Prepared `docs/todos/2026-09-05.00.fix-post-merge-bugs-and-auth-boundaries.md` for confirmed post-merge bugs: inconsistent 2FA cancellation recording/bulk continuation, loss of bulk partial reports on cancellation, unsafe download replacement/finalization failure recovery, and stale frontend Library responses. The plan includes focused authentication/Tauri prompt/frontend lifecycle boundaries, one semantic cancellation predicate, recoverable destination-side installation with DB coordination, deterministic fault/race tests, and separate live 2FA validation. Linked it from the existing 2FA TODO. No runtime code changed. Validation: inspected current source and relevant design notes; `git diff --check` passed. Tests/builds were not rerun for this documentation-only planning slice.
- Revised the post-merge fix plan after independent review: preserve existing replacement DB records before any attempt write, use transactionally recorded finalization commit identity for restart recovery, reconcile frontend content state separately from attempt outcomes, invalidate pending list/facet/detail requests on data mutations, and cancel authentication HTTP waits without retaining account locks. Added explicit regression and completion criteria and requested a fresh independent re-review. No runtime code changed. Validation: source/design cross-check and `git diff --check` passed; tests/builds were not run because this slice changes only documentation. Re-review outcome will be recorded separately.
- Independent re-review accepted the four corrections but found a P2 recovery gap in deletion/manual marking. Extended the plan with a shared core per-work mutation guard and recovery preflight for all download-state writers (including local scan/import), explicit blocked-recovery behavior, and restart/concurrency tests. Requested focused reviewer verification. Validation: `git diff --check` and the untracked plan's `git diff --no-index --check /dev/null` check produced no whitespace errors; no runtime code or tests changed.
- The independent reviewer verified the recovery-preflight correction and approved the final plan with no remaining actionable P1/P2 findings. Updated the plan's review status and activity log. Approval covers static plan review only; implementation tests and live 2FA/reCAPTCHA verification remain pending. Final whitespace validation passed; no runtime code changed and no tests/builds were run.
- Began implementation. Mechanically extracted core authentication and Tauri prompt handling, then reproduced the two confirmed cancellation bugs with failing tests (sync persisted Failed; bulk prompted again after cancellation). Unified cancellation classification, retained typed bulk interruption reports, added cancellation-aware authentication waits and account-mutation locking, and guaranteed prompt cleanup when its future is dropped. Added destination-side finalization/recovery storage and DB rollback coverage, core work-mutation guards, and frontend query/2FA lifecycle controllers with deterministic tests. Interim validation: all 46 dm-library tests, 8 frontend tests, and full-workspace clippy with warnings denied passed. Frontend typecheck identified incomplete request fixtures in the new tests; corrected those fixtures, with revalidation pending. Finalization restart/failure tests and final documentation/build checks are still in progress.
- Completed the recoverable installation and mutation-guard slice. Added the `download_finalizations` migration/storage API, atomic download-row/commit-marker update, explicit retained-data errors/cleanup warnings, and canonical overlap checks before removing staging (including previously manually marked content). Tests cover file-backed DB reopen around each swap/commit boundary, equal-sized payloads, copy/rename/DB/rollback/cleanup failures, cancellation, guarded deletion/manual marking/scans, and same-work mutation serialization. The initial workspace run caught the migration-count test's old expected value (5); updated it to 6 and reran successfully. Known boundary: manual marking/scanning cannot recover a separate staging root without that root's authority, so they block/skip with diagnostics; no power-loss or external-writer guarantee is claimed.
- Completed frontend/native lifecycle integration. Single/bulk terminal events now refresh authoritative content state instead of projecting attempt failure onto existing content. Query generations cover filter/page changes and mutations, clamp/facet responses, detail close/switch, loading/errors; tag completion captures its work ID rather than dereferencing a potentially closed detail. Request-scoped 2FA controller state and drop-safe Tauri prompt cleanup have deterministic tests. Added Vitest and CI invocation without changing presentation components. Updated the two-factor, jobs, download, storage, frontend design notes and both relevant TODOs.
- Final automated validation passed: `cargo fmt --all --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --quiet` with `DMSITE_API_TEST_LIVE=0 DMSITE_API_PUBLIC_PRODUCT_TEST_LIVE=0 DMSITE_DOWNLOAD_TEST_LIVE=0 DMSITE_ARCHIVE_TEST_LEGACY_SPLIT_RAR=0` (176 unit tests, plus 7 gated live/fixture cases that self-skipped); `pnpm check` (0 errors/warnings), `pnpm test` (10 tests), `pnpm build`, `pnpm build-storybook`, and `pnpm tauri build --no-bundle`. Used Node 22/pnpm 10 through `npx --package=node@22 --package=pnpm@10` because pnpm/mise were absent from PATH and the default Node was 26. The final macOS executable is `target/release/dlsite-manager`; no signed bundle or app launch against existing user data was performed. Storybook reported its non-fatal chunk-size warning. Whitespace checks passed. Interactive native/browser QA and live TOTP/reCAPTCHA verification remain explicitly pending; they require a UI session/test account and user-entered OTP, not secrets in logs or chat. No commit or push was made.
- 2026-09-05: Prepared the requested commit/push handoff and added release gates to the post-merge TODO. Read-only `git fetch origin` confirmed `main` had not diverged; `gh release list --limit 5` showed `v3.2.2` as latest. Inspected CI/release workflows: main pushes run CI, RC tags publish prereleases, and stable tags create drafts after release-branch/version checks. Recommended implementation review, isolated upgrade/native/live-auth QA, then an explicitly approved RC before stable publication. This handoff changes documentation only after the automated validation above; code tests were not rerun. No release/tag/version change was made.
- Confirmed commit `8855893` was pushed to `main` and GitHub CI run `33954775012` completed successfully. Independent implementation reviews identified three P2s: empty ownership-marker lifecycle interruptions block recovery; delete after rollback can leave staging untracked; a queued account save can undo a queued disable using stale enabled state. Corrections and failing regressions are in progress; this is not release approval.
- Added a file-backed v3.2.2 upgrade regression in `dm-storage`, verifying preservation of representative settings/account/ownership/sync/manual-download/tag state and historical migration checksums, repeat/reopen migration, SQLite integrity/foreign keys, and usable recovery records. `git diff v3.2.2 HEAD -- crates/dm-storage/migrations` confirmed the five original migrations are unchanged. Validation: targeted upgrade test, all 34 `dm-storage` tests, `cargo clippy -p dm-storage --all-targets -- -D warnings`, `cargo fmt --all --check`, and whitespace checks passed. Only disposable fixture data was used, not an existing user database.
- Added an opt-in Tauri QA build override with a separate identifier/window title and disabled updater endpoints/artifacts, plus a release-verification checklist and storage design note. Verified the QA app-data/log paths did not already exist and validated the JSON isolation fields. Created disposable QA library/staging directories under `/private/tmp/dlsite-manager-qa.s6YoMP`; no app launch or live login has occurred yet. The user will enter credentials/OTP directly in the app. Normal release configuration/version remains unchanged; build validation follows the review fixes.
- Fixed the reviewed account-save race in `dm-library`/Tauri: an existing account's enabled state is preserved under its auth/mutation lock, while the request flag initializes only new accounts. Removed the adapter's stale pre-read; success audit uses saved state and failure audit omits the unconfirmed enabled flag. Added a deterministic gated auth → Disable → Save test, ordinary existing-state preservation, and new-account defaults. Validation by the worker: targeted save tests failed before the fix (1 passed/2 failed) and passed after (3/0); account-filtered library tests 9/0; Tauri default-command test 1/0. Combined validation follows the filesystem fixes.
- Fixed recovery-marker transitions and retained staging in `dm-library/finalization.rs` and library orchestration. Empty recorded temporary directories and strict-prefix incomplete initial marker files are removable only with intact pre-install/committed-cleanup topology and no unexpected contents; wrong/symlink/committed incomplete markers remain blocked. Cross-review caught normal rollback clearing intent before a later deletion; restored staging is now persisted before intent removal on all paths, and replacement tracks staging before transfer. Normal recovery retains a distinct prior staging directory/intent; only explicit deletion with validated authority may remove both paths. Narrow design refinement: prior content status/local path/bytes/policy/errors/timestamps remain unchanged, but operational `staging_path` is allowed to change. Updated design/plan guarantees accordingly. Regression tests reproduced missing-marker, zero-length marker, interrupted-delete, normal-rollback/later-delete, and pre-intent manual transfer failure/cancellation before fixes. Worker validation: all 73 library tests, rustfmt, and whitespace checks passed. Final independent re-review and combined Rust/QA build validation are pending.
- Final focused independent re-review confirmed closure of the marker and staging findings (including normal rollback → restart → deletion), with no remaining P1/P2 in the reviewed scope. QA override/upgrade fixture review found no P1/P2 either. Parent validation passed: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace --quiet` with all four documented live gates set to 0 (190 unit tests, plus 7 gated live/fixture cases that self-skipped); Node 22/pnpm 10 `pnpm check` (0 errors/warnings) and `pnpm test` (10 passed). The QA command's frontend production build passed; native bundling is still running. This does not establish live 2FA or native manual acceptance.
- Built the macOS QA bundle with Node 22/pnpm 10 `pnpm tauri build --bundles app --config src-tauri/tauri.qa.conf.json`. Output: `target/release/bundle/macos/dlsite-manager QA.app`. Verified `CFBundleIdentifier = dev.ashrimp.dlsite-manager.qa` and `codesign --verify --deep --strict --verbose=2` passed. This uses local ad-hoc signing; bundler skipped Apple notarization because no Apple signing/notarization credentials were supplied, and updater artifacts are deliberately disabled for QA. The normal app's identifier/version/release workflow is unchanged. Re-fetched origin and confirmed main had not diverged before preparing the follow-up commit.
- Launched the QA bundle after rechecking that its app-data profile did not exist. Verified the running bundle process and, with read-only SQLite queries against only the new QA database, six applied migrations plus the recovery table. Did not read account rows, the credential vault, or authentication logs. The production app/database/content was not opened or copied. QA folders are `/private/tmp/dlsite-manager-qa.s6YoMP/library` and `/private/tmp/dlsite-manager-qa.s6YoMP/staging`; interactive/live acceptance is handed to the user. No release tag, release-branch change, or publication was performed.

## 2026-09-06

- Investigated #47 against local Opener/open sources, public Tauri #15804/#10078/#6172,
  npm CLI release metadata, and CI/release workflows. Identified bundled xdg-open and
  inherited AppImage library paths as likely causes; detached launch also hides helper
  failures. Recorded evidence, a child-environment/host-opener fix proposal and staged
  Linux CI/packaged desktop verification in
  `docs/todos/2026-09-06.00.investigate-appimage-open-issue-47.md`. Exact reporter failure
  remains unconfirmed. No implementation, release, remote message or workflow dispatch.
  Validation: source/config inspection and public API reads; no runtime tests/builds
  because this is an investigation-only documentation change. GitHub CLI returned 401;
  unauthenticated public reads succeeded.

## 2026-09-09

- Refreshed all direct Rust/npm dependency requirements to stable releases and regenerated
  both lockfiles. Major changes: ZIP 2.4.2 → 8.6.0, SQLx 0.9.0-alpha.1 → 0.9.0,
  Vite 6 → 8, Svelte Vite plugin 5 → 7, Vitest 3 → 5, and TypeScript 5 → 7;
  also updated Tauri and plugins, SvelteKit/Svelte, Storybook, and transitive dependencies.
  Registry checks found all direct Rust requirements current. npm's only remaining
  outdated entry is the intentional TypeScript 6 compiler-API dependency described below.
- Resolved TypeScript 7's startup failure in svelte-check by following its documented
  dual installation: `typescript` 6.0.3 supplies the JS compiler API and
  `@typescript/native` aliases stable TypeScript 7.0.2; check/watch use `--tsgo`.
  Replaced the removed Svelte plugin `hot` option with `compilerOptions.hmr`.
  Pinned pnpm 12.3.4 across package.json/mise/release CI, declared the Node engine
  requirements, removed pnpm's obsolete `onlyBuiltDependencies` setting, and updated
  mise-action 4.3.0 / pnpm action-setup 6.1.0 to verified release commit SHAs.
  Other pinned GitHub Actions were already current. Updated storage/workbench design notes.
- Added an independent Python-generated Deflate/UTF-8 ZIP fixture and extraction
  regression in `dm-archive`; previous ZIP fixtures only exercised Stored entries.
  Validation so far: `cargo check --workspace --all-targets`, existing workspace tests
  (190 unit cases; 7 gated live/fixture cases self-skipped), workspace clippy with
  `-D warnings`, rustfmt, `pnpm check` (0 errors/warnings), `pnpm test` (10 passed),
  `pnpm build`, `pnpm build-storybook`, and frozen install with strict peer checks passed.
  Live gates used: `DMSITE_API_TEST_LIVE=0 DMSITE_API_PUBLIC_PRODUCT_TEST_LIVE=0
  DMSITE_DOWNLOAD_TEST_LIVE=0 DMSITE_ARCHIVE_TEST_LEGACY_SPLIT_RAR=0`.
  The SQLx run includes the file-backed v3.2.2 upgrade/checksum/data-preservation test;
  no migrations were changed. Storybook retains its non-fatal chunk-size warning.
  Used Node 22.23.2/pnpm 12.3.4 via npx because pnpm/mise are absent from shell PATH.
  The added ZIP regression and native release build are being validated separately.
- Completed the additional validation: `DMSITE_ARCHIVE_TEST_LEGACY_SPLIT_RAR=0
  cargo test -p dm-archive` passed all 15 unit tests, including the new independent
  Deflate/UTF-8 fixture (191 Rust unit cases validated overall). The gated external
  RAR fixture case self-skipped. `pnpm tauri build --no-bundle` succeeded and produced
  `target/release/dlsite-manager`; no app launch or installer/updater signing was done.
  `pnpm audit` reports one low-severity development-only transitive `cookie` advisory
  from SvelteKit's upstream `^0.6.0` requirement. Recorded it and the intentional TS6
  API dependency in the dependency-refresh TODO without adding a forced override or
  suppression. Windows/Linux and live/manual release acceptance remain pending.
- Final checks: `pnpm audit --prod --json` reported zero advisories; `cargo fmt --all --check` and `git diff --check` passed.


## 2026-09-10

- Started the requested `3.3.0-rc.1` release in the sibling worktree
  `/Users/ashrimp/Devel/dlsite-manager-release-3.3.0-rc.1`, preserving this main
  checkout's existing #47 investigation edits. Selected minor 3.3.0 for pagination,
  TOTP login, and Linux AppImage support; RC status reflects pending live/native QA.
  Release commit `7098f9174fb7f0f6a261031ad6a81f83d104fb38` contains aligned app/crate/
  lockfile versions, `docs/releases/3.3.0-rc.1.md`, and updated verification trackers.
- Local validation passed: 191 Rust unit tests (7 gated live/fixture cases self-skipped),
  workspace clippy with warnings denied, rustfmt, version consistency, frozen pnpm
  install, frontend check (0 errors/warnings), 10 frontend tests, production frontend
  build, and whitespace checks. All four documented live gates were disabled.
- Atomically fast-forwarded `origin/release` and pushed tag `v3.3.0-rc.1`. Release run
  https://github.com/AcrylicShrimp/dlsite-manager/actions/runs/34462503175 passed the
  tag/branch/version/signing-secret guard and started macOS, Windows, and Linux jobs.
  CI run: https://github.com/AcrylicShrimp/dlsite-manager/actions/runs/34462505189.
  Builds/publication are still in progress, not verified complete. The workflow publishes
  a prerelease on success; stable publication and native/live/updater acceptance remain
  pending, and AppImage folder-opening issue #47 has no dedicated fix in this candidate.
  The detailed candidate release notes are committed; the existing workflow initially
  uses its generic automated-artifact description on GitHub.

- Investigated the RC Windows failure: compilation completed, then WiX/MSI rejected
  the alphabetic `rc.1` version suffix. macOS/Linux succeeded; release publication
  was skipped. Release-branch fix `f1d74a3` selects NSIS only for Windows prereleases
  and keeps stable packaging unchanged. Parsed YAML and validated all six OS ×
  prerelease/stable command paths. Application code and `v3.3.0-rc.1` tag are unchanged.
  Dispatched corrected workflow from `release` for the same tag:
  https://github.com/AcrylicShrimp/dlsite-manager/actions/runs/34463778788.
  The retry result is pending. The release workflow/design/log fix remains on the
  release branch and needs merging back to main before the next release preparation.

- User clarified MSI should remain available for RCs. Superseded the NSIS-only fix
  with release commit `5ee5b7a`: Windows RC builds pass an explicit numeric WiX version
  (`3.3.0-rc.1` → `3.3.0.1`) while keeping MSI and NSIS, original app/tag versions,
  filenames, and updater metadata. Cancelled retry `34463778788` and started
  https://github.com/AcrylicShrimp/dlsite-manager/actions/runs/34464213959.
  YAML/bash and all platform/channel/RC-boundary/error-path dry runs passed. MSI
  ignores the fourth field for comparison; current Tauri upgrade settings support
  related-version replacement, but native install/update acceptance is still pending.
  Build/publication results are pending; merge the final release workflow fix into
  main before the next release. This supersedes the preceding NSIS-only handoff.


## 2026-09-10

- Started the user-requested release from `69cc077` (latest main CI `34316175494`
  passed), comparing all changes since published `v3.2.2`. Selected minor `3.3.0`
  for pagination, TOTP login, and Linux AppImage support, with `3.3.0-rc.1` as the
  first candidate because live/native acceptance remains pending. Updated both app
  JSON versions, all nine Rust package manifests, and only their Cargo.lock entries.
- Added `docs/releases/3.3.0-rc.1.md` with changes, version rationale, upgrade behavior,
  and explicit live-auth/native/signing/#47 limitations. Updated the release-candidate
  and dependency-refresh trackers. The new release request supersedes the previous
  session's hold on starting an RC; stable publication still needs the recorded
  acceptance checks. Used a separate `codex/release-3.3.0-rc.1` worktree so the main
  checkout's uncommitted #47 investigation and work-log edits remain untouched.
- Validation passed: all JSON/Rust/lockfile versions agree; `cargo fmt --all --check`;
  `cargo clippy --workspace --all-targets --offline --locked -- -D warnings`;
  `cargo test --workspace --offline --quiet` (191 unit tests, plus 7 gated live/fixture
  cases that self-skipped); frozen pnpm install; `pnpm check` (0 errors/warnings),
  `pnpm test` (10 passed), `pnpm build`; `git diff --check`. Set all four documented
  live/fixture gates to 0. Used Node 22.23.2/pnpm 12.3.4 via npx and reused the local
  Cargo target cache. No app launch or real-account/data test was performed.
- Confirmed the updater signing secret exists and origin/release is an ancestor of
  the candidate. Next: fast-forward the remote release branch and push `v3.3.0-rc.1`
  to start macOS/Windows/Linux artifact builds. The existing workflow publishes RCs
  as prereleases; the stable updater endpoint continues to resolve the stable release.

- Diagnosed Windows failure in release run `34462503175`: Rust/frontend compilation
  succeeded, but WiX rejected `3.3.0-rc.1` because its prerelease identifier is not
  numeric-only. macOS/Linux jobs succeeded; publication was skipped. Updated the
  workflow to select NSIS only for Windows prereleases, preserving stable MSI/NSIS
  builds and the existing NSIS updater format. Documented the packaging constraint
  and workflow-only retry procedure in the updater design.
- Validation: parsed release YAML and exercised the extracted build shell step with
  a stub pnpm for all six OS × RC/stable combinations; every command matched the
  intended bundle selection. `git diff --check` passed. No application code/version
  changed, so application tests were not repeated. The same immutable RC tag will be
  built via workflow_dispatch using the corrected workflow on `release`; actual
  Windows NSIS packaging/signing still requires the runner result. Merge this release
  workflow fix back into main before preparing a later release from main.

- Restored MSI support after the user clarified that RCs should still have MSI
  installers. Replaced the NSIS-only workaround with a build-time
  `bundle.windows.wix.version` override: app/tag `3.3.0-rc.1` → MSI `3.3.0.1`.
  Both default Windows installers remain enabled; filenames, app version, and updater
  metadata keep SemVer. Cancelled the superseded NSIS-only retry `34463778788`.
- Checked the exact Tauri CLI 2.11.4 WiX converter/template and Microsoft ProductVersion
  documentation: explicit wix.version bypasses the failing conversion; MSI compares only
  the first three fields. Existing Tauri upgrade settings allow related-version replacement;
  the fourth field is not a strict RC ordering guarantee. Recorded that boundary and kept
  native RC-to-stable installation verification pending in the updater design.
- Validation passed: YAML parse, bash syntax, extracted actual shell/Node step across
  all six platform/channel combinations plus RC2 and maximum MSI fields, and rejection
  of unsupported suffixes/overflow before invoking pnpm. The first local dry run caught
  Bash 3.2's nounset behavior for empty arrays; initializing the argument array with
  `tauri build` fixed it, and every case passed afterward. `git diff --check` passed.
  No app source/tag/version change or extra app test run; Windows packaging/signing
  will be checked in a fresh dispatch of the corrected release workflow.

- Completed the requested commit/push and release-to-main integration. Committed the
  remaining main-checkout documentation as `4b930ff` and pushed it. Prepared the merge
  of `origin/release` (`5ee5b7a`); resolved the sole work-log conflict by preserving
  every main entry and appending every release entry. The #47 investigation is retained.
- Release run `34464213959` succeeded on macOS, Windows, and Linux and published
  `v3.3.0-rc.1` as a prerelease. Downloaded the Windows artifact and verified both
  RC-named MSI/NSIS installers, both signature files, and all SHA-256 checksums.
  Verified 13 GitHub release assets including `latest.json`; the stable endpoint
  still resolves `v3.2.2`. Updated the published release notes and candidate tracker.
  No installer was executed and no live authentication or updater installation was tested.
- Merge validation: source/config matches the successful release branch; differences
  are only documentation. All app/9 Rust package/lockfile versions match `3.3.0-rc.1`,
  rustfmt and staged whitespace checks passed. Release-branch CI `34464208319` passed.
  No redundant application tests were rerun for this documentation-only conflict
  resolution. The merge commit will run main CI; manual/native acceptance remains
  pending before a stable release. The existing RC tag is unchanged.


## 2026-09-11

- Prepared an isolated author/committer email repair after the user reported incorrect
  attribution. Eight recent commits used `ashrimp@ashrimp-mms.local`; local Git config,
  historical maintainer commits, and the GitHub profile agree on
  `AcrylicShrimp <led789zxpp@naver.com>`. Corrected only the matching maintainer identity
  and the RC tagger; unrelated contributors and the older unattributed `a <a>` commit
  remain unchanged. Future commits already use the corrected current Git configuration.
- Preserved every original tree, commit message, author/committer timestamp, and merge
  parent order while replacing the affected identities and parent object references.
  `git fsck --full --no-reflogs`, exact tree/message/date/parent checks, and a scan for
  remaining machine-local email metadata passed. Application tests are unnecessary
  for this metadata-only rewrite; this work-log entry is the only added file content.
- Preserved a verified pre-rewrite Git bundle outside the repository. Remote history
  replacement requires main/release/RC-tag updates with exact expected-old leases.
  The Release workflow must be paused while replacing the existing tag and restored
  afterward to preserve the already-published 13 assets and updater signatures.
  Remote branches, tags, workflow state, and release assets were unchanged during
  preparation; publication is pending the user's approval of the history replacement.
- Original → corrected commit IDs (historical work-log references above use the originals):
  - `8855893` → `cd05302` — fix: harden two-factor auth and download recovery
  - `2bf5328` → `7622b0e` — fix: close release review gaps and prepare isolated QA
  - `69cc077` → `c35d778` — chore: update dependencies and migrate frontend tooling
  - `4b930ff` → `fdedb56` — docs: record release preparation and AppImage investigation
  - `7098f91` → `e87e754` — chore: prepare v3.3.0-rc.1 release
  - `f1d74a3` → `4d87919` — fix: use NSIS for Windows release candidates
  - `5ee5b7a` → `451e46e` — fix: retain MSI installers with numeric RC package versions
  - `35203cb` → `c3a1e2d` — Merge release into main after v3.3.0-rc.1 publication

- After explicit user approval, atomically replaced remote main, release, and
  `v3.3.0-rc.1` using an exact expected-old force-with-lease for every ref. Paused the
  Release workflow for the tag update and restored its previously active state in a
  finally block. Verified no replacement release run was triggered and all 13 release
  asset IDs, names, sizes, and SHA-256 digests remained identical.
- Synchronized both original worktrees with `git reset --keep` after checking that
  their working trees and old HEADs had not changed. All referenced commit identities
  are free of the incorrect machine-local email. GitHub resolves both author and
  committer of the rewritten merge to AcrylicShrimp / led789zxpp@naver.com. Updated
  the candidate tracker with the rewritten RC target while retaining original build
  provenance. The pre-rewrite bundle and full mapping remain in the sibling
  `dlsite-manager-email-repair-20260911-41x3n6m9` directory. Validation: exact remote
  ref/asset comparisons, GitHub identity lookup, clean worktrees, and whitespace checks;
  no application tests rerun for metadata and documentation changes.

## 2026-09-27

- Raised `@tauri-apps/cli` from 2.11.4 to 2.12.0 in `package.json` and
  `pnpm-lock.yaml` to adopt the released AppImage packaging fix in Tauri #15804.
  The CLI embeds the bundler that removes bundled xdg-open/xdg-utils; application
  Rust/runtime and opener versions remain unchanged. Retained pnpm's generated,
  exact-version release-age exceptions for the CLI and its platform binaries in
  `pnpm-workspace.yaml`, allowing this newly published version to install in CI.
- Documented the upstream-first packaging choice and remaining desktop acceptance
  in `docs/designs/2026-05-12.01-manual-auto-update.md`. This supersedes the custom
  opener proposal in the September 6 investigation as the immediate next step.
  Issue #47 still needs a newly built AppImage tested on the reporter's Linux desktop;
  inherited environment-variable conflicts are not proven resolved by this change.
- Validation passed with pnpm 12.3.4 via `npx` (pnpm was absent from the shell PATH):
  `pnpm install --frozen-lockfile`, `pnpm tauri --version` (2.12.0),
  `pnpm tauri info`, `pnpm check` (0 errors/warnings), and
  `pnpm tauri build --debug --bundles app --config src-tauri/tauri.qa.conf.json -- --locked`
  (frontend build, Rust compilation, and ad-hoc-signed macOS QA app bundle).
  `git diff --check` passed. Linux AppImage build/runtime verification was not run
  on this macOS host; no release was published or existing artifact replaced.

- Prepared stable 3.3.0 at the maintainer's explicit request, superseding the earlier
  RC-only publication hold without claiming outstanding manual acceptance passed.
  Updated all nine Rust package versions, Cargo.lock, package.json, and Tauri config;
  added `docs/releases/3.3.0.md` with changes and remaining live/Linux verification.
- Updated the final AppImage signing command to pass the validated `--app-version`
  required to retain CLI 2.12.0's authenticated version metadata after repacking.
  The maintainer also requested a concise #47 release comment and issue closure
  after successful publication, while disclosing unavailable Linux desktop testing.
- Validation passed: `cargo fmt --all --check`, `cargo test --workspace --locked`
  (live/fixture cases remain environment-gated),
  `cargo clippy --workspace --all-targets --locked -- -D warnings`, frozen pnpm
  installation, `pnpm check` (0 errors/warnings), `pnpm test` (10 passed), and
  `pnpm build`. Workflow YAML parsing, all embedded shell syntax, version consistency,
  CLI signing-option inspection, and `git diff --check` passed. Python lacked PyYAML;
  workflow validation used the installed Ruby YAML parser instead. Remote platform
  builds, final asset/signature checks, stable publication, and #47 follow-up are next.

- Published stable `v3.3.0` from release commit `d8108dd` after both main/release CI
  runs (`36319639686`, `36319639799`) and all macOS/Windows/Linux jobs in release
  run `36319639931` succeeded. Downloaded all 13 draft assets and checked every
  SHA-256 checksum, all four updater signatures against the committed public key
  (including authenticated 3.3.0 version comments), and all three updater entries.
  Updated release notes, published the draft as a non-prerelease, and marked it latest.
- Confirmed the public stable updater endpoint serves metadata identical to the
  verified 3.3.0 asset. Published artifacts were not executed; live authentication,
  interactive installation/update, and Linux desktop folder opening remain unverified.
  Added the validation provenance to `docs/releases/3.3.0.md`.
- At the maintainer's explicit request, posted the concise #47 comment linking the
  release, disclosing the lack of a Linux machine, and asking for remaining failures:
  https://github.com/AcrylicShrimp/dlsite-manager/issues/47#issuecomment-5855994171
  Closed #47 as completed and verified its closed state and posted comment.
  Closure records delivery of the upstream fix, not a verified Linux desktop result.

## 2026-09-28

- Finalized the agreed logging redesign in
  `docs/designs/2026-09-28.00-diagnostic-logging.md`: one always-on system, no detailed
  recording mode/timer, correlated command/job/phase evidence, allowlisted inherited
  and child environments, truthful desktop-open outcomes, bounded storage/health,
  privacy at collection, and support export independent of folder opening.
- Defined module ownership, event fields, safe error/output conversion, initial resource
  limits, bootstrap and frontend reporting failures, legacy-log handling, acceptance
  scenarios, and ordered next architecture slices. Kept #47's root cause and real
  desktop acceptance unproven; helper pipe/deadline behavior requires platform tests.
  Linked the superseding design from the existing audit and job design documents.
- Validation: manually stress-checked concurrent operations, missing/nonzero/slow
  helpers, inherited output pipes, private environment/output values, queue/disk
  exhaustion, retention/export races, and IPC/save failures. Document checks passed
  for local links, unique headings, balanced fences, required agreements, and
  whitespace. No source edits, implementation tests, release, or GitHub comment:
  this session was explicitly design-only. Next work starts with the safe event,
  writer, and health contract plus fault-injection tests.

- Ran the user-requested `fresh-context-review` loop for the diagnostics design with
  two separate read-only agents, neither inheriting the conversation. Both returned
  PASS_WITH_NOTES and no blocking findings; before/after hashes confirmed no reviewer
  edits. Verified the first round's three notes against the code/document and fixed
  them: exclude existing body snippets, distinguish pre-handler IPC rejection, and
  explicitly merge sanitized ring/disk evidence with shared intake-assigned IDs.
- The second fresh review found only implementation-level notes: set numeric budgets
  for frontend fallback/deduplication/alias state and specify the opener operation
  tree so acceptance, observation, and reaping cannot create duplicate terminal events.
  Recorded these as non-blocking implementation-plan obligations in the design. No
  reviewer claims were rejected or left inconclusive. Document structure/link and
  whitespace checks passed; no implementation tests run for this documentation-only
  review. Packaged Linux helper/pipe behavior and #47 remain runtime verification work.

- Implemented the agreed diagnostics redesign in `dm-audit`, with one sanitized event
  stream, run/operation/job correlation, bounded queue/ring, background disk writer,
  4 MiB rotation, seven-day/50 MiB retention, OS leases, health/drop counters, storage
  retry, bounded shutdown flush, and ZIP export merging disk/ring identities. Export
  skips legacy/symlink inputs, preserves existing destinations, and reports missing
  ranges, malformed records, incomplete operations, and omitted context.
- Added allowlisted startup/child environment snapshots and path aliases, bounded
  output classification, build/platform metadata, early Tauri bootstrap, typed command
  causes, HTTP role/status/duration/transport evidence, job phase/panic handling, and
  filesystem prepare/install/rollback/cleanup milestones. Removed the parallel raw
  tracing file sink. Wrapped frontend/native calls with bounded safe reporting and
  added Activity export/operation details/copy-summary and saved-path controls.
- Consolidated folder/link dispatch in `src-tauri/src/desktop.rs`. Linux retains opener
  helper order and helper-specific environment overrides, then observes an owned
  subprocess without delaying command acceptance. Exit, signal, output truncation/
  completion, and observation timeout remain distinct. After timeout, bounded readers
  drain/discard while reaping rather than closing pipes and risking SIGPIPE; the
  observer slot stays occupied. This is documented as a design refinement, not a #47 fix.
- Validation: `cargo test --workspace --locked --quiet` passed (live gates disabled; seven
  live/optional fixtures self-skipped). Final focused audit/
  desktop tests passed; `cargo clippy --workspace --all-targets --locked -- -D warnings`,
  `cargo fmt --all --check`, `pnpm check` (0 errors/warnings), and `pnpm test` (13 tests)
  passed. Tests inspect actual JSONL/ZIP privacy, storage failure/recovery, retention
  leases, saturation, context isolation, safe tracing, IPC recovery/flooding, and real
  subprocess nonzero/signal/large-output/deadline/inherited-pipe behavior on macOS.
- During verification, fixed output classes being reclassified as unknown, stale disk
  metadata overriding the current memory snapshot, permanent storage initialization
  failure, missing WSL helper environment overrides, repeated phase logging, and task
  panic leaving jobs active. All were resolved before the passing validation above.
- The macOS debug QA bundle built with the QA identifier and passed ad-hoc code-signature
  verification. Updated the design's implementation notes and `docs/todo.md` with
  remaining packaged Linux/Windows/native UI acceptance. No live account testing,
  production-profile launch, version bump, release publication, or issue update was
  performed. Linux AppImage and actual desktop opening remain unverified.

- Final boundary checks additionally preserve PATH fallback after a denied candidate,
  handle an unset PATH, record resolved helper symlinks/AppImage origin, validate
  inherited job IDs, and reject a symlinked diagnostics root during export. The
  symlink-root regression confirms that the outside directory is untouched and
  bounded ring evidence still exports. These changes do not establish Linux desktop
  acceptance; that remains the next platform check.

- Ran the requested `fresh-context-review` of the diagnostics implementation with one
  fresh-context, read-only reviewer. Recorded diff/status plus SHA-256 baselines for
  all 35 changed/untracked files; post-review hashes showed no reviewer modifications.
  Verdict: BLOCK. Locally verified three blockers: manager-owned output pipes can
  SIGPIPE surviving desktop processes on app exit (and launch lost setsid isolation),
  export budgets records before resolving the selected operation tree, and wrapped
  download/archive errors lose available typed causes during privacy projection.
  Also verified the minor historical-drop/flush-completion conflation.
- Independently reproduced the process-lifetime problem with separate-session shell
  children: closed reader => exit -13; previous null output => exit 0. Confirmed the
  other findings against export selection, error conversion/privacy, and flush/writer
  control flow. No claims rejected or inconclusive. Existing passing tests do not
  exercise these missing cases. No source edits or release performed in this review.
- Paused after round 1 under the skill's architecture escalation rule: preserving
  independent desktop-process lifetime while capturing output needs an explicit
  design decision, not a silent launch behavior change. Recorded accepted findings,
  required regression scenarios, and the two lifetime/observation alternatives in
  the design and `docs/todo.md`. Validation this turn: subprocess reproduction and
  `git diff --check`; code tests were not rerun because only review documentation changed.

- Applied the maintainer's explicit decision after review: diagnostics must preserve
  the existing Tauri opener. Removed the custom Linux launcher, stdout/stderr pipes,
  observers, output classifiers, child-environment reconstruction, and direct `open`
  dependency. Every platform delegates to the original plugin; logs describe the
  sanitized parent environment and API acceptance/error, with child details and
  desktop completion explicitly unobserved. Updated the design and next steps.
- Corrected the other verified review findings: export discovers operation context
  before bounded record selection; wrapped download/archive failures preserve safe
  archive subtypes and OS codes; flush tickets report their own outcome independently
  of historical drops. Added actual JSONL/ZIP regressions for distinct typed failures,
  old selected-operation evidence in a >20 MiB retained run, and storage recovery.
- Focused validation: all 13 dm-audit and 74 dm-library tests passed; frontend tests
  (13), Svelte typecheck (0 errors/warnings), and `git diff --check` passed. An obsolete
  output-classifier assertion initially failed after removing capture; removed it and
  reran the focused suites successfully. Full workspace checks and round-2 independent
  review follow. No Linux desktop validation or release was performed.

- Full validation after opener restoration passed: `cargo test --workspace --locked
  --quiet` with live gates disabled; `cargo clippy --workspace --all-targets --locked
  -- -D warnings`; `cargo fmt --all --check`; frontend tests/typecheck; macOS debug QA
  app build and `codesign --verify --deep --strict`. No packaged Linux/Windows runtime
  or native UI acceptance was performed.
- Round 2 fresh-context, read-only review returned BLOCK; all 36 baseline hashes were
  unchanged. Confirmed the original Tauri opener, scope-first export, wrapped single-job
  causes and flush-result corrections. Verified two remaining P2 gaps locally: bulk
  aggregation loses individual typed causes/work references and `partial_failure`
  projects to `unclassified`; post-sync failure under `output.localScan` is dropped,
  leaving only a successful sync with no durable scan failure. A compiled `/tmp`
  projection probe reproduced both omissions; source tracing confirmed no alternative
  structured failure event. No claims rejected or inconclusive.
- Paused the loop per fresh-context-review's repeated-blocking-class rule: failure
  evidence loss recurred at consumed-suboperation boundaries. Updated design/todo
  with the explicit next correction and JSONL/ZIP scenarios. Applied no additional
  source changes after round 2 and did not publish a release or update issue #47.

- Resumed after the maintainer explicitly requested fixes for both round-2 findings.
  `dm-library` now passes structured causes in bulk `WorkFailed` progress before
  discarding the typed error. The Tauri progress adapter records a bounded, sanitized
  cause with work alias, phase and current job context. Added `partial_failure` to the
  fixed diagnostic code vocabulary; aggregate raw failure arrays remain excluded.
- Extracted the existing post-sync scan result adaptation into `post_sync_scan_output`
  and record its failed cause before preserving the existing warning/output. Successful
  sync and bulk partial-failure business outcomes remain unchanged. Opener unchanged.
- Focused tests passed: real library mixed-success bulk test verifies structured cause
  propagation; two Tauri tests inspect actual JSONL and exported ZIP for distinct
  permission/disk-full/archive causes, private-data omission, work aliases, correlated
  job identities, failed bulk terminal and successful sync with failed scan. Updated
  diagnostic design/todo with the consumed-error boundary. Workspace validation and a
  fresh independent review of these corrections follow.

- Completed the maintainer-requested corrections. Full locked workspace tests (live
  gates disabled), locked workspace/all-target Clippy with `-D warnings`, rustfmt and
  diff checks passed. No frontend or opener changes; their checks were not repeated.
  The macOS bundle was not rebuilt for this correction; prior packaging validation
  predates it. Native Linux/Windows and issue #47 verification remain pending.
- One resumed fresh-context review returned PASS with no blocking/minor findings.
  Locally verified production call sites, privacy/context propagation, parent outcomes,
  and actual JSONL/ZIP regressions; all 37 pre-review hashes were unchanged. No rejected
  or inconclusive claims. Updated design status and removed the resolved corrections
  from next steps. No version bump, release, or issue comment was performed.

- Added `scripts/linux-qa.sh`, guest provisioning/session/capture helpers and an
  optional Playwright/noVNC driver; documented usage and boundaries in
  `docs/linux-qa.md`. Provisioned isolated OrbStack Ubuntu 22.04 amd64 `dlsite-qa`
  with Xvfb/IceWM, private D-Bus, Thunar and authenticated loopback VNC/noVNC.
  Local assets/password/screenshots stay under ignored `.linux-qa/`.
- Corrected setup findings: root-owned intermediate home directories initially
  prevented app startup; created those directories with qa ownership. Minimal
  desktop needed GLib tools and MIME handlers, and must identify as IceWM rather
  than pretend to be XFCE. Initial missing-handler failure still appeared as a
  successful open request in v3.3.0 audit logs, confirming why actual windows matter.
  SSH forwarding attempt did not serve HTTP; verified OrbStack's direct localhost
  forwarding and removed the tunnel. Narrowed checksum selection to exclude `.sig`.
- Verified the published v3.3.0 checksum, normal AppImage launch, browser-driven
  Library/Downloads/Settings/Activity rendering, shell `xdg-open`, and app Activity
  Open Folder after quitting Thunar: a real file-manager window showed the app log
  directory. Local Library capture has no white bottom bar; original screenshot
  cause and reporter's issue #47 environment remain unresolved. The release tested
  predates main's diagnostic overhaul; no new export acceptance is claimed.
- Validation: repeated provisioning and stop/start, HTTP noVNC access, Playwright
  mouse input/screenshots, guest screenshot/window inventory/journal capture,
  `bash -n scripts/linux-qa.sh scripts/linux-qa/*.sh`, Node syntax check and diff
  check. App source unchanged; no app builds/unit tests were needed. No release,
  commit/push, or issue comment was made for this environment task.

- Investigated the user-observed updater failure in Linux v3.3.0. Captured the
  on-screen `Could not fetch a valid release JSON from the remote` error. Direct
  curl fetched valid published v3.3.0 metadata from both Mac and guest. Matching
  updater 2.11.0's `Accept: application/json` returned HTTP 500 on both; changing
  only Accept to `*/*` returned 200 on Mac, and changing user agent did not remove
  the JSON-Accept failure. The direct versioned asset URL also returned 500 with
  JSON Accept. Local upstream source confirms this header default and loss of HTTP
  status detail in the `ReleaseNotFound` error. Recorded the proposed explicit
  header override for follow-up; no application code or release was changed.

- Committed the local Linux QA environment as `8db5ee9` at the maintainer's request.
  Updated the existing native updater call to send `Accept: */*`; JSON parsing and
  signature verification remain with Tauri. Recorded the HTTP compatibility choice
  in the updater design. Frontend tests (13), Svelte check (0 errors/warnings),
  production frontend build and diff check passed.
- Preparing stable 3.4.0 from main, including the previously reviewed diagnostic
  overhaul and updater repair. Updated package/Tauri/Cargo versions and release
  notes. Minor version reflects additive diagnostics capabilities. Maintainer
  explicitly authorized commit, main push and stable publication. Existing release
  automation still builds drafts from tags reachable from `release`; publication
  follows artifact validation and Linux runtime checks. Older clients failing to
  fetch metadata will need a manual download; release notes state this limitation.

- Pushed main and fast-forwarded release to `10f23fd`, then tagged `v3.4.0`. Main
  CI `36373358652`, release CI `36373361704`, and all three platform release builds
  in `36373364273` passed. Downloaded all 13 uploaded assets and verified every
  checksum, four Ed25519 updater signatures and signed version comments, plus all
  three manifest URLs/signatures. macOS strict/deep codesign verification passed.
- Exercised the actual 3.4.0 AppImage through browser/noVNC: update check changed
  from JSON failure to up-to-date; native export cancel/retry saved a valid ZIP;
  inspected complete sequences/flush, version/platform/environment metadata and
  updater success, with raw QA home/mount paths absent. After quitting Thunar,
  Activity Open Folder displayed its log directory. Clipboard write failed but
  exposed the support-summary text fallback. GTK clipboard probe was unavailable
  because the minimal guest lacks its GI namespace; no clipboard success claimed.
  Recorded the narrow-window Activity layout limitation and missing guest Downloads
  setting for follow-up, without modifying release source or opener behavior.
- Published v3.4.0 as non-draft, non-prerelease Latest at 2026-09-28 03:35:07 UTC,
  under the user's explicit stable-release authorization. Public latest.json now
  serves 3.4.0 and the three expected platforms. Updated release/QA notes and next
  steps. Issue #47 reporter environment, real update installation, live accounts,
  Wayland/GPU and native Windows UI remain unverified; no issue comment was sent.

- Fixed Activity overflow after the maintainer requested it. `ActivityView.svelte`
  now scrolls the complete view and keeps both job/audit grid rows at least 220px
  high, preserving their internal list scrolling and distributing spare height on
  larger windows. Removed the inconsistent narrow-width row override. Added an
  InAppShell Storybook variant using the actual sidebar/header and documented the
  scroll boundary in the workbench design. #47 remains upstream-waiting as directed.
- Validation: Svelte check (0 errors/warnings), production frontend build and diff
  check passed. Browser-driven Storybook checks in Chromium and WebKit covered
  800×600, 1440×1100 and 390×700 with exported-path status plus support-summary text
  expanded. Wheel scrolling exposed Open Folder; a real coordinate click reached
  its callback; audit-list scrolling and absence of horizontal overflow were checked.
  Reapplying the old CSS at 800px reproduced the blocked outer wheel scroll in both
  engines. Native diagnostic commands were fixture responses for these layout checks.
  No Rust change or new unit test; no packaged AppImage rebuild, commit or release.

- The maintainer rejected the nested-scroll Activity layout and requested an
  application-wide UI/UX redesign. Entered design-only discussion; recorded
  official Heroic, qBittorrent, Zotero, calibre and HandBrake references in
  `docs/ui-reference-research.md`, separating observations from proposals. Viewed
  official Heroic library/download, qBittorrent and HandBrake queue screenshots;
  product wheel behavior was not tested. calibre browser navigation timed out,
  but its official manual was available through web retrieval. Updated next steps
  so the prior scroll patch is not mistaken for an accepted release-ready design.
  No source changes or runtime tests in this research step; documentation diff
  checked for whitespace. Navigation/details decisions remain open.

- Built the explicitly requested five-screen Storybook redesign prototype and
  A/B workbench under `src/stories/redesign/`, with shared synthetic fixtures and
  Redesign/Compare + Redesign/Workspace stories. The baseline composes working-tree
  production views; the draft uses a common single content scroller, concurrent
  download overview, separated history/log views and on-demand details/export.
  Equal-sized iframes support side-by-side or same-position switching, synchronized
  navigation/scenarios and 800×600, 1200×800, 390×700 viewport selection. Recorded
  prototype limits and non-final design choices in `docs/ui-redesign-preview.md`.
- Validation: Svelte check passed with zero diagnostics; Storybook production
  bundle passed. Chromium/WebKit checks covered all five views at all three sizes,
  long/empty data, real wheel scrolling, preserved scroll on dialog/navigation
  return, search, failure-to-export flow, account/settings edits, and synchronized
  comparison canvases. Fixed stale preview notifications intercepting next-view
  controls. A narrow WebKit check needed settled layout before wheel input; the
  complete rerun passed. Scoped axe WCAG 2 A/AA checks found no violations on the
  five default draft workspaces. Native actions remain simulated; no production
  integration, packaged runtime validation, commit or release in this step.

- Addressed maintainer feedback on the Storybook draft: retain the accepted
  thumbnail/title/maker grid while restoring all production filter groups and
  the complete product-detail field/action surface. `DraftLibraryFilters` reuses
  production `LibraryFilters`; both comparison canvases now have functional
  fixture search/filter/sort and details. Added a shared story-only query/detail
  projection, richer multi-owner/local-only/failed-work fixtures, and
  `DraftProductDetail` with credits, identity, dates, ownership, download paths,
  error information, translated variants, cover preview, copy and custom tags.
  Tags update the grid, search and facet counts in memory. Native actions remain
  simulated. Added conditional Back to top with reduced-motion handling and
  heading focus; detail close stays visible during long scrolling.
- Recorded a capability preservation matrix and clarified that visual simplification
  does not authorize dropping functionality. Validation: Svelte check has zero
  diagnostics; Storybook build passed. Chromium/WebKit checks at 800×600,
  1200×800 and 390×700 exercised filter combinations/tag cycling, tag edit/search,
  full/sparse/error details, baseline detail access, and top navigation. Full
  five-view comparison/scroll-return checks also passed; scoped axe checks found
  no WCAG 2 A/AA violations in expanded filters/detail. Browser tests were rerun
  after formatting HMR and initial Storybook args interfered with fixture setup;
  final tests explicitly wait for mounting before selecting their scenario.
  No production API changes, packaged runtime test, commit or release.

- Refined the Storybook draft after visual feedback: fixed zero horizontal padding
  on shared text actions and sidebar download buttons; kept row-title hover
  text-only. Main Back to top is now an icon-only 40px circle with accessible name
  and tooltip. Reorganized `DraftProductDetail` around identity/status and visible
  custom/DLsite tags, compact credits, and initially collapsed metadata groups;
  retained every field/action and kept download errors visible near the top.
  Added `DraftWorkBadges` shared by covers/details, preserving existing kind hues
  and showing age ratings alongside them; moved downloaded markers away from badges.
- Validation: `pnpm check` has zero errors/warnings; Storybook build passed.
  Chromium/WebKit at 800×600, 1200×800 and 390×700 passed hover padding, badge
  colors/fit, visible tags, tag add/dedup/remove, metadata disclosure/field access,
  visible download error, dialog overflow and icon-only Back to top behavior.
  Visually checked desktop and narrow WebKit detail captures. Driver/captures are
  ignored under `.linux-qa/`; `git diff --check` passed. Production UI is unchanged.

- Replaced the draft library's completed checkmark with requested status icons:
  unmarked when not downloaded, clock when queued, download arrow / open box
  while downloading / unpacking, folder when available locally. Added state
  tooltips and accessible names. Active jobs override saved product state;
  cancelling a preview download clears its stale in-progress state. Shared
  fixtures now include an unpacking job, with matching file-progress text.
- Validation: Svelte check passed without diagnostics. Chromium/WebKit at 800px
  and 390px passed state/icon counts, badge separation, queue addition,
  running/queued cancellation and no horizontal overflow. Visually inspected
  the desktop capture; `git diff --check` passed. Storybook prototype only.

- Refined draft custom-tag chips: removed the rounded inner divider that made
  removal look like a second attached button. Chips now have one outer outline,
  a compact label and inset 24px remove target with hover/focus feedback.
  Chromium/WebKit checks passed Korean tag addition, keyboard removal and narrow
  layout with a 64-character Korean tag; visually checked the hover capture.
  CSS-only change; no additional build needed. `git diff --check` passed.

- Removed redundant explanatory copy from the Storybook draft following maintainer
  feedback: logging assurance/export introduction, page and brand taglines,
  download destination/future-list text, duplicate waiting-state text, account
  credential reassurance and obvious library-folder description. Export retains
  scope selection/action; staging-folder distinction, recovery guidance, errors,
  bulk scope and prototype-only notices remain. Removed orphaned CSS and adjusted
  settings/footer spacing. Recorded the copy rule in `docs/ui-redesign-preview.md`.
- Validation: Svelte check passed with zero diagnostics after removing an unused
  About paragraph selector. Chromium/WebKit at 800px and 390px passed all five
  view layouts, export scope/action and retained settings controls/explanation.
  `git diff --check` passed. Draft only; no production UI changes.

- Corrected the previous padding fixes: oversized sidebar children/negative
  offsets and tag hover backgrounds attached to unpadded text caused inconsistent
  bounds. Introduced story-only `DraftButton` for repeated sidebar/text/icon
  controls and `DraftTagChip` for padded copy/remove hit areas; migrated their
  workspace/detail usages. Menu and queue rows now share container width and
  horizontal insets. Adjusted sidebar parent spacing to fit 800×600 without
  overflow. Removed negative version spacing and tab underline offsets.
- Replaced the detail header's negative padding compensation with an unpadded
  dialog containing separately padded sticky header/body. Documented primitive
  ownership and the no-overflow-compensation layout rule in preview/workbench notes.
- Validation: Svelte check and Storybook build passed. Chromium/WebKit at 800×600,
  1200×800 and 390×700 passed exact sidebar boundary/padding comparisons, five-view
  layout, tag hover geometry/long Korean labels/keyboard removal, sticky header
  visibility and actual close clicks, export and account dialogs. Initial driver
  used an exact Activity name that omitted its failed-job accessible label; updated
  locator and reran successfully. Desktop hover captures visually checked;
  `git diff --check` passed. No production control replacement or release.

- Added Tailwind 4.3.3 and its Vite plugin for the Storybook draft after maintainer
  feedback that per-screen CSS was repeatedly missing control padding. Utilities
  and variables use the `dm` prefix with no Preflight reset. Production app theme
  and the Current comparison canvas remain separate. Restarted Storybook after
  installing the plugin so the running workbench compiled utilities correctly.
- Expanded shared controls: primary/secondary/text/icon/navigation buttons,
  tabs/filter choices, padded clickable history/log rows, download/account rows,
  sidebar, progress, tags and work/age badges. Moved ordinary dialog/form actions
  onto the button primitive. History/log, download and account rows use 16px
  insets; removed the redundant active-download location hint. Added the
  Redesign/Controls/Shared story for hover/focus/disabled/narrow inspection.
- Centralized literal draft colors in `src/stories/redesign/draft.css` as semantic
  surface/text/border/action/selection/error roles, separate kind/age/source/tag
  palettes, and status colors. Remaining scoped page/detail CSS references the
  same tokens. A scoped bridge themes the reused production LibraryFilters,
  including excluded tags, without altering the baseline. Native actions remain
  simulated. Documented the theme boundary and component ownership in design notes.
- Validation: Svelte check passed with zero diagnostics; all 13 frontend tests
  passed; Storybook and application builds passed. Chromium/WebKit at 800×600,
  1200×800 and 390×700 passed five-view interactions, actual wheel scrolling,
  scroll restoration, A/B data/navigation/viewport synchronization, sidebar bounds,
  tag hit areas/long labels/removal, and sticky dialogs. Additional checks passed
  semantic-token propagation across surfaces, unchanged kind colors/baseline,
  shared-control hover/focus/disabled behavior, all library filters and tag
  editing/search, filter theme overrides and destructive-action tone. Color
  assertions wait for the production filter's 120ms transition before sampling.
  Visually checked desktop rows and narrow controls/detail captures.
  `git diff --check` passed; no raw colors or compensating negative margins remain
  in Draft components. No production UI migration, commit or release.

- Replaced duplicate library/log search markup with `DraftSearchField`. Removed
  the input's inset rectangular focus outline; the existing outer border changes
  color on focus, preserving keyboard visibility without adding another box.
  Clearing a library query now returns focus to the input. Uses shared Tailwind
  spacing and semantic colors; other form fields retain their focus styles.
- Validation: Svelte check passed. Chromium/WebKit at 800px and 390px passed
  keyboard entry, no inner outline, stable field bounds, filtering, clear/refocus
  and log search; visually checked the focused search capture. An overbroad
  markup replacement was caught by the compiler and restored before validation;
  full five-view/A-B checks at all three sizes and library filter/tag checks were
  rerun successfully. Query test uses a unique work ID because fixture titles
  repeat; filter color checks await the actual transition result rather than a
  fixed delay. `git diff --check` passed. Storybook draft only.

- Aligned the search clear control with the leading search icon using equal 32px
  slots and parent padding. Added the shared button's field-icon variant: no hover
  fill, semantic text hover and inset keyboard focus. Reserved the clear slot so
  typing/clearing does not change the input's width; clearing retains input focus.
- Validation: Svelte check passed with zero diagnostics. Chromium/WebKit at 800px
  and 390px passed symmetric icon positions, vertical centering, transparent hover,
  stable input width, keyboard clear/refocus and restored results. Visually checked
  the hovered desktop capture; `git diff --check` passed. Storybook draft only.
- WebKit's default Tab navigation skips buttons; its keyboard check uses Option+Tab
  to include the clear button. That check passed at both widths, including Enter
  activation and focus returning to the input.

- Removed the redundant Back to library button from the draft detail dialog; the
  sticky close control remains. Moved archive-only, mark downloaded, re-download
  and delete actions beside the primary Download/Open folder action above tags,
  preserving state-dependent availability and simulated callbacks. The renamed
  Download details disclosure now contains information only.
- Added shared Tailwind `DraftDisclosure` for detail metadata: padded summaries,
  subtle keyboard background/text/underline focus, native Enter/Space behavior,
  and arrows scoped to each disclosure's own open state. Updated the preview
  preservation matrix and control rules.
- Validation: Svelte check passed with zero diagnostics. Chromium/WebKit at 800px
  and 390px passed queued/not-downloaded/downloaded/failed action states, visible
  placement, simulated re-download callback, disclosure keyboard toggles and
  nested arrow states, sticky close and no horizontal overflow. Visually checked
  desktop actions and narrow focused metadata. `git diff --check` passed.
  Storybook draft only; no production migration or release.

- Replaced inline detail-cover expansion with the shared story-only
  `DraftImagePreview` native modal. The underlying detail layout/scroll stays
  fixed; close and Escape dismiss only the image and return focus to the cover.
  Added Save image with an in-popup simulated save-dialog response, keeping
  actual image fetching/file persistence outside this acceptance prototype.
- Close updates preview state synchronously to avoid a delayed native close event
  racing an immediate reopen. Explicitly restore cover focus without scrolling
  because WebKit does not focus clicked buttons consistently. Save feedback stays
  in the image dialog rather than adding a second message to the underlying detail.
- Validation: Svelte check passed with zero diagnostics. Chromium/WebKit at 800px
  and 390px passed popup/image bounds, unchanged detail geometry, save feedback,
  Escape and button dismissal, immediate keyboard reopen, and focus restoration.
  The initial driver located the parent by its transient product-dialog class
  after closing it; switched to the stable dialog identity. Visually checked
  desktop and narrow captures; `git diff --check` passed. Storybook draft only.

- Centralized draft focus in Tailwind utilities and semantic focus/shadow tokens.
  Removed separate outer-outline rules from buttons, tabs, tags, rows, text links,
  cover controls, disclosures and page-specific forms. Controls use inset bottom
  markers, rows use background/left markers, text uses underlines, covers use a
  bottom overlay, and fields reuse existing borders. Primary controls have a
  contrasting on-accent marker. The reused production filters receive the same
  scoped treatment; Current comparison styling remains unchanged.
- Added forced-colors system-outline fallbacks and search/disclosure examples to
  the shared-controls story. Documented focus ownership in preview/workbench notes.
  Field border variables avoid scoped CSS overriding the shared focus color;
  primary shadow has its own token because inherited shadow variables resolve
  referenced colors before local color overrides.
- Validation: Svelte check (zero diagnostics), Storybook build and diff checks
  passed. Chromium/WebKit at 800px and 390px checked 201/181 enabled controls each
  across five views, filters and dialogs for visible focus without outer outlines.
  Additional checks passed pointer-versus-keyboard behavior, primary contrast,
  and Chromium forced-colors fallbacks. Visually inspected row and popup focus.
  The driver opens metadata before auditing nested controls to avoid WebKit's
  misleading visibility result inside closed details. Storybook draft only.

- Corrected the draft sidebar's temporary dm mark from mismatched height/width
  to a nonshrinking square: 32px desktop, 24px narrow, including the border.
- Validation: Chromium/WebKit confirmed exact square bounds at 800px and 390px;
  `git diff --check` passed. Styling-only adjustment; no new tests or build needed.

- Reworked draft Settings/About into a compact identity row: square mark beside
  name/version, update action alongside with natural wrapping, and project/license
  links below a divider. Extracted `DraftAppMark` so About and the sidebar share
  square geometry, border and colors instead of duplicating placeholder markup.
- Validation: Svelte check passed with zero diagnostics. Chromium/WebKit at 800px
  and 390px passed square bounds, centered identity, title/version alignment,
  no overflow, update/link callbacks; desktop and narrow captures visually checked.
  `git diff --check` passed. Storybook draft only.

- Restored missing MFA coverage in the redesign prototype. Added a native draft
  verification dialog using existing TwoFactorRequest data and shared controls,
  with account identity, automatic code focus, rejected-code reset/retry, busy
  state and cancellation. The scenario harness simulates success for 123456 and
  rejection otherwise; it never calls authentication APIs or persists/logs codes.
- Added initial/rejected/submitting scenarios to the A/B selector and dedicated
  workspace stories. Current renders the existing TwoFactorDialog; Draft renders
  the new dialog. Timers are cleaned up on scenario changes; success/cancel can be
  replayed through the harness. Documented production-controller integration as
  follow-up. Named the harness prop previewState to avoid Svelte's state/$state
  store-rune ambiguity caught by the first compiler check.
- Validation: Svelte check passed with zero diagnostics, all 13 frontend tests
  passed, Storybook build and diff checks passed. Chromium/WebKit at 800px and
  390px passed focus, initial/rejected/submitting, duplicate-submit prevention,
  success, cancel/Escape, empty-code reset and overflow checks. Both engines
  passed A/B scenario synchronization and removal; screenshots visually checked.
  Storybook draft only; production authentication behavior remains unchanged.

- Maintainer accepted the visual direction and requested a checkpoint commit
  before production cutover. Updated preview status and next steps accordingly.
  Checkpoint includes the original Activity scroll investigation, equal-viewport
  A/B workbench, reference notes, shared Tailwind/semantic controls and all reviewed
  detail/filter/MFA refinements. Production controllers remain the integration
  boundary; fixture queries, fake native actions, MFA test codes and fixed version
  text must not enter the application during cutover.
- Checkpoint validation: Svelte check passed with zero diagnostics, all 13 frontend
  tests passed, application build passed; latest Storybook build and browser
  checks are recorded above. `git diff --check` passed. Local commit only; no
  release or remote push requested in this step.

- Completed maintainer-requested fresh-context review of the Storybook cutover
  reference in two read-only rounds: BLOCK, then PASS_WITH_NOTES. Baseline was
  clean checkpoint 79683c9; neither reviewer edited files. Full findings and
  dispositions: docs/reviews/2026-09-28-storybook-cutover.md.
- Verified/fixed the account form's required email restriction and preserved
  optional credentials for new sources; normalized nullable login values. Passed
  actual active jobs into product details so running/unpacking no longer display
  Queued. Added cancellation guards and changed the enabled-account label to avoid
  claiming an authenticated connection.
- Recorded concrete cutover destinations for account sync/cancel/status/removal,
  job classification and progress, and primary-action guards for active jobs or
  missing local paths. Fixture-only projections remain intentionally deferred to
  production integration; no unsupported findings were adopted.
- Validation: Svelte check zero diagnostics, all 13 tests passed, Storybook build
  and diff checks passed. Chromium/WebKit at 800/390px passed credentialless edit/
  creation, text login IDs, download phases and busy/cancel guards; the second
  reviewer independently reproduced the passing browser checks. Review fixes
  remain uncommitted after the checkpoint; no production cutover or release.


- Started the maintainer-authorized production cutover after committing independent
  review fixes as 9af167b. Promoted accepted Tailwind controls and semantic tokens
  from Storybook to shared application code; all five production views now use
  the redesigned shell, headers, lists, tabs and native dialogs.
- Preserved controller/query pagination, complete filters/details/tag mutations,
  account operations and confirmations, actual job classification/progress/cancel,
  diagnostic export recovery, updater and MFA events. Removed unreachable card-menu
  plumbing after moving those actions into work details. Notifications now portal
  into the active native modal; error toasts remain visible above nested dialogs.
- Added real cover Save image: work-ID-only adapter resolves cached metadata,
  bounded credentialless HTTPS fetch in dm-library, detected image extension,
  native save destination and visible save/cancel/error state. Added diagnostics
  command vocabulary and focused image-byte validation test.
- Added App/Production workspace to mount the real route/controllers against 216
  synthetic works and isolated IPC/events. Updated comparison labels and design
  notes: Current now means production cutover, not old released layout.
- Validation so far: Svelte check zero diagnostics; all 13 frontend tests; app and
  Storybook builds; cargo check -p dlsite-manager; cover test; all 13 dm-audit tests.
  Chromium/WebKit integration passed at 1200/800/390px: pagination, scroll, detail
  guards, tag mutation, stacked image/confirmation Escape, account save error toast,
  diagnostics/updater and no horizontal overflow. Both engines passed real MFA
  controller event queueing, submitting lock, late completion, rejected retry and
  diagnostic export/clipboard failure recovery. Native platform save dialogs are
  not exercised by IPC mocks; packaged smoke tests remain before release.
- First independent cutover review found one blocking account-identity regression
  and two navigation omissions. Verified and fixed all: Activity uses resolved
  account labels; native-shaped fixture titles expose regressions; shared main/
  detail BackToTop focuses headings and honors reduced motion; filters regain
  Show results. Also restored forced-colors focus fallback for filters/TextInput.
  Chromium/WebKit targeted checks passed (forced-colors checked in Chromium).
  Review record: docs/reviews/2026-09-28-production-cutover.md.

- Second fresh cutover review passed with no findings; reviewer independently ran
  all 13 frontend tests and both navigation/edge browser drivers. Final local card
  state audit found one stored-downloading fallback omission, reproduced it, and
  fixed it without changing active-job precedence or local-path availability.
  A third bounded fresh review passed that follow-up and additional state cases
  in Chromium/WebKit. No reviewer edited files and no findings were rejected.
- Final validation: Svelte check zero diagnostics, app and Storybook builds, all
  13 frontend tests, cargo check -p dlsite-manager, cover byte-validation test,
  all 13 dm-audit tests and git diff --check passed. Browser coverage and native
  limits are recorded in docs/reviews/2026-09-28-production-cutover.md. Requested
  the App/Production workspace Storybook tab in Codex. Cutover is complete as a
  local implementation; native packaged smoke tests remain before release.

- Renamed the account identifier label from Login to Email or username in the
  production editor and approved Storybook prototype after native-app feedback.
  Validation: inspected both labels and git diff --check passed. Text-only change;
  no tests or app rebuild performed.

- Investigated native Bulk Download confirmation feedback. The recorded preview
  request failed before planning at 11:25:28Z; folder settings were saved later at
  11:25:51Z. Sanitized logs do not retain the exact failure reason, so missing
  folder configuration is a likely cause, pending a native retry. No bulk-flow
  code changed. Chromium/WebKit real-route IPC mocks passed count/size confirmation,
  cancel without starting downloads, zero-candidate notice, and visible missing-
  library-folder error toast. No real downloads were started during investigation.

- Native retry confirmed Bulk Download count/size confirmation works after folder
  setup. The screenshot exposed an unformatted diagnostic suffix in error toasts.
  Split that marker for presentation, added View in Activity, and shared an
  operation-detail dialog with application-log rows. Direct correlated lookup,
  copy with manual fallback, and scoped export preserve traceability without
  exposing long IDs in the main error sentence. Existing editors/MFA remain open
  underneath details. Backend error transport and privacy policy are unchanged.
- Fixed stale Activity logs: entering Activity or selecting Application logs now
  refreshes records, including failures before job creation. Added latest-request
  guards to prevent older refreshes from replacing newer results.
- Validation: Svelte check 0 errors/warnings; 15 frontend tests; diagnostic marker
  parsing tests and CorrelatedError toast story. Chromium/WebKit drivers passed
  clean error rendering, operation lookup, Activity navigation, copy/export scope,
  editor draft preservation, empty/unavailable history, clipboard/export failures,
  narrow layout, log refresh on entry/tab selection and out-of-order responses.
  Drivers: .linux-qa/diagnostic-activity-check.cjs and activity-refresh-check.cjs.
- Packaged macOS build passed with `pnpm tauri build --bundles app --config
  '{"bundle":{"createUpdaterArtifacts":false}}'`; relaunched the local app for
  native QA after the diagnostic job states were terminal. Includes the earlier
  account-label correction. No release, commit, or push performed.

- Removed the redundant Downloads shortcut above the shared sidebar queue summary.
  Separated the application name/version footer with a semantic divider and spacing.
  Validation: Svelte check passed; Chromium/WebKit verified the remaining main
  Downloads navigation, active/empty queue layout and footer border/padding.
  Packaged macOS build passed and the local app was relaunched for native QA.

- Made the shared sidebar independently scrollable at short window heights,
  preserving child control sizes and containing wheel scrolling within the sidebar.
  Validation: Svelte check passed; Chromium/WebKit at 800x320 confirmed wheel and
  keyboard access, reachable footer and unchanged main scroll position. Tall
  800x900 and narrow 390x320 layouts also passed without horizontal overflow.
  Packaged macOS build passed; relaunched the idle local app for native QA.

- Removed Settings-only 680px Storage and 600px About content width caps so
  fields, actions, update panel and separators align with the shared page width.
  Validation: Svelte check passed; Chromium/WebKit verified both tabs at
  1440/800/390px with full content width and no horizontal overflow.
  Packaged macOS build passed; relaunched the local app for native QA.

- Standardized action placement across Library, Downloads, Accounts, Activity and
  Settings. Extended PageHeader with tabs/toolbar slots; added PageToolbar owning
  rightmost Reload and FormActions owning edit footers. Global actions stay beside
  page titles; query controls are left, result/tab actions right. Settings Revert
  changes now sits next to Save changes; default folder selection stays with its
  field. Preserved command callbacks, filters, pagination and update behavior.
- Chromium/WebKit real-route checks passed at 1200/800/390px: aligned Reload style/
  position, no overflow, correct reload command per tab, library search/reset/
  filters/bulk confirmation, Activity search/export, account editor and settings
  revert without saving. Driver: .linux-qa/page-toolbar-check.cjs.
- Validation also passed: Svelte check (0 errors/warnings), all 15 frontend
  tests, Storybook build and git diff --check. Shared layout rules are documented
  in docs/designs/2026-08-12.00-frontend-component-workbench.md.
- Native packaging initially failed with rustc LLVM `No space left on device`.
  Removed only this repository's regenerable target/debug/incremental cache after
  confirming no Rust builds were running; available disk space recovered to 7.8 GiB.
- Packaged macOS build passed on retry; relaunched the local app with the
  unified page actions for native QA. No release, commit or push performed.

- Committed the native-QA UI follow-ups as d66357d. Preparing stable 3.5.0,
  covering all changes since 3.4.0: redesigned workspace, complete library/detail
  workflows, image saving, diagnostic navigation and common action placement.
  Updated package/Tauri/Cargo app versions and Cargo.lock; core crate versions
  remain unchanged. README screenshot refresh is deferred at user request.
- Pushed main/release and tagged v3.5.0 at e0782e4. Main CI 36421286522,
  release CI 36421285847 and all release jobs in 36421286251 passed. Downloaded
  all 13 assets; verified SHA-256, four updater signatures/version comments, three
  manifest entries and macOS strict/deep codesign plus embedded version 3.5.0.
- The published AppImage ran on OrbStack Ubuntu 22.04/IceWM. Update checking
  succeeded; an empty account submission produced a real correlated error;
  View in Activity opened the correct operation above the editor, and native
  export saved a valid ZIP containing exactly its three records. No account was
  created. No new claim about #47 or updater installation is made.
- Published 3.5.0 as non-draft, non-prerelease Latest at 2026-09-28 12:36:20 UTC.
  The public Latest API and downloaded latest.json match the verified release.
  Added final release validation notes and preserved deferred README screenshots.

- Planned issue #49 without changing code. Added three ordered, independently
  reviewed plans under `docs/plans/2026-10-19.*`: remove stored selected-name
  columns in favor of localized JSON, search all language values, persist and
  apply one work/maker language priority, then expose its editor in Settings.
  The review found and resolved an omitted-priority save hazard by specifying
  a transactional settings patch; it also clarified empty-name fallback and
  stale-response checks. Round 2 verdicts: PASS_WITH_NOTES, PASS, PASS.
  Updated `docs/todo.md` with the implementation sequence. Documentation-only
  validation: plan format/link checks and whitespace check; no code tests or
  builds run because no implementation was authorized.

- Refined issue #49 plans after clarifying that the five named API language
  codes are only the current default order; unknown codes remain representable.
  Added discovery of cached language codes, stable priority snapshots for the
  bulk candidate loop, and a Settings draft baseline so path-only and undone
  reorder saves preserve the stored preference. Fresh-context reviews reached
  PASS for plan 00 and PASS_WITH_NOTES for plans 01 and 02; the sole plan 01
  heading note was rejected because `Execution Result` was already present.
  Rechecked plan section order, local links, untracked-plan whitespace, and
  `git diff --check`; all passed. No code tests/builds were run: these edits
  only prepare implementation plans, and code work was not requested.

- Refined the issue #49 Settings plan to show names from the complete pinned
  Unicode CLDR 48.2.3 English language, territory, and script tables while
  retaining each original code. The plan calls for unchanged local copies,
  source/license attribution, exact source comparison, and code fallback for
  unrecognized labels. Removed the arbitrary language-priority size caps from
  the dependent backend plan so every discovered code can be reordered, and
  specified one bound JSON array for constant-shape SQL ranking. Fresh-context
  review after these revisions: PASS for both backend and Settings plans; all
  three issue #49 plans are Ready. Checked plan format, links, whitespace, and
  `git diff --check`. No code tests/builds were run because this was planning.

- Recorded user approval of the three reviewed issue #49 plans in their status
  sections and `docs/todo.md`. The proposals remain Ready/PASS and execution
  remains not started, consistent with this session's planning scope. Checked
  approval/status metadata and whitespace; no code tests/builds were needed
  for this documentation-only status update.

- Implemented issue #49 plan 00: a forward migration removes selected-name
  columns/indexes, repairs unusable maps with `und`, and preserves work-linked
  records. `dm-storage` now projects names from JSON before sort/pagination and
  searches every localized string; `dm-library` stores only the name maps and
  uses `und` for unlabeled sources. Updated design notes and upgrade fixtures.
  Validation: 36 storage + 76 library tests, Tauri `cargo check`, and Rust format
  passed. Disposable legacy-copy migration and foreign-key checks passed. A
  10,000-row synthetic query-shape benchmark measured 18–30ms per JSON-backed
  operation versus <1ms for scalar-only equivalents; documented the linear
  overhead. Plan 00 is Completed; the priority backend step is In Progress.

- Completed issue #49 plan 01: persisted a shared language priority through an
  atomic settings patch, constant-shape JSON SQL ranking, cached-code discovery,
  stable maker keys and preference-ranked facet labels. Core bulk selection and
  Tauri candidate discovery share one snapshot/pagination path. Updated IPC/TS
  contracts and filter fixtures. Validation: 39 storage, 77 library, 13 Tauri
  and 15 frontend tests, Tauri check and frontend check passed. Browser smoke
  testing confirmed maker-key selection survives a label change. Frontend
  scripts use the existing pnpm with automatic version switching disabled
  because the configured local 12.3.4 target is not executable; dependencies
  and the package-manager declaration remain unchanged. Synthetic 10,000-row
  sort/facet queries remained under 35ms. Settings implementation is next.

- Completed issue #49 plan 02 and the approved chain. Settings now edits the
  shared name-language order with baseline-aware saves, safe discovery retry,
  failure/revert behavior and immediate generation-guarded Library refresh.
  Vendored all English CLDR 48.2.3 language/territory/script maps unchanged,
  with raw-code fallback, original license and full source/hash comparison;
  the license is included in About. Updated stories, IPC fixtures and design
  notes. Added repeatable `scripts/qa-name-language-settings.cjs` browser QA.
  Validation: 21 frontend tests, zero-error/warning frontend check, app and
  Storybook builds, 39 storage + 77 library + 13 Tauri tests, Tauri check,
  relevant-package all-target Clippy with `-D warnings`, format and whitespace
  checks passed. Browser checks on the real route with mocked IPC covered
  save/reload/search/filter/paging, undo and failure preservation, discovery
  retry, delayed old list/detail responses, and 320px long labels. Visually
  inspected desktop/narrow captures and verified nondefault priority after
  reopening a real SQLite file. No live account/native-WebView check was run;
  that is outside this change's required mocked-IPC smoke gate. All three
  plan files are Completed with actual evidence; no required work is deferred.

- Committed issue #49 as `2e42728` at the maintainer's request and prepared
  3.6.0 as the next feature release. Synchronized package/Tauri/Cargo app
  versions and Cargo.lock; added release notes with schema upgrade behavior,
  verified coverage and remaining native checks. Local release gates passed:
  `cargo test --workspace --locked`, workspace all-target Clippy with
  `-D warnings`, `cargo fmt --all --check`, frontend check (zero errors/warnings),
  21 frontend tests and production build. Opt-in live suites returned without
  real-account access. Frontend scripts used the previously documented pnpm
  version-switch workaround. Release automation will assemble a draft from
  the explicit tag after main/release are pushed.

- Pushed main/release to `d10e0f5` and annotated `v3.6.0` there. Main CI
  `39217161092`, release branch CI `39217164967`, and every platform/publish
  job in release run `39217176536` passed. Created the 3.6.0 draft with the
  authored release notes; the workflow attached all 13 expected files.
  `gh release download v3.6.0` plus a temporary Node verifier checked all
  SHA-256 manifests, four Ed25519/BLAKE2b updater signatures, signed version
  comments and all three latest.json entries against the configured public
  key. The downloaded macOS app passed `codesign --verify --deep --strict`
  and its plist reports 3.6.0. Verification files are in
  `/tmp/dlsite-manager-3.6.0-release.diPc7y`. Updated release/todo notes with
  actual results. Native desktop acceptance/updater installation remain
  unverified; public Latest remains 3.5.0 and 3.6.0 remains a draft as requested
  by the release-preparation scope.

- Shortened the 3.6.0 release notes at the maintainer's request. Kept the user
  changes, database upgrade compatibility notice and platform caveats; removed
  validation reports and implementation details from the release text. Detailed
  verification remains in this work log and the completed plans. Documentation
  validation: whitespace check and exact GitHub/local release-body comparison;
  no code tests were needed for this prose-only change.

## 2026-11-15 — Reproduce issue #50

- Confirmed both reported ZIP failures on macOS using current `4087506`
  `dm-archive::extract_single_zip`, with production code unchanged. Constructed
  the reporter's stored CP932 ZIP fixtures with UTF-8 flags cleared; Python
  verified CRCs and recovered the expected names by decoding raw bytes as CP932.
- `a.zip` succeeds with mojibake (`âTâôâvâï/Éαû╛Åæ.txt` instead of
  `サンプル/説明書.txt`); `b.zip` adds `表紙.txt` and fails with
  `UnsafeArchiveEntry` because CP932's 0x5C trail byte becomes a backslash.
  Failed extraction leaves an empty output directory with staging cleaned.
  An equivalent UTF-8 ZIP succeeds, including correct `表紙.txt` contents.
- Temporary fixtures, output directories and assertion-based Rust harness are
  retained at `/tmp/dlsite-issue-50.6porQ0`. Options disable root flattening and
  source removal for inspection. All three source ZIPs remain present.
  Repeated the reproduction using a copy of repository Cargo.lock to retain
  its dependency versions; both runs confirmed the same behavior. Harness:
  `CARGO_TARGET_DIR=/Users/ashrimp/Devel/dlsite-manager/target cargo run --manifest-path /tmp/dlsite-issue-50.6porQ0/Cargo.toml --offline`
  (remove only this harness's a-out/b-out/utf8-out directories before rerunning).
- Validation: `cargo test -p dm-archive --locked --offline` passed all 15 unit
  tests; the opt-in live RAR test returned without live fixture execution.
  Existing tests do not cover these CP932 cases. Updated `docs/todo.md`;
  decoding policy, regression tests and a fix remain next steps.

## 2026-11-15 — Fix issue #50 filename decoding

- Added explicit UTF-8/Unicode metadata handling, unflagged UTF-8 recognition,
  then strict CP932 decoding in `dm-archive`. Per maintainer policy there is no
  CP437 fallback: undecodable names return `InvalidZipEntryEncoding`, keeping
  source ZIPs and cleaning staging through the existing error path. Detection
  is metadata/UTF-8 validation, not a general statistical encoding detector.
- Path validation and directory detection now use decoded names; extensionless
  `表` is a file even though its CP932 bytes end with 0x5C. Added the sanitized
  `zip_filename_encoding` diagnostic code to `dm-audit`'s allowlist. Reused the
  locked `encoding_rs` version; no dependency versions changed.
- Added eight reproducible synthetic ZIP fixtures and a Python generator;
  regression cases cover CP932 names, 0x5C trail bytes, unflagged UTF-8,
  authoritative Unicode Path metadata, malformed names/UTF-8 flags, cleanup
  after partial staging, and decoded traversal/backslash/absolute path rejection.
  Updated fixture README, archive design notes and next steps.
- Validation: `cargo test -p dm-archive --locked --offline` (17 unit tests),
  `cargo test -p dm-audit --locked --offline` (13 tests), targeted all-target
  Clippy with `-D warnings`, formatting and `git diff --check` passed. The live
  RAR test remained opt-in; no real download/native-app validation was run.

## 2026-11-15 — Finalize CP932-only policy for unlabeled ZIP names

- Per maintainer direction, removed unflagged UTF-8 probing. Explicit Unicode
  metadata remains authoritative; unlabeled filenames now use strict CP932
  directly and fail without detection or fallback. Updated the encoding error
  wording, fixture expectations, TODO and archive design; captured the final
  decision in `docs/designs/2026-11-15.00-zip-filename-encoding.md`.
- Added a regression proving ambiguous UTF-8/CP932 bytes use CP932 when
  unlabeled, and changed unflagged non-CP932 input to require failure and source
  preservation. Validation: 18 archive unit tests and all-target archive Clippy
  with `-D warnings` passed; formatting and whitespace checks passed. Live RAR
  remained opt-in, and no native-app/real-download validation was performed.

## 2026-11-15 — Publish issue #50 fix

- Prepared the reviewed local changes for commit/push on main at the maintainer's
  request. Commit references issue #50 and contributor PR #51; this implementation
  follows the agreed strict CP932 policy rather than that PR's UTF-8 probing and
  CP437 fallback. Existing validation remains applicable; final whitespace check
  passed and origin/main matched the local base before committing.

## 2026-11-15 — Prepare combined 3.6.0 publication

- Maintainer authorized publishing the pending name-language feature together
  with issue #50's ZIP fix as stable 3.6.0. Expanded release notes, referencing
  contributor PR #51. Existing 3.6.0 is still a draft; its old artifacts lack
  the ZIP fix and must be rebuilt before publication. Main CI on `5d91795`
  passed (run `43615233054`). Release tag will be updated from its unpublished
  draft revision, release branch advanced, and all platform bundles rebuilt.

- Release run `43617276464` could not start macOS: GitHub rejected retired
  `macos-14-arm64-us-default`. Official runner-images documentation confirms
  macOS 14 retirement on November 2, 2026 and macos-15 as ARM64 replacement.
  Cancelled the incomplete run and changed the release matrix to macos-15;
  a fresh build of all platforms is required before publishing.

- Checked Codex review on contributor PR #51 before publication. Its directory
  misclassification finding is already covered by decoded-name directory checks
  and the extensionless `表` extraction fixture in main; reran
  `cargo test -p dm-archive --locked --offline decodes_zip_filenames_before_extracting`
  successfully. Its validation-log finding is covered by the entries above.
  At the maintainer's explicit request, posted the approved message
  (issuecomment-6880996957) and closed PR #51 without merging.

## 2026-11-15 — Publish stable 3.6.0

- Published the combined name-language preference and ZIP filename fix release
  at `v3.6.0` / `8474cb8`, marking it stable and Latest. Main/release CI runs
  `43617358101` and `43617358106` passed; all three builds and publish job in
  release run `43617368700` passed after switching to macos-15.
- `gh release download v3.6.0` and the temporary Node verifier checked all
  SHA-256 manifests, four Ed25519/BLAKE2b signatures and trusted version comments,
  and all three platform entries in latest.json. All 13 draft assets were
  replaced by this build. Downloaded macOS/Linux files match workflow artifacts.
  macOS `codesign --verify --deep --strict` passed; plist version is 3.6.0,
  binary is ARM64 and includes the new ZIP decoding error. Release body matches
  `docs/releases/3.6.0.md`. Verification files are retained in
  `/tmp/dlsite-manager-3.6.0-final.cH5qnQ`.
- After `gh release edit v3.6.0 --draft=false --prerelease=false --latest`,
  confirmed the public latest/download/latest.json equals the verified 3.6.0
  manifest. Updated next steps. No actual updater installation or new native
  desktop acceptance was performed; the release retains documented caveats.

## 2026-11-15 — Close shipped issues and link #49 in release notes

- Closed #49 and #50 as completed after stable 3.6.0 publication; removed
  #49's stale in-progress label. Added #49's link and original Japanese name
  preference wording to the existing name-language feature in both local and
  published release notes. Verified exact local/GitHub release-body agreement
  and whitespace; no code tests needed for this documentation-only change.

## 2026-12-17 — WebView account cutover (#53)

- Added explicit hard-cutover guidance in AGENTS.md following the sibling
  repositories. The maintainer authorized a one-time account and secret reset.
  SQLx upgrade and vault tests verify reset and retention across reopen.
- Replaced password and TOTP submission with a private WebView, verified
  customer identity and resumable job login. Removed old prompts, IPC,
  parsing and fixtures. Developer probes read existing sessions. See
  docs/designs/2026-12-17.00-webview-accounts.md for storage impact and QA.
- The earlier Windows PoC passed automatic login, purchases, process restore
  and a download range request without a challenge. The anonymous authorize
  endpoint returned an empty array. Signed-in customer_id, reauthentication
  on desktop and challenge handling still need live verification.
- Verified on origin/main with cargo test --locked --workspace (210 passed,
  live flags off), cargo clippy --locked --workspace --all-targets -- -D warnings,
  cargo fmt --all --check, pnpm install --frozen-lockfile, pnpm check, pnpm test
  (19 passed), pnpm build and git diff --check. A temporary isolated macOS
  smoke on the dependency-refresh checkout opened and cancelled the new
  sign-in window twice without opening the production database.
- The maintainer confirmed Windows sign-in and a real download on the
  integrated WebView branch. This exercises the required Play customer ID
  check. Updated docs/todo.md and ran git diff --check (docs only).
- Deferred the reported ZIP decoding failure at the maintainer's request.
  Ignored /test-bin/ and verified with git check-ignore and git diff --check.
  No archive inspection or extraction performed.

## 2026-12-17 — Play v4 investigation, local only

- Catalogued the public Play manifest in docs/designs/2026-12-17.01-play-api-inventory.md.
  Verified 51 method/path pairs against the shared client and four separately
  constructed requests. The site's ZIP actions still use v3. The v4 signature
  endpoint supplies media parameters. No production request paths changed.
- Used an isolated WebView and a temporary private session for a read-only
  live comparison. Full sales lengths and work/date sets agreed. Both versions
  returned the same 97 of 100 sampled IDs, with all compared fields matching
  after normalization. A 1,000-ID v4 batch also succeeded. Removed the temporary
  session and login helper. No credentials, account IDs or response dumps saved
  in the repository. No push requested.
- Added the session-based probe_play_v4 example. After the live run, tightened
  duplicate comparison and verified with cargo test --locked -p dm-api --lib
  --example probe_play_v4 (21 passed), cargo clippy --locked -p dm-api
  --example probe_play_v4 -- -D warnings, cargo fmt --all --check and
  git diff --check. Production-account pagination and split/serial downloads
  were not exercised.

## 2026-12-17 — Play v4 cutover

- Routed session validation and sync through one v4 count request builder.
  Count and sales send last=0 for full snapshots or explicit Unix seconds.
  Removed the research comparison example when its v3 baseline ceased to
  exist. The inventory records how to reproduce it at the research revision.
  cargo test --locked -p dm-api --lib (20 tests), cargo fmt --all and
  git diff --check passed.
- Replaced both typed and raw work lookup with Play v4 worknos batches and
  a typed PlayWork conversion. Preserve the original maker, stable cache
  keys, tags, sizes and release dates. Retry only the pending IDs when the
  server supplies a strictly smaller limit. ZIP downloads remain on v3.
  The first isolated live sync failed on scheme-relative image URLs omitted
  from the research sample. After resolving both image fields against HTTPS,
  WebView validation and a full multi-batch account sync passed against
  in-memory SQLite, with ownership, size and image present in product detail.
  Removed local smoke helpers and the temporary session. cargo test --locked
  -p dm-api --lib, cargo fmt --all --check and git diff --check passed.
- Added a dm-library integration test from synthetic v4 JSON through sync
  to SQLite product details. Reversed response order verifies the work ID
  join. Checked ownership dates, nullable publication, original maker, tags,
  credits, image and size. cargo test --locked --workspace passed (214 tests
  with opt-in live tests disabled), as did cargo clippy --locked --workspace
  --all-targets -- -D warnings, cargo fmt --all --check and git diff --check.
  No Windows/Linux UI or fresh archive download run in this API slice.

## 2026-12-17 — Prepare stable 4.0.0

- Bumped package.json, Tauri configuration, app Cargo manifest and lockfile
  for the breaking account reset. Release notes lead with sign-in readiness,
  data retention and re-sync steps. Replaced the in progress label on #53
  with in-review and kept the issue open for reporter confirmation.
- Local cargo fmt --all --check, cargo test --workspace --locked (214 tests),
  cargo clippy --workspace --all-targets --locked -- -D warnings, pnpm check,
  pnpm test (19 tests), pnpm build and git diff --check passed.

## 2026-12-17 — ZIP filename research (#50)

- Held 4.0.0 publication per maintainer request. Added the read-only
  dm-archive example probe_zip_names, separate from extraction. All 29
  private sample entries were unmarked and valid only as UTF-8 among the
  two candidates. No private names or data were added to fixtures.
- Ran cargo test --locked -p dm-archive --example probe_zip_names (2 passed),
  the example against the local sample and five fixtures, cargo clippy
  --locked -p dm-archive --example probe_zip_names -- -D warnings,
  cargo fmt --all --check and git diff --check. No release changes.

## 2026-12-17 — Apply ZIP filename detection (#50)

- Shared the probe's strict archive-wide UTF-8/CP932 classification with
  dm-archive extraction. Preserve explicit Unicode, prefer CP932 on ties
  and reject conflicting or invalid entries before payload extraction.
  Added synthetic late evidence, ambiguity, conflict and traversal fixtures.
- A temporary helper ran extract_single_zip on the original private sample
  with remove_sources=false and flatten_single_root=false. All 29 entries
  were verified, including 23 files (5,038,629,374 bytes) checked against
  UTF-8 paths, sizes and CRC32. The source was preserved and temporary output
  removed. No private material committed.
- Passed cargo test --locked -p dm-archive --all-targets, cargo test --locked
  --workspace (216 tests), cargo clippy --locked --workspace --all-targets
  -- -D warnings, cargo fmt --all --check and git diff --check. Release
  publication remains paused. The existing v4.0.0 tag predates this change.

## 2026-12-17 — Prepare stable 4.0.1

- Superseded the unpublished v4.0.0 draft with a new 4.0.1 version and
  release notes that include the archive-wide ZIP fix and 3.x account reset.
  Retained the previous tag and draft. Keep #53 open and labeled in-review.
- Verified cargo fmt --all --check, cargo test --locked --workspace (216),
  cargo clippy --locked --workspace --all-targets -- -D warnings, pnpm check,
  pnpm test (19), pnpm build and git diff --check.
- Put the 3.x account reset and recovery steps under an H2 BREAKING CHANGES
  heading at the top of the 4.0.1 notes per maintainer request. Verified
  heading order and git diff --check. Only v4.0.1 is to be published.

## 2026-12-17 — Publish 4.0.1

- Published v4.0.1 (d6e1803) as stable Latest. Left v4.0.0 in draft.
  CI runs 50078138415 and 50078139860 and release run 50078140349 passed.
  Verified all 13 assets, the SHA-256 lists, four updater signatures and
  version comments, three manifest platform entries, and macOS codesign,
  architecture, version and ZIP fix. Public latest/download/latest.json
  matched the verified draft bytes. Published notes match docs/releases/4.0.1.md
  including the H2 BREAKING CHANGES warning. Actual updater installation and
  Cloudflare challenge completion remain unverified.
- Posted issuecomment-7809774151 requesting 4.0.1 feedback on #53. Verified
  the issue is open with enhancement and in-review labels. Updated todo and
  ran git diff --check.

## 2026-12-18 — Hidden works (#20)

- Added a local works.hidden preference, exclusive list/facet scope, and
  set_product_hidden through dm-storage, dm-library and Tauri. Bulk preview,
  candidate selection and execution exclude hidden works. The separate
  issue #12 follow-up remains in the earlier WebView worktree.
- cargo test --locked --workspace passed (220 tests), including migration
  from the previous schema, resync and reopen with two owners, local files,
  search, counts, facets, bulk reselection and IPC scope. cargo fmt --all and
  git diff --check passed. See docs/designs/2026-12-18.00-hidden-works.md.
- Added right-click and detail actions, Visible/Hidden views and is:hidden
  search with normal filters and page clamping. Bulk Download stays disabled
  in Hidden. Updated the production Storybook fixture, README and QA script.
- pnpm check, pnpm test (19 passed), pnpm build, strict all-target Clippy,
  git diff --check and scripts/qa-hidden-works.cjs passed in Chromium and
  WebKit including a failed write and retry. A temporary macOS native test
  used the built frontend, real IPC and a unique synthetic SQLite profile
  across three launches to verify hide, persistence and restore. The normal
  app configuration is restored. No live account or user database was used.
- Prepared stable 4.1.0 for #20, updating the four app version references
  and user-facing release notes. Highlighted the existing account reset for
  direct 3.x upgrades. Re-ran cargo fmt --all --check, locked workspace
  tests (220), strict all-target Clippy, pnpm check, pnpm test (19), pnpm
  build and git diff --check successfully.

## 2026-12-18 — Publish stable 4.1.0

- Published v4.1.0 / 38d16b9 as Latest for #20. Main CI 50099509517,
  release CI 50099510296 and release run 50099509981 passed. Verified the
  public release body and all 13 assets, three SHA-256 lists, four updater
  signatures and signed versions, plus platform URLs and byte equality of
  public latest/download/latest.json with the verified manifest.
- macOS workflow files matched release assets. codesign --verify --deep
  --strict passed. Confirmed ARM64, version 4.1.0, hidden-work command and
  migration in the packaged binary. Existing name-language browser QA passed.
  Updated docs/todo.md and ran git diff --check. Windows/Linux native UI and
  actual in-app installation were not exercised.
- Restored the full 3.x migration guide at the top of the published 4.1.0
  notes, with separate 4.0.1 instructions. Verified the Latest release body
  matches docs/releases/4.1.0.md, the warning is the first H2, asset IDs are
  unchanged and git diff --check passes. Documentation only.

## 2026-12-31 — Issue #54 HTTP transport resilience and diagnostics

- Investigated issue #54 (`isConnect: true`, `isTimeout: true`, ~21.4s on
  `GET https://play.dlsite.com/api/v4/content/count?last=0` during
  `save_account` while browser and WebView login succeeded). Audited
  `DlsiteClient` (`reqwest 0.13.5` with `rustls`/`aws-lc-rs`, `http2`,
  `system-proxy`, `GaiResolver`, no explicit `connect_timeout`, no `socks`
  feature) and `hyper-util` proxy/connect handling.
- Enabled `reqwest`'s zero-dependency `socks` feature in `crates/dm-api` and
  `crates/dm-library` (no `Cargo.lock` change), added a 12s `connect_timeout`
  and a single 500ms-backoff retry on cloneable connect failures in
  `crates/dm-api/src/client.rs` (keeping worst-case two attempts within
  `web_login.rs`'s 30s timeout and allowing faster multi-IP failover), and
  added `request_os_error_code` / `request_error_causes` in
  `crates/dm-api/src/error.rs`.
- Updated `dm-library` `DmApiError::Request` support messages to sanitize the
  URL with `safe_url_for_log` and append the bounded underlying error cause
  chain, and recorded `isDns` and `osCode` in transport diagnostics and
  `support_details`. Fixed `dm-audit/src/privacy.rs` so `apiErrorKind:
  "request"` is preserved instead of mapped to `"unclassified"`, allowed
  `isDns`, and added presence-only proxy env keys (`HTTP_PROXY`/`HTTPS_PROXY`/
  `ALL_PROXY`/`NO_PROXY` and lowercase variants, no values recorded) to
  `dm-audit/src/environment.rs`. Added 3 targeted unit tests across `dm-api`,
  `dm-library`, and `dm-audit`.
- Validation: `cargo fmt --all --check`, `cargo test --locked --workspace`
  (223 passed, 0 failed), `cargo clippy --locked --workspace --all-targets --
  -D warnings`, and `git diff --check` passed. Native Windows proxy/firewall
  reproduction remains unperformed; awaiting reporter environment details.
- Issue #54 root cause confirmed: the reporter's ISP (XL Axiata) intercepts
  plain DNS and returns a block-page address for play.dlsite.com. Added
  crates/dm-api/src/dns.rs: a reqwest Resolve implementation that queries
  DNS-over-HTTPS JSON endpoints by IP literal (1.1.1.1, then 8.8.8.8;
  1.5s per-query timeout, 5-minute cache) and falls back to system DNS when
  DoH is unreachable. Wired into the dm-api client and dm-library cover
  fetch; proxied requests still resolve at the proxy. Live check returned
  Cloudflare addresses (104.18.14.9/15.9) in about 0.1s.
- Validation: cargo fmt --all --check, cargo test --locked --workspace,
  and cargo clippy --locked --workspace --all-targets -- -D warnings passed.
- Updated `docs/releases/4.1.2.md` with connection fix details (DoH, SOCKS
  proxy support, richer failure diagnostics) and known issues, and synced the
  published `v4.1.2` GitHub release body to match. Verified exact body match
  and `git diff --check`. Documentation only.

## 2026-12-31 — AGENTS.md refresh, dependency upgrades, and dead-code cleanup

- Replaced `AGENTS.md` with the hard-cutover / structural-simplicity template
  adapted for `dlsite-manager`: centralized workspace rules (`edition = "2024"`,
  `[workspace.dependencies]`, `unsafe_code = "forbid"`), persisted user-data /
  SQLite compatibility with a one-release migration grace period, security and
  `dm-audit` privacy rules, release note and `gh release edit --notes-file`
  publishing procedures, and mandatory GUI visual/behavioral verification.
- Centralized Rust dependencies under root `[workspace.dependencies]`, switched
  all workspace crates to `edition = "2024"` with `unsafe_code = "forbid"`, and
  upgraded Rust and frontend dependencies to latest stable releases:
  - Rust: `tauri 2.13.1`, `tauri-build 2.8.1`, `tauri-plugin-dialog 2.9.0`,
    `tauri-plugin-opener 2.7.3`, `tauri-plugin-process 2.4.0`,
    `tauri-plugin-updater 2.14.1`, `zip 9.10.1` (migrated `dm-archive` EFS UTF-8
    flag check to `ZipFile::flags()` and `dm-audit` test to `ZipFile::name()`
    `Result`), `sqlx 0.9.1` (`libsqlite3-sys 0.40.0`), `reqwest 0.13.6`,
    `tokio 1.55.1`, `serde 1.0.230`, `serde_json 1.0.158`, `url 2.5.9`, etc.
    Tauri 3.x remains `3.0.0-alpha.*` and was intentionally not adopted.
    `cargo audit` vulnerabilities dropped from 37 to 0 (4 unmaintained warnings
    remain in `chrono` and Linux D-Bus transitive crates `zbus_names`/`zvariant`).
  - Frontend: `@sveltejs/kit 3.7.0` + `@sveltejs/adapter-static 4.0.2` (removed
    `svelte.config.js`, moved config to `vite.config.js`, migrated `$lib/` to
    `#lib/` subpath imports, switched `tsconfig.json` to extend `$app/tsconfig`),
    `storybook` / `@storybook/* 11.1.2`, `typescript 7.1.2` with
    `@sveltejs/ts-content-mapper 0.2.2`, `svelte 5.64.0`, `vite 8.4.6`,
    `vitest 5.1.2`, `@tauri-apps/*` 2.x latest, `pnpm 12.31.0`, and
    `source-map-js >= 1.2.2` override. `pnpm audit` vulnerabilities dropped from
    34 (3 critical) to 0.
- Refactored dead code and shims without altering DB migrations or user-data
  compatibility: removed unused Tauri commands (`scan_local_work_downloads`,
  `get_job`, `get_job_logs`) and DTOs, merged `dm-audit`'s split
  `operation_name`/`legacy_operation` allowlist (and added missing
  `list_name_languages` discovered during native startup inspection), removed
  unused frontend components (`SidebarNav`, `WorkspaceHeader`, `AuditLogList`,
  `JobList`), eliminated the `ui/Button.svelte` wrapper shim in favor of direct
  `workspace/Button.svelte` calls, removed obsolete 3.5.0 redesign prototype
  files under `src/stories/redesign/` (keeping `fixtures/library-preview.ts`
  for `ProductionAppStory`), and pruned unused utility exports.
- Validation: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --locked --workspace` (223 passed), `cargo audit` (0 vulns),
  `pnpm audit` (0 vulns), `pnpm check` (0 errors), `pnpm test` (19 passed),
  `pnpm build`, `pnpm build-storybook`, `pnpm tauri build --debug --no-bundle`,
  and `git diff --check` all passed.
- Visual/behavioral verification: launched native `target/debug/dlsite-manager`
  against an isolated temporary `HOME` profile (confirmed SQLite DB creation,
  migrations, and all startup IPC calls succeeded in diagnostic logs; macOS
  screen was locked so native window capture was unavailable), and exercised the
  real `App / Production workspace` route in Orca's embedded browser across
  Library, BulkDownloadDialog, Downloads, Activity, Accounts, and Settings
  (Storage / About & updates) with 0 console errors and 7 verified screenshots.

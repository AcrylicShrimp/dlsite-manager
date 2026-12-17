# Next steps

- [4.1.0](releases/4.1.0.md) shipped [hidden works](designs/2026-12-18.00-hidden-works.md)
  for #20 as Latest. All builds, checksums, signatures and the public updater
  manifest passed verification. Native Windows/Linux context menus and an
  installed-app update remain untested.

- [4.0.1](releases/4.0.1.md) shipped as Latest. Leave 4.0.0 in draft.
  All platform builds, checksums, updater signatures and the public manifest
  passed verification. Actual in-app upgrade testing remains outstanding.

- [#53 WebView sign-in](designs/2026-12-17.00-webview-accounts.md) — the maintainer
  confirmed Windows sign-in and a real download in the integrated app.
  Still verify session expiry, wrong-account rejection, a real Cloudflare
  challenge and signed-in Linux flow. Keep #53 open with in-review while
  awaiting reporter feedback on 4.0.1.
- [Play v4 sync](designs/2026-12-17.01-play-api-inventory.md) is implemented.
  macOS WebView validation and full sync passed with an isolated test DB.
  Retest the current UI on Windows and Linux. Archive
  downloads continue to use v3, including split and serial cases.

- [ZIP filename detection](designs/2026-11-15.00-zip-filename-encoding.md)
  shipped in 4.0.1. Keep collecting
  independently labeled ambiguous examples for any future language predictor.

- Issue #50 shipped in stable 3.6.0: ZIP filenames honor explicit Unicode information;
  unlabeled names use strict CP932 directly; undecodable names fail without CP437 fallback. Synthetic
  extraction, encoding-error cleanup and decoded-path safety regressions pass.
  Real downloaded CP932 archive/native-app validation remains unperformed.

- Issue #49 is implemented through three completed plans, in dependency order:
  [localized JSON as the name source](plans/2026-10-19.00-use-localized-names-as-storage-source.md),
  [persist and apply language priority](plans/2026-10-19.01-apply-name-language-priority.md),
  then [edit priority in Settings](plans/2026-10-19.02-edit-name-language-priority-in-settings.md).
  All three steps are complete. Database upgrade, Rust/frontend checks, builds, and mocked-IPC browser regression checks passed.

- Stable 3.6.0 is published with name-language preferences and the ZIP filename
  fix; see [release notes](releases/3.6.0.md). Main/release CI and all platform
  builds passed. All 13 assets, checksums, updater signatures/manifest and macOS
  app signature/version are verified; public latest.json serves 3.6.0. Native
  desktop acceptance and an actual updater installation remain unverified.

- Stable 3.5.0 is published with the redesigned workspace and native-QA fixes.
  All platform builds and uploaded artifact signatures/checksums passed; its
  updater manifest was verified at publication. Linux startup, update checks and correlated diagnostic
  export passed. Actual installation through the updater remains unverified.

- Local OrbStack Linux GUI baseline is available; see `docs/linux-qa.md`.
  Published v3.3.0 startup/navigation and actual log-folder opening passed on
  Ubuntu 22.04 + IceWM/Thunar. Issue #47 remains on hold for the upstream Tauri
  fix per the maintainer's decision; do not restart reporter data collection.

- Packaged 3.4.0 Linux checks passed for sanitized environment metadata, native
  save/cancel/retry, complete diagnostic ZIP and actual log-folder opening. Support
  summary automatic copy fell back to a text field in this session. Verify native
  clipboard support, startup-failure export, browser links and other desktop systems.
- Production UI cutover is implemented from the approved checkpoint: shared Tailwind
  controls and semantic colors, one main scroller, compact library/full detail,
  account edit/MFA, download queue, Activity tabs and Settings tabs. Page headers,
  query/action toolbars and edit footers now share placement and spacing rules. See
  `docs/ui-redesign-preview.md`. These changes shipped in 3.5.0.
- App/Production workspace now mounts the real route/controllers against isolated
  IPC fixtures; Redesign/Compare is current cutover versus the approved prototype,
  not a frozen old-layout comparison. Shared tokens live in
  `src/lib/styles/workspace.css`; Tailwind is enabled in production too.
- Remaining platform checks include
  cover Save image (download, save/cancel/write errors), the sign-in window above other dialogs,
  and native Windows UI. macOS maintainer QA and the 3.5.0 Linux smoke check passed;
  broader browser coverage uses mocked native IPC.

- Refresh README screenshots to show the redesigned interface; explicitly deferred
  by the maintainer until after the next release.

# Changelog

All notable changes to PHNV are documented in this file. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and version numbers
follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Changed

- Simplified the interface to flat surfaces: removed the starfield and glow
  backdrop, translucent glass cards, gradients, drop shadows, decorative
  backdrop assets and the sidebar read-only card (replaced by a single note),
  condensed Settings by dropping the duplicated three-step guide and format
  list, and changed file-type chips to outlined toggles so only the primary
  action is filled. Screenshots and the demo GIF were re-rendered.
- Increased interface font sizes for comfortable reading and switched main
  interface text to the bundled DejaVu Sans regular and bold faces for clearer
  Vietnamese diacritics and smoother prose. Device names, offsets, raw bytes and
  sector dumps keep DejaVu Sans Mono.
- Simplified appearance settings to Light and Dark only, removing the System
  option, its icon and its catalog string. The app starts in Light and switches
  live between the two themes.
- Renamed the product to PHNV (Phục hồi file trên thiết bị ngoại vi) across
  all eleven translation catalogs, the window title, About links, updater
  repository, native installers, package IDs and documentation
  (`github.com/vanhieuca6795/phnv`).
- Replaced the application icon with a simple red-dot mark across PNG, ICO,
  ICNS, Snap and Flatpak assets, and applied the Chickenzero brand palette
  (red accent) to the Slint light and dark themes. The existing recovery
  arrow glyph remains as the action icon for Recover selected.
- Redesigned the interface with a compact layout (940x660 default window,
  860x600 minimum, smaller controls and rows), translucent glass surfaces over
  an ambient gradient, the bundled DejaVu Sans Mono terminal font, and an HLV
  terminal-prompt logo mark and header label. The rest of the interface keeps
  the PHNV naming.
- Adopted the StellarHub "Orbital" observatory design tokens: deep-space dark
  glass with a starfield and coral/ice accents, the warm Star chart paper grid
  in light mode, top-lit glass sheen/rim edges, coral primary buttons with
  on-accent text, and ice-blue focus rings and live progress indicators.
- Added a complete Vietnamese (`vi`) interface catalog, flag and language
  picker entry, bringing the interface to eleven languages.

### Fixed

- Removed a per-byte category lookup in signature detection during full scans.
  The new scanner benchmark on 4 MiB of dense mixed data improved from about
  3.0 seconds to 0.14 seconds (roughly 1.3 to 28 MiB/s), and the 512-byte
  sector-aligned path improved from about 2.25 seconds to 0.14 seconds.
- Fixed the advisory expiry check so a reviewed exception remains valid through
  its stated date and fails starting the following day.
- Restored CI and supply-chain checks by re-reviewing the remaining advisory
  exceptions against current dependency releases, and refreshed the locked
  `owned_ttf_parser` from yanked 0.25.1 to 0.25.3 (the `ttf-parser 0.25.1`
  dependency and its reviewed advisory exception are unchanged).
- Split the third-party flag icon notice out of `LICENSE` so the project's own
  MIT license is unambiguous, and included `THIRD_PARTY_NOTICES.md` in all
  distribution packages.
- Corrected stale references in the development and security documentation,
  updated Flatpak AppStream release metadata, and fixed the Snap description's
  language count.

### Added

- Dedicated **User guide** sidebar page with a safety reminder, four-step
  recovery walkthrough, Quick Drive Check and Sector viewer notes, practical
  tips, and links to the full guide and issue tracker, with a Vietnamese
  translation.
- `.github/workflows/security.yml` with dependency advisory checks, targeted
  Miri safety tests, and AddressSanitizer fuzz runs for all four fuzz targets.
- Community files: `SECURITY.md`, `CONTRIBUTING.md`, issue and pull request
  templates, and Dependabot configuration.
- Coverage, mutation-testing, and scanner benchmark configuration for measuring
  quality regressions.

## [0.2.9] - 2026-12-10

### Changed

- Removed the project website source from the repository.
- Added retry against another package mirror when the default Ubuntu mirror
  stalls in CI.

### Fixed

- Kept a finished scan's results when Stop is pressed late.
- Kept tar.gz style extensions on long recovered names and marked in-progress
  recovery files.
- Kept scanning when the NTFS resident-data cap is reached.
- Fit recovered file names to the Windows path limit.

## [0.2.8] - 2026-12-02

### Added

- Quick drive check panel on the Sources page, with plain-language health
  verdict, partition table inspection, and sector viewer.
- Automatic update check with an in-app update dialog.

### Fixed

- Bounded FAT recovery memory and retried missing installers.
- Improved button activation, refresh spinner handling, and UI error handling.

## Earlier releases

See the [upstream Reclaim releases](https://github.com/sudo-py-dev/reclaim/releases)
page for release notes and downloadable packages before the fork at 0.2.8.

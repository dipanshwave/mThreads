# Changelog

All notable changes to mThreads are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.1.1] - 2026-12-23

### Changed

- New look: a custom dark/light theme with an accent colour, rounded widgets, and refined spacing and type sizes.
- Graph canvas: nodes with depth and a selection glow; hovering or selecting an entity highlights its neighbours and fades the rest; labels drawn on readable pills; link labels shown where they help instead of everywhere; a new empty state.
- Panels: compact entity palette, list-style transform and machine rows, underlined side tabs, and a brand mark in the menu bar.

## [0.1.0] - 2026-12-23

First public release.

### Added

- Graph canvas: pan/zoom, drag, box-select, link drawing, bookmarks, pinning, weights, notes, attachments, undo/redo, collections and bubble views.
- 26 built-in entity types plus custom types.
- 70 transforms: DNS, certificate transparency, WHOIS/RDAP, BGP/ASN, geolocation, website scraping and fingerprinting, Wayback Machine, usernames on 17 sites, GitHub, Gravatar, phone numbers, CVEs, VirusTotal, Shodan and more.
- Local transforms: run your own scripts in any language as transforms.
- 9 built-in machines plus a machine editor; headless machines from the command line.
- Layouts: organic, hierarchical, circular, block and centrality.
- Files: native `.mthx`/`.madhu`; Maltego `.mtgx`/`.mtgl`/`.mtz`/`.graphml`/evidence `.zip` import; `.mtgx`/`.mtgl` export; GraphML; CSV/XLSX/XLS/ODS import; CSV/XLSX export; PDF/HTML reports; PNG/JPG/BMP/SVG images.
- Command line: `--list`, `--run`, `--machine`, `--convert`, `--table`.
- Windows and Linux (X11/Wayland) builds, with file associations on both.

[Unreleased]: https://github.com/dipanshwave/mThreads/compare/v0.1.1...HEAD
[0.1.1]: https://github.com/dipanshwave/mThreads/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/dipanshwave/mThreads/releases/tag/v0.1.0

# Changelog

All notable changes to mThreads are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.2.7] - 2027-01-02

### Added

- **Every link shows where it came from**: the transform, who answered (such as `crt.sh` or `dns.google`) and when the answer was fetched, in UTC. Dates in the data itself are kept too, such as the period certificates were valid or when a page was archived, because they can be years from the time of the lookup. Hover a link or click it to see its sources. They are saved in graphs, included in CSV, Excel, HTML, PDF, GraphML and Maltego exports, and read back from GraphML and Maltego files written by mThreads. Links in older graphs say "Not recorded".
- **Shared entities are flagged**: an amber badge marks entities that 10 or more different things lead to, such as a hosting provider's IP address, since they can make unrelated domains look connected. Host names under one domain count once. They are listed in the Overview tab and in reports, and Shortest path warns when it runs through one. Change the number, or turn it off, in Settings.
- Local transforms can report a `source` and a `date` for each result.

### Fixed

- Merging entities dropped the properties of their links.

## [0.2.6] - 2027-01-02

### Fixed

- On a computer set to light mode, mThreads started with the wrong look: the theme chosen in mThreads was ignored, and scroll bars could still cover the **+** buttons. The chosen theme is now used whatever the system setting is.
- The social media picker showed an empty box between the platform and the profile link.

## [0.2.5] - 2027-01-02

### Added

- **macOS version for Apple Silicon Macs** (M1 or newer, macOS 11 or later): a `mThreads.app` download, built, tested and opened on an Apple Silicon Mac in CI before every release. Settings are kept in `~/Library/Application Support/mThreads`, keyboard shortcuts use ⌘, and "Show in folder" reveals the file in Finder. The app isn't notarized yet, so macOS asks you to allow it once (see the README). This is the first Mac release and it has only been tested automatically, so [feedback](https://github.com/dipanshwave/mThreads/issues) is very welcome. ([#16](https://github.com/dipanshwave/mThreads/issues/16))

### Fixed

- Scroll bars were drawn on top of list contents and covered the **+** buttons in the entity palette. They now have their own space (the ribbon's stays hidden until you hover it).
- PDF reports keep accented letters and symbols such as € and curly quotes: "Société Générale" used to come out as "Soci?t? G?n?rale". Thanks to [@Tlilixmed](https://github.com/Tlilixmed). ([#33](https://github.com/dipanshwave/mThreads/pull/33))
- Linux: when a system library is missing, the start error now names it and the package to install, instead of suggesting a graphics driver update. Thanks to [@Tlilixmed](https://github.com/Tlilixmed). ([#32](https://github.com/dipanshwave/mThreads/pull/32))

## [0.2.1] - 2026-12-31

### Fixed

- **Linux: the app closed when you clicked Open** (or Save, Export, Attach files, Choose photo and every other button that shows a file dialog), with the error "there is no reactor running". ([#28](https://github.com/dipanshwave/mThreads/issues/28))

## [0.2.0] - 2026-12-29

### Added

- **Ribbon toolbar** with tabs (Investigate, View, Layout, Transforms, Import | Export, Settings) and grouped icon buttons; only File stays a menu.
- **Themes:** Dark, Light and a black-and-green **Hacker** theme (View or Settings → Appearance).
- **Icon entities:** every entity type has its own vector icon on the graph and in the palette (switch back to circles under Appearance).
- **New entity** button: pick a type from a list with icons and it is placed in the view.
- **Real files on entities:** add documents, images and videos from disk (ribbon **Add files**, right-click **Attach files…**, or drag files onto an entity). Files become Image / Video / Document entities that record the path, size, date and a SHA-256 fingerprint, linked to the person or entity you chose.
- **Photos on the graph:** a person's photo is shown in place of the icon (set automatically when you attach their first picture, or with **Choose photo…**); image entities show a thumbnail; documents and videos get a file-type badge (PDF, DOCX, MP4…); a red mark shows when a file is missing. Graphs moved to another computer find files placed next to the `.mthx`.
- **Social media profiles:** the **Social media** button links a person to LinkedIn, Instagram, Facebook, X, TikTok, YouTube, GitHub, Reddit, Telegram, WhatsApp, Snapchat, Threads, Bluesky and more. Type a username or paste a profile link (the platform is detected). Profiles show a coloured platform badge and open in the browser from the Details panel.
- **Video** entity type (27 built-in types).

### Fixed

- **Windows: the app could close at launch without any message** when OpenGL was missing (virtual machines, remote desktop, old or basic graphics drivers). It now falls back to DirectX 12, and then to drawing on the CPU, which needs no graphics driver.
- A failed start now shows an error window, and every start is recorded in `mthreads.log` next to the settings file. Crashes are logged there too.
- Windows release builds no longer need the Visual C++ runtime to be installed.
- Mistyped or incomplete command-line options (e.g. `--convert` without files) printed nothing and opened the GUI; they now print usage.
- Property values in the Details panel were squeezed to a few characters.
- Types exported to Maltego files as `mthreads.<Type>` (custom types, Video) came back with the prefix when re-imported.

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

[Unreleased]: https://github.com/dipanshwave/mThreads/compare/v0.2.7...HEAD
[0.2.7]: https://github.com/dipanshwave/mThreads/compare/v0.2.6...v0.2.7
[0.2.6]: https://github.com/dipanshwave/mThreads/compare/v0.2.5...v0.2.6
[0.2.5]: https://github.com/dipanshwave/mThreads/compare/v0.2.1...v0.2.5
[0.2.1]: https://github.com/dipanshwave/mThreads/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/dipanshwave/mThreads/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/dipanshwave/mThreads/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/dipanshwave/mThreads/releases/tag/v0.1.0

<p align="center">
  <img src="docs/logo.svg" alt="mThreads logo" width="112">
</p>

<h1 align="center">mThreads</h1>

<p align="center">
  <b>Free, open-source OSINT link analysis: pull on one thread, see the whole web.</b><br>
  Drop a domain, email, username or IP on a graph, run transforms against public sources, and watch the connections appear.<br>
  Add the people behind them too: photos, documents and social media profiles, all on one graph.
</p>

<p align="center">
  <a href="https://github.com/dipanshwave/mThreads/actions/workflows/ci.yml"><img src="https://github.com/dipanshwave/mThreads/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/dipanshwave/mThreads/releases/latest"><img src="https://img.shields.io/github/v/release/dipanshwave/mThreads?include_prereleases&label=release" alt="Latest release"></a>
  <a href="https://github.com/dipanshwave/mThreads/releases"><img src="https://img.shields.io/github/downloads/dipanshwave/mThreads/total?label=downloads" alt="Downloads"></a>
  <a href="#license"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg" alt="License: MIT OR Apache-2.0"></a>
  <a href="https://github.com/dipanshwave/mThreads/issues?q=is%3Aissue+is%3Aopen+label%3A%22good+first+issue%22"><img src="https://img.shields.io/github/issues/dipanshwave/mThreads/good%20first%20issue?color=7057ff&label=good%20first%20issues" alt="Good first issues"></a>
  <a href="https://github.com/dipanshwave/mThreads/stargazers"><img src="https://img.shields.io/github/stars/dipanshwave/mThreads?style=social" alt="GitHub stars"></a>
  <a href="https://buymeacoffee.com/dipanshwave"><img src="https://img.shields.io/badge/Buy%20me%20a%20coffee-FFDD00?logo=buymeacoffee&logoColor=black" alt="Buy me a coffee"></a>
</p>

<p align="center">
  <a href="#download-a-release">Download</a> ·
  <a href="#install">Install</a> ·
  <a href="#quick-start">Quick start</a> ·
  <a href="#features">Features</a> ·
  <a href="#screenshots">Screenshots</a> ·
  <a href="#file-formats">File formats</a> ·
  <a href="ROADMAP.md">Roadmap</a> ·
  <a href="#contributing">Contributing</a>
</p>

<p align="center">
  <img src="docs/demo.gif" alt="mThreads demo: the Footprint L1 machine grows wikipedia.org into a graph of 38 entities, a link shows where it came from, a network that 12 entities lead to is flagged as possibly shared, then a person gets a photo, a CV and LinkedIn, GitHub and X profiles, shown in the Light, Hacker and Dark themes" width="900">
</p>

<p align="center"><sub>The person in the demo is made up, and their photo is a generated cartoon avatar.</sub></p>

## Why mThreads?

- **Free and open source.** No account, no licence key, no transform credits. Fork it and make it yours.
- **Local-first.** Your graphs stay on your machine. The only network traffic is the lookups *you* run, and there is no telemetry.
- **People, not just infrastructure.** Attach real documents, photos and videos to anyone in the graph (each file is fingerprinted with SHA-256), show a person's photo on the graph, and link their LinkedIn, Instagram, Facebook, X, TikTok, GitHub and other profiles in two clicks.
- **Works out of the box.** 70 transforms and 9 machines, most needing **no API key**: DNS, certificate transparency, WHOIS/RDAP, BGP, geolocation, website scraping, usernames, GitHub, CVEs and more.
- **Plays well with others.** Opens Maltego `.mtgx`/`.mtgl`/`.mtz` files, imports and exports GraphML (Gephi, yEd, Cytoscape), CSV and Excel, and writes PDF/HTML reports.
- **Fast and small.** A single native binary written in Rust, with no Java and no Electron. It runs on **Windows, Linux** (X11 and Wayland) **and macOS** (Apple Silicon).
- **Looks the way you like.** A ribbon toolbar, an icon for every entity type, and three themes: Light, Dark and Hacker.
- **Scriptable.** Add your own transforms in any language, or run machines headlessly from the command line.

> ⭐ **If mThreads is useful to you, a star helps other investigators find it.**

## Screenshots

| Light | Dark | Hacker |
|---|---|---|
| <img src="docs/screenshots/light.png" alt="Light theme: a person with a photo, a CV and three social profiles" width="300"> | <img src="docs/screenshots/dark.png" alt="Dark theme" width="300"> | <img src="docs/screenshots/hacker.png" alt="Hacker theme: black and green with monospace text" width="300"> |

<p align="center">
  <img src="docs/screenshots/overview.png" alt="A footprint of wikipedia.org with one link selected. The Details panel shows where it came from: To IP Address, A record, from dns.google, with the time it was retrieved. An amber badge marks a network that 12 entities lead to" width="900">
</p>

Every link shows **where it came from**: which lookup, who answered and when. The amber **12** marks an entity that 12 others lead to. It may be shared, so links through it don't prove a connection.

Switch themes under **View → Appearance** (or the Settings tab). **Icons / Circles** next to it changes how entities are drawn.

## Install

### Download a release

| Your system | Download (v0.2.7) | Checksum |
|---|---|---|
| **Windows** 10 or 11, 64-bit | [**Windows .zip, 8.5 MB**](https://github.com/dipanshwave/mThreads/releases/download/v0.2.7/mthreads-v0.2.7-windows-x86_64.zip) | [SHA-256](https://github.com/dipanshwave/mThreads/releases/download/v0.2.7/mthreads-v0.2.7-windows-x86_64.zip.sha256) |
| **macOS** 11 or later, Apple Silicon (M1 or newer) | [**macOS .zip, 7 MB**](https://github.com/dipanshwave/mThreads/releases/download/v0.2.7/mthreads-v0.2.7-macos-aarch64.zip) | [SHA-256](https://github.com/dipanshwave/mThreads/releases/download/v0.2.7/mthreads-v0.2.7-macos-aarch64.zip.sha256) |
| **Linux** 64-bit (x86_64) | [**Linux .tar.gz, 10.6 MB**](https://github.com/dipanshwave/mThreads/releases/download/v0.2.7/mthreads-v0.2.7-linux-x86_64.tar.gz) | [SHA-256](https://github.com/dipanshwave/mThreads/releases/download/v0.2.7/mthreads-v0.2.7-linux-x86_64.tar.gz.sha256) |

**[Latest release](https://github.com/dipanshwave/mThreads/releases/latest)** (always the newest version, with release notes) · [All releases](https://github.com/dipanshwave/mThreads/releases)

**Windows 10 or 11 (64-bit):** unzip `mthreads-…-windows-x86_64.zip` and run `mthreads.exe`. There is nothing else to install. The app isn't code-signed yet, so Windows may show "Windows protected your PC": click **More info → Run anyway**.

**macOS (Apple Silicon: M1 or newer, macOS 11 or later):** unzip `mthreads-…-macos-aarch64.zip` and drag `mThreads.app` into **Applications**. The app isn't notarized by Apple yet, so the first time you open it macOS says it "could not verify" mThreads. Click **Done**, then open **System Settings → Privacy & Security**, scroll down to the message about mThreads and click **Open Anyway**. You only need to do this once. (Or, in Terminal: `xattr -dr com.apple.quarantine /Applications/mThreads.app`.) On an Intel Mac, build from source.

| A possibly shared entity, flagged | Where a link came from | The first-launch message: click **Done** |
|---|---|---|
| <img src="docs/screenshots/macos-shared.png" alt="mThreads on a Mac: a network that 12 entities lead to is selected, with a warning that it may be shared" width="300"> | <img src="docs/screenshots/macos-source.png" alt="mThreads on a Mac: a selected link shows its transform, source and retrieval time" width="300"> | <img src="docs/screenshots/macos-first-launch.png" alt="macOS message: mThreads Not Opened. Apple could not verify mThreads is free of malware. Buttons: Move to Trash, Done" width="300"> |

**Linux:**

```sh
tar xzf mthreads-*-linux-x86_64.tar.gz
cd mthreads-*-linux-x86_64
./mthreads                 # run it straight away, or:
./install.sh               # install to ~/.local/bin and add it to your app menu
```

`install.sh` needs no root. It also makes double-clicking `.mthx`/`.madhu` files open mThreads. `./install.sh --uninstall` removes it again. The Linux build works on X11 and Wayland. File dialogs use the XDG desktop portal, which GNOME, KDE and most other desktops already include. On a bare window manager, install `xdg-desktop-portal-gtk`.

### Build from source

You need [Rust](https://rustup.rs) (see `rust-version` in `Cargo.toml` for the minimum version).

```sh
# Linux only: GUI libraries (Debian/Ubuntu; Fedora names are in CONTRIBUTING.md)
sudo apt install build-essential pkg-config libxkbcommon-dev libgl1-mesa-dev \
  libwayland-dev libx11-dev libxcursor-dev libxrandr-dev libxi-dev

git clone https://github.com/dipanshwave/mThreads
cd mThreads
cargo build --release      # -> target/release/mthreads (mthreads.exe on Windows)
```

On macOS, install Apple's command line tools first (`xcode-select --install`). `./packaging/macos/make-app.sh target/release/mthreads 0.0.0 .` wraps the build in `mThreads.app`.

On Windows, either the MSVC toolchain (Visual Studio Build Tools) or `x86_64-pc-windows-gnu` with [WinLibs MinGW-w64](https://winlibs.com/) on PATH works.

## Quick start

1. Download and start mThreads (see [Install](#install)).
2. Click **New entity ▾** on the ribbon and pick **Domain** (or drag one from the palette on the left). Type a value, e.g. `example.com`, in the Details panel.
3. Right-click it → **Run machine → Footprint L1 (fast)**, or use **Transforms → Run transform** on the ribbon.
4. Click any entity to see its properties, links and notes. Save your investigation as `.mthx`.

**Investigating a person?** Add a **Person** with **New entity**, keep it selected, then:

- **Add files** (or drag files onto them): documents, images and videos become linked entities. Their first picture becomes their photo on the graph.
- **Social media**: pick LinkedIn, Instagram, Facebook, X, TikTok, YouTube, GitHub… and type a username or paste a profile link.

Prefer the terminal?

```sh
mthreads --run dns.to_mx Domain github.com
mthreads --machine "Footprint L1 (fast)" Domain example.com recon.mthx
```

## Features

| Area | What you get |
|---|---|
| **Graph** | Pan and zoom canvas. Drag entities, box-select, Shift+drag to draw links, directed arrows with labels, dashed manual links, bookmarks (5 colours), pinning, weights, notes, file attachments, undo/redo |
| **Entities** | 27 built-in types (Domain, DNS Name, MX/NS, IPv4/IPv6, Netblock, AS, URL, Website, Port, Technology, Person, Alias, Email, Phone, Social Profile, Image, Video, Organization, Location, CVE, Hash, Crypto Wallet, Phrase, Document, Hashtag), each with its own icon, plus your own custom types |
| **Files & photos** | Add real documents, images and videos (button, right-click, or drag onto an entity). They become linked entities with path, size, date and SHA-256. A person's photo shows on the graph, images show thumbnails, documents get a PDF/DOCX/… badge |
| **Social media** | Link a person to LinkedIn, Instagram, Facebook, X, TikTok, YouTube, GitHub, Reddit, Telegram, WhatsApp, Snapchat, Threads, Bluesky and more: type a username or paste a link. Profiles get a platform badge and open in your browser |
| **Sources** | Every link records the transform, who answered, when it was fetched (UTC) and any dates in the data itself, e.g. how long certificates were valid. Hover or click a link to see them; all exports include them |
| **Look** | Ribbon toolbar, Dark / Light / Hacker themes, icon or circle entities |
| **Transforms** | 70 built-in transforms in 10 categories (see below), plus **local transforms**: your own scripts in any language |
| **Machines** | 9 built-in transform chains (Footprint L1/L2/L3, Company Stalker, Email Investigation, Username Hunt, Website/IP Intelligence, Person Recon), plus an editor for your own |
| **Views** | Graph view, Entity list (sortable table), bubble views (size by links / incoming / outgoing / weight), **collections** (groups similar entities into one node), show/hide by type |
| **Layouts** | Organic (force-directed), Hierarchical, Circular, Block (by type), Centrality, lock layout, auto re-layout |
| **Analysis** | Investigate tab (ranks entities by closeness and shared neighbours), shortest path, select parents/children/neighbours/leaves/type, merge entities, search. Entities that many different things lead to, such as shared hosting IPs, are flagged so they aren't mistaken for a real connection |
| **Files** | See below |

### Transform categories
DNS (A/AAAA, MX, NS, CNAME, TXT, SPF, DMARC, SOA, reverse DNS, common-subdomain brute force, certificate transparency) · Convert · Website (title/server, headers, emails, phones, links, linked domains, social profiles, technology fingerprints, analytics/ad tracking IDs, robots.txt, security.txt, Wayback Machine) · Network (RDAP netblock and owner, BGP routing, AS holder and prefixes, netblock → IPs, geolocation, ipinfo, Shodan InternetDB ports/CVEs) · WHOIS (RDAP) · Threat Intel (VirusTotal ×5, Shodan, CVE details, hash identification) · Identity (Gravatar, username checks on 17 sites, GitHub profile and commit emails, name → username/email permutations, phone parsing, organization → domains) · Location (geocoding, map links) · Search (DuckDuckGo, Wikipedia) · Extraction (pull emails/phones/URLs/IPs/domains/hashes/wallets out of any entity's properties).

Most transforms need **no API key**. Optional keys (Settings tab → Settings & keys): VirusTotal, Shodan, ipinfo.io, GitHub.

## File formats

| | Open | Save / Export |
|---|---|---|
| **mThreads graph `.mthx` / `.madhu`** | ✅ | ✅ (default save format, keeps everything) |
| Maltego graph `.mtgx` / `.mtgl` | ✅ | ✅ export |
| Maltego config bundle `.mtz` (incl. password/AES) | ✅ entity types | – |
| GraphML `.graphml` (Maltego, Gephi, yEd, Cytoscape) | ✅ | ✅ |
| GEXF `.gexf` (Gephi) | – | ✅ |
| Evidence / archive `.zip` | ✅ (finds graphs inside) | – |
| Tables `.csv`, `.xlsx`, `.xls`, `.ods` | ✅ (column → type mapping) | ✅ `.csv`, `.xlsx` |
| Reports | – | ✅ `.pdf`, `.html` |
| Images | – | ✅ `.png`, `.jpg`, `.bmp`, `.svg` |

You can also drag files from Explorer or your file manager onto the window: graphs and tables open, while documents, images and videos become file entities (dropped on an entity, they are linked to it). Graph files store each file's path, not the file itself: to share an investigation, put the files in the same folder as the `.mthx` and mThreads will find them there. **Settings tab → File types** registers the file types so double-clicking a graph opens it.

> Maltego's formats are not publicly documented. Import is tolerant: it reads every entity, property, position and link it can find. `.mtgx`/`.mtgl` export follows the structure Maltego graphs are known to use, but it has not been tested against every Maltego version.

## Command line

```
mthreads <file>                                     open a file
mthreads --list                                     list all transforms
mthreads --run <transform-id> <Type> <value>        run one transform, print results
mthreads --machine "<name>" <Type> <value> out.mthx run a machine headlessly, save the graph
mthreads --convert in.mtgx out.xlsx                 convert between formats
mthreads --table file.xlsx                          preview a table
```
Examples: `mthreads --run dns.to_mx Domain github.com`, `mthreads --machine "Footprint L2 (subdomains)" Domain example.com recon.mthx`.

## Local transforms
Transforms → Local transforms (your own scripts)…. Give a command and arguments (placeholders `{value}`, `{type}`, `{props}`; also env vars `MTHREADS_VALUE`, `MTHREADS_TYPE`, `MTHREADS_PROPS`). The program prints one result per line, either:
```
EmailAddress|someone@example.com|Found in breach
{"type":"Person","value":"Jane Doe","label":"Owner","source":"my-db","date":"2021-05","props":{"role":"CEO"}}
```
See [docs/ADDING_A_TRANSFORM.md](docs/ADDING_A_TRANSFORM.md#no-rust-local-transforms) for details.

## Settings

Settings and API keys are stored in `%APPDATA%\MThreads\settings.json` (Windows), `~/Library/Application Support/mThreads/settings.json` (macOS) or `~/.config/mthreads/settings.json` (Linux). They are never written into graph files or exports.

## If it doesn't start

mThreads shows an error window and writes `mthreads.log` to the same folder as the settings file. Please attach that log when you [open an issue](https://github.com/dipanshwave/mThreads/issues).

On Windows it uses OpenGL, and switches to DirectX 12 or CPU drawing by itself if that fails. To choose one yourself, set the environment variable `MTHREADS_RENDERER` to `opengl`, `directx` or `software`.

## Roadmap

Highlights from [ROADMAP.md](ROADMAP.md): more transforms (urlscan, URLhaus, GreyNoise, OTX…), video thumbnails, a timeline view, STIX/GEXF import/export, a mobile app (v0.3), and packages for Flatpak, AUR, Scoop and winget. **Want one of these? Grab the issue and say hi.**

## Contributing

Contributions are very welcome: new transforms, file-format fixes, UI work, docs and bug reports. **You don't need to be a Rust expert.** Many transforms are 30–60 lines of straightforward code, and [docs/ADDING_A_TRANSFORM.md](docs/ADDING_A_TRANSFORM.md) walks you through one. You can also write a transform in Python, or any other language, without touching Rust at all.

- Start with [CONTRIBUTING.md](CONTRIBUTING.md).
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) explains how the code is organised.
- [docs/ADDING_A_TRANSFORM.md](docs/ADDING_A_TRANSFORM.md) walks through adding a transform, machine, entity type or file format.
- Look for issues labelled **good first issue**.

```sh
cargo fmt --all && cargo clippy --all-targets -- -D warnings && cargo test
```

### Contributors

<a href="https://github.com/dipanshwave/mThreads/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=dipanshwave/mThreads" alt="Contributors">
</a>

### Star history

<a href="https://star-history.com/#dipanshwave/mThreads&Date">
  <img src="https://api.star-history.com/svg?repos=dipanshwave/mThreads&type=Date" alt="Star history chart" width="600">
</a>

## Responsible use

mThreads only queries public sources and the services you configure. Follow each service's terms and rate limits, follow the law where you are, and only investigate targets you are authorised to investigate. When an investigation involves real people (photos, documents, social media profiles), respect their privacy and data-protection law such as the GDPR, and keep graphs that hold personal data secure.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

mThreads is an independent project. It is not affiliated with or endorsed by Maltego Technologies GmbH. "Maltego" is a trademark of its owner and is used here only to describe file-format compatibility.

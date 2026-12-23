<p align="center">
  <img src="docs/logo.svg" alt="mThreads logo" width="112">
</p>

<h1 align="center">mThreads</h1>

<p align="center">
  <b>Free, open-source OSINT link analysis: pull on one thread, see the whole web.</b><br>
  Drop a domain, email, username or IP on a graph, run transforms against public sources, and watch the connections appear.
</p>

<p align="center">
  <a href="https://github.com/dipanshwave/mThreads/actions/workflows/ci.yml"><img src="https://github.com/dipanshwave/mThreads/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/dipanshwave/mThreads/releases/latest"><img src="https://img.shields.io/github/v/release/dipanshwave/mThreads?include_prereleases&label=release" alt="Latest release"></a>
  <a href="https://github.com/dipanshwave/mThreads/releases"><img src="https://img.shields.io/github/downloads/dipanshwave/mThreads/total?label=downloads" alt="Downloads"></a>
  <a href="#license"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg" alt="License: MIT OR Apache-2.0"></a>
  <a href="https://github.com/dipanshwave/mThreads/issues?q=is%3Aissue+is%3Aopen+label%3A%22good+first+issue%22"><img src="https://img.shields.io/github/issues/dipanshwave/mThreads/good%20first%20issue?color=7057ff&label=good%20first%20issues" alt="Good first issues"></a>
  <a href="https://github.com/dipanshwave/mThreads/stargazers"><img src="https://img.shields.io/github/stars/dipanshwave/mThreads?style=social" alt="GitHub stars"></a>
</p>

<p align="center">
  <a href="#install">Install</a> ·
  <a href="#quick-start">Quick start</a> ·
  <a href="#features">Features</a> ·
  <a href="#file-formats">File formats</a> ·
  <a href="ROADMAP.md">Roadmap</a> ·
  <a href="#contributing">Contributing</a>
</p>

<p align="center">
  <img src="docs/demo.gif" alt="mThreads running the Footprint L1 machine on python.org: one domain grows into a graph of 53 entities" width="900">
</p>

## Why mThreads?

- **Free and open source.** No account, no licence key, no transform credits. Fork it and make it yours.
- **Local-first.** Your graphs stay on your machine. The only network traffic is the lookups *you* run, and there is no telemetry.
- **Works out of the box.** 70 transforms and 9 machines, most needing **no API key**: DNS, certificate transparency, WHOIS/RDAP, BGP, geolocation, website scraping, usernames, GitHub, CVEs and more.
- **Plays well with others.** Opens Maltego `.mtgx`/`.mtgl`/`.mtz` files, imports and exports GraphML (Gephi, yEd, Cytoscape), CSV and Excel, and writes PDF/HTML reports.
- **Fast and small.** A single native binary written in Rust, with no Java and no Electron. It runs on **Windows and Linux** (X11 and Wayland).
- **Scriptable.** Add your own transforms in any language, or run machines headlessly from the command line.

> ⭐ **If mThreads is useful to you, a star helps other investigators find it.**

## Install

### Download a release

Grab the latest build from the [Releases page](https://github.com/dipanshwave/mThreads/releases).

**Windows:** unzip `mthreads-…-windows-x86_64.zip` and run `mthreads.exe`.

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

On Windows, either the MSVC toolchain (Visual Studio Build Tools) or `x86_64-pc-windows-gnu` with [WinLibs MinGW-w64](https://winlibs.com/) on PATH works.

## Quick start

1. Download and start mThreads (see [Install](#install)).
2. Click **New entity ▾** on the ribbon and pick **Domain** (or drag one from the palette on the left). Type a value, e.g. `example.com`, in the Details panel.
3. Right-click it → **Run machine → Footprint L1 (fast)**, or use **Transforms → Run transform** on the ribbon.
4. Click any entity to see its properties, links and notes. Save your investigation as `.mthx`.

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
| **Look** | Ribbon toolbar, Dark / Light / Hacker themes, icon or circle entities |
| **Transforms** | 70 built-in transforms in 10 categories (see below), plus **local transforms**: your own scripts in any language |
| **Machines** | 9 built-in transform chains (Footprint L1/L2/L3, Company Stalker, Email Investigation, Username Hunt, Website/IP Intelligence, Person Recon), plus an editor for your own |
| **Views** | Graph view, Entity list (sortable table), bubble views (size by links / incoming / outgoing / weight), **collections** (groups similar entities into one node), show/hide by type |
| **Layouts** | Organic (force-directed), Hierarchical, Circular, Block (by type), Centrality, lock layout, auto re-layout |
| **Analysis** | Investigate tab (ranks entities by closeness and shared neighbours), shortest path, select parents/children/neighbours/leaves/type, merge entities, search |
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
{"type":"Person","value":"Jane Doe","label":"Owner","props":{"source":"my-db"}}
```
See [docs/ADDING_A_TRANSFORM.md](docs/ADDING_A_TRANSFORM.md#no-rust-local-transforms) for details.

## Settings

Settings and API keys are stored in `%APPDATA%\MThreads\settings.json` (Windows) or `~/.config/mthreads/settings.json` (Linux). They are never written into graph files or exports.

## Roadmap

Highlights from [ROADMAP.md](ROADMAP.md): pictures, videos and documents on entities, more transforms (urlscan, URLhaus, GreyNoise, OTX…), a timeline view, STIX/GEXF import/export, macOS builds, and packages for Flatpak, AUR, Scoop and winget. **Want one of these? Grab the issue and say hi.**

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

mThreads only queries public sources and the services you configure. Follow each service's terms and rate limits, follow the law where you are, and only investigate targets you are authorised to investigate.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

mThreads is an independent project. It is not affiliated with or endorsed by Maltego Technologies GmbH. "Maltego" is a trademark of its owner and is used here only to describe file-format compatibility.

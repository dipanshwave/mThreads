# mThreads

[![CI](https://github.com/dipanshwave/mThreads/actions/workflows/ci.yml/badge.svg)](https://github.com/dipanshwave/mThreads/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)
[![Contributions welcome](https://img.shields.io/badge/contributions-welcome-brightgreen.svg)](CONTRIBUTING.md)

mThreads is a free, open-source OSINT link-analysis tool written in Rust. You put entities on a graph (domains, IPs, people, emails, phone numbers, social profiles…), run **transforms** that find related entities from public sources, and chain transforms into **machines** to automate recon. It runs on **Windows and Linux** and can open and save Maltego graph files.

<p align="center">
  <img src="docs/demo.gif" alt="mThreads running the Footprint L1 machine on python.org: one domain grows into a graph of 53 entities" width="900">
</p>

- [Install](#install) · [Features](#features) · [File formats](#file-formats) · [Command line](#command-line) · [Contributing](#contributing)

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

## Features

| Area | What you get |
|---|---|
| **Graph** | Pan and zoom canvas. Drag entities, box-select, Shift+drag to draw links, directed arrows with labels, dashed manual links, bookmarks (5 colours), pinning, weights, notes, file attachments, undo/redo |
| **Entities** | 26 built-in types (Domain, DNS Name, MX/NS, IPv4/IPv6, Netblock, AS, URL, Website, Port, Technology, Person, Alias, Email, Phone, Social Profile, Image, Organization, Location, CVE, Hash, Crypto Wallet, Phrase, Document, Hashtag), plus your own custom types |
| **Transforms** | 70 built-in transforms in 10 categories (see below), plus **local transforms**: your own scripts in any language |
| **Machines** | 9 built-in transform chains (Footprint L1/L2/L3, Company Stalker, Email Investigation, Username Hunt, Website/IP Intelligence, Person Recon), plus an editor for your own |
| **Views** | Graph view, Entity list (sortable table), bubble views (size by links / incoming / outgoing / weight), **collections** (groups similar entities into one node), show/hide by type |
| **Layouts** | Organic (force-directed), Hierarchical, Circular, Block (by type), Centrality, lock layout, auto re-layout |
| **Analysis** | Investigate tab (ranks entities by closeness and shared neighbours), shortest path, select parents/children/neighbours/leaves/type, merge entities, search |
| **Files** | See below |

### Transform categories
DNS (A/AAAA, MX, NS, CNAME, TXT, SPF, DMARC, SOA, reverse DNS, common-subdomain brute force, certificate transparency) · Convert · Website (title/server, headers, emails, phones, links, linked domains, social profiles, technology fingerprints, analytics/ad tracking IDs, robots.txt, security.txt, Wayback Machine) · Network (RDAP netblock and owner, BGP routing, AS holder and prefixes, netblock → IPs, geolocation, ipinfo, Shodan InternetDB ports/CVEs) · WHOIS (RDAP) · Threat Intel (VirusTotal ×5, Shodan, CVE details, hash identification) · Identity (Gravatar, username checks on 17 sites, GitHub profile and commit emails, name → username/email permutations, phone parsing, organization → domains) · Location (geocoding, map links) · Search (DuckDuckGo, Wikipedia) · Extraction (pull emails/phones/URLs/IPs/domains/hashes/wallets out of any entity's properties).

Most transforms need **no API key**. Optional keys (Settings → API keys): VirusTotal, Shodan, ipinfo.io, GitHub.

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

You can also drag files from Explorer or your file manager onto the window. **Settings → Open .mthx / .madhu files with mThreads** registers the file types so double-clicking a graph opens it.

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

## Contributing

Contributions are very welcome: new transforms, file-format fixes, UI work, docs and bug reports.

- Start with [CONTRIBUTING.md](CONTRIBUTING.md).
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) explains how the code is organised.
- [docs/ADDING_A_TRANSFORM.md](docs/ADDING_A_TRANSFORM.md) walks through adding a transform, machine, entity type or file format.
- Look for issues labelled **good first issue**.

```sh
cargo fmt --all && cargo clippy --all-targets -- -D warnings && cargo test
```

## Responsible use

mThreads only queries public sources and the services you configure. Follow each service's terms and rate limits, follow the law where you are, and only investigate targets you are authorised to investigate.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

mThreads is an independent project. It is not affiliated with or endorsed by Maltego Technologies GmbH. "Maltego" is a trademark of its owner and is used here only to describe file-format compatibility.

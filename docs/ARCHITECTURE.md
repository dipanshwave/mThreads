# Architecture

mThreads is a single Rust binary: an [egui](https://github.com/emilk/egui) desktop app plus a small command-line mode. Everything runs locally. The only network traffic is the HTTP requests that transforms make.

```
src/
├── main.rs            entry point: CLI flags (--list, --run, --convert, --machine, --table) or start the GUI
├── startup.rs         opens the window: graphics fallback (OpenGL, DirectX, CPU), log file, error window
├── app.rs             the whole GUI: ribbon, canvas, panels, dialogs, import/export dispatch
├── app/ribbon.rs      ribbon toolbar widgets (tabs, groups, buttons, drop-downs) and their line icons
├── app/icons.rs       vector pictograms for entity types, drawn with egui shapes
├── app/theme.rs       Dark, Light and Hacker themes; canvas colours
├── app/media.rs       real files on entities: kinds, size/date/SHA-256, path lookup, background thumbnails
├── app/social.rs      social media platforms, profile-link parsing and badges
├── app/demo.rs        scripted demo for recording docs/demo.gif (--record-demo)
├── model.rs           Graph, Entity, Link, EntityType + the built-in entity types
├── extract.rs         regex extractors, entity-type detection, registrable-domain logic
├── jobs.rs            background workers that run transforms/machines and report over a channel
├── layout.rs          graph layouts (organic, circular, hierarchical, block, centrality)
├── machines.rs        Machine = ordered steps of transform ids + the built-in machines
├── settings.rs        user settings (API keys, limits, local transforms), stored as JSON
├── io.rs              native .mthx/.madhu project files, CSV, GraphML, SVG, HTML export
├── formats/
│   ├── mod.rs         shared types (Imported), supported extensions, spreadsheet reader
│   ├── maltego.rs     Maltego .mtgx/.mtgl/.mtz/.zip/.graphml import & export
│   ├── xlsx.rs        minimal .xlsx writer
│   └── pdf.rs         minimal PDF report writer
└── transforms/
    ├── mod.rs         Out, Snap, Ctx (HTTP + cache + retry), the transform registry, run_one
    ├── dns.rs         DNS-over-HTTPS lookups, crt.sh, conversions
    ├── web.rs         website fetching and page extraction
    ├── intel.rs       RDAP/WHOIS, RIPEstat, ipinfo, InternetDB, VirusTotal, Shodan, CVE, geo, search
    ├── people.rs      emails, usernames, GitHub, phone numbers, person names
    └── local.rs       user-defined external commands ("local transforms")
```

## Core data model (`model.rs`)

- **`Graph`** holds `entities: BTreeMap<Id, Entity>` and `links: BTreeMap<Id, Link>`.
- An **entity** is unique by *(type, normalised value)*. `Graph::add_entity` returns the existing id if a matching entity already exists, so transform results merge into the graph automatically.
- A **link** is unique by *(from, to)*. Adding a second link between the same pair appends its label (`"A record, Passive DNS"`) instead of creating a duplicate edge.
- A link's **`sources`** say where it came from: transform, answering host, first and last fetch time (UTC) and dates in the data. `run_one` collects them through `Ctx`, which remembers when a cached answer was fetched. Use `add_link_from` for new links.
- **`Graph::shared(min)`** finds entities that many different things lead to, which may be shared infrastructure.
- **Entity types** are plain data (`EntityType { id, name, category, color, glyph }`). Users can add their own in the GUI, and unknown types in imported files become new types.

## Transforms (`transforms/`)

A transform is a plain function:

```rust
pub type TFn = fn(&Ctx, &Snap) -> Result<Vec<Out>, String>;
```

- **`Snap`** is a read-only snapshot of the input entity (type, value, properties, notes). Transforms never touch the graph directly, so they are easy to test and safe to run on worker threads.
- **`Out`** is one result: `Out::new(type, value, link_label).p(key, val)`. If an `Out` has the *same type and value as the input* (`e.upd()`), it is treated as a **property update** on the input entity rather than a new node.
- **`Ctx`** gives you `get`, `text`, `json` and `page`. These include a shared HTTP client, a response cache, timeouts, a configurable User-Agent, and automatic retries on connection errors, 429s and 5xx.
- **`registry()`** lists every transform with an id, display name, category, accepted input types, description and optional API-key name. The GUI, the CLI, machines and tests all read from this one list.
- **`run_one()`** is the single place that checks API keys, de-duplicates results and applies the result limit.

## Jobs (`jobs.rs`)

The UI thread never blocks. Running a transform or machine spawns worker threads, limited by `max_concurrent` through a small semaphore. Workers send `Msg::Result`, `Msg::Log` and `Msg::Done` over an `mpsc` channel, and `app.rs` drains the channel each frame, merging results into the graph and placing new entities around their parent.

A **machine** runs its steps in order. Each step applies its transforms to *every* entity known so far, and a done-set stops the same (transform, entity) pair from running twice.

## GUI (`app.rs`)

`App` implements `eframe::App`. Each frame it:

1. drains the job channel and screenshot events;
2. draws the menus, the palette, the canvas (pan/zoom, selection, drag, links, collections), the side tabs (Details / Run / Overview / Investigate), the output log and the entity list;
3. draws any open dialog windows.

Undo/redo keeps whole-graph snapshots, which is cheap at the sizes this tool handles. Image and PDF exports ask egui for a screenshot and crop it to the canvas.

## Files (`io.rs`, `formats/`)

- **Native format**: `.mthx` and `.madhu` are the same thing, pretty-printed JSON of `io::Project` (graph, view, custom types). Keep it backward compatible. New fields need `#[serde(default)]`.
- **Maltego formats** are undocumented ZIPs of GraphML plus property files. The importer is deliberately *tolerant*: it ignores what it doesn't understand and maps known Maltego types through the `MAP` table in `formats/maltego.rs`. The exporter writes the minimum Maltego is known to accept.
- **Opening a non-native file** sets the save path to `.mthx`, so saving never silently overwrites a Maltego file.

## Design rules

- **No network access in tests.** Test parsers on fixed strings. Live checks are manual (`--run`).
- **Transforms are pure** (input → outputs) and stateless apart from `Ctx`'s cache.
- **Keep the binary dependency-light.** Before adding a crate, check that it builds on Windows (MSVC and GNU) and Linux (X11 and Wayland).
- **Fail softly.** A broken API or a malformed file should produce a log message, never a panic.

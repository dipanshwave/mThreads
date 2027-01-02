# Extending mThreads

This guide covers four kinds of extension, from most common to least:

1. [A built-in transform](#1-a-built-in-transform) (Rust, ships with the app)
2. [A machine](#2-a-machine) (a chain of transforms)
3. [An entity type](#3-an-entity-type)
4. [A file format](#4-a-file-format)

You can also write a [local transform](#no-rust-local-transforms) in any language without touching the code.

---

## 1. A built-in transform

### Step 1: write the function

Pick the file in `src/transforms/` that matches the data source (`dns.rs`, `web.rs`, `intel.rs`, `people.rs`), or add a new module. A transform takes the input entity and returns results. Here is a slightly shortened version of the existing `net.internetdb` transform:

```rust
// src/transforms/intel.rs
use super::*;

/// IP -> open ports and hostnames from Shodan InternetDB (free, no key).
pub fn internetdb(ctx: &Ctx, e: &Snap) -> R {
    let (status, body) = ctx.get(
        &format!("https://internetdb.shodan.io/{}", enc(e.value.trim())),
        &[],
    )?;
    if status == 404 {
        // Same type + value as the input = update the input's properties.
        return Ok(vec![e.upd().p("internetdb", "no data")]);
    }
    if status != 200 {
        return Err(format!("InternetDB HTTP {status}"));
    }
    let v: serde_json::Value = serde_json::from_str(&body).map_err(|er| er.to_string())?;
    let mut out = vec![];
    for p in v["ports"].as_array().cloned().unwrap_or_default() {
        // New entity of type Port, linked from the input with label "Open port".
        out.push(Out::new("Port", p.to_string(), "Open port"));
    }
    Ok(out)
}
```

Useful helpers:

| Helper | What it does |
|---|---|
| `ctx.json(url, headers)` | GET + parse JSON, with retry. Errors on non-2xx. |
| `ctx.text(url, headers)` | GET body as a string, with retry. |
| `ctx.get(url, headers)` | GET returning `(status, body)` when you need to handle a status yourself. |
| `ctx.page(url)` | Cached page fetch (body + headers), shared by all website transforms. |
| `ctx.s.key("name")` | The user's API key for a keyed transform. |
| `enc(s)` | URL-encode a path or query component. |
| `Out::new(type, value, label).p(k, v)` | A result entity with properties. Empty values are skipped. |
| `.dated(when)` | When the source itself dates the result, e.g. `"archived 2019-03-12"`. Kept on the link. |
| `.via(host)` | The host that reported this result, if your transform asks several. |
| `e.upd()` | An `Out` that updates the input entity instead of creating a new one. |
| `extract::*` | Regex extractors (`emails`, `domains`, …), `registrable()`, `host_of()`, `detect()`. |

Rules:

- Return `Err(String)` with a short, human-readable message. Never `panic!` or `unwrap()` on network data.
- Don't de-duplicate or truncate. `run_one` already does both, using the user's result limit.
- Make requests through `ctx`. It records on each link which host answered and when, so you don't have to. If the data has its own dates, add them with `.dated(...)`.
- Respect the service's terms and rate limits. If it needs a key, use a keyed registration (below).

### Step 2: register it

Add an entry to the `vec![...]` in `registry()` in `src/transforms/mod.rs`. This is how `net.internetdb` is registered (a new transform needs its own unique id):

```rust
b(
    "net.internetdb",                                  // unique id: <area>.<name>
    "To Ports, CVEs, Hostnames [Shodan InternetDB]",   // menu label: "To <Output> [<Source>]"
    NET,                                               // category constant
    &["IPv4"],                                         // accepted input types ("*" = any)
    "Free Shodan InternetDB: open ports, vulns, CPEs.",
    internetdb,
),
```

For a service that needs an API key, use `bk(...)` and pass the key name as the extra argument before the function. If it's a new service, add a field to `Settings` (in `settings.rs`), add a match arm in `Settings::key()`, and add an input box in the Settings window in `app.rs`.

### Step 3: test it

Try it against the live service from the command line:

```sh
cargo run -- --run net.internetdb IPv4 1.1.1.1
```

Then add an **offline** unit test for any parsing logic. Split the parsing into a function that takes the response body as a `&str`, and test that against a saved sample:

```rust
#[cfg(test)]
mod tests {
    #[test]
    fn parses_internetdb_sample() {
        let body = r#"{"ports":[53,443],"hostnames":["one.one.one.one"]}"#;
        // call your parse function on `body` and assert on the Outs
    }
}
```

The test suite already checks that every transform id is unique and that every input type exists.

---

## 2. A machine

Built-in machines live in `machines::builtin()` (`src/machines.rs`). Each machine is a list of steps, and each step is a list of transform ids:

```rust
m(
    "Mail Infrastructure",
    "Domain -> MX/SPF/DMARC, then the mail servers' IPs and their networks.",
    &[
        &["dns.to_mx", "dns.to_spf", "dns.to_dmarc"],
        &["dns.to_ip"],
        &["net.routing"],
    ],
),
```

A test fails if a machine refers to a transform id that doesn't exist. Users can also create machines in the GUI (**Machines → Manage machines…**), and those are stored in their settings.

---

## 3. An entity type

Add a line to `builtin_types()` in `src/model.rs`:

```rust
t("Vehicle", "Vehicle", "Personal", [120, 140, 200], "VH", "A car, truck or other vehicle"),
```

If Maltego has an equivalent type, add it to `MAP` in `src/formats/maltego.rs`, `(maltego_type, mthreads_type, main_property)`, so it survives import and export.

---

## 4. A file format

- **Import**: write a reader in `src/formats/` that returns `formats::Imported { graph, types, messages }`. Then:
  - add the extension to `OPEN_EXT` in `formats/mod.rs`;
  - add an arm in `App::open_path_pw` (`app.rs`);
  - add an arm in `convert()` (`main.rs`) so `--convert` works too.
- **Export**: write a `fn(&Path, &Graph, …) -> Result<(), String>`, then add it to the File → Export menu and the ribbon's Import | Export tab (`ribbon_band` in `app.rs`), the matching `match` in `app.rs`, and to `convert()` in `main.rs`.
- Add a round-trip test (write, read back, compare) like the ones in `formats/maltego.rs`.
- Readers must tolerate malformed input. Return an error instead of panicking.

---

## No Rust: local transforms

Any program can be a transform. In **Transforms → Local transforms (your own scripts)…**, set:

- **Command**: e.g. `python3`
- **Args**: e.g. `my_script.py {value}`. Placeholders: `{value}`, `{type}`, `{props}` (JSON).
- **Inputs**: the entity types it accepts.

The program also receives the environment variables `MTHREADS_VALUE`, `MTHREADS_TYPE` and `MTHREADS_PROPS`. It prints one result per line, in either form:

```
EmailAddress|admin@example.com|Found in page
{"type":"Person","value":"Jane Doe","label":"Owner","source":"my-db","date":"2021-05","props":{"role":"CEO"}}
```

Only `type` and `value` are needed. `source` (who reported it) and `date` (when the data is from) are kept on the link.

A bare value on its own line gets its type auto-detected. If a local transform turns out to be generally useful, consider porting it to Rust and sending a PR.

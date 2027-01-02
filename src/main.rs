#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod extract;
mod formats;
mod io;
mod jobs;
mod layout;
mod machines;
mod model;
mod settings;
mod startup;
mod transforms;

use eframe::egui;
use std::process::ExitCode;

/// Headless mode: `mthreads --run <transform-id> <EntityType> <value>` prints results;
/// `mthreads --list` lists transforms.
fn cli(args: &[String]) -> bool {
    let s = settings::Settings::load();
    match args.get(1).map(|a| a.as_str()) {
        Some("--list") => {
            for t in transforms::registry(&s) {
                println!("{:<22} {:<45} inputs: {}", t.id, t.name, t.inputs.join(","));
            }
            true
        }
        Some("--run") if args.len() >= 5 => {
            let reg = transforms::registry(&s);
            let Some(t) = reg.iter().find(|t| t.id == args[2]) else {
                eprintln!("unknown transform {}", args[2]);
                return true;
            };
            let ctx = transforms::Ctx::new(s.clone());
            let e = transforms::Snap {
                etype: args[3].clone(),
                value: args[4..].join(" "),
                props: Default::default(),
                notes: String::new(),
            };
            match transforms::run_one(&ctx, t, &e) {
                Ok((outs, origin)) => {
                    // on stderr, so that scripts reading the results don't see it
                    let src = model::Source {
                        name: origin.name,
                        via: origin.via,
                        last: origin.at,
                        ..Default::default()
                    };
                    eprintln!("source: {}", src.describe());
                    for o in outs {
                        let mut props: Vec<String> = o
                            .props
                            .iter()
                            .map(|(k, v)| format!("{}={}", k, v))
                            .collect();
                        if !o.observed.is_empty() {
                            props.push(o.observed.clone());
                        }
                        println!(
                            "{:<14} {:<50} [{}] {}",
                            o.etype,
                            o.value,
                            o.label,
                            props.join("; ")
                        );
                    }
                }
                Err(er) => eprintln!("error: {}", er),
            }
            true
        }
        Some("--table") if args.len() >= 3 => {
            let p = std::path::Path::new(&args[2]);
            let ext = p
                .extension()
                .map(|e| e.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            let r = if ext == "csv" || ext == "tsv" || ext == "txt" {
                io::read_csv(p)
            } else {
                formats::read_spreadsheet(p)
            };
            match r {
                Ok((h, rows)) => {
                    println!("columns: {}", h.join(" | "));
                    for r in rows.iter().take(5) {
                        println!("  {}", r.join(" | "));
                    }
                    println!("{} data rows", rows.len());
                }
                Err(e) => eprintln!("error: {}", e),
            }
            true
        }
        Some("--convert") if args.len() >= 4 => {
            match convert(
                &s,
                std::path::Path::new(&args[2]),
                std::path::Path::new(&args[3]),
            ) {
                Ok(msg) => println!("{}", msg),
                Err(e) => eprintln!("error: {}", e),
            }
            true
        }
        Some("--machine") if args.len() >= 6 => {
            run_machine_headless(&s, &args[2], &args[3], &args[4], &args[5]);
            true
        }
        // `--record-demo` is handled in main() and opens the GUI on purpose.
        Some("--record-demo") => false,
        // Any other `--flag` (unknown, or missing its arguments) prints usage
        // instead of silently opening the GUI.
        Some(a) if a.starts_with("--") => {
            eprintln!(
                "mThreads: unknown option or missing arguments: {}\n\n\
                 Usage:\n  \
                 mthreads [file.mthx]                                  open the GUI\n  \
                 mthreads --list                                       list transforms\n  \
                 mthreads --run <transform-id> <EntityType> <value>    run one transform\n  \
                 mthreads --table <file>                               preview a table file\n  \
                 mthreads --convert <in> <out>                         convert between formats\n  \
                 mthreads --machine <name> <EntityType> <value> <out>  run a machine headless\n  \
                 mthreads --record-demo <dir>                          record the README demo",
                args[1..].join(" ")
            );
            true
        }
        _ => false,
    }
}

/// Run a machine without the GUI and save the resulting graph.
fn run_machine_headless(s: &settings::Settings, name: &str, etype: &str, value: &str, out: &str) {
    use std::collections::HashSet;
    let reg = transforms::registry(s);
    let mut all = machines::builtin();
    all.extend(s.custom_machines.iter().cloned());
    let Some(m) = all.into_iter().find(|m| m.name.eq_ignore_ascii_case(name)) else {
        eprintln!("unknown machine '{}'", name);
        return;
    };
    let ctx = transforms::Ctx::new(s.clone());
    let mut g = model::Graph::default();
    g.add_entity(etype, value, [0.0, 0.0]);
    let mut done: HashSet<(String, Id)> = HashSet::new();
    for (si, step) in m.steps.iter().enumerate() {
        let ids: Vec<Id> = g.entities.keys().copied().collect();
        let mut runs = 0;
        for id in ids {
            for tid in step {
                let Some(t) = reg.iter().find(|t| &t.id == tid) else {
                    continue;
                };
                let e = &g.entities[&id];
                if !t.accepts(&e.etype) || !done.insert((tid.clone(), id)) || runs >= 300 {
                    continue;
                }
                runs += 1;
                let snap = transforms::Snap {
                    etype: e.etype.clone(),
                    value: e.value.clone(),
                    props: e.props.clone(),
                    notes: String::new(),
                };
                match transforms::run_one(&ctx, t, &snap) {
                    Ok((outs, origin)) => {
                        let before = g.children(id).len();
                        let pos = g.entities[&id].pos;
                        let mut new_ids = vec![];
                        for o in outs {
                            if o.etype == snap.etype && o.value.eq_ignore_ascii_case(&snap.value) {
                                g.entities.get_mut(&id).unwrap().props.extend(o.props);
                                continue;
                            }
                            let source = origin.source(&o);
                            let (nid, is_new) = g.add_entity(&o.etype, &o.value, pos);
                            g.entities.get_mut(&nid).unwrap().props.extend(o.props);
                            g.add_link_from(id, nid, &o.label, false, source);
                            if is_new {
                                new_ids.push(nid);
                            }
                        }
                        layout::place_around(&mut g, id, &new_ids, before);
                    }
                    Err(er) => eprintln!("  {} on {}: {}", t.name, snap.value, er),
                }
            }
        }
        println!(
            "step {}/{}: {} runs, graph now {} entities / {} links",
            si + 1,
            m.steps.len(),
            runs,
            g.entities.len(),
            g.links.len()
        );
    }
    let ids: Vec<Id> = g.entities.keys().copied().collect();
    layout::organic(&mut g, &ids, &HashSet::new());
    let p = io::Project {
        app: "mThreads".into(),
        version: 1,
        graph: g,
        pan: [0.0, 0.0],
        zoom: 0.5,
        custom_types: vec![],
    };
    match io::save(std::path::Path::new(out), &p) {
        Ok(()) => println!("saved {}", out),
        Err(e) => eprintln!("save failed: {}", e),
    }
}

use model::Id;

/// Convert between any readable and writable format (headless).
fn convert(
    s: &settings::Settings,
    input: &std::path::Path,
    output: &std::path::Path,
) -> Result<String, String> {
    use std::collections::{HashMap, HashSet};
    let mut types = model::builtin_types();
    types.extend(s.custom_types.iter().cloned());
    let known: HashSet<String> = types.iter().map(|t| t.id.clone()).collect();
    let ext = |p: &std::path::Path| {
        p.extension()
            .map(|e| e.to_string_lossy().to_lowercase())
            .unwrap_or_default()
    };
    let pw = std::env::var("MTHREADS_PASSWORD").ok();
    let (graph, extra) = match ext(input).as_str() {
        "mtgx" | "mtgl" => {
            let i = formats::maltego::read_mtgx(input, pw.as_deref(), &known)?;
            (i.graph, i.types)
        }
        "mtz" => {
            let i = formats::maltego::read_mtz(input, pw.as_deref(), &known)?;
            for m in &i.messages {
                println!("{}", m);
            }
            (i.graph, i.types)
        }
        "zip" => {
            let i = formats::maltego::read_zip(input, pw.as_deref(), &known)?;
            (i.graph, i.types)
        }
        "graphml" => {
            let t = std::fs::read_to_string(input).map_err(|e| e.to_string())?;
            let i = formats::maltego::read_graphml(&t, &known)?;
            (i.graph, i.types)
        }
        _ => {
            let p = io::load(input)?;
            (p.graph, p.custom_types)
        }
    };
    types.extend(extra);
    let tmap: HashMap<String, model::EntityType> =
        types.into_iter().map(|t| (t.id.clone(), t)).collect();
    match ext(output).as_str() {
        "mthx" | "madhu" | "lattice" | "json" => {
            let p = io::Project {
                app: "mThreads".into(),
                version: 1,
                graph: graph.clone(),
                pan: [0.0, 0.0],
                zoom: 1.0,
                custom_types: vec![],
            };
            io::save(output, &p)?
        }
        "mtgx" | "mtgl" => formats::maltego::write_mtgx(output, &graph, &tmap)?,
        "graphml" => io::export_graphml(output, &graph)?,
        "gexf" => io::export_gexf(output, &graph, &tmap)?,
        "xlsx" => formats::xlsx::write(output, &graph, &tmap)?,
        "csv" => io::export_entities_csv(output, &graph)?,
        "html" => io::export_html(output, &graph, &tmap, "mThreads report", s.shared_min)?,
        "svg" => io::export_svg(output, &graph, &tmap, false)?,
        "pdf" => formats::pdf::write(output, "mThreads report", &graph, &tmap, None, s.shared_min)?,
        other => return Err(format!("cannot write .{} (images need the GUI)", other)),
    }
    Ok(format!(
        "{} -> {}: {} entities, {} links",
        input.display(),
        output.display(),
        graph.entities.len(),
        graph.links.len()
    ))
}

/// Release builds on Windows have no console; re-attach to the parent terminal for CLI modes.
#[cfg(windows)]
fn attach_console() {
    #[link(name = "kernel32")]
    extern "system" {
        fn AttachConsole(pid: u32) -> i32;
    }
    unsafe {
        AttachConsole(u32::MAX); // ATTACH_PARENT_PROCESS
    }
}

#[cfg(not(windows))]
fn attach_console() {}

/// Window/taskbar icon, embedded from assets/icon.png.
fn app_icon() -> egui::IconData {
    let img = image::load_from_memory(include_bytes!("../assets/icon.png"))
        .map(|i| i.to_rgba8())
        .unwrap_or_else(|_| image::RgbaImage::new(1, 1));
    egui::IconData {
        width: img.width(),
        height: img.height(),
        rgba: img.into_raw(),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(|a| a.starts_with("--")).unwrap_or(false) {
        attach_console();
    }
    if cli(&args) {
        return ExitCode::SUCCESS;
    }
    // `--record-demo <dir>`: play the scripted demo and save frames (see src/app/demo.rs)
    let demo_dir = match (args.get(1).map(|a| a.as_str()), args.get(2)) {
        (Some("--record-demo"), Some(d)) => {
            let d = std::path::PathBuf::from(d);
            if let Err(e) = std::fs::create_dir_all(&d) {
                eprintln!("cannot create {}: {e}", d.display());
                return ExitCode::SUCCESS;
            }
            Some(d)
        }
        _ => None,
    };
    let size = if demo_dir.is_some() {
        [1280.0, 760.0]
    } else {
        [1500.0, 920.0]
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(size)
            .with_min_inner_size([900.0, 600.0])
            .with_title("mThreads - OSINT Link Analysis")
            .with_icon(app_icon()),
        ..Default::default()
    };
    startup::run(options, demo_dir)
}

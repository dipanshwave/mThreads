//! The user interface.

mod demo;
mod icons;
mod media;
mod ribbon;
mod social;
mod theme;

use crate::extract;
use crate::formats;
use crate::io;
use crate::jobs::{Jobs, Msg};
use crate::layout;
use crate::machines::{self, Machine};
use crate::model::{self, Entity, EntityType, Graph, Id, Source, BOOKMARKS};
use crate::settings::{LocalTransform, NodeStyle, Settings};
use crate::transforms::{self, Ctx, Snap, TransformInfo};
use eframe::egui::{
    self, vec2, Align2, Color32, CornerRadius, FontId, Pos2, Rect, RichText, Sense, Shape, Stroke,
    StrokeKind, Vec2,
};
use egui_extras::{Column, TableBuilder};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

/// An export drop-down: id, icon, label, (format key, menu label) items.
type ExportGroup = (
    &'static str,
    ribbon::Ic,
    &'static str,
    &'static [(&'static str, &'static str)],
);

/// A transform row in a picker: id, name, description, missing API key.
type TfRow = (String, String, String, bool);

#[derive(Clone, Copy, PartialEq, Eq)]
enum RibbonTab {
    Investigate,
    View,
    Layout,
    Transforms,
    ImportExport,
    Settings,
}

#[derive(PartialEq, Clone, Copy)]
enum CentralTab {
    Graph,
    List,
}

#[derive(PartialEq, Clone, Copy)]
enum RightTab {
    Details,
    Run,
    Overview,
    Investigate,
}

#[derive(PartialEq, Clone, Copy)]
enum SizeMode {
    Normal,
    Links,
    Incoming,
    Outgoing,
    Weight,
}

#[derive(Clone, Copy, PartialEq)]
enum LayoutKind {
    Organic,
    Hierarchical,
    Circular,
    Block,
    Centrality,
}

enum Drag {
    None,
    Nodes,
    Box(Pos2),
    Pan,
    Link(Id),
}

struct DNode {
    members: Vec<Id>,
    pos: Pos2,
    etype: String,
    label: String,
    radius: f32,
    group: Option<String>,
    bookmark: Option<usize>,
    pinned: bool,
}

struct DEdge {
    a: usize,
    b: usize,
    label: String,
    manual: bool,
    color: Option<[u8; 3]>,
    thick: f32,
    link: Option<Id>,
}

struct CsvImport {
    path: String,
    headers: Vec<String>,
    rows: Vec<Vec<String>>,
    col_types: Vec<String>,
    link_mode: usize,
}

struct TextImport {
    text: String,
    per_line: bool,
    etype: String,
    link_to_selected: bool,
}

struct MachineBuf {
    name: String,
    description: String,
    steps: String,
}

pub struct App {
    egui_ctx: egui::Context,
    graph: Graph,
    types: Vec<EntityType>,
    type_map: HashMap<String, EntityType>,
    settings: Settings,
    ctx: Arc<Ctx>,
    reg: Vec<TransformInfo>,
    machines: Vec<Machine>,
    jobs: Jobs,
    log: Vec<String>,
    selected: HashSet<Id>,
    sel_link: Option<Id>,
    highlight: HashSet<Id>,
    pan: Vec2,
    zoom: f32,
    drag: Drag,
    ctx_world: Pos2,
    undo: Vec<Graph>,
    redo: Vec<Graph>,
    editing: bool,
    path: Option<PathBuf>,
    dirty: bool,
    central: CentralTab,
    ribbon_tab: RibbonTab,
    thumbs: media::Thumbs,
    social_platform: usize,
    social_input: String,
    right: RightTab,
    size_mode: SizeMode,
    show_labels: bool,
    show_link_labels: bool,
    collections: bool,
    coll_threshold: usize,
    expanded: HashSet<String>,
    hidden_types: HashSet<String>,
    palette_filter: String,
    search: String,
    focus_search: bool,
    run_filter: String,
    list_filter: String,
    list_sort: (usize, bool),
    tm_filter: String,
    new_prop_k: String,
    new_prop_v: String,
    focus_value: bool,
    fit_request: bool,
    canvas_rect: Rect,
    new_since_layout: Vec<Id>,
    win_settings: bool,
    win_tm: bool,
    win_local: bool,
    win_machines: bool,
    win_types: bool,
    win_about: bool,
    csv_import: Option<CsvImport>,
    text_import: Option<TextImport>,
    machine_bufs: Vec<MachineBuf>,
    last_title: String,
    password_prompt: Option<(PathBuf, String)>,
    pending_shot: Option<(String, PathBuf, u8)>,
    demo: Option<demo::Demo>,
}

fn c32(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

/// Explains the "shared" badge (see [`Graph::shared`]).
fn shared_hint(n: usize) -> String {
    format!("{n} different entities lead here. If it is shared, such as a hosting provider's IP address, a CDN or a large mail server, links through it do not show that those entities are related.")
}

/// A clickable coloured dot (bookmark colours), drawn rather than relying on font glyphs.
fn dot_button(ui: &mut egui::Ui, color: Color32, selected: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::click());
    let p = ui.painter();
    if selected || resp.hovered() {
        p.circle_stroke(
            rect.center(),
            9.0,
            Stroke::new(2.0_f32, ui.visuals().strong_text_color()),
        );
    }
    p.circle_filled(rect.center(), 6.5, color);
    resp
}

fn truncate(s: &str, n: usize) -> String {
    if s.chars().count() > n {
        format!("{}…", s.chars().take(n).collect::<String>())
    } else {
        s.to_string()
    }
}

fn snap(e: &Entity) -> Snap {
    Snap {
        etype: e.etype.clone(),
        value: e.value.clone(),
        props: e.props.clone(),
        notes: e.notes.clone(),
    }
}

fn browser_url(e: &Entity) -> String {
    let v = e.value.trim();
    match e.etype.as_str() {
        "URL" | "SocialProfile" | "Image" => v.to_string(),
        "Website" | "Domain" | "DNSName" => format!("https://{}", v),
        "EmailAddress" => format!("mailto:{}", v),
        "Location" => format!(
            "https://www.openstreetmap.org/search?query={}",
            transforms::enc(v)
        ),
        "IPv4" | "IPv6" => format!("https://ipinfo.io/{}", v),
        "AS" => format!("https://bgp.he.net/{}", v),
        "CVE" => format!("https://nvd.nist.gov/vuln/detail/{}", v),
        _ => format!(
            "https://duckduckgo.com/?q={}",
            transforms::enc(&format!("\"{}\"", v))
        ),
    }
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, demo_dir: Option<PathBuf>) -> Self {
        // the README demo always records with default settings (no personal keys or theme)
        let settings = if demo_dir.is_some() {
            // the demo records in the Light theme; MTHREADS_DEMO_THEME=dark|hacker picks another
            Settings {
                theme: match std::env::var("MTHREADS_DEMO_THEME").as_deref() {
                    Ok("dark") => theme::Theme::Dark,
                    Ok("hacker") => theme::Theme::Hacker,
                    _ => theme::Theme::Light,
                },
                ..Settings::default()
            }
        } else {
            Settings::load()
        };
        theme::apply(&cc.egui_ctx, settings.theme);
        let mut app = App {
            egui_ctx: cc.egui_ctx.clone(),
            graph: Graph::default(),
            types: vec![],
            type_map: HashMap::new(),
            ctx: Arc::new(Ctx::new(settings.clone())),
            settings,
            reg: vec![],
            machines: vec![],
            jobs: Jobs::new(),
            log: vec![],
            selected: HashSet::new(),
            sel_link: None,
            highlight: HashSet::new(),
            pan: Vec2::ZERO,
            zoom: 1.0,
            drag: Drag::None,
            ctx_world: Pos2::ZERO,
            undo: vec![],
            redo: vec![],
            editing: false,
            path: None,
            dirty: false,
            central: CentralTab::Graph,
            ribbon_tab: RibbonTab::Investigate,
            thumbs: media::Thumbs::default(),
            social_platform: 0,
            social_input: String::new(),
            right: RightTab::Details,
            size_mode: SizeMode::Normal,
            show_labels: true,
            show_link_labels: true,
            collections: true,
            coll_threshold: 12,
            expanded: HashSet::new(),
            hidden_types: HashSet::new(),
            palette_filter: String::new(),
            search: String::new(),
            focus_search: false,
            run_filter: String::new(),
            list_filter: String::new(),
            list_sort: (0, true),
            tm_filter: String::new(),
            new_prop_k: String::new(),
            new_prop_v: String::new(),
            focus_value: false,
            fit_request: false,
            canvas_rect: Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0)),
            new_since_layout: vec![],
            win_settings: false,
            win_tm: false,
            win_local: false,
            win_machines: false,
            win_types: false,
            win_about: false,
            csv_import: None,
            text_import: None,
            machine_bufs: vec![],
            last_title: String::new(),
            password_prompt: None,
            pending_shot: None,
            demo: demo_dir.map(demo::Demo::new),
        };
        app.rebuild();
        app.push_log(format!(
            "mThreads ready: {} transforms, {} machines, {} entity types. Drag an entity from the palette to start.",
            app.reg.len(),
            app.machines.len(),
            app.types.len()
        ));
        if let Some(p) = std::env::args().nth(1).filter(|a| !a.starts_with("--")) {
            app.open_path(PathBuf::from(p));
        }
        app
    }

    fn rebuild(&mut self) {
        let mut types = model::builtin_types();
        for ct in &self.settings.custom_types {
            if ct.id.trim().is_empty() {
                continue;
            }
            if let Some(t) = types.iter_mut().find(|t| t.id == ct.id) {
                *t = ct.clone();
            } else {
                types.push(ct.clone());
            }
        }
        self.type_map = types.iter().map(|t| (t.id.clone(), t.clone())).collect();
        self.types = types;
        self.reg = transforms::registry(&self.settings);
        self.machines = machines::builtin();
        self.machines
            .extend(self.settings.custom_machines.iter().cloned());
        self.ctx = Arc::new(Ctx::new(self.settings.clone()));
    }

    fn type_info(&self, id: &str) -> (Color32, String, String) {
        match self.type_map.get(id) {
            Some(t) => (c32(t.color), t.glyph.clone(), t.name.clone()),
            None => (Color32::GRAY, "?".into(), id.to_string()),
        }
    }

    fn push_log(&mut self, s: String) {
        self.log.push(format!(
            "{}  {}",
            chrono::Local::now().format("%H:%M:%S"),
            s
        ));
        if self.log.len() > 3000 {
            self.log.drain(0..500);
        }
    }

    fn snapshot(&mut self) {
        self.undo.push(self.graph.clone());
        if self.undo.len() > 100 {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.dirty = true;
    }

    fn undo(&mut self) {
        if let Some(g) = self.undo.pop() {
            self.redo.push(std::mem::replace(&mut self.graph, g));
            self.after_graph_swap();
        }
    }

    fn redo(&mut self) {
        if let Some(g) = self.redo.pop() {
            self.undo.push(std::mem::replace(&mut self.graph, g));
            self.after_graph_swap();
        }
    }

    fn after_graph_swap(&mut self) {
        let g = &self.graph;
        self.selected.retain(|i| g.entities.contains_key(i));
        self.highlight.retain(|i| g.entities.contains_key(i));
        if let Some(l) = self.sel_link {
            if !g.links.contains_key(&l) {
                self.sel_link = None;
            }
        }
        self.dirty = true;
    }

    fn sorted_selection(&self) -> Vec<Id> {
        let mut v: Vec<Id> = self
            .selected
            .iter()
            .copied()
            .filter(|i| self.graph.entities.contains_key(i))
            .collect();
        v.sort();
        v
    }

    fn view_center_world(&self) -> Pos2 {
        (-self.pan / self.zoom).to_pos2()
    }

    // ---------------- transforms & jobs ----------------

    fn run_transforms(&mut self, tids: &[String]) {
        let mut tasks = vec![];
        for id in self.sorted_selection() {
            let e = &self.graph.entities[&id];
            for tid in tids {
                if let Some(t) = self.reg.iter().find(|t| &t.id == tid) {
                    if t.accepts(&e.etype) {
                        tasks.push((t.clone(), snap(e)));
                    }
                }
            }
        }
        if tasks.is_empty() {
            self.push_log("No selected entity accepts that transform.".into());
            return;
        }
        let label = if tids.len() == 1 {
            self.reg
                .iter()
                .find(|t| t.id == tids[0])
                .map(|t| t.name.clone())
                .unwrap_or_default()
        } else {
            format!("{} transforms", tids.len())
        };
        self.push_log(format!("> {} ({} run(s))", label, tasks.len()));
        self.snapshot();
        self.jobs
            .run_tasks(self.ctx.clone(), self.egui_ctx.clone(), tasks, label);
    }

    fn run_machine(&mut self, idx: usize) {
        let Some(m) = self.machines.get(idx).cloned() else {
            return;
        };
        let start: Vec<Snap> = self
            .sorted_selection()
            .iter()
            .map(|i| snap(&self.graph.entities[i]))
            .collect();
        if start.is_empty() {
            self.push_log("Select one or more entities to run a machine on.".into());
            return;
        }
        self.snapshot();
        self.jobs.run_machine(
            self.ctx.clone(),
            self.egui_ctx.clone(),
            m,
            self.reg.clone(),
            start,
        );
    }

    fn apply_result(
        &mut self,
        src: (String, String),
        outs: Vec<transforms::Out>,
        origin: transforms::Origin,
    ) {
        let src_id = match self.graph.find(&src.0, &src.1) {
            Some(i) => i,
            None => {
                let p = self.view_center_world();
                self.graph.add_entity(&src.0, &src.1, [p.x, p.y]).0
            }
        };
        let existing_children = self.graph.children(src_id).len();
        let srcpos = self.graph.entities[&src_id].pos;
        let mut new_ids = vec![];
        for o in outs {
            if o.etype == src.0 && model::norm(&o.value) == model::norm(&src.1) {
                if let Some(e) = self.graph.entities.get_mut(&src_id) {
                    for (k, v) in o.props {
                        e.props.insert(k, v);
                    }
                }
                continue;
            }
            let source = origin.source(&o);
            let (id, is_new) = self.graph.add_entity(&o.etype, &o.value, srcpos);
            if let Some(e) = self.graph.entities.get_mut(&id) {
                for (k, v) in o.props {
                    e.props.insert(k, v);
                }
            }
            self.graph
                .add_link_from(src_id, id, &o.label, false, source);
            if is_new {
                new_ids.push(id);
            }
        }
        layout::place_around(&mut self.graph, src_id, &new_ids, existing_children);
        self.new_since_layout.extend(new_ids);
        self.dirty = true;
    }

    fn poll_jobs(&mut self) {
        let mut finished = false;
        while let Ok(m) = self.jobs.rx.try_recv() {
            match m {
                Msg::Log(s) => self.push_log(s),
                Msg::Result { src, outs, origin } => self.apply_result(src, outs, origin),
                Msg::Done(id) => {
                    self.jobs.running.remove(&id);
                    finished = true;
                }
            }
        }
        if finished && self.jobs.running.is_empty() {
            if self.settings.auto_layout && !self.new_since_layout.is_empty() {
                let ids: Vec<Id> = self.visible_ids();
                let newset: HashSet<Id> = self.new_since_layout.iter().copied().collect();
                let fixed: HashSet<Id> = if self.settings.lock_layout {
                    ids.iter()
                        .filter(|i| !newset.contains(i))
                        .copied()
                        .collect()
                } else {
                    HashSet::new()
                };
                layout::organic(&mut self.graph, &ids, &fixed);
            }
            self.new_since_layout.clear();
        }
    }

    // ---------------- graph operations ----------------

    fn visible_ids(&self) -> Vec<Id> {
        self.graph
            .entities
            .values()
            .filter(|e| !self.hidden_types.contains(&e.etype))
            .map(|e| e.id)
            .collect()
    }

    fn add_entity_at(&mut self, etype: &str, p: Pos2) {
        self.snapshot();
        let name = self.type_info(etype).2;
        let mut value = format!("New {}", name);
        let mut n = 2;
        while self.graph.find(etype, &value).is_some() {
            value = format!("New {} {}", name, n);
            n += 1;
        }
        let (id, _) = self.graph.add_entity(etype, &value, [p.x, p.y]);
        self.selected = HashSet::from([id]);
        self.sel_link = None;
        self.right = RightTab::Details;
        self.focus_value = true;
    }

    /// Screen position on the canvas -> graph (world) position.
    fn screen_to_world(&self, p: Pos2) -> Pos2 {
        ((p - self.canvas_rect.center() - self.pan) / self.zoom).to_pos2()
    }

    /// The entity drawn at a world position, if any.
    fn entity_at_world(&self, w: Pos2) -> Option<Id> {
        let reach = 34.0_f32;
        self.graph
            .entities
            .values()
            .map(|e| (e.id, (Pos2::new(e.pos[0], e.pos[1]) - w).length()))
            .filter(|(_, d)| *d <= reach)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(id, _)| id)
    }

    /// Files dropped on the window: dropped on an entity, they are linked to it; dropped on
    /// empty canvas, they are placed there; dropped elsewhere, they link to the selection.
    fn drop_files(&mut self, files: Vec<PathBuf>, pos: Option<Pos2>) {
        let on_canvas =
            pos.filter(|p| self.central == CentralTab::Graph && self.canvas_rect.contains(*p));
        match on_canvas {
            Some(p) => {
                let w = self.screen_to_world(p);
                match self.entity_at_world(w) {
                    Some(id) => self.add_files(files, None, vec![id]),
                    None => self.add_files(files, Some(w), vec![]),
                }
            }
            None => {
                let sel = self.sorted_selection();
                self.add_files(files, None, sel);
            }
        }
    }

    /// Show the ribbon's "Social media" drop-down.
    fn open_social_picker(&mut self, ctx: &egui::Context) {
        self.ribbon_tab = RibbonTab::Investigate;
        ctx.memory_mut(|m| m.open_popup(ribbon::dropdown_id("social")));
    }

    /// Add a social media profile entity, linked from the selected entities.
    fn add_social(&mut self, prof: social::Profile) {
        let link_to = self.sorted_selection();
        self.snapshot();
        let anchor = link_to
            .first()
            .and_then(|i| self.graph.entities.get(i))
            .map(|e| Pos2::new(e.pos[0], e.pos[1]))
            .unwrap_or_else(|| self.view_center_world());
        // fan profiles out above the person: straight up, then right, left, further right…
        let k = self
            .graph
            .links
            .values()
            .filter(|l| link_to.first() == Some(&l.from))
            .filter(|l| {
                self.graph
                    .entities
                    .get(&l.to)
                    .is_some_and(|e| e.etype == "SocialProfile")
            })
            .count();
        let side = if k % 2 == 1 { 1.0 } else { -1.0 };
        let a = -std::f32::consts::FRAC_PI_2 + side * k.div_ceil(2) as f32 * 0.55;
        let pos = if link_to.is_empty() {
            anchor
        } else {
            anchor + vec2(a.cos(), a.sin()) * 190.0
        };
        let (id, _) = self
            .graph
            .add_entity("SocialProfile", &prof.value(), [pos.x, pos.y]);
        if let Some(e) = self.graph.entities.get_mut(&id) {
            e.props.insert("platform".into(), prof.platform.into());
            if !prof.username.is_empty() {
                e.props.insert("username".into(), prof.username.clone());
            }
            if !prof.url.is_empty() {
                e.props.insert("url".into(), prof.url.clone());
            }
        }
        for &from in &link_to {
            if from != id {
                self.graph
                    .add_link_from(from, id, prof.platform, false, Source::by_hand());
            }
        }
        if link_to.is_empty() {
            self.selected = HashSet::from([id]);
        }
        let to = if link_to.is_empty() {
            String::new()
        } else {
            format!(
                " to {} entit{}",
                link_to.len(),
                if link_to.len() == 1 { "y" } else { "ies" }
            )
        };
        self.push_log(format!(
            "Added {} profile {}{to}",
            prof.platform,
            prof.value()
        ));
    }

    /// Drop-down panel: pick a platform, type a username or paste a link, add.
    fn social_panel(&mut self, ui: &mut egui::Ui) -> bool {
        ui.label(RichText::new("Add a social media profile").strong());
        let names: Vec<String> = self
            .sorted_selection()
            .iter()
            .filter_map(|i| self.graph.entities.get(i))
            .map(|e| e.value.clone())
            .collect();
        if names.is_empty() {
            ui.label(
                RichText::new("Tip: select a person first to link the profile to them.")
                    .small()
                    .weak(),
            );
        } else {
            ui.label(
                RichText::new(format!("Linked to: {}", truncate(&names.join(", "), 60))).small(),
            );
        }
        ui.add_space(4.0);
        egui::Grid::new("social_platforms")
            .spacing([4.0, 4.0])
            .show(ui, |ui| {
                for (i, p) in social::PLATFORMS.iter().enumerate() {
                    let selected = self.social_platform == i;
                    let r = ui.horizontal(|ui| {
                        let (rect, _) = ui.allocate_exact_size(vec2(22.0, 18.0), Sense::hover());
                        ui.painter()
                            .rect_filled(rect, CornerRadius::same(4), social::color(p));
                        ui.painter().text(
                            rect.center(),
                            Align2::CENTER_CENTER,
                            p.short,
                            FontId::proportional(10.5),
                            Color32::WHITE,
                        );
                        ui.selectable_label(selected, p.name)
                    });
                    if r.inner.clicked() {
                        self.social_platform = i;
                    }
                    if i % 3 == 2 {
                        ui.end_row();
                    }
                }
            });
        ui.add_space(6.0);
        let plat = &social::PLATFORMS[self.social_platform.min(social::PLATFORMS.len() - 1)];
        let resp = ui.add(
            egui::TextEdit::singleline(&mut self.social_input)
                .hint_text(format!(
                    "{}: {} — or paste a profile link",
                    plat.name, plat.hint
                ))
                .desired_width(380.0),
        );
        let preview = social::parse(&self.social_input, plat);
        if let Some(p) = &preview {
            let note = if p.url.is_empty() {
                format!("{}: {}", p.platform, p.username)
            } else {
                format!("{}: {}", p.platform, p.url)
            };
            ui.label(RichText::new(note).small().weak());
        }
        let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        ui.horizontal(|ui| {
            let go = ui
                .add_enabled(preview.is_some(), egui::Button::new("Add profile"))
                .clicked();
            if (go || enter) && preview.is_some() {
                if let Some(p) = social::parse(&self.social_input, plat) {
                    self.add_social(p);
                    self.social_input.clear();
                }
            }
            if let Some(p) = preview.as_ref().filter(|p| !p.url.is_empty()) {
                if ui
                    .button("Open link")
                    .on_hover_text("Check the profile in your browser")
                    .clicked()
                {
                    let _ = open::that(&p.url);
                }
            }
        });
        // stay open so several profiles can be added in a row
        false
    }

    /// Ask for files and add them, linked to the current selection.
    fn pick_and_attach(&mut self) {
        if let Some(files) = rfd::FileDialog::new()
            .set_title("Add documents, images or videos")
            .pick_files()
        {
            let sel = self.sorted_selection();
            self.add_files(files, None, sel);
        }
    }

    /// Add files from disk as Image / Video / Document entities (path, size, date and
    /// SHA-256 stored as properties) and link each one from every entity in `link_to`.
    /// An image linked to a person without a photo becomes that person's photo.
    fn add_files(&mut self, files: Vec<PathBuf>, at: Option<Pos2>, link_to: Vec<Id>) {
        if files.is_empty() {
            return;
        }
        self.snapshot();
        let anchor = at
            .or_else(|| {
                link_to
                    .first()
                    .and_then(|i| self.graph.entities.get(i))
                    .map(|e| Pos2::new(e.pos[0], e.pos[1]))
            })
            .unwrap_or_else(|| self.view_center_world());
        let n = files.len();
        let spread = !(link_to.is_empty() && n == 1);
        let mut new_sel = HashSet::new();
        let mut photos = 0;
        for (k, path) in files.iter().enumerate() {
            let kind = media::kind_of(path);
            let props = media::file_props(path);
            let stored = props[media::FILE].clone();
            let name = path
                .file_name()
                .map(|f| f.to_string_lossy().to_string())
                .unwrap_or_else(|| stored.clone());
            // the same file again reuses its entity; a different file with the same name gets a number
            let mut value = name.clone();
            let mut i = 2;
            while let Some(eid) = self.graph.find(kind.etype(), &value) {
                if self.graph.entities[&eid].props.get(media::FILE) == Some(&stored) {
                    break;
                }
                value = format!("{name} ({i})");
                i += 1;
            }
            let pos = if spread {
                let a = std::f32::consts::FRAC_PI_2 + (k as f32 - (n as f32 - 1.0) / 2.0) * 0.55;
                anchor + vec2(a.cos(), a.sin()) * 170.0
            } else {
                anchor
            };
            let (id, _) = self.graph.add_entity(kind.etype(), &value, [pos.x, pos.y]);
            if let Some(e) = self.graph.entities.get_mut(&id) {
                e.props.extend(props);
            }
            for &from in &link_to {
                if from == id {
                    continue;
                }
                let person = self
                    .graph
                    .entities
                    .get(&from)
                    .map(|e| e.etype == "Person")
                    .unwrap_or(false);
                self.graph.add_link_from(
                    from,
                    id,
                    kind.link_label(person),
                    false,
                    Source::by_hand(),
                );
                if person && kind == media::Kind::Image && media::can_preview(path) {
                    if let Some(pe) = self.graph.entities.get_mut(&from) {
                        if !pe.props.contains_key(media::PHOTO) {
                            pe.props.insert(media::PHOTO.into(), stored.clone());
                            photos += 1;
                        }
                    }
                }
            }
            new_sel.insert(id);
        }
        self.selected = new_sel;
        self.sel_link = None;
        self.right = RightTab::Details;
        let linked = if link_to.is_empty() {
            String::new()
        } else {
            format!(
                ", linked to {} entit{}",
                link_to.len(),
                if link_to.len() == 1 { "y" } else { "ies" }
            )
        };
        let photo = if photos > 0 {
            format!("; set {photos} profile photo(s)")
        } else {
            String::new()
        };
        self.push_log(format!("Added {n} file(s){linked}{photo}"));
    }

    fn delete_selected(&mut self) {
        if self.selected.is_empty() {
            if let Some(l) = self.sel_link.take() {
                self.snapshot();
                self.graph.links.remove(&l);
            }
            return;
        }
        self.snapshot();
        let s = std::mem::take(&mut self.selected);
        self.graph.remove_entities(&s);
        self.highlight.retain(|i| !s.contains(i));
    }

    fn select_related(&mut self, parents: bool, children: bool) {
        let mut add = HashSet::new();
        for &id in &self.selected {
            if parents {
                add.extend(self.graph.parents(id));
            }
            if children {
                add.extend(self.graph.children(id));
            }
        }
        self.selected.extend(add);
    }

    fn select_same_type(&mut self) {
        let types: HashSet<String> = self
            .selected
            .iter()
            .filter_map(|i| self.graph.entities.get(i))
            .map(|e| e.etype.clone())
            .collect();
        self.selected = self
            .graph
            .entities
            .values()
            .filter(|e| types.contains(&e.etype))
            .map(|e| e.id)
            .collect();
    }

    fn select_type(&mut self, t: &str) {
        self.selected = self
            .graph
            .entities
            .values()
            .filter(|e| e.etype == t)
            .map(|e| e.id)
            .collect();
    }

    fn invert_selection(&mut self) {
        self.selected = self
            .graph
            .entities
            .keys()
            .filter(|i| !self.selected.contains(i))
            .copied()
            .collect();
    }

    fn shortest_path(&mut self) {
        let s = self.sorted_selection();
        if s.len() != 2 {
            self.push_log("Select exactly two entities to find the shortest path.".into());
            return;
        }
        match self.graph.shortest_path(s[0], s[1]) {
            Some(p) => {
                self.push_log(format!(
                    "Shortest path: {} hops (highlighted in orange)",
                    p.len() - 1
                ));
                let shared = self.graph.shared(self.settings.shared_min);
                for id in &p[1..p.len() - 1] {
                    if let Some(n) = shared.get(id) {
                        self.push_log(format!(
                            "Note: the path runs through '{}', which {n} different entities lead to. If it is shared, the connection may be a coincidence.",
                            truncate(&self.graph.entities[id].value, 60)
                        ));
                    }
                }
                self.highlight = p.iter().copied().collect();
                self.selected = self.highlight.clone();
            }
            None => self.push_log("No path between the two entities.".into()),
        }
    }

    fn merge_selected(&mut self) {
        let s = self.sorted_selection();
        if s.len() < 2 {
            return;
        }
        self.snapshot();
        self.graph.merge(s[0], &s[1..]);
        self.selected = HashSet::from([s[0]]);
        self.push_log(format!("Merged {} entities", s.len()));
    }

    fn link_selected(&mut self) {
        let s = self.sorted_selection();
        if s.len() < 2 {
            return;
        }
        self.snapshot();
        for &o in &s[1..] {
            self.graph
                .add_link_from(s[0], o, "", true, Source::by_hand());
        }
    }

    fn set_bookmark(&mut self, b: Option<usize>) {
        self.snapshot();
        for id in self.selected.clone() {
            if let Some(e) = self.graph.entities.get_mut(&id) {
                e.bookmark = b;
            }
        }
    }

    fn toggle_pin(&mut self) {
        self.snapshot();
        let any_unpinned = self.selected.iter().any(|i| {
            self.graph
                .entities
                .get(i)
                .map(|e| !e.pinned)
                .unwrap_or(false)
        });
        for id in self.selected.clone() {
            if let Some(e) = self.graph.entities.get_mut(&id) {
                e.pinned = any_unpinned;
            }
        }
    }

    fn copy_values(&mut self) {
        let s: Vec<String> = self
            .sorted_selection()
            .iter()
            .map(|i| self.graph.entities[i].value.clone())
            .collect();
        if !s.is_empty() {
            self.egui_ctx.copy_text(s.join("\n"));
        }
    }

    fn open_in_browser(&mut self) {
        for id in self.sorted_selection().into_iter().take(10) {
            let url = browser_url(&self.graph.entities[&id]);
            if let Err(e) = open::that(&url) {
                self.push_log(format!("Could not open {}: {}", url, e));
            }
        }
    }

    /// Add entities parsed from text (paste / import).
    fn add_from_text(&mut self, text: &str, forced_type: Option<&str>, link_from: &[Id]) -> usize {
        let mut items: Vec<(String, String)> = vec![];
        for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
            if let Some(t) = forced_type {
                items.push((t.to_string(), line.to_string()));
                continue;
            }
            let d = extract::detect(line);
            if d != "Phrase" {
                items.push((d.into(), line.trim_start_matches('@').to_string()));
            } else {
                let found = extract::extract_all(line);
                if found.is_empty() {
                    if line.chars().count() <= 120 {
                        items.push(("Phrase".into(), line.to_string()));
                    }
                } else {
                    items.extend(found);
                }
            }
        }
        if items.is_empty() {
            return 0;
        }
        self.snapshot();
        let c = self.view_center_world();
        let cols = (items.len() as f32).sqrt().ceil().max(1.0) as usize;
        let mut new_sel = HashSet::new();
        for (i, (t, v)) in items.iter().enumerate() {
            let p = [
                c.x + (i % cols) as f32 * 110.0 - cols as f32 * 55.0,
                c.y + (i / cols) as f32 * 110.0,
            ];
            let (id, _) = self.graph.add_entity(t, v, p);
            for &src in link_from {
                self.graph
                    .add_link_from(src, id, "Imported", true, Source::now("Added from text"));
            }
            new_sel.insert(id);
        }
        let n = new_sel.len();
        self.selected = new_sel;
        n
    }

    fn apply_layout(&mut self, kind: LayoutKind) {
        let ids: Vec<Id> = if self.selected.len() >= 3 {
            self.sorted_selection()
        } else {
            self.visible_ids()
        };
        if ids.is_empty() {
            return;
        }
        self.snapshot();
        let fixed = HashSet::new();
        match kind {
            LayoutKind::Organic => layout::organic(&mut self.graph, &ids, &fixed),
            LayoutKind::Hierarchical => layout::hierarchical(&mut self.graph, &ids, &fixed),
            LayoutKind::Circular => layout::circular(&mut self.graph, &ids, &fixed),
            LayoutKind::Block => layout::block(&mut self.graph, &ids, &fixed),
            LayoutKind::Centrality => layout::centrality(&mut self.graph, &ids, &fixed),
        }
        self.fit_request = true;
    }

    fn fit(&mut self) {
        let ids = self.visible_ids();
        if ids.is_empty() {
            self.pan = Vec2::ZERO;
            self.zoom = 1.0;
            return;
        }
        let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for id in &ids {
            let p = self.graph.entities[id].pos;
            x0 = x0.min(p[0]);
            y0 = y0.min(p[1]);
            x1 = x1.max(p[0]);
            y1 = y1.max(p[1]);
        }
        let r = self.canvas_rect;
        let w = (x1 - x0 + 200.0).max(1.0);
        let h = (y1 - y0 + 200.0).max(1.0);
        self.zoom = (r.width() / w).min(r.height() / h).clamp(0.05, 2.0);
        let c = vec2((x0 + x1) / 2.0, (y0 + y1) / 2.0);
        self.pan = -c * self.zoom;
    }

    fn center_on(&mut self, id: Id) {
        if let Some(e) = self.graph.entities.get(&id) {
            self.pan = -vec2(e.pos[0], e.pos[1]) * self.zoom;
        }
    }

    fn do_search(&mut self) {
        let q = self.search.trim().to_lowercase();
        if q.is_empty() {
            return;
        }
        let hits: Vec<Id> = self
            .graph
            .entities
            .values()
            .filter(|e| {
                e.value.to_lowercase().contains(&q)
                    || e.notes.to_lowercase().contains(&q)
                    || e.props.values().any(|v| v.to_lowercase().contains(&q))
            })
            .map(|e| e.id)
            .collect();
        self.push_log(format!(
            "Search '{}': {} match(es)",
            self.search,
            hits.len()
        ));
        if let Some(&first) = hits.first() {
            self.center_on(first);
        }
        self.selected = hits.into_iter().collect();
        self.central = CentralTab::Graph;
    }

    // ---------------- files ----------------

    fn project(&self) -> io::Project {
        let used: HashSet<&String> = self.graph.entities.values().map(|e| &e.etype).collect();
        io::Project {
            app: "mThreads".into(),
            version: 1,
            graph: self.graph.clone(),
            pan: [self.pan.x, self.pan.y],
            zoom: self.zoom,
            custom_types: self
                .settings
                .custom_types
                .iter()
                .filter(|t| used.contains(&t.id))
                .cloned()
                .collect(),
        }
    }

    fn save_to(&mut self, p: PathBuf) {
        match io::save(&p, &self.project()) {
            Ok(()) => {
                self.push_log(format!("Saved {}", p.display()));
                self.path = Some(p);
                self.dirty = false;
            }
            Err(e) => self.push_log(format!("Save failed: {}", e)),
        }
    }

    fn save(&mut self) {
        let native = |p: &PathBuf| {
            let e = p
                .extension()
                .map(|e| e.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            formats::NATIVE_EXT.contains(&e.as_str())
        };
        match self.path.clone() {
            // a file opened from another format (or never saved) gets a native file name first
            Some(p) if native(&p) && p.exists() => self.save_to(p),
            _ => self.save_as(),
        }
    }

    fn save_as(&mut self) {
        let stem = self
            .path
            .as_ref()
            .and_then(|p| p.file_stem())
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "investigation".into());
        if let Some(p) = rfd::FileDialog::new()
            .add_filter("mThreads graph (.mthx)", &["mthx"])
            .add_filter("mThreads graph (.madhu)", &["madhu"])
            .set_file_name(format!("{}.mthx", stem))
            .save_file()
        {
            self.save_to(p);
        }
    }

    fn open(&mut self) {
        if let Some(p) = rfd::FileDialog::new()
            .add_filter("All supported files", formats::OPEN_EXT)
            .add_filter("mThreads graph (.mthx, .madhu)", formats::NATIVE_EXT)
            .add_filter("Maltego graph (.mtgx, .mtgl)", &["mtgx", "mtgl"])
            .add_filter("Maltego config bundle (.mtz)", &["mtz"])
            .add_filter("GraphML (.graphml)", &["graphml"])
            .add_filter("Evidence / archive (.zip)", &["zip"])
            .add_filter(
                "Table (.csv, .xlsx, .xls)",
                &["csv", "tsv", "txt", "xlsx", "xls", "xlsm", "ods"],
            )
            .pick_file()
        {
            self.open_path(p);
        }
    }

    fn known_types(&self) -> HashSet<String> {
        self.types.iter().map(|t| t.id.clone()).collect()
    }

    /// Register entity types found in an imported file (persisted in settings).
    fn adopt_types(&mut self, types: Vec<EntityType>) {
        let mut added = 0;
        for t in types {
            if !self.type_map.contains_key(&t.id)
                && !self.settings.custom_types.iter().any(|c| c.id == t.id)
            {
                self.settings.custom_types.push(t);
                added += 1;
            }
        }
        if added > 0 {
            let _ = self.settings.save();
            self.rebuild();
            self.push_log(format!(
                "Added {} new entity type(s) from the file (see Settings > Custom entity types)",
                added
            ));
        }
    }

    /// Open any supported file, choosing the reader by extension.
    fn open_path(&mut self, p: PathBuf) {
        self.open_path_pw(p, None);
    }

    fn open_path_pw(&mut self, p: PathBuf, password: Option<String>) {
        let ext = p
            .extension()
            .map(|e| e.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        let known = self.known_types();
        let pw = password.as_deref();
        let result: Result<Option<formats::Imported>, String> = match ext.as_str() {
            "csv" | "tsv" | "txt" | "xlsx" | "xls" | "xlsm" | "ods" => {
                self.start_table_import(Some(p.clone()));
                return;
            }
            "mtgx" | "mtgl" => formats::maltego::read_mtgx(&p, pw, &known).map(Some),
            "mtz" => formats::maltego::read_mtz(&p, pw, &known).map(Some),
            "zip" => formats::maltego::read_zip(&p, pw, &known).map(Some),
            "graphml" | "xml" => std::fs::read_to_string(&p)
                .map_err(|e| e.to_string())
                .and_then(|t| formats::maltego::read_graphml(&t, &known))
                .map(Some),
            _ => match io::load(&p) {
                Ok(pr) => {
                    self.adopt_types(pr.custom_types);
                    self.snapshot();
                    self.graph = pr.graph;
                    self.pan = vec2(pr.pan[0], pr.pan[1]);
                    self.zoom = if pr.zoom > 0.0 { pr.zoom } else { 1.0 };
                    self.reset_view_state();
                    self.push_log(format!(
                        "Opened {} ({} entities)",
                        p.display(),
                        self.graph.entities.len()
                    ));
                    self.path = Some(p);
                    self.dirty = false;
                    return;
                }
                Err(e) => Err(e),
            },
        };
        match result {
            Ok(Some(imp)) => {
                for m in &imp.messages {
                    self.push_log(format!("  {}", m));
                }
                self.adopt_types(imp.types);
                if ext == "mtz" && imp.graph.entities.is_empty() {
                    self.push_log(format!("Imported configuration bundle {}", p.display()));
                    return;
                }
                self.snapshot();
                self.graph = imp.graph;
                self.reset_view_state();
                self.push_log(format!("Opened {} ({} entities). Save keeps it as .mthx; File > Export writes Maltego formats.", p.display(), self.graph.entities.len()));
                // foreign file: Save will ask for a native file name instead of overwriting it
                self.path = Some(p.with_extension("mthx"));
                self.dirty = true;
            }
            Ok(None) => {}
            Err(e) if e == formats::PASSWORD_REQUIRED => {
                if password.is_some() {
                    self.push_log("Wrong password.".into());
                }
                self.password_prompt = Some((p, String::new()));
            }
            Err(e) => self.push_log(format!("Open failed ({}): {}", p.display(), e)),
        }
    }

    fn new_graph(&mut self) {
        self.snapshot();
        self.graph = Graph::default();
        self.reset_view_state();
        self.fit_request = false;
        self.path = None;
        self.dirty = false;
        self.pan = Vec2::ZERO;
        self.zoom = 1.0;
    }

    fn reset_view_state(&mut self) {
        self.thumbs.clear_paths();
        self.selected.clear();
        self.highlight.clear();
        self.expanded.clear();
        self.sel_link = None;
        self.fit_request = true;
    }

    fn export(&mut self, kind: &str) {
        let (name, ext) = match kind {
            "entities" => ("entities.csv", "csv"),
            "links" => ("links.csv", "csv"),
            "graphml" => ("graph.graphml", "graphml"),
            "gexf" => ("graph.gexf", "gexf"),
            "svg" => ("graph.svg", "svg"),
            "mtgx" => ("graph.mtgx", "mtgx"),
            "mtgl" => ("graph.mtgl", "mtgl"),
            "xlsx" => ("graph.xlsx", "xlsx"),
            "png" => ("graph.png", "png"),
            "jpg" => ("graph.jpg", "jpg"),
            "bmp" => ("graph.bmp", "bmp"),
            "pdf" => ("report.pdf", "pdf"),
            _ => ("report.html", "html"),
        };
        let stem = self
            .path
            .as_ref()
            .and_then(|p| p.file_stem())
            .map(|s| s.to_string_lossy().to_string());
        let file_name = match &stem {
            Some(s) => format!("{}.{}", s, ext),
            None => name.to_string(),
        };
        let Some(p) = rfd::FileDialog::new()
            .add_filter(ext, &[ext])
            .set_file_name(file_name)
            .save_file()
        else {
            return;
        };
        if matches!(kind, "png" | "jpg" | "bmp" | "pdf") {
            // rendered from the live canvas: fit the graph, then capture it next frames
            self.central = CentralTab::Graph;
            self.fit_request = true;
            self.pending_shot = Some((kind.to_string(), p, 0));
            return;
        }
        let r = match kind {
            "entities" => io::export_entities_csv(&p, &self.graph),
            "links" => io::export_links_csv(&p, &self.graph),
            "graphml" => io::export_graphml(&p, &self.graph),
            "gexf" => io::export_gexf(&p, &self.graph, &self.type_map),
            "svg" => io::export_svg(
                &p,
                &self.graph,
                &self.type_map,
                self.settings.theme.is_dark(),
            ),
            "mtgx" | "mtgl" => formats::maltego::write_mtgx(&p, &self.graph, &self.type_map),
            "xlsx" => formats::xlsx::write(&p, &self.graph, &self.type_map),
            _ => io::export_html(
                &p,
                &self.graph,
                &self.type_map,
                &self.title(),
                self.settings.shared_min,
            ),
        };
        match r {
            Ok(()) => self.push_log(format!("Exported {}", p.display())),
            Err(e) => self.push_log(format!("Export failed: {}", e)),
        }
    }

    fn title(&self) -> String {
        self.path
            .as_ref()
            .and_then(|p| p.file_stem())
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "mThreads investigation".into())
    }

    /// Drive image/PDF export: stage 0 waits for the fit, stage 1 requests a screenshot.
    fn tick_export(&mut self, ctx: &egui::Context) {
        let Some((_, _, stage)) = self.pending_shot.as_mut() else {
            return;
        };
        if *stage < 2 {
            *stage += 1;
            if *stage == 2 {
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
            }
            ctx.request_repaint();
        }
    }

    fn handle_screenshot(&mut self, image: &egui::ColorImage, ppp: f32) {
        let Some((kind, path, _)) = self.pending_shot.take() else {
            return;
        };
        let region = image.region(&self.canvas_rect, Some(ppp));
        let [w, h] = region.size;
        let rgba: Vec<u8> = region.pixels.iter().flat_map(|c| c.to_array()).collect();
        let Some(img) = image::RgbaImage::from_raw(w as u32, h as u32, rgba) else {
            self.push_log("Export failed: could not capture the graph".into());
            return;
        };
        let rgb = image::DynamicImage::ImageRgba8(img).to_rgb8();
        let r: Result<(), String> = match kind.as_str() {
            "pdf" => {
                let mut jpg = std::io::Cursor::new(Vec::new());
                rgb.write_to(&mut jpg, image::ImageFormat::Jpeg)
                    .map_err(|e| e.to_string())
                    .and_then(|_| {
                        formats::pdf::write(
                            &path,
                            &self.title(),
                            &self.graph,
                            &self.type_map,
                            Some((jpg.into_inner(), w as u32, h as u32)),
                            self.settings.shared_min,
                        )
                    })
            }
            "jpg" => rgb
                .save_with_format(&path, image::ImageFormat::Jpeg)
                .map_err(|e| e.to_string()),
            "bmp" => rgb
                .save_with_format(&path, image::ImageFormat::Bmp)
                .map_err(|e| e.to_string()),
            _ => rgb
                .save_with_format(&path, image::ImageFormat::Png)
                .map_err(|e| e.to_string()),
        };
        match r {
            Ok(()) => self.push_log(format!("Exported {} ({}x{} px)", path.display(), w, h)),
            Err(e) => self.push_log(format!("Export failed: {}", e)),
        }
    }

    fn start_csv_import(&mut self) {
        self.start_table_import(None);
    }

    fn start_table_import(&mut self, path: Option<PathBuf>) {
        let p = match path {
            Some(p) => p,
            None => match rfd::FileDialog::new()
                .add_filter(
                    "Tables (.csv, .xlsx, .xls)",
                    &["csv", "tsv", "txt", "xlsx", "xls", "xlsm", "ods"],
                )
                .pick_file()
            {
                Some(p) => p,
                None => return,
            },
        };
        let ext = p
            .extension()
            .map(|e| e.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        let data = if matches!(ext.as_str(), "xlsx" | "xls" | "xlsm" | "ods") {
            formats::read_spreadsheet(&p)
        } else {
            io::read_csv(&p)
        };
        match data {
            Ok((headers, rows)) => {
                let col_types = headers
                    .iter()
                    .enumerate()
                    .map(|(i, h)| {
                        let hl = h.to_lowercase();
                        let guess = if hl.contains("email") || hl.contains("mail") {
                            "EmailAddress"
                        } else if hl.contains("phone")
                            || hl.contains("mobile")
                            || hl.contains("tel")
                        {
                            "PhoneNumber"
                        } else if hl.contains("company")
                            || hl.contains("org")
                            || hl.contains("employer")
                        {
                            "Organization"
                        } else if hl.contains("user")
                            || hl.contains("handle")
                            || hl.contains("alias")
                        {
                            "Alias"
                        } else if hl.contains("city")
                            || hl.contains("country")
                            || hl.contains("address")
                            || hl.contains("location")
                        {
                            "Location"
                        } else if hl.contains("name") {
                            "Person"
                        } else {
                            rows.first()
                                .and_then(|r| r.get(i))
                                .map(|v| extract::detect(v))
                                .unwrap_or("Phrase")
                        };
                        guess.to_string()
                    })
                    .collect();
                self.csv_import = Some(CsvImport {
                    path: p.display().to_string(),
                    headers,
                    rows,
                    col_types,
                    link_mode: 2,
                });
            }
            Err(e) => self.push_log(format!("Table import failed: {}", e)),
        }
    }

    /// Register .mthx/.madhu so double-clicking opens mThreads.
    fn associate_files(&mut self) {
        let exe = match std::env::current_exe() {
            Ok(e) => e,
            Err(e) => {
                self.push_log(format!("Cannot find program path: {}", e));
                return;
            }
        };
        let r = associate(&exe);
        match r {
            Ok(()) => self.push_log("Registered .mthx and .madhu to open with mThreads.".into()),
            Err(e) => self.push_log(format!("File association failed: {}", e)),
        }
    }

    fn do_csv_import(&mut self, ci: CsvImport) {
        self.snapshot();
        let c = self.view_center_world();
        let mut count = 0;
        let mut new_sel = HashSet::new();
        for (ri, row) in ci.rows.iter().enumerate() {
            let mut ids: Vec<Id> = vec![];
            let mut extra: Vec<(String, String)> = vec![];
            for (ci_, t) in ci.col_types.iter().enumerate() {
                let Some(v) = row.get(ci_).map(|s| s.trim()).filter(|s| !s.is_empty()) else {
                    continue;
                };
                if t.is_empty() {
                    extra.push((
                        ci.headers.get(ci_).cloned().unwrap_or_default(),
                        v.to_string(),
                    ));
                    continue;
                }
                let p = [c.x + (ids.len() as f32) * 160.0, c.y + ri as f32 * 90.0];
                let (id, is_new) = self.graph.add_entity(t, v, p);
                if is_new {
                    count += 1;
                }
                new_sel.insert(id);
                ids.push(id);
            }
            if let Some(&first) = ids.first() {
                if let Some(e) = self.graph.entities.get_mut(&first) {
                    for (k, v) in extra {
                        if !k.is_empty() {
                            e.props.insert(k, v);
                        }
                    }
                }
            }
            let file = std::path::Path::new(&ci.path)
                .file_name()
                .map(|f| f.to_string_lossy().to_string())
                .unwrap_or_default();
            let source = Source::now(format!("Imported from {file}"));
            match ci.link_mode {
                1 => {
                    for w in ids.windows(2) {
                        self.graph
                            .add_link_from(w[0], w[1], "", true, source.clone());
                    }
                }
                2 => {
                    for &o in ids.iter().skip(1) {
                        self.graph
                            .add_link_from(ids[0], o, "", true, source.clone());
                    }
                }
                _ => {}
            }
        }
        self.selected = new_sel;
        self.push_log(format!("Imported {} new entities from {}", count, ci.path));
        let ids = self.sorted_selection();
        if ids.len() > 2 {
            layout::organic(&mut self.graph, &ids, &HashSet::new());
        }
        self.fit_request = true;
    }

    fn apply_settings(&mut self) {
        if let Err(e) = self.settings.save() {
            self.push_log(format!("Could not save settings: {}", e));
        }
        theme::apply(&self.egui_ctx, self.settings.theme);
        self.rebuild();
        self.push_log("Settings saved.".into());
    }

    fn load_machine_bufs(&mut self) {
        self.machine_bufs = self
            .settings
            .custom_machines
            .iter()
            .map(|m| MachineBuf {
                name: m.name.clone(),
                description: m.description.clone(),
                steps: machines::steps_text(m),
            })
            .collect();
    }

    // ---------------- display model ----------------

    fn build_display(&self) -> (Vec<DNode>, Vec<DEdge>) {
        let g = &self.graph;
        let visible: Vec<&Entity> = g
            .entities
            .values()
            .filter(|e| !self.hidden_types.contains(&e.etype))
            .collect();
        let vis: HashSet<Id> = visible.iter().map(|e| e.id).collect();
        let deg = g.degrees();
        let mut adj: HashMap<Id, BTreeSet<Id>> = HashMap::new();
        for l in g.links.values() {
            if vis.contains(&l.from) && vis.contains(&l.to) {
                adj.entry(l.from).or_default().insert(l.to);
                adj.entry(l.to).or_default().insert(l.from);
            }
        }
        let mut nodes: Vec<DNode> = vec![];
        let mut map: HashMap<Id, usize> = HashMap::new();
        if self.collections {
            let mut groups: BTreeMap<String, Vec<Id>> = BTreeMap::new();
            for e in &visible {
                if let Some(nb) = adj.get(&e.id) {
                    if e.bookmark.is_some() || e.pinned {
                        continue;
                    }
                    groups
                        .entry(format!("{}|{:?}", e.etype, nb))
                        .or_default()
                        .push(e.id);
                }
            }
            for (key, members) in groups {
                if members.len() < self.coll_threshold.max(2) || self.expanded.contains(&key) {
                    continue;
                }
                let n = members.len() as f32;
                let (sx, sy) = members.iter().fold((0.0, 0.0), |a, m| {
                    (a.0 + g.entities[m].pos[0], a.1 + g.entities[m].pos[1])
                });
                let etype = g.entities[&members[0]].etype.clone();
                let idx = nodes.len();
                for m in &members {
                    map.insert(*m, idx);
                }
                nodes.push(DNode {
                    label: format!("{} × {}", members.len(), self.type_info(&etype).2),
                    members,
                    pos: Pos2::new(sx / n, sy / n),
                    etype,
                    radius: 30.0,
                    group: Some(key),
                    bookmark: None,
                    pinned: false,
                });
            }
        }
        for e in &visible {
            if map.contains_key(&e.id) {
                continue;
            }
            let (i, o) = deg.get(&e.id).copied().unwrap_or((0, 0));
            let radius = match self.size_mode {
                SizeMode::Normal => 20.0,
                SizeMode::Links => 12.0 + 5.0 * ((i + o) as f32).sqrt(),
                SizeMode::Incoming => 12.0 + 6.0 * (i as f32).sqrt(),
                SizeMode::Outgoing => 12.0 + 6.0 * (o as f32).sqrt(),
                SizeMode::Weight => 12.0 + 4.0 * (e.weight.unsigned_abs() as f32).sqrt(),
            }
            .min(80.0);
            map.insert(e.id, nodes.len());
            nodes.push(DNode {
                members: vec![e.id],
                pos: Pos2::new(e.pos[0], e.pos[1]),
                etype: e.etype.clone(),
                label: truncate(&e.value, 40),
                radius,
                group: None,
                bookmark: e.bookmark,
                pinned: e.pinned,
            });
        }
        let mut emap: HashMap<(usize, usize), DEdge> = HashMap::new();
        for l in g.links.values() {
            let (Some(&a), Some(&b)) = (map.get(&l.from), map.get(&l.to)) else {
                continue;
            };
            if a == b {
                continue;
            }
            emap.entry((a, b))
                .and_modify(|d| {
                    d.link = None;
                    d.label = String::new();
                })
                .or_insert(DEdge {
                    a,
                    b,
                    label: l.label.clone(),
                    manual: l.manual,
                    color: l.color,
                    thick: l.thickness,
                    link: Some(l.id),
                });
        }
        (nodes, emap.into_values().collect())
    }

    // ---------------- UI: canvas ----------------

    fn canvas(&mut self, ui: &mut egui::Ui) {
        let (resp, painter) = ui.allocate_painter(ui.available_size(), Sense::click_and_drag());
        let rect = resp.rect;
        self.canvas_rect = rect;
        if self.fit_request {
            self.fit();
            self.fit_request = false;
        }
        let ui_theme = self.settings.theme;
        let hacker = ui_theme == theme::Theme::Hacker;
        let cc = theme::canvas(ui_theme);
        let icon_style = self.settings.node_style == NodeStyle::Icons;
        let graph_path = self.path.clone();
        let ui_ctx = ui.ctx().clone();
        let label_font = |size: f32| {
            if hacker {
                FontId::monospace(size)
            } else {
                FontId::proportional(size)
            }
        };
        let fg = ui.visuals().text_color();
        painter.rect_filled(rect, 0.0, cc.bg);
        let center = rect.center();

        // zoom around cursor
        if let Some(hp) = resp.hover_pos() {
            let (scroll, pinch) = ui.input(|i| (i.smooth_scroll_delta.y, i.zoom_delta()));
            let factor = (scroll * 0.002).exp() * pinch;
            if (factor - 1.0).abs() > 1e-4 {
                let world = (hp - center - self.pan) / self.zoom;
                self.zoom = (self.zoom * factor).clamp(0.03, 6.0);
                self.pan = hp - center - world * self.zoom;
            }
        }
        let (zoom, pan) = (self.zoom, self.pan);
        let to_s = |p: Pos2| -> Pos2 { center + pan + p.to_vec2() * zoom };
        let from_s = |p: Pos2| -> Pos2 { ((p - center - pan) / zoom).to_pos2() };

        // dot grid
        let step = 48.0 * zoom;
        if step >= 14.0 {
            let dot = cc.grid;
            let ox = (center.x + pan.x).rem_euclid(step);
            let oy = (center.y + pan.y).rem_euclid(step);
            let mut x = rect.left() + ox;
            while x < rect.right() {
                let mut y = rect.top() + oy;
                while y < rect.bottom() {
                    painter.circle_filled(Pos2::new(x, y), 1.1, dot);
                    y += step;
                }
                x += step;
            }
        }

        let (nodes, edges) = self.build_display();
        let shared = self.graph.shared(self.settings.shared_min);
        let hit = |p: Pos2| -> Option<usize> {
            nodes
                .iter()
                .enumerate()
                .rev()
                .find(|(_, n)| (to_s(n.pos) - p).length() <= (n.radius * zoom).max(6.0))
                .map(|(i, _)| i)
        };
        let edge_hit = |p: Pos2| -> Option<Id> {
            edges.iter().find_map(|e| {
                let (a, b) = (to_s(nodes[e.a].pos), to_s(nodes[e.b].pos));
                let ab = b - a;
                let t = ((p - a).dot(ab) / ab.length_sq().max(1.0)).clamp(0.0, 1.0);
                ((a + ab * t - p).length() < 5.0)
                    .then_some(e.link)
                    .flatten()
            })
        };
        let mods = ui.input(|i| i.modifiers);
        let pointer = ui.input(|i| i.pointer.latest_pos());

        // palette drop
        if let Some(payload) = resp.dnd_release_payload::<String>() {
            if let Some(p) = pointer {
                self.add_entity_at(&payload, from_s(p));
            }
        }

        if resp.drag_started_by(egui::PointerButton::Primary) {
            let p = resp.interact_pointer_pos().unwrap_or(center);
            if let Some(h) = hit(p) {
                if mods.shift && nodes[h].group.is_none() {
                    self.drag = Drag::Link(nodes[h].members[0]);
                } else {
                    if !nodes[h].members.iter().any(|m| self.selected.contains(m)) {
                        if !mods.command {
                            self.selected.clear();
                        }
                        self.selected.extend(nodes[h].members.iter().copied());
                    }
                    self.snapshot();
                    self.drag = Drag::Nodes;
                }
            } else {
                if !mods.command && !mods.shift {
                    self.selected.clear();
                }
                self.drag = Drag::Box(p);
            }
        }
        if resp.drag_started_by(egui::PointerButton::Middle)
            || resp.drag_started_by(egui::PointerButton::Secondary)
        {
            self.drag = Drag::Pan;
        }
        if resp.dragged() {
            let d = resp.drag_delta();
            match self.drag {
                Drag::Pan => self.pan += d,
                Drag::Nodes => {
                    let dw = d / self.zoom;
                    for id in &self.selected {
                        if let Some(e) = self.graph.entities.get_mut(id) {
                            e.pos[0] += dw.x;
                            e.pos[1] += dw.y;
                        }
                    }
                }
                _ => {}
            }
        }
        if resp.drag_stopped() {
            match std::mem::replace(&mut self.drag, Drag::None) {
                Drag::Box(start) => {
                    if let Some(end) = pointer {
                        let r = Rect::from_two_pos(start, end);
                        for n in &nodes {
                            if r.contains(to_s(n.pos)) {
                                self.selected.extend(n.members.iter().copied());
                            }
                        }
                    }
                }
                Drag::Link(from) => {
                    if let Some(h) = pointer.and_then(hit) {
                        if nodes[h].group.is_none() && nodes[h].members[0] != from {
                            self.snapshot();
                            self.graph.add_link_from(
                                from,
                                nodes[h].members[0],
                                "",
                                true,
                                Source::by_hand(),
                            );
                        }
                    }
                }
                _ => {}
            }
        }
        if resp.clicked() {
            if let Some(p) = resp.interact_pointer_pos() {
                match hit(p) {
                    Some(h) => {
                        let mem = &nodes[h].members;
                        if mods.command || mods.shift {
                            if mem.iter().all(|m| self.selected.contains(m)) {
                                for m in mem {
                                    self.selected.remove(m);
                                }
                            } else {
                                self.selected.extend(mem.iter().copied());
                            }
                        } else {
                            self.selected = mem.iter().copied().collect();
                        }
                        self.sel_link = None;
                    }
                    None => {
                        self.selected.clear();
                        self.sel_link = edge_hit(p);
                        if self.sel_link.is_some() {
                            self.right = RightTab::Details;
                        }
                        self.highlight.clear();
                    }
                }
            }
        }
        if resp.double_clicked() {
            if let Some(h) = resp.interact_pointer_pos().and_then(hit) {
                if let Some(k) = &nodes[h].group {
                    self.expanded.insert(k.clone());
                } else {
                    self.right = RightTab::Details;
                    self.focus_value = true;
                }
            }
        }
        if resp.secondary_clicked() {
            if let Some(p) = resp.interact_pointer_pos() {
                self.ctx_world = from_s(p);
                match hit(p) {
                    Some(h) => {
                        if !nodes[h].members.iter().any(|m| self.selected.contains(m)) {
                            self.selected = nodes[h].members.iter().copied().collect();
                        }
                    }
                    None => self.selected.clear(),
                }
            }
        }

        // ---- focus: the hovered node (or a small selection) and its neighbours stand out ----
        let hovered: Option<usize> = if matches!(self.drag, Drag::None) {
            pointer.filter(|p| rect.contains(*p)).and_then(hit)
        } else {
            None
        };
        // ---- tooltips: why an entity is flagged, and where a link came from ----
        let tip = match (&self.drag, hovered) {
            (Drag::None, Some(h)) => match nodes[h].members[..] {
                [id] => shared.get(&id).map(|n| shared_hint(*n)),
                _ => None,
            },
            (Drag::None, None) => pointer
                .filter(|p| rect.contains(*p))
                .and_then(edge_hit)
                .and_then(|l| self.graph.links.get(&l))
                .map(|l| {
                    let value = |id| {
                        let e = self.graph.entities.get(id);
                        truncate(e.map(|e| e.value.as_str()).unwrap_or(""), 40)
                    };
                    let ends = format!("{} -> {}", value(&l.from), value(&l.to));
                    format!("{ends}\n{}", l.sources_text())
                }),
            _ => None,
        };
        if let Some(t) = tip {
            resp.clone().on_hover_ui_at_pointer(|ui| {
                ui.set_max_width(460.0);
                ui.label(t);
            });
        }
        let mut focus: HashSet<usize> = HashSet::new();
        if let Some(h) = hovered {
            focus.insert(h);
        } else if !self.selected.is_empty() && self.selected.len() <= 12 {
            for (i, n) in nodes.iter().enumerate() {
                if n.members.iter().any(|m| self.selected.contains(m)) {
                    focus.insert(i);
                }
            }
        }
        let mut near = focus.clone();
        for e in &edges {
            if focus.contains(&e.a) {
                near.insert(e.b);
            }
            if focus.contains(&e.b) {
                near.insert(e.a);
            }
        }
        let dim_others = !focus.is_empty() && nodes.len() > 2 && near.len() < nodes.len();
        let all_link_labels = self.show_link_labels && zoom > 0.5 && edges.len() <= 250;

        // a text label on a rounded, semi-transparent pill so it stays readable over links
        let pill =
            |pos: Pos2, align: Align2, text: String, size: f32, color: Color32, bg: Color32| {
                let galley = painter.layout_no_wrap(text, label_font(size), color);
                let sz = galley.size();
                let r = align.anchor_size(pos, sz + vec2(10.0, 4.0));
                painter.rect_filled(r, 5.0, bg);
                painter.galley(r.min + vec2(5.0, 2.0), galley, color);
            };

        // ---- draw edges ----
        let hl_col = theme::WARN;
        for e in &edges {
            let (na, nb) = (&nodes[e.a], &nodes[e.b]);
            let (pa, pb) = (to_s(na.pos), to_s(nb.pos));
            if !rect.intersects(Rect::from_two_pos(pa, pb).expand(10.0)) {
                continue;
            }
            let v = pb - pa;
            let len = v.length();
            if len < 1.0 {
                continue;
            }
            let dir = v / len;
            let s = pa + dir * (na.radius * zoom + 1.0);
            let t = pb - dir * (nb.radius * zoom + 3.0);
            let in_path =
                self.highlight.contains(&na.members[0]) && self.highlight.contains(&nb.members[0]);
            let selected_link = e.link.is_some() && e.link == self.sel_link;
            let touches = focus.contains(&e.a) || focus.contains(&e.b);
            let col = if in_path {
                hl_col
            } else if selected_link {
                theme::accent_soft()
            } else if dim_others && touches {
                theme::accent_soft().gamma_multiply(0.85)
            } else if dim_others {
                cc.edge_dim
            } else {
                e.color.map(c32).unwrap_or(cc.edge)
            };
            let strong = in_path || selected_link || (dim_others && touches);
            let w = (e.thick * zoom.sqrt()).clamp(0.8, 4.0) * if strong { 1.7 } else { 1.0 };
            if e.manual {
                painter.extend(Shape::dashed_line(&[s, t], Stroke::new(w, col), 6.0, 4.0));
            } else {
                painter.line_segment([s, t], Stroke::new(w, col));
            }
            let ah = (8.0 * zoom.sqrt()).clamp(5.0, 12.0) * if strong { 1.2 } else { 1.0 };
            let perp = vec2(-dir.y, dir.x);
            painter.add(Shape::convex_polygon(
                vec![
                    t,
                    t - dir * ah + perp * ah * 0.45,
                    t - dir * ah - perp * ah * 0.45,
                ],
                col,
                Stroke::NONE,
            ));
            let show_label = !e.label.is_empty()
                && zoom > 0.35
                && (selected_link || (dim_others && touches) || (all_link_labels && !dim_others));
            if show_label {
                let mid = s + (t - s) * 0.5;
                pill(
                    mid,
                    Align2::CENTER_CENTER,
                    truncate(&e.label, 30),
                    (9.5 * zoom.sqrt()).clamp(9.0, 12.5),
                    if strong {
                        cc.label
                    } else {
                        cc.label.gamma_multiply(0.75)
                    },
                    cc.label_bg,
                );
            }
        }

        // ---- draw nodes ----
        for (idx, n) in nodes.iter().enumerate() {
            let p = to_s(n.pos);
            let r = n.radius * zoom;
            if !rect.expand(r + 120.0).contains(p) {
                continue;
            }
            let (col, glyph, _) = self.type_info(&n.etype);
            // social profiles show their platform as a coloured badge (e.g. "in", "IG")
            let brand = if n.etype == "SocialProfile" && n.group.is_none() {
                n.members
                    .first()
                    .and_then(|m| self.graph.entities.get(m))
                    .and_then(|e| {
                        e.props
                            .get("platform")
                            .and_then(|p| social::by_name(p))
                            .or_else(|| social::by_url(&e.value))
                    })
            } else {
                None
            };
            // social profiles are labelled "@username" instead of the full link
            let short_label = brand.and_then(|_| {
                n.members
                    .first()
                    .and_then(|m| self.graph.entities.get(m))
                    .and_then(|e| e.props.get("username"))
                    .filter(|u| !u.is_empty())
                    .map(|u| format!("@{u}"))
            });
            let (col, glyph, icon_type) = match brand {
                Some(b) => {
                    // near-black platform colours (X, Threads, Medium) would vanish on dark themes
                    let c = social::color(b);
                    let dark_brand = (c.r() as u16 + c.g() as u16 + c.b() as u16) < 150;
                    let c = if dark_brand && ui_theme.is_dark() {
                        Color32::from_gray(85)
                    } else {
                        c
                    };
                    (c, b.short.to_string(), "social-badge")
                }
                None => (col, glyph, n.etype.as_str()),
            };
            let sel = n.members.iter().any(|m| self.selected.contains(m));
            let hl = n.members.iter().any(|m| self.highlight.contains(m));
            let is_hover = hovered == Some(idx);
            let faded = dim_others && !near.contains(&idx);
            let a = if !faded {
                1.0
            } else if ui_theme == theme::Theme::Light {
                0.4
            } else {
                0.22
            };
            let col = col.gamma_multiply(a);
            // real files: a person's photo or an image's thumbnail replaces the icon
            let (file_stored, pic_stored) =
                match n.members.first().and_then(|m| self.graph.entities.get(m)) {
                    Some(e) if n.group.is_none() => {
                        let file = e.props.get(media::FILE).cloned();
                        let pic = match e.etype.as_str() {
                            "Person" => e.props.get(media::PHOTO).cloned().map(|s| (s, true)),
                            "Image" => file.clone().map(|s| (s, false)),
                            _ => None,
                        };
                        (file, pic)
                    }
                    _ => (None, None),
                };
            let file_missing = file_stored
                .as_ref()
                .map(|s| self.thumbs.resolve(s, graph_path.as_deref()).is_none())
                .unwrap_or(false);
            let pic = if r >= 6.0 {
                pic_stored.and_then(|(s, round)| {
                    self.thumbs
                        .resolve(&s, graph_path.as_deref())
                        .and_then(|fp| self.thumbs.get(&ui_ctx, &fp))
                        .map(|t| (t, round))
                })
            } else {
                None
            };
            let paint_pic = |tex: &egui::TextureHandle, round: bool, ring: Stroke| {
                let [w, h] = tex.size();
                let (w, h) = (w.max(1) as f32, h.max(1) as f32);
                let tint = Color32::WHITE.gamma_multiply(a);
                if round {
                    // centre-crop to a square, drawn as a circle
                    let rect = Rect::from_center_size(p, vec2(2.0 * r, 2.0 * r));
                    let uv = if w > h {
                        let d = (1.0 - h / w) / 2.0;
                        Rect::from_min_max(Pos2::new(d, 0.0), Pos2::new(1.0 - d, 1.0))
                    } else {
                        let d = (1.0 - w / h) / 2.0;
                        Rect::from_min_max(Pos2::new(0.0, d), Pos2::new(1.0, 1.0 - d))
                    };
                    painter.add(
                        egui::epaint::RectShape::filled(
                            rect,
                            CornerRadius::same(r.min(255.0) as u8),
                            tint,
                        )
                        .with_texture(tex.id(), uv),
                    );
                    painter.circle_stroke(p, r, ring);
                } else {
                    let k = 1.9 * r / w.max(h);
                    let rect = Rect::from_center_size(p, vec2(w * k, h * k));
                    painter.add(
                        egui::epaint::RectShape::filled(rect, CornerRadius::same(3), tint)
                            .with_texture(
                                tex.id(),
                                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                            ),
                    );
                    painter.rect_stroke(rect, CornerRadius::same(3), ring, StrokeKind::Outside);
                }
            };
            if icon_style {
                // pictogram nodes: the icon itself, with a soft box behind it when selected
                let half = r + 3.0;
                let bx = Rect::from_center_size(p, vec2(half * 2.0, half * 2.0));
                let frame = if sel {
                    Some((
                        theme::accent().gamma_multiply(0.16),
                        Stroke::new(1.5_f32, theme::accent()),
                    ))
                } else if hl {
                    Some((hl_col.gamma_multiply(0.14), Stroke::new(2.0_f32, hl_col)))
                } else if is_hover {
                    Some((
                        cc.hover.gamma_multiply(0.08),
                        Stroke::new(1.0_f32, cc.hover.gamma_multiply(0.6)),
                    ))
                } else {
                    None
                };
                if let Some((fill, stroke)) = frame {
                    painter.rect(bx, CornerRadius::same(4), fill, stroke, StrokeKind::Middle);
                }
                let detail = if hacker {
                    cc.bg
                } else {
                    Color32::WHITE.gamma_multiply(a)
                };
                if n.group.is_some() {
                    for (k, f) in [(2.0, 0.35), (1.0, 0.6)] {
                        let o = vec2(4.0, -4.0) * k * zoom.sqrt();
                        painter.rect_filled(
                            Rect::from_center_size(p + o, vec2(r * 1.7, r * 1.7)),
                            CornerRadius::same(4),
                            col.gamma_multiply(f),
                        );
                    }
                }
                if let Some((tex, round)) = &pic {
                    paint_pic(
                        tex,
                        *round,
                        Stroke::new(if *round { 2.0_f32 } else { 1.0_f32 }, col),
                    );
                } else if r < 4.0 {
                    painter.circle_filled(p, r.max(1.5), col);
                } else {
                    icons::draw(&painter, icon_type, &glyph, p, r * 1.9, col, detail, hacker);
                }
                // file type badge (PDF, DOCX, MP4…) on document and video files
                if let Some(fs_path) = file_stored
                    .as_ref()
                    .filter(|_| r > 9.0 && n.etype != "Image")
                {
                    let b = media::badge(fs_path);
                    if !b.is_empty() {
                        let fs = (r * 0.32).clamp(7.0, 11.0);
                        let g = painter.layout_no_wrap(b, label_font(fs), Color32::WHITE);
                        let br = Align2::RIGHT_BOTTOM
                            .anchor_size(p + vec2(r * 1.1, r * 1.0), g.size() + vec2(6.0, 2.0));
                        painter.rect_filled(br, CornerRadius::same(3), col);
                        painter.galley(br.min + vec2(3.0, 1.0), g, Color32::WHITE);
                    }
                }
                if n.group.is_some() && r > 7.0 {
                    let fs = (r * 0.45).clamp(8.0, 16.0);
                    let g = painter.layout_no_wrap(
                        n.members.len().to_string(),
                        label_font(fs),
                        Color32::WHITE,
                    );
                    let br = Align2::CENTER_CENTER
                        .anchor_size(p + vec2(r * 0.8, r * 0.8), g.size() + vec2(8.0, 2.0));
                    painter.rect_filled(br, CornerRadius::same(8), theme::accent());
                    painter.galley(br.min + vec2(4.0, 1.0), g, Color32::WHITE);
                }
                if let Some(b) = n.bookmark {
                    let bc = p + vec2(-r * 0.85, -r * 0.85);
                    painter.circle(
                        bc,
                        (3.5 * zoom.sqrt()).max(2.5),
                        c32(BOOKMARKS[b % 5].1).gamma_multiply(a),
                        Stroke::new(1.0_f32, cc.bg),
                    );
                }
            } else {
                if let Some(b) = n.bookmark {
                    painter.circle_stroke(
                        p,
                        r + 4.0 * zoom.max(0.6),
                        Stroke::new(3.0_f32, c32(BOOKMARKS[b % 5].1).gamma_multiply(a)),
                    );
                }
                // Hacker theme: outlined "wireframe" nodes; other themes: flat filled circles
                let fill = if hacker { cc.bg } else { col };
                if n.group.is_some() {
                    let back = if hacker {
                        cc.bg
                    } else {
                        col.gamma_multiply(0.45)
                    };
                    let mid = if hacker {
                        cc.bg
                    } else {
                        col.gamma_multiply(0.7)
                    };
                    let edge = Stroke::new(1.0_f32, if hacker { col } else { cc.node_outline });
                    painter.circle(p + vec2(5.0, -5.0) * zoom, r, back, edge);
                    painter.circle(p + vec2(2.5, -2.5) * zoom, r, mid, edge);
                }
                let ring = if sel {
                    Stroke::new(3.0_f32, cc.select)
                } else if hl {
                    Stroke::new(3.0_f32, hl_col)
                } else if is_hover {
                    Stroke::new(2.0_f32, cc.hover)
                } else if hacker {
                    Stroke::new(1.5_f32, col)
                } else {
                    Stroke::new(1.0_f32, cc.node_outline.gamma_multiply(a))
                };
                painter.circle(p, r, fill, ring);
                if let Some((tex, _)) = &pic {
                    paint_pic(tex, true, ring);
                } else if r > 7.0 {
                    let gs = if n.group.is_some() {
                        (r * 0.4).clamp(6.0, 30.0)
                    } else {
                        (r * 0.6).clamp(6.0, 32.0)
                            / (glyph.chars().count().max(2) as f32 / 2.0).sqrt()
                    };
                    let text = if n.group.is_some() {
                        n.members.len().to_string()
                    } else {
                        glyph
                    };
                    let glyph_col = if hacker {
                        col
                    } else {
                        Color32::WHITE.gamma_multiply(a)
                    };
                    painter.text(p, Align2::CENTER_CENTER, text, label_font(gs), glyph_col);
                }
            }
            if n.pinned {
                painter.circle_filled(
                    p + vec2(r * 0.75, -r * 0.75),
                    (3.0 * zoom).max(2.0),
                    theme::ERR,
                );
            }
            // many different things lead here: possibly shared, so don't read much into it
            let flagged = match n.members[..] {
                [id] if n.group.is_none() => shared.get(&id),
                _ => None,
            };
            if let Some(count) = flagged.filter(|_| r > 5.0) {
                let text = if zoom > 0.6 {
                    format!("shared: {count}")
                } else {
                    count.to_string()
                };
                let fs = (9.0 * zoom.sqrt()).clamp(8.0, 12.0);
                let ink = Color32::from_gray(20).gamma_multiply(a);
                let g = painter.layout_no_wrap(text, label_font(fs), ink);
                let br = Align2::CENTER_BOTTOM
                    .anchor_size(p - vec2(0.0, r * 0.95), g.size() + vec2(8.0, 2.0));
                let amber = theme::WARN.gamma_multiply(a);
                painter.rect(
                    br,
                    CornerRadius::same(6),
                    amber,
                    Stroke::new(1.0_f32, cc.bg),
                    StrokeKind::Outside,
                );
                painter.galley(br.min + vec2(4.0, 1.0), g, ink);
            }
            if file_missing && r > 5.0 {
                // the entity's file is not on this computer
                let c = p + vec2(-r * 0.8, r * 0.8);
                let rr = (4.5 * zoom.sqrt()).max(3.5);
                painter.circle(c, rr, theme::ERR, Stroke::new(1.0_f32, cc.bg));
                painter.text(
                    c,
                    Align2::CENTER_CENTER,
                    "!",
                    FontId::proportional(rr * 1.5),
                    Color32::WHITE,
                );
            }
            if self.show_labels && (zoom > 0.3 || sel || is_hover) && (!faded || zoom > 0.7) {
                let fs = (11.0 * zoom.sqrt()).clamp(9.5, 15.0);
                let label = short_label.as_ref().unwrap_or(&n.label);
                let text = if sel || is_hover {
                    label.clone()
                } else {
                    truncate(label, 28)
                };
                // plain text label under the node (no background box)
                painter.text(
                    p + vec2(0.0, r + 3.0),
                    Align2::CENTER_TOP,
                    text,
                    label_font(fs),
                    if sel || is_hover {
                        cc.label
                    } else {
                        cc.label.gamma_multiply(a)
                    },
                );
            }
        }

        // ---- overlays ----
        match &self.drag {
            Drag::Box(start) => {
                if let Some(end) = pointer {
                    let r = Rect::from_two_pos(*start, end);
                    painter.rect_filled(r, 0.0, Color32::from_rgba_unmultiplied(80, 150, 255, 30));
                    let c = Color32::from_rgb(80, 150, 255);
                    painter.line_segment([r.left_top(), r.right_top()], Stroke::new(1.0_f32, c));
                    painter
                        .line_segment([r.right_top(), r.right_bottom()], Stroke::new(1.0_f32, c));
                    painter
                        .line_segment([r.right_bottom(), r.left_bottom()], Stroke::new(1.0_f32, c));
                    painter.line_segment([r.left_bottom(), r.left_top()], Stroke::new(1.0_f32, c));
                }
            }
            Drag::Link(from) => {
                if let (Some(e), Some(end)) = (self.graph.entities.get(from), pointer) {
                    painter.extend(Shape::dashed_line(
                        &[to_s(Pos2::new(e.pos[0], e.pos[1])), end],
                        Stroke::new(2.0_f32, Color32::from_rgb(80, 200, 120)),
                        6.0,
                        4.0,
                    ));
                }
            }
            _ => {}
        }
        if self.graph.entities.is_empty() {
            // empty state: a small logo and three steps
            let c = center - vec2(0.0, 70.0);
            let k = 0.55;
            let dots = [
                (vec2(0.0, -40.0), Color32::from_rgb(59, 130, 246), 24.0),
                (vec2(-50.0, 45.0), Color32::from_rgb(240, 140, 46), 20.0),
                (vec2(50.0, 45.0), Color32::from_rgb(42, 163, 184), 20.0),
                (vec2(0.0, 25.0), Color32::from_rgb(168, 85, 247), 13.0),
            ];
            for (i, j) in [(0, 1), (0, 2), (1, 2), (0, 3)] {
                painter.line_segment(
                    [c + dots[i].0 * k, c + dots[j].0 * k],
                    Stroke::new(3.0_f32, cc.edge),
                );
            }
            for (o, col, r) in dots {
                painter.circle_filled(c + o * k, r * k, col);
            }
            painter.text(
                center + vec2(0.0, -8.0),
                Align2::CENTER_CENTER,
                "Start an investigation",
                label_font(20.0),
                fg,
            );
            let steps = [
                "Drag an entity type from the palette onto the graph",
                "or paste text with Ctrl+V to create entities from it",
                "then right-click an entity to run transforms and machines",
            ];
            for (i, t) in steps.iter().enumerate() {
                painter.text(
                    center + vec2(0.0, 24.0 + i as f32 * 22.0),
                    Align2::CENTER_CENTER,
                    keys(t),
                    label_font(14.0),
                    fg.gamma_multiply(0.6),
                );
            }
        }
        pill(
            rect.left_bottom() + vec2(10.0, -10.0),
            Align2::LEFT_BOTTOM,
            format!(
                "{} entities  ·  {} links  ·  {} selected  ·  {:.0}%",
                self.graph.entities.len(),
                self.graph.links.len(),
                self.selected.len(),
                self.zoom * 100.0
            ),
            11.0,
            fg.gamma_multiply(0.7),
            cc.label_bg,
        );

        resp.context_menu(|ui| self.context_menu(ui));
    }

    // ---------------- menus ----------------

    fn transform_menu_items(&mut self, ui: &mut egui::Ui) {
        let types: HashSet<String> = self
            .selected
            .iter()
            .filter_map(|i| self.graph.entities.get(i))
            .map(|e| e.etype.clone())
            .collect();
        if types.is_empty() {
            ui.label("Select entities first");
            return;
        }
        let mut cats: BTreeMap<String, Vec<(String, String, String, bool)>> = BTreeMap::new();
        for t in &self.reg {
            if types.iter().any(|ty| t.accepts(ty)) {
                let missing = t
                    .key
                    .map(|k| self.settings.key(k).trim().is_empty())
                    .unwrap_or(false);
                cats.entry(t.category.clone()).or_default().push((
                    t.id.clone(),
                    t.name.clone(),
                    t.desc.clone(),
                    missing,
                ));
            }
        }
        let mut run: Option<Vec<String>> = None;
        for (cat, list) in &cats {
            ui.menu_button(format!("{} ({})", cat, list.len()), |ui| {
                if ui
                    .button(RichText::new("> Run all in this category").strong())
                    .clicked()
                {
                    run = Some(list.iter().filter(|x| !x.3).map(|x| x.0.clone()).collect());
                    ui.close_menu();
                }
                ui.separator();
                for (id, name, desc, missing) in list {
                    let label = if *missing {
                        format!("{}  (needs key)", name)
                    } else {
                        name.clone()
                    };
                    if ui.button(label).on_hover_text(desc).clicked() {
                        run = Some(vec![id.clone()]);
                        ui.close_menu();
                    }
                }
            });
        }
        ui.separator();
        if ui
            .button("> Run ALL applicable transforms")
            .on_hover_text("Runs every keyless transform in every category")
            .clicked()
        {
            run = Some(
                cats.values()
                    .flatten()
                    .filter(|x| !x.3 && !x.0.starts_with("search."))
                    .map(|x| x.0.clone())
                    .collect(),
            );
            ui.close_menu();
        }
        if let Some(r) = run {
            self.run_transforms(&r);
        }
    }

    fn machine_menu_items(&mut self, ui: &mut egui::Ui) {
        let mut run = None;
        for (i, m) in self.machines.iter().enumerate() {
            if ui.button(&m.name).on_hover_text(&m.description).clicked() {
                run = Some(i);
                ui.close_menu();
            }
        }
        if let Some(i) = run {
            self.run_machine(i);
        }
    }

    fn select_menu_items(&mut self, ui: &mut egui::Ui) {
        if ui.button(keys("Select all  (Ctrl+A)")).clicked() {
            self.selected = self.graph.entities.keys().copied().collect();
            ui.close_menu();
        }
        if ui.button("Invert selection").clicked() {
            self.invert_selection();
            ui.close_menu();
        }
        ui.separator();
        if ui.button("Add parents").clicked() {
            self.select_related(true, false);
            ui.close_menu();
        }
        if ui.button("Add children").clicked() {
            self.select_related(false, true);
            ui.close_menu();
        }
        if ui.button("Add neighbours").clicked() {
            self.select_related(true, true);
            ui.close_menu();
        }
        if ui.button("Select all of same type").clicked() {
            self.select_same_type();
            ui.close_menu();
        }
        if ui.button("Select leaves (no children)").clicked() {
            let ch: HashSet<Id> = self.graph.links.values().map(|l| l.from).collect();
            self.selected = self
                .graph
                .entities
                .keys()
                .filter(|i| !ch.contains(i))
                .copied()
                .collect();
            ui.close_menu();
        }
        if ui.button("Select bookmarked").clicked() {
            self.selected = self
                .graph
                .entities
                .values()
                .filter(|e| e.bookmark.is_some())
                .map(|e| e.id)
                .collect();
            ui.close_menu();
        }
        ui.separator();
        if ui.button("Shortest path between 2 selected").clicked() {
            self.shortest_path();
            ui.close_menu();
        }
        if ui.button("Clear path highlight").clicked() {
            self.highlight.clear();
            ui.close_menu();
        }
        ui.separator();
        let mut pick: Option<String> = None;
        ui.menu_button("By type", |ui| {
            let present: BTreeSet<String> = self
                .graph
                .entities
                .values()
                .map(|e| e.etype.clone())
                .collect();
            for t in present {
                if ui.button(self.type_info(&t).2).clicked() {
                    pick = Some(t);
                    ui.close_menu();
                }
            }
        });
        if let Some(t) = pick {
            self.select_type(&t);
        }
    }

    fn layout_menu_items(&mut self, ui: &mut egui::Ui) {
        let mut pick = None;
        for (k, name, tip) in [
            (
                LayoutKind::Organic,
                "Organic (force-directed)",
                "Clusters related entities naturally",
            ),
            (
                LayoutKind::Hierarchical,
                "Hierarchical (tree)",
                "Top-down by link direction",
            ),
            (
                LayoutKind::Circular,
                "Circular",
                "Entities on a circle, grouped by type",
            ),
            (
                LayoutKind::Block,
                "Block (by type)",
                "Grids grouped by entity type",
            ),
            (
                LayoutKind::Centrality,
                "Centrality",
                "Most-connected entities in the centre",
            ),
        ] {
            if ui.button(name).on_hover_text(tip).clicked() {
                pick = Some(k);
                ui.close_menu();
            }
        }
        ui.label(
            RichText::new("Applies to the selection if 3+ selected, else the whole graph")
                .small()
                .weak(),
        );
        ui.separator();
        ui.checkbox(
            &mut self.settings.lock_layout,
            "Lock layout (existing entities stay put)",
        );
        ui.checkbox(
            &mut self.settings.auto_layout,
            "Re-layout when transforms finish",
        );
        if let Some(k) = pick {
            self.apply_layout(k);
        }
    }

    fn context_menu(&mut self, ui: &mut egui::Ui) {
        if self.selected.is_empty() {
            let mut add: Option<String> = None;
            ui.menu_button("Add entity here", |ui| {
                let mut cats: BTreeMap<&str, Vec<&EntityType>> = BTreeMap::new();
                for t in &self.types {
                    cats.entry(&t.category).or_default().push(t);
                }
                for (cat, list) in cats {
                    ui.menu_button(cat, |ui| {
                        for t in list {
                            if ui.button(&t.name).clicked() {
                                add = Some(t.id.clone());
                                ui.close_menu();
                            }
                        }
                    });
                }
            });
            if let Some(t) = add {
                let p = self.ctx_world;
                self.add_entity_at(&t, p);
            }
            if ui
                .button("Add files here…")
                .on_hover_text("Documents, images or videos")
                .clicked()
            {
                ui.close_menu();
                if let Some(files) = rfd::FileDialog::new().pick_files() {
                    let at = self.ctx_world;
                    self.add_files(files, Some(at), vec![]);
                }
            }
            if ui.button("Import text / paste entities…").clicked() {
                self.text_import = Some(TextImport {
                    text: String::new(),
                    per_line: false,
                    etype: "Phrase".into(),
                    link_to_selected: false,
                });
                ui.close_menu();
            }
            ui.menu_button("Select", |ui| self.select_menu_items(ui));
            ui.menu_button("Layout", |ui| self.layout_menu_items(ui));
            if ui.button("Fit to screen").clicked() {
                self.fit();
                ui.close_menu();
            }
            return;
        }
        let n = self.selected.len();
        ui.label(RichText::new(format!("{} selected", n)).strong());
        ui.separator();
        ui.menu_button("Run transform", |ui| self.transform_menu_items(ui));
        ui.menu_button("Run machine", |ui| self.machine_menu_items(ui));
        if ui
            .button("Attach files…")
            .on_hover_text("Add documents, images or videos linked to the selection")
            .clicked()
        {
            ui.close_menu();
            self.pick_and_attach();
        }
        if ui
            .button("Add social media…")
            .on_hover_text("LinkedIn, Instagram, Facebook, X, TikTok and more")
            .clicked()
        {
            ui.close_menu();
            self.open_social_picker(ui.ctx());
        }
        ui.separator();
        ui.menu_button("Select", |ui| self.select_menu_items(ui));
        let mut bm: Option<Option<usize>> = None;
        ui.menu_button("Bookmark", |ui| {
            if ui.button("None").clicked() {
                bm = Some(None);
                ui.close_menu();
            }
            for (i, (name, c)) in BOOKMARKS.iter().enumerate() {
                if ui
                    .button(RichText::new(*name).strong().color(c32(*c)))
                    .clicked()
                {
                    bm = Some(Some(i));
                    ui.close_menu();
                }
            }
        });
        if let Some(b) = bm {
            self.set_bookmark(b);
        }
        ui.menu_button("Layout", |ui| self.layout_menu_items(ui));
        if ui.button("Pin / unpin").clicked() {
            self.toggle_pin();
            ui.close_menu();
        }
        if n >= 2 {
            if ui.button("Link selected (first -> others)").clicked() {
                self.link_selected();
                ui.close_menu();
            }
            if ui.button("Merge into first selected").clicked() {
                self.merge_selected();
                ui.close_menu();
            }
        }
        if n == 2 && ui.button("Find shortest path").clicked() {
            self.shortest_path();
            ui.close_menu();
        }
        ui.separator();
        if ui.button("Open in browser").clicked() {
            self.open_in_browser();
            ui.close_menu();
        }
        if ui.button(keys("Copy values  (Ctrl+C)")).clicked() {
            self.copy_values();
            ui.close_menu();
        }
        if ui.button("Details").clicked() {
            self.right = RightTab::Details;
            ui.close_menu();
        }
        if ui
            .button(RichText::new("Delete  (Del)").color(Color32::from_rgb(230, 90, 90)))
            .clicked()
        {
            self.delete_selected();
            ui.close_menu();
        }
    }

    fn menu_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("menu")
            .frame(
                egui::Frame::side_top_panel(&ctx.style())
                    .inner_margin(egui::Margin::symmetric(8, 5)),
            )
            .show(ctx, |ui| {
                egui::menu::bar(ui, |ui| {
                    // brand mark: a tiny version of the logo
                    let (r, p) = ui.allocate_painter(vec2(22.0, 20.0), Sense::hover());
                    let c = r.rect.center();
                    let pts = [c + vec2(0.0, -5.5), c + vec2(-6.0, 5.0), c + vec2(6.0, 5.0)];
                    for (i, j) in [(0, 1), (0, 2), (1, 2)] {
                        p.line_segment(
                            [pts[i], pts[j]],
                            Stroke::new(1.5_f32, Color32::from_gray(140)),
                        );
                    }
                    p.circle_filled(pts[0], 3.6, theme::accent());
                    p.circle_filled(pts[1], 3.0, Color32::from_rgb(240, 140, 46));
                    p.circle_filled(pts[2], 3.0, Color32::from_rgb(42, 163, 184));
                    ui.label(RichText::new("mThreads").strong());
                    ui.add_space(6.0);
                    ui.menu_button("File", |ui| {
                        if ui.button(keys("New graph  (Ctrl+N)")).clicked() {
                            self.new_graph();
                            ui.close_menu();
                        }
                        if ui.button(keys("Open…  (Ctrl+O)")).clicked() {
                            ui.close_menu();
                            self.open();
                        }
                        if ui.button(keys("Save  (Ctrl+S)")).clicked() {
                            ui.close_menu();
                            self.save();
                        }
                        if ui.button("Save as…").clicked() {
                            ui.close_menu();
                            self.save_as();
                        }
                        ui.separator();
                        ui.menu_button("Import", |ui| {
                            if ui.button("Table: CSV / Excel (.csv .xlsx .xls)…").clicked() {
                                ui.close_menu();
                                self.start_csv_import();
                            }
                            if ui
                                .button("Maltego graph / bundle / GraphML / evidence zip…")
                                .clicked()
                            {
                                ui.close_menu();
                                if let Some(p) = rfd::FileDialog::new()
                                    .add_filter(
                                        "Maltego & graph files",
                                        &["mtgx", "mtgl", "mtz", "graphml", "zip"],
                                    )
                                    .pick_file()
                                {
                                    self.open_path(p);
                                }
                            }
                            if ui.button("Text / paste (auto-detect entities)…").clicked() {
                                self.text_import = Some(TextImport {
                                    text: String::new(),
                                    per_line: false,
                                    etype: "Phrase".into(),
                                    link_to_selected: false,
                                });
                                ui.close_menu();
                            }
                        });
                        ui.menu_button("Export", |ui| {
                            let groups: [(&str, &[(&str, &str)]); 4] = [
                                (
                                    "Graph files",
                                    &[
                                        ("mtgx", "Maltego graph (.mtgx)…"),
                                        ("mtgl", "Maltego graph (.mtgl)…"),
                                        ("graphml", "GraphML (Gephi, yEd, Cytoscape)…"),
                                        ("gexf", "GEXF (Gephi)…"),
                                    ],
                                ),
                                (
                                    "Reports",
                                    &[("pdf", "PDF report…"), ("report", "HTML report…")],
                                ),
                                (
                                    "Images",
                                    &[
                                        ("png", "PNG image…"),
                                        ("jpg", "JPEG image…"),
                                        ("bmp", "BMP image…"),
                                        ("svg", "SVG vector image…"),
                                    ],
                                ),
                                (
                                    "Tables",
                                    &[
                                        ("xlsx", "Excel workbook (.xlsx)…"),
                                        ("entities", "Entities (.csv)…"),
                                        ("links", "Links (.csv)…"),
                                    ],
                                ),
                            ];
                            for (gname, items) in groups {
                                ui.label(RichText::new(gname).small().weak());
                                for (k, name) in items {
                                    if ui.button(*name).clicked() {
                                        ui.close_menu();
                                        self.export(k);
                                    }
                                }
                            }
                        });
                        ui.separator();
                        if ui.button("Exit").clicked() {
                            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    });
                    ui.add_space(4.0);
                    for (t, name) in [
                        (RibbonTab::Investigate, "Investigate"),
                        (RibbonTab::View, "View"),
                        (RibbonTab::Layout, "Layout"),
                        (RibbonTab::Transforms, "Transforms"),
                        (RibbonTab::ImportExport, "Import | Export"),
                        (RibbonTab::Settings, "Settings"),
                    ] {
                        if ribbon::tab(ui, name, self.ribbon_tab == t) {
                            self.ribbon_tab = t;
                        }
                    }
                    ui.add_space(8.0);
                    ui.separator();
                    let r = ui.add(
                        egui::TextEdit::singleline(&mut self.search)
                            .hint_text(keys("Search graph… (Ctrl+F)"))
                            .desired_width(200.0),
                    );
                    if self.focus_search {
                        r.request_focus();
                        self.focus_search = false;
                    }
                    if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        self.do_search();
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if !self.jobs.running.is_empty() {
                            if ui.button("Stop").clicked() {
                                self.jobs.stop_all();
                            }
                            let names: Vec<String> = self
                                .jobs
                                .running
                                .values()
                                .map(|j| j.label.clone())
                                .collect();
                            ui.label(format!("{} running", names.len()))
                                .on_hover_text(names.join("\n"));
                            ui.spinner();
                        }
                    });
                });
                ui.add_space(3.0);
                egui::Frame::new()
                    .fill(ui.visuals().faint_bg_color)
                    .corner_radius(6)
                    .inner_margin(egui::Margin::symmetric(6, 4))
                    .show(ui, |ui| {
                        // the ribbon only scrolls on narrow windows: keep its bar hidden until hovered
                        ui.spacing_mut().scroll = egui::style::ScrollStyle::floating();
                        egui::ScrollArea::horizontal()
                            .id_salt("ribbon_scroll")
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 2.0;
                                    self.ribbon_band(ui);
                                });
                            });
                    });
            });
    }

    // ---------------- ribbon toolbar ----------------

    fn ribbon_band(&mut self, ui: &mut egui::Ui) {
        use ribbon::{big, column, dropdown, group, small, toggle, Ic};
        let has_sel = !self.selected.is_empty();
        match self.ribbon_tab {
            RibbonTab::Investigate => {
                group(ui, "Graph", |ui| {
                    if big(ui, Ic::New, "New", true, false)
                        .on_hover_text(keys("New graph (Ctrl+N)"))
                        .clicked()
                    {
                        self.new_graph();
                    }
                    if big(ui, Ic::Open, "Open", true, false)
                        .on_hover_text(keys("Open a graph (Ctrl+O)"))
                        .clicked()
                    {
                        self.open();
                    }
                    if big(ui, Ic::Save, "Save", true, false)
                        .on_hover_text(keys("Save (Ctrl+S)"))
                        .clicked()
                    {
                        self.save();
                    }
                });
                group(ui, "Entities", |ui| {
                    dropdown(ui, "new_entity", Ic::Types, "New entity", true, |ui| {
                        self.new_entity_panel(ui)
                    });
                    if big(ui, Ic::Attach, "Add files", true, false)
                        .on_hover_text(
                            "Add documents, images or videos from your computer.\nSelect a person (or any entity) first to link the files to it.\nYou can also drag files onto an entity.",
                        )
                        .clicked()
                    {
                        self.pick_and_attach();
                    }
                    dropdown(ui, "social", Ic::Social, "Social media", true, |ui| {
                        self.social_panel(ui)
                    });
                    column(ui, |ui| {
                        if small(ui, Ic::Link, "Link selected", self.selected.len() >= 2).clicked()
                        {
                            self.link_selected();
                        }
                        if small(ui, Ic::Merge, "Merge selected", self.selected.len() >= 2)
                            .clicked()
                        {
                            self.merge_selected();
                        }
                        if small(ui, Ic::Settings, "New entity type…", true).clicked() {
                            self.win_types = true;
                        }
                    });
                });
                group(ui, "Edit", |ui| {
                    column(ui, |ui| {
                        if small(ui, Ic::Undo, "Undo", !self.undo.is_empty()).clicked() {
                            self.undo();
                        }
                        if small(ui, Ic::Redo, "Redo", !self.redo.is_empty()).clicked() {
                            self.redo();
                        }
                        if small(ui, Ic::Copy, "Copy values", has_sel).clicked() {
                            self.copy_values();
                        }
                    });
                    column(ui, |ui| {
                        if small(ui, Ic::Delete, "Delete", has_sel || self.sel_link.is_some())
                            .clicked()
                        {
                            self.delete_selected();
                        }
                    });
                });
                group(ui, "Selection", |ui| {
                    column(ui, |ui| {
                        if small(ui, Ic::SelectAll, "Select all", true).clicked() {
                            self.selected = self.graph.entities.keys().copied().collect();
                        }
                        if small(ui, Ic::Invert, "Invert selection", true).clicked() {
                            self.invert_selection();
                        }
                        if small(ui, Ic::SameType, "Same type", has_sel).clicked() {
                            self.select_same_type();
                        }
                    });
                    column(ui, |ui| {
                        if small(ui, Ic::Parents, "Add parents", has_sel).clicked() {
                            self.select_related(true, false);
                        }
                        if small(ui, Ic::Children, "Add children", has_sel).clicked() {
                            self.select_related(false, true);
                        }
                        if small(ui, Ic::Neighbours, "Add neighbours", has_sel).clicked() {
                            self.select_related(true, true);
                        }
                    });
                    column(ui, |ui| {
                        if small(ui, Ic::Leaves, "Select leaves", true).clicked() {
                            let ch: HashSet<Id> =
                                self.graph.links.values().map(|l| l.from).collect();
                            self.selected = self
                                .graph
                                .entities
                                .keys()
                                .filter(|i| !ch.contains(i))
                                .copied()
                                .collect();
                        }
                        if small(ui, Ic::Bookmark, "Bookmarked", true).clicked() {
                            self.selected = self
                                .graph
                                .entities
                                .values()
                                .filter(|e| e.bookmark.is_some())
                                .map(|e| e.id)
                                .collect();
                        }
                    });
                    dropdown(
                        ui,
                        "by_type",
                        Ic::ByType,
                        "By type",
                        !self.graph.entities.is_empty(),
                        |ui| {
                            let present: BTreeSet<String> = self
                                .graph
                                .entities
                                .values()
                                .map(|e| e.etype.clone())
                                .collect();
                            let mut pick = None;
                            for t in present {
                                if ui.button(self.type_info(&t).2).clicked() {
                                    pick = Some(t);
                                }
                            }
                            if let Some(t) = &pick {
                                self.select_type(t);
                            }
                            pick.is_some()
                        },
                    );
                });
                group(ui, "Path", |ui| {
                    if big(
                        ui,
                        Ic::Path,
                        "Shortest path",
                        self.selected.len() == 2,
                        false,
                    )
                    .on_hover_text("Select exactly 2 entities")
                    .clicked()
                    {
                        self.shortest_path();
                    }
                    if big(
                        ui,
                        Ic::ClearPath,
                        "Clear path",
                        !self.highlight.is_empty(),
                        false,
                    )
                    .clicked()
                    {
                        self.highlight.clear();
                    }
                });
            }
            RibbonTab::View => {
                group(ui, "Views", |ui| {
                    if big(
                        ui,
                        Ic::Graph,
                        "Graph",
                        true,
                        self.central == CentralTab::Graph,
                    )
                    .clicked()
                    {
                        self.central = CentralTab::Graph;
                    }
                    if big(
                        ui,
                        Ic::List,
                        "Entity list",
                        true,
                        self.central == CentralTab::List,
                    )
                    .clicked()
                    {
                        self.central = CentralTab::List;
                    }
                });
                group(ui, "Zoom", |ui| {
                    if big(ui, Ic::Fit, "Fit", true, false)
                        .on_hover_text("Fit the graph to the screen")
                        .clicked()
                    {
                        self.fit();
                    }
                    if big(ui, Ic::ZoomReset, "100%", true, false)
                        .on_hover_text("Reset zoom")
                        .clicked()
                    {
                        self.zoom = 1.0;
                    }
                });
                group(ui, "Show", |ui| {
                    column(ui, |ui| {
                        toggle(ui, &mut self.show_labels, "Entity labels");
                        toggle(ui, &mut self.show_link_labels, "Link labels");
                        toggle(ui, &mut self.collections, "Collections");
                    });
                    column(ui, |ui| {
                        ui.add(
                            egui::Slider::new(&mut self.coll_threshold, 2..=100)
                                .text("collection size"),
                        );
                        if small(
                            ui,
                            Ic::Collections,
                            "Re-collapse",
                            !self.expanded.is_empty(),
                        )
                        .clicked()
                        {
                            self.expanded.clear();
                        }
                    });
                    dropdown(
                        ui,
                        "types_vis",
                        Ic::Eye,
                        "Types",
                        !self.graph.entities.is_empty(),
                        |ui| {
                            let present: BTreeSet<String> = self
                                .graph
                                .entities
                                .values()
                                .map(|e| e.etype.clone())
                                .collect();
                            for t in present {
                                let mut vis = !self.hidden_types.contains(&t);
                                if ui.checkbox(&mut vis, self.type_info(&t).2).changed() {
                                    if vis {
                                        self.hidden_types.remove(&t);
                                    } else {
                                        self.hidden_types.insert(t);
                                    }
                                }
                            }
                            ui.separator();
                            if ui.button("Show all").clicked() {
                                self.hidden_types.clear();
                            }
                            false
                        },
                    );
                });
                group(ui, "Entity size", |ui| {
                    column(ui, |ui| {
                        ui.radio_value(&mut self.size_mode, SizeMode::Normal, "Normal");
                        ui.radio_value(&mut self.size_mode, SizeMode::Links, "By links");
                        ui.radio_value(&mut self.size_mode, SizeMode::Weight, "By weight");
                    });
                    column(ui, |ui| {
                        ui.radio_value(&mut self.size_mode, SizeMode::Incoming, "Incoming");
                        ui.radio_value(&mut self.size_mode, SizeMode::Outgoing, "Outgoing");
                    });
                });
                self.appearance_group(ui);
            }
            RibbonTab::Layout => {
                group(
                    ui,
                    "Layout (selection if 3+ selected, else whole graph)",
                    |ui| {
                        let mut pick = None;
                        for (k, ic, name, tip) in [
                            (
                                LayoutKind::Organic,
                                Ic::Organic,
                                "Organic",
                                "Clusters related entities naturally",
                            ),
                            (
                                LayoutKind::Hierarchical,
                                Ic::Tree,
                                "Tree",
                                "Top-down by link direction",
                            ),
                            (
                                LayoutKind::Circular,
                                Ic::Circle,
                                "Circle",
                                "Entities on a circle, grouped by type",
                            ),
                            (
                                LayoutKind::Block,
                                Ic::Block,
                                "Block",
                                "Grids grouped by entity type",
                            ),
                            (
                                LayoutKind::Centrality,
                                Ic::Central,
                                "Central",
                                "Most-connected entities in the centre",
                            ),
                        ] {
                            if big(ui, ic, name, true, false).on_hover_text(tip).clicked() {
                                pick = Some(k);
                            }
                        }
                        if let Some(k) = pick {
                            self.apply_layout(k);
                        }
                    },
                );
                group(ui, "Options", |ui| {
                    column(ui, |ui| {
                        let a = toggle(
                            ui,
                            &mut self.settings.lock_layout,
                            "Lock layout (entities stay put)",
                        )
                        .changed();
                        let b = toggle(
                            ui,
                            &mut self.settings.auto_layout,
                            "Re-layout when transforms finish",
                        )
                        .changed();
                        if a || b {
                            let _ = self.settings.save();
                        }
                    });
                });
                group(ui, "Zoom", |ui| {
                    if big(ui, Ic::Fit, "Fit", true, false).clicked() {
                        self.fit();
                    }
                });
            }
            RibbonTab::Transforms => {
                group(ui, "Run", |ui| {
                    dropdown(ui, "run_tf", Ic::Run, "Run transform", has_sel, |ui| {
                        self.transform_panel(ui)
                    });
                    dropdown(
                        ui,
                        "run_machine",
                        Ic::Machine,
                        "Run machine",
                        has_sel,
                        |ui| {
                            let mut run = None;
                            for (i, m) in self.machines.iter().enumerate() {
                                if ui.button(&m.name).on_hover_text(&m.description).clicked() {
                                    run = Some(i);
                                }
                            }
                            if let Some(i) = run {
                                self.run_machine(i);
                            }
                            run.is_some()
                        },
                    );
                });
                group(ui, "Manage", |ui| {
                    if big(ui, Ic::Manage, "Transforms", true, false)
                        .on_hover_text("Transform manager")
                        .clicked()
                    {
                        self.win_tm = true;
                    }
                    if big(ui, Ic::Machine, "Machines", true, false)
                        .on_hover_text("Manage machines")
                        .clicked()
                    {
                        self.load_machine_bufs();
                        self.win_machines = true;
                    }
                    if big(ui, Ic::Script, "Local scripts", true, false)
                        .on_hover_text("Local transforms: run your own programs")
                        .clicked()
                    {
                        self.win_local = true;
                    }
                });
                group(ui, "Jobs", |ui| {
                    if big(
                        ui,
                        Ic::Stop,
                        "Stop all",
                        !self.jobs.running.is_empty(),
                        false,
                    )
                    .clicked()
                    {
                        self.jobs.stop_all();
                    }
                });
            }
            RibbonTab::ImportExport => {
                group(ui, "Import", |ui| {
                    if big(ui, Ic::Table, "Table", true, false)
                        .on_hover_text("CSV / Excel (.csv .xlsx .xls)")
                        .clicked()
                    {
                        self.start_csv_import();
                    }
                    if big(ui, Ic::Import, "Graph file", true, false)
                        .on_hover_text("Maltego graph / bundle / GraphML / evidence zip")
                        .clicked()
                    {
                        if let Some(p) = rfd::FileDialog::new()
                            .add_filter(
                                "Maltego & graph files",
                                &["mtgx", "mtgl", "mtz", "graphml", "zip"],
                            )
                            .pick_file()
                        {
                            self.open_path(p);
                        }
                    }
                    if big(ui, Ic::Text, "Text", true, false)
                        .on_hover_text("Paste text and auto-detect entities")
                        .clicked()
                    {
                        self.text_import = Some(TextImport {
                            text: String::new(),
                            per_line: false,
                            etype: "Phrase".into(),
                            link_to_selected: false,
                        });
                    }
                });
                let groups: [ExportGroup; 4] = [
                    (
                        "graph",
                        Ic::Export,
                        "Graph file",
                        &[
                            ("mtgx", "Maltego graph (.mtgx)…"),
                            ("mtgl", "Maltego graph (.mtgl)…"),
                            ("graphml", "GraphML (Gephi, yEd, Cytoscape)…"),
                            ("gexf", "GEXF (Gephi)…"),
                        ],
                    ),
                    (
                        "report",
                        Ic::Report,
                        "Report",
                        &[("pdf", "PDF report…"), ("report", "HTML report…")],
                    ),
                    (
                        "image",
                        Ic::Image,
                        "Image",
                        &[
                            ("png", "PNG image…"),
                            ("jpg", "JPEG image…"),
                            ("bmp", "BMP image…"),
                            ("svg", "SVG vector image…"),
                        ],
                    ),
                    (
                        "table",
                        Ic::Table,
                        "Table",
                        &[
                            ("xlsx", "Excel workbook (.xlsx)…"),
                            ("entities", "Entities (.csv)…"),
                            ("links", "Links (.csv)…"),
                        ],
                    ),
                ];
                group(ui, "Export", |ui| {
                    for (id, ic, name, items) in groups {
                        dropdown(ui, id, ic, name, true, |ui| {
                            let mut pick = None;
                            for (k, label) in items {
                                if ui.button(*label).clicked() {
                                    pick = Some(*k);
                                }
                            }
                            if let Some(k) = pick {
                                self.export(k);
                            }
                            pick.is_some()
                        });
                    }
                });
                group(ui, "File", |ui| {
                    if big(ui, Ic::SaveAs, "Save as", true, false).clicked() {
                        self.save_as();
                    }
                });
            }
            RibbonTab::Settings => {
                group(ui, "Settings", |ui| {
                    if big(ui, Ic::Settings, "Settings & keys", true, false).clicked() {
                        self.win_settings = true;
                    }
                    if big(ui, Ic::Types, "Entity types", true, false)
                        .on_hover_text("Create your own entity types")
                        .clicked()
                    {
                        self.win_types = true;
                    }
                    // not on macOS yet: it needs the app bundle to declare the file types
                    if !cfg!(target_os = "macos")
                        && big(ui, Ic::Associate, "File types", true, false)
                            .on_hover_text(
                                "Open .mthx / .madhu files with mThreads when double-clicked",
                            )
                            .clicked()
                    {
                        self.associate_files();
                    }
                });
                self.appearance_group(ui);
                group(ui, "Help", |ui| {
                    if big(ui, Ic::Help, "Shortcuts & about", true, false).clicked() {
                        self.win_about = true;
                    }
                });
            }
        }
    }

    /// Theme and entity style pickers (shown on the View and Settings tabs).
    fn appearance_group(&mut self, ui: &mut egui::Ui) {
        use ribbon::{column, group};
        let mut changed = false;
        group(ui, "Appearance", |ui| {
            column(ui, |ui| {
                for t in theme::Theme::ALL {
                    changed |= ui
                        .radio_value(&mut self.settings.theme, t, t.name())
                        .changed();
                }
            });
            column(ui, |ui| {
                changed |= ui
                    .radio_value(&mut self.settings.node_style, NodeStyle::Icons, "Icons")
                    .changed();
                changed |= ui
                    .radio_value(&mut self.settings.node_style, NodeStyle::Circles, "Circles")
                    .changed();
            });
        });
        if changed {
            self.apply_settings();
        }
    }

    /// Drop-down panel for "New entity": click a type to add one in the middle of the view.
    fn new_entity_panel(&mut self, ui: &mut egui::Ui) -> bool {
        ui.label(
            RichText::new("Click a type to add it to the graph")
                .small()
                .weak(),
        );
        let mut cats: BTreeMap<String, Vec<(String, String, String, Color32)>> = BTreeMap::new();
        for t in &self.types {
            cats.entry(t.category.clone()).or_default().push((
                t.id.clone(),
                t.name.clone(),
                t.glyph.clone(),
                c32(t.color),
            ));
        }
        let mut pick = None;
        ribbon::scroll_list(ui, "new_entity", |ui| {
            for (cat, list) in &cats {
                ui.add_space(4.0);
                theme::caption(ui, cat);
                for (id, name, glyph, col) in list {
                    let r = ui.horizontal(|ui| {
                        let (rect, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
                        let detail = if self.settings.theme == theme::Theme::Hacker {
                            ui.visuals().window_fill
                        } else {
                            Color32::WHITE
                        };
                        icons::draw(
                            ui.painter(),
                            id,
                            glyph,
                            rect.center(),
                            16.0,
                            *col,
                            detail,
                            false,
                        );
                        ui.add(egui::Button::new(name.as_str()).frame(false))
                    });
                    if r.inner.clicked() {
                        pick = Some(id.clone());
                    }
                }
            }
        });
        if let Some(t) = &pick {
            // offset each new entity a little so several don't stack exactly
            let n = self.graph.entities.len() as f32;
            let c = self.view_center_world()
                + vec2((n * 37.0) % 120.0 - 60.0, (n * 23.0) % 80.0 - 40.0);
            self.add_entity_at(t, c);
            self.push_log("New entity added: type its value in the Details panel.".into());
        }
        pick.is_some()
    }

    /// Drop-down panel listing the transforms that apply to the selection, by category.
    fn transform_panel(&mut self, ui: &mut egui::Ui) -> bool {
        let types: HashSet<String> = self
            .selected
            .iter()
            .filter_map(|i| self.graph.entities.get(i))
            .map(|e| e.etype.clone())
            .collect();
        if types.is_empty() {
            ui.label("Select entities first");
            return false;
        }
        let mut cats: BTreeMap<String, Vec<TfRow>> = BTreeMap::new();
        for t in &self.reg {
            if types.iter().any(|ty| t.accepts(ty)) {
                let missing = t
                    .key
                    .map(|k| self.settings.key(k).trim().is_empty())
                    .unwrap_or(false);
                cats.entry(t.category.clone()).or_default().push((
                    t.id.clone(),
                    t.name.clone(),
                    t.desc.clone(),
                    missing,
                ));
            }
        }
        let mut run: Option<Vec<String>> = None;
        if ui
            .button(RichText::new("Run all applicable transforms").strong())
            .on_hover_text("Runs every keyless transform in every category")
            .clicked()
        {
            run = Some(
                cats.values()
                    .flatten()
                    .filter(|x| !x.3 && !x.0.starts_with("search."))
                    .map(|x| x.0.clone())
                    .collect(),
            );
        }
        ui.separator();
        ribbon::scroll_list(ui, "transforms", |ui| {
            for (cat, list) in &cats {
                egui::CollapsingHeader::new(format!("{} ({})", cat, list.len()))
                    .id_salt(("tf_cat", cat))
                    .show(ui, |ui| {
                        if ui
                            .button(RichText::new("Run all in this category").strong())
                            .clicked()
                        {
                            run = Some(list.iter().filter(|x| !x.3).map(|x| x.0.clone()).collect());
                        }
                        for (id, name, desc, missing) in list {
                            let label = if *missing {
                                format!("{}  (needs key)", name)
                            } else {
                                name.clone()
                            };
                            if ui.button(label).on_hover_text(desc).clicked() {
                                run = Some(vec![id.clone()]);
                            }
                        }
                    });
            }
        });
        let close = run.is_some();
        if let Some(r) = run {
            self.run_transforms(&r);
        }
        close
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        use egui::{Key, KeyboardShortcut as KS, Modifiers as M};
        let typing = ctx.wants_keyboard_input();
        let (save, open, newg, find) = ctx.input_mut(|i| {
            (
                i.consume_shortcut(&KS::new(M::COMMAND, Key::S)),
                i.consume_shortcut(&KS::new(M::COMMAND, Key::O)),
                i.consume_shortcut(&KS::new(M::COMMAND, Key::N)),
                i.consume_shortcut(&KS::new(M::COMMAND, Key::F)),
            )
        });
        if save {
            self.save();
        }
        if open {
            self.open();
        }
        if newg {
            self.new_graph();
        }
        if find {
            self.focus_search = true;
        }
        if typing {
            return;
        }
        let (undo, redo, redo2, all, del) = ctx.input_mut(|i| {
            (
                i.consume_shortcut(&KS::new(M::COMMAND, Key::Z)),
                i.consume_shortcut(&KS::new(M::COMMAND, Key::Y)),
                i.consume_shortcut(&KS::new(M::COMMAND | M::SHIFT, Key::Z)),
                i.consume_shortcut(&KS::new(M::COMMAND, Key::A)),
                i.key_pressed(Key::Delete),
            )
        });
        if redo || redo2 {
            self.redo();
        } else if undo {
            self.undo();
        }
        if all {
            self.selected = self.graph.entities.keys().copied().collect();
        }
        if del {
            self.delete_selected();
        }
        let events = ctx.input(|i| i.events.clone());
        for ev in events {
            match ev {
                egui::Event::Paste(s) => {
                    let n = self.add_from_text(&s, None, &[]);
                    self.push_log(format!("Pasted {} entities", n));
                }
                egui::Event::Copy => self.copy_values(),
                _ => {}
            }
        }
    }

    // ---------------- panels ----------------

    fn palette_ui(&mut self, ui: &mut egui::Ui) {
        ui.add_space(4.0);
        theme::caption(ui, "Entity palette");
        ui.add(
            egui::TextEdit::singleline(&mut self.palette_filter)
                .hint_text("Search types…")
                .desired_width(f32::INFINITY),
        );
        ui.label(
            RichText::new("Drag onto the graph, or click +")
                .small()
                .weak(),
        );
        ui.add_space(2.0);
        let f = self.palette_filter.to_lowercase();
        let mut cats: BTreeMap<String, Vec<EntityType>> = BTreeMap::new();
        for t in &self.types {
            if f.is_empty()
                || t.name.to_lowercase().contains(&f)
                || t.category.to_lowercase().contains(&f)
            {
                cats.entry(t.category.clone()).or_default().push(t.clone());
            }
        }
        let mut add: Option<String> = None;
        egui::ScrollArea::vertical()
            .id_salt("palette")
            .show(ui, |ui| {
                for (cat, list) in cats {
                    egui::CollapsingHeader::new(RichText::new(&cat).strong())
                        .default_open(true)
                        .show(ui, |ui| {
                            for t in list {
                                ui.horizontal(|ui| {
                                    let (r, p) =
                                        ui.allocate_painter(vec2(18.0, 20.0), Sense::hover());
                                    if self.settings.node_style == NodeStyle::Icons {
                                        let detail = if self.settings.theme == theme::Theme::Hacker
                                        {
                                            ui.visuals().panel_fill
                                        } else {
                                            Color32::WHITE
                                        };
                                        icons::draw(
                                            &p,
                                            &t.id,
                                            &t.glyph,
                                            r.rect.center(),
                                            16.0,
                                            c32(t.color),
                                            detail,
                                            false,
                                        );
                                    } else {
                                        p.circle_filled(r.rect.center(), 6.5, c32(t.color));
                                    }
                                    ui.dnd_drag_source(
                                        egui::Id::new(("palette", &t.id)),
                                        t.id.clone(),
                                        |ui| {
                                            ui.label(&t.name);
                                        },
                                    )
                                    .response
                                    .on_hover_cursor(egui::CursorIcon::Grab)
                                    .on_hover_text(&t.description);
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if ui
                                                .add(egui::Button::new("+").small().frame(false))
                                                .on_hover_text("Add to the centre of the graph")
                                                .clicked()
                                            {
                                                add = Some(t.id.clone());
                                            }
                                        },
                                    );
                                });
                            }
                        });
                }
            });
        if let Some(t) = add {
            let c = self.view_center_world();
            self.add_entity_at(&t, c);
        }
    }

    fn log_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            theme::caption(ui, "Output");
            if ui.small_button("Clear").clicked() {
                self.log.clear();
            }
            if ui.small_button("Copy").clicked() {
                ui.ctx().copy_text(self.log.join("\n"));
            }
            if !self.jobs.running.is_empty() {
                ui.separator();
                ui.spinner();
                for j in self.jobs.running.values() {
                    ui.label(RichText::new(&j.label).small());
                }
                if ui.small_button("Stop all").clicked() {
                    self.jobs.stop_all();
                }
            }
        });
        egui::ScrollArea::vertical()
            .id_salt("log")
            .stick_to_bottom(true)
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                for l in &self.log {
                    let col = if l.contains("ERR ") {
                        theme::ERR
                    } else if l.contains("Done: ") {
                        theme::OK
                    } else if l.contains("OK  ") {
                        ui.visuals().text_color()
                    } else {
                        ui.visuals().weak_text_color()
                    };
                    ui.label(RichText::new(l).monospace().size(11.5).color(col));
                }
            });
    }

    fn side_ui(&mut self, ui: &mut egui::Ui) {
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 16.0;
            for (tab, name) in [
                (RightTab::Details, "Details"),
                (RightTab::Run, "Run"),
                (RightTab::Overview, "Overview"),
                (RightTab::Investigate, "Investigate"),
            ] {
                let on = self.right == tab;
                let txt = if on {
                    RichText::new(name).strong().color(theme::accent_soft())
                } else {
                    RichText::new(name)
                };
                let r = ui.add(egui::Button::new(txt).frame(false));
                if on {
                    let b = r.rect;
                    ui.painter().line_segment(
                        [
                            b.left_bottom() + vec2(0.0, 3.0),
                            b.right_bottom() + vec2(0.0, 3.0),
                        ],
                        Stroke::new(2.0_f32, theme::accent()),
                    );
                }
                if r.clicked() {
                    self.right = tab;
                }
            }
        });
        ui.add_space(4.0);
        ui.separator();
        let tab = self.right;
        egui::ScrollArea::vertical()
            .id_salt("side")
            .auto_shrink([false; 2])
            .show(ui, |ui| match tab {
                RightTab::Details => self.details_ui(ui),
                RightTab::Run => self.run_ui(ui),
                RightTab::Overview => self.overview_ui(ui),
                RightTab::Investigate => self.investigate_ui(ui),
            });
    }

    fn details_ui(&mut self, ui: &mut egui::Ui) {
        if self.selected.is_empty() {
            if let Some(lid) = self.sel_link {
                self.link_details(ui, lid);
                return;
            }
            ui.label("Nothing selected.");
            ui.add_space(8.0);
            ui.label(RichText::new(keys(
                "• Click an entity to see and edit its properties.\n• Drag on empty space to box-select; Ctrl+click to add.\n• Shift+drag from one entity to another to draw a link.\n• Right-click for transforms, machines, bookmarks and more.\n• Right/middle-drag pans, scroll wheel zooms.",
            ))
            .weak());
            return;
        }
        let sel = self.sorted_selection();
        if sel.len() > 1 {
            self.multi_details(ui, &sel);
            return;
        }
        let id = sel[0];
        let Some(orig) = self.graph.entities.get(&id).cloned() else {
            return;
        };
        let mut e = orig.clone();
        let (col, glyph, tname) = self.type_info(&e.etype);
        ui.horizontal(|ui| {
            let (r, p) = ui.allocate_painter(vec2(22.0, 22.0), Sense::hover());
            if self.settings.node_style == NodeStyle::Icons {
                let detail = if self.settings.theme == theme::Theme::Hacker {
                    ui.visuals().panel_fill
                } else {
                    Color32::WHITE
                };
                icons::draw(
                    &p,
                    &e.etype,
                    &glyph,
                    r.rect.center(),
                    20.0,
                    col,
                    detail,
                    false,
                );
            } else {
                p.circle_filled(r.rect.center(), 10.0, col);
            }
            ui.heading(&tname);
        });
        if let Some(n) = self.graph.shared(self.settings.shared_min).get(&id) {
            egui::Frame::group(ui.style())
                .stroke(Stroke::new(1.0_f32, theme::WARN))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(shared_hint(*n));
                });
        }
        let attach = self.file_section(ui, &mut e);
        let mut goto: Option<Id> = None;
        egui::Grid::new("details")
            .num_columns(2)
            .spacing([8.0, 5.0])
            .show(ui, |ui| {
                ui.label("Type");
                egui::ComboBox::from_id_salt("etype")
                    .selected_text(&tname)
                    .width(200.0)
                    .show_ui(ui, |ui| {
                        for t in &self.types {
                            ui.selectable_value(&mut e.etype, t.id.clone(), &t.name);
                        }
                    });
                ui.end_row();
                ui.label("Value");
                let r =
                    ui.add(egui::TextEdit::singleline(&mut e.value).desired_width(f32::INFINITY));
                if self.focus_value {
                    r.request_focus();
                    self.focus_value = false;
                }
                ui.end_row();
                ui.label("Weight");
                ui.add(egui::DragValue::new(&mut e.weight).range(-1000..=1000));
                ui.end_row();
                ui.label("Pinned");
                ui.checkbox(&mut e.pinned, "fixed in layouts");
                ui.end_row();
                ui.label("Bookmark");
                ui.horizontal(|ui| {
                    if ui.selectable_label(e.bookmark.is_none(), "none").clicked() {
                        e.bookmark = None;
                    }
                    for (i, (name, c)) in BOOKMARKS.iter().enumerate() {
                        if dot_button(ui, c32(*c), e.bookmark == Some(i))
                            .on_hover_text(*name)
                            .clicked()
                        {
                            e.bookmark = Some(i);
                        }
                    }
                });
                ui.end_row();
                ui.label("Created");
                ui.label(RichText::new(&e.created).weak());
                ui.end_row();
            });
        ui.separator();
        egui::CollapsingHeader::new(format!("Properties ({})", e.props.len()))
            .default_open(true)
            .show(ui, |ui| {
                let mut remove = None;
                // fixed widths: text boxes inside a grid otherwise shrink to a few characters
                let vw = (ui.available_width() - 150.0).clamp(120.0, 420.0);
                egui::Grid::new("props")
                    .num_columns(3)
                    .striped(true)
                    .spacing([6.0, 3.0])
                    .show(ui, |ui| {
                        let keys: Vec<String> = e.props.keys().cloned().collect();
                        for k in keys {
                            ui.label(RichText::new(&k).strong());
                            let mut v = e.props[&k].clone();
                            if ui
                                .add_sized([vw, 20.0], egui::TextEdit::singleline(&mut v))
                                .changed()
                            {
                                e.props.insert(k.clone(), v);
                            }
                            if ui
                                .small_button("x")
                                .on_hover_text("Remove property")
                                .clicked()
                            {
                                remove = Some(k.clone());
                            }
                            ui.end_row();
                        }
                        ui.add_sized(
                            [90.0, 20.0],
                            egui::TextEdit::singleline(&mut self.new_prop_k).hint_text("name"),
                        );
                        ui.add_sized(
                            [vw, 20.0],
                            egui::TextEdit::singleline(&mut self.new_prop_v).hint_text("value"),
                        );
                        if ui.small_button("Add").clicked() && !self.new_prop_k.trim().is_empty() {
                            e.props.insert(
                                self.new_prop_k.trim().to_string(),
                                self.new_prop_v.clone(),
                            );
                            self.new_prop_k.clear();
                            self.new_prop_v.clear();
                        }
                        ui.end_row();
                    });
                if let Some(k) = remove {
                    e.props.remove(&k);
                }
            });
        egui::CollapsingHeader::new("Notes")
            .default_open(true)
            .show(ui, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut e.notes)
                        .desired_rows(4)
                        .desired_width(f32::INFINITY)
                        .hint_text("Analyst notes…"),
                );
            });
        egui::CollapsingHeader::new(format!("Attachments ({})", e.attachments.len())).show(
            ui,
            |ui| {
                let mut remove = None;
                for (i, a) in e.attachments.iter().enumerate() {
                    ui.horizontal(|ui| {
                        if ui.small_button("Open").clicked() {
                            let _ = open::that(a);
                        }
                        if ui.small_button("x").clicked() {
                            remove = Some(i);
                        }
                        ui.label(truncate(a, 40)).on_hover_text(a);
                    });
                }
                if let Some(i) = remove {
                    e.attachments.remove(i);
                }
                if ui.button("Attach file…").clicked() {
                    if let Some(p) = rfd::FileDialog::new().pick_file() {
                        e.attachments.push(p.display().to_string());
                    }
                }
            },
        );
        egui::CollapsingHeader::new("Links")
            .default_open(true)
            .show(ui, |ui| {
                let mut inc: Vec<(Id, String, String)> = vec![];
                let mut out: Vec<(Id, String, String)> = vec![];
                for l in self.graph.links.values() {
                    if l.to == id {
                        inc.push((l.from, l.label.clone(), l.sources_text()));
                    }
                    if l.from == id {
                        out.push((l.to, l.label.clone(), l.sources_text()));
                    }
                }
                ui.label(RichText::new(format!("Incoming ({})", inc.len())).strong());
                for (o, label, sources) in inc.iter().take(200) {
                    if let Some(oe) = self.graph.entities.get(o) {
                        if ui
                            .link(format!("<- {}  [{}]", truncate(&oe.value, 40), label))
                            .on_hover_text(sources)
                            .clicked()
                        {
                            goto = Some(*o);
                        }
                    }
                }
                ui.label(RichText::new(format!("Outgoing ({})", out.len())).strong());
                for (o, label, sources) in out.iter().take(200) {
                    if let Some(oe) = self.graph.entities.get(o) {
                        if ui
                            .link(format!("-> {}  [{}]", truncate(&oe.value, 40), label))
                            .on_hover_text(sources)
                            .clicked()
                        {
                            goto = Some(*o);
                        }
                    }
                }
            });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui.button("Open in browser").clicked() {
                let _ = open::that(browser_url(&e));
            }
            if ui.button("Copy value").clicked() {
                ui.ctx().copy_text(e.value.clone());
            }
        });

        if e != orig {
            if !self.editing {
                self.snapshot();
                self.editing = true;
            }
            self.graph.entities.insert(id, e);
            self.dirty = true;
        } else if !ui.ctx().wants_keyboard_input() && !ui.input(|i| i.pointer.any_down()) {
            self.editing = false;
        }
        if let Some(g) = goto {
            self.selected = HashSet::from([g]);
            self.center_on(g);
        }
        if let Some(files) = attach {
            self.add_files(files, None, vec![id]);
        }
    }

    /// Preview and actions for an entity's file, a person's photo, and "Attach files".
    /// Returns files the user picked to attach (added after the entity edits are saved).
    fn file_section(&mut self, ui: &mut egui::Ui, e: &mut Entity) -> Option<Vec<PathBuf>> {
        let graph_path = self.path.clone();
        let ctx = ui.ctx().clone();
        let mut attach = None;
        if let Some(stored) = e.props.get(media::FILE).cloned() {
            let found = self.thumbs.resolve(&stored, graph_path.as_deref());
            let mut replace: Option<PathBuf> = None;
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_width(ui.available_width());
                match &found {
                    Some(p) => {
                        if let Some(tex) = self.thumbs.get(&ctx, p) {
                            let w = ui.available_width().min(330.0);
                            ui.add(
                                egui::Image::from_texture(egui::load::SizedTexture::from_handle(
                                    &tex,
                                ))
                                .max_width(w)
                                .max_height(260.0)
                                .corner_radius(4),
                            );
                        } else if media::can_preview(p) {
                            ui.spinner();
                        }
                        let name = p
                            .file_name()
                            .map(|f| f.to_string_lossy().to_string())
                            .unwrap_or_default();
                        ui.label(RichText::new(name).strong())
                            .on_hover_text(p.display().to_string());
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .button("Open")
                                .on_hover_text("Open with the default app")
                                .clicked()
                            {
                                let _ = open::that(p);
                            }
                            if ui.button("Show in folder").clicked() {
                                media::show_in_folder(p);
                            }
                            if ui
                                .button("Replace…")
                                .on_hover_text("Point this entity at another file")
                                .clicked()
                            {
                                replace = rfd::FileDialog::new().pick_file();
                            }
                        });
                    }
                    None => {
                        ui.colored_label(theme::ERR, "File not found");
                        ui.label(RichText::new(&stored).small().weak());
                        if ui.button("Locate file…").clicked() {
                            replace = rfd::FileDialog::new().pick_file();
                        }
                    }
                }
            });
            if let Some(np) = replace {
                if let Some(old) = &found {
                    self.thumbs.forget(old);
                }
                self.thumbs.forget(&np);
                e.props.extend(media::file_props(&np));
            }
        }
        if e.etype == "Person" {
            let mut choose = false;
            let mut clear = false;
            ui.horizontal(|ui| {
                let photo = e
                    .props
                    .get(media::PHOTO)
                    .and_then(|s| self.thumbs.resolve(s, graph_path.as_deref()))
                    .and_then(|p| self.thumbs.get(&ctx, &p));
                if let Some(tex) = photo {
                    // centre-crop to a square so the round photo is not stretched
                    let [w, h] = tex.size();
                    let (w, h) = (w.max(1) as f32, h.max(1) as f32);
                    let uv = if w > h {
                        let d = (1.0 - h / w) / 2.0;
                        Rect::from_min_max(Pos2::new(d, 0.0), Pos2::new(1.0 - d, 1.0))
                    } else {
                        let d = (1.0 - w / h) / 2.0;
                        Rect::from_min_max(Pos2::new(0.0, d), Pos2::new(1.0, 1.0 - d))
                    };
                    ui.add(
                        egui::Image::from_texture(egui::load::SizedTexture::from_handle(&tex))
                            .uv(uv)
                            .fit_to_exact_size(vec2(72.0, 72.0))
                            .corner_radius(36),
                    );
                } else if e.props.contains_key(media::PHOTO) {
                    ui.colored_label(theme::ERR, "Photo not found");
                }
                ui.vertical(|ui| {
                    ui.label(RichText::new("Photo").strong());
                    choose = ui.button("Choose photo…").clicked();
                    if e.props.contains_key(media::PHOTO) {
                        clear = ui.button("Remove photo").clicked();
                    }
                });
            });
            if choose {
                if let Some(p) = rfd::FileDialog::new()
                    .add_filter(
                        "Images",
                        &["png", "jpg", "jpeg", "jfif", "bmp", "gif", "webp"],
                    )
                    .pick_file()
                {
                    self.thumbs.forget(&p);
                    e.props.insert(media::PHOTO.into(), p.display().to_string());
                }
            }
            if clear {
                e.props.remove(media::PHOTO);
            }
        }
        if e.etype == "SocialProfile" {
            let url = e
                .props
                .get("url")
                .cloned()
                .filter(|u| !u.is_empty())
                .or_else(|| e.value.starts_with("http").then(|| e.value.clone()));
            let plat = e
                .props
                .get("platform")
                .and_then(|p| social::by_name(p))
                .or_else(|| social::by_url(&e.value));
            ui.horizontal(|ui| {
                if let Some(p) = plat {
                    let (rect, _) = ui.allocate_exact_size(vec2(26.0, 20.0), Sense::hover());
                    ui.painter()
                        .rect_filled(rect, CornerRadius::same(4), social::color(p));
                    ui.painter().text(
                        rect.center(),
                        Align2::CENTER_CENTER,
                        p.short,
                        FontId::proportional(11.0),
                        Color32::WHITE,
                    );
                    ui.label(RichText::new(p.name).strong());
                }
                if let Some(u) = e.props.get("username") {
                    ui.label(RichText::new(format!("@{u}")).weak());
                }
                if let Some(u) = &url {
                    if ui
                        .button("Open profile")
                        .on_hover_text(u.as_str())
                        .clicked()
                    {
                        let _ = open::that(u);
                    }
                }
            });
        }
        if e.etype == "Person" {
            let profiles: Vec<(String, String, Option<String>)> = self
                .graph
                .links
                .values()
                .filter(|l| l.from == e.id)
                .filter_map(|l| self.graph.entities.get(&l.to))
                .filter(|t| t.etype == "SocialProfile")
                .map(|t| {
                    let plat = t.props.get("platform").cloned().unwrap_or_default();
                    let url = t
                        .props
                        .get("url")
                        .cloned()
                        .filter(|u| !u.is_empty())
                        .or_else(|| t.value.starts_with("http").then(|| t.value.clone()));
                    (plat, t.value.clone(), url)
                })
                .collect();
            ui.label(RichText::new(format!("Social media ({})", profiles.len())).strong());
            for (plat, value, url) in &profiles {
                ui.horizontal(|ui| {
                    let p = social::by_name(plat).or_else(|| social::by_url(value));
                    let (rect, _) = ui.allocate_exact_size(vec2(22.0, 16.0), Sense::hover());
                    let (c, short) = p
                        .map(|p| (social::color(p), p.short))
                        .unwrap_or((Color32::GRAY, "?"));
                    ui.painter().rect_filled(rect, CornerRadius::same(3), c);
                    ui.painter().text(
                        rect.center(),
                        Align2::CENTER_CENTER,
                        short,
                        FontId::proportional(10.0),
                        Color32::WHITE,
                    );
                    if let Some(u) = url {
                        if ui
                            .link(truncate(value, 42))
                            .on_hover_text("Open in browser")
                            .clicked()
                        {
                            let _ = open::that(u);
                        }
                    } else {
                        ui.label(truncate(value, 42));
                    }
                });
            }
            if ui
                .button("Add social media…")
                .on_hover_text("LinkedIn, Instagram, Facebook, X, TikTok and more")
                .clicked()
            {
                self.open_social_picker(ui.ctx());
            }
        }
        if !e.props.contains_key(media::FILE)
            && ui
                .button("Attach files…")
                .on_hover_text("Add documents, images or videos linked to this entity")
                .clicked()
        {
            attach = rfd::FileDialog::new().pick_files();
        }
        ui.separator();
        attach
    }

    fn multi_details(&mut self, ui: &mut egui::Ui, sel: &[Id]) {
        ui.heading(format!("{} entities selected", sel.len()));
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        for id in sel {
            *counts
                .entry(self.graph.entities[id].etype.clone())
                .or_default() += 1;
        }
        let mut pick = None;
        egui::Grid::new("multi").striped(true).show(ui, |ui| {
            for (t, n) in &counts {
                ui.label(self.type_info(t).2);
                ui.label(n.to_string());
                if ui.small_button("only these").clicked() {
                    pick = Some(t.clone());
                }
                ui.end_row();
            }
        });
        if let Some(t) = pick {
            let g = &self.graph;
            self.selected
                .retain(|i| g.entities.get(i).map(|e| e.etype == t).unwrap_or(false));
        }
        ui.separator();
        ui.horizontal(|ui| {
            ui.label("Bookmark:");
            if ui.small_button("none").clicked() {
                self.set_bookmark(None);
            }
            for (i, (name, c)) in BOOKMARKS.iter().enumerate() {
                if dot_button(ui, c32(*c), false)
                    .on_hover_text(*name)
                    .clicked()
                {
                    self.set_bookmark(Some(i));
                }
            }
        });
        ui.horizontal(|ui| {
            if ui.button("Merge into first").clicked() {
                self.merge_selected();
            }
            if ui.button("Link first -> others").clicked() {
                self.link_selected();
            }
            if ui.button("Copy values").clicked() {
                self.copy_values();
            }
        });
        if ui
            .button(RichText::new("Delete selected").color(Color32::from_rgb(230, 90, 90)))
            .clicked()
        {
            self.delete_selected();
        }
        ui.separator();
        for id in sel.iter().take(300) {
            let e = &self.graph.entities[id];
            ui.label(format!(
                "{}  ·  {}",
                self.type_info(&e.etype).2,
                truncate(&e.value, 50)
            ));
        }
    }

    fn link_details(&mut self, ui: &mut egui::Ui, lid: Id) {
        let Some(orig) = self.graph.links.get(&lid).cloned() else {
            self.sel_link = None;
            return;
        };
        let mut l = orig.clone();
        let from = self
            .graph
            .entities
            .get(&l.from)
            .map(|e| e.value.clone())
            .unwrap_or_default();
        let to = self
            .graph
            .entities
            .get(&l.to)
            .map(|e| e.value.clone())
            .unwrap_or_default();
        ui.heading("Link");
        ui.label(format!(
            "{}  ->  {}",
            truncate(&from, 30),
            truncate(&to, 30)
        ));
        egui::Grid::new("link").num_columns(2).show(ui, |ui| {
            ui.label("Label");
            ui.text_edit_singleline(&mut l.label);
            ui.end_row();
            ui.label("Thickness");
            ui.add(egui::Slider::new(&mut l.thickness, 0.5..=8.0));
            ui.end_row();
            ui.label("Colour");
            ui.horizontal(|ui| {
                let mut custom = l.color.is_some();
                if ui.checkbox(&mut custom, "custom").changed() {
                    l.color = if custom { Some([90, 170, 255]) } else { None };
                }
                if let Some(c) = l.color.as_mut() {
                    ui.color_edit_button_srgb(c);
                }
            });
            ui.end_row();
            ui.label("Style");
            ui.checkbox(&mut l.manual, "dashed (manual link)");
            ui.end_row();
        });
        ui.add_space(4.0);
        ui.label(RichText::new("Where it came from").strong());
        if l.sources.is_empty() {
            ui.label(
                RichText::new("Not recorded. The link was made by an older version of mThreads or by another program.")
                    .weak(),
            );
        }
        for s in &l.sources {
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(&s.name).strong());
                let via = if s.via.is_empty() {
                    String::new()
                } else {
                    format!("From {}", s.via)
                };
                for line in [&s.label, &via, &s.when(), &s.observed] {
                    if !line.is_empty() {
                        let mut c = line.chars();
                        let first = c.next().unwrap_or_default().to_uppercase();
                        ui.label(format!("{first}{}", c.as_str()));
                    }
                }
            });
        }
        ui.add_space(4.0);
        if ui.button("Reverse direction").clicked() {
            std::mem::swap(&mut l.from, &mut l.to);
        }
        if ui
            .button(RichText::new("Delete link").color(Color32::from_rgb(230, 90, 90)))
            .clicked()
        {
            self.snapshot();
            self.graph.links.remove(&lid);
            self.sel_link = None;
            return;
        }
        if l != orig {
            if !self.editing {
                self.snapshot();
                self.editing = true;
            }
            self.graph.links.insert(lid, l);
        } else if !ui.ctx().wants_keyboard_input() && !ui.input(|i| i.pointer.any_down()) {
            self.editing = false;
        }
    }

    fn run_ui(&mut self, ui: &mut egui::Ui) {
        let types: HashSet<String> = self
            .selected
            .iter()
            .filter_map(|i| self.graph.entities.get(i))
            .map(|e| e.etype.clone())
            .collect();
        if types.is_empty() {
            ui.label("Select one or more entities to see the transforms you can run on them.");
            return;
        }
        ui.add(
            egui::TextEdit::singleline(&mut self.run_filter)
                .hint_text("filter transforms")
                .desired_width(f32::INFINITY),
        );
        let f = self.run_filter.to_lowercase();
        let mut cats: BTreeMap<String, Vec<&TransformInfo>> = BTreeMap::new();
        for t in &self.reg {
            if types.iter().any(|ty| t.accepts(ty))
                && (f.is_empty()
                    || t.name.to_lowercase().contains(&f)
                    || t.category.to_lowercase().contains(&f))
            {
                cats.entry(t.category.clone()).or_default().push(t);
            }
        }
        let mut run: Option<Vec<String>> = None;
        let mut run_m: Option<usize> = None;
        for (cat, list) in &cats {
            egui::CollapsingHeader::new(
                RichText::new(format!("{} ({})", cat, list.len())).strong(),
            )
            .default_open(true)
            .show(ui, |ui| {
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new("Run all").small().color(theme::accent_soft()),
                        )
                        .frame(false),
                    )
                    .clicked()
                {
                    run = Some(
                        list.iter()
                            .filter(|t| {
                                t.key
                                    .map(|k| !self.settings.key(k).trim().is_empty())
                                    .unwrap_or(true)
                            })
                            .map(|t| t.id.clone())
                            .collect(),
                    );
                }
                for t in list {
                    let missing = t
                        .key
                        .map(|k| self.settings.key(k).trim().is_empty())
                        .unwrap_or(false);
                    let txt = if missing {
                        RichText::new(format!("{}  (needs key)", t.name))
                    } else {
                        RichText::new(&t.name)
                    };
                    if theme::run_row(ui, txt, !missing)
                        .on_hover_text(format!(
                            "{}\nInputs: {}\nid: {}",
                            t.desc,
                            t.inputs.join(", "),
                            t.id
                        ))
                        .clicked()
                    {
                        run = Some(vec![t.id.clone()]);
                    }
                }
            });
        }
        ui.separator();
        egui::CollapsingHeader::new(RichText::new("Machines").strong())
            .default_open(true)
            .show(ui, |ui| {
                for (i, m) in self.machines.iter().enumerate() {
                    if theme::run_row(ui, RichText::new(&m.name), true)
                        .on_hover_text(&m.description)
                        .clicked()
                    {
                        run_m = Some(i);
                    }
                }
            });
        if let Some(r) = run {
            self.run_transforms(&r);
        }
        if let Some(i) = run_m {
            self.run_machine(i);
        }
    }

    fn overview_ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Graph overview");
        ui.label(format!(
            "{} entities, {} links",
            self.graph.entities.len(),
            self.graph.links.len()
        ));
        let bm = self
            .graph
            .entities
            .values()
            .filter(|e| e.bookmark.is_some())
            .count();
        ui.label(format!(
            "{} bookmarked, {} with notes",
            bm,
            self.graph
                .entities
                .values()
                .filter(|e| !e.notes.is_empty())
                .count()
        ));
        let mut shared: Vec<(Id, usize)> = self
            .graph
            .shared(self.settings.shared_min)
            .into_iter()
            .collect();
        if !shared.is_empty() {
            ui.label(
                RichText::new(format!("{} possibly shared (listed below)", shared.len()))
                    .color(theme::WARN),
            );
        }
        ui.separator();
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        for e in self.graph.entities.values() {
            *counts.entry(e.etype.clone()).or_default() += 1;
        }
        let mut sel = None;
        let mut toggle = None;
        egui::Grid::new("ov")
            .striped(true)
            .num_columns(4)
            .show(ui, |ui| {
                ui.strong("Type");
                ui.strong("Count");
                ui.strong("");
                ui.strong("Visible");
                ui.end_row();
                for (t, n) in &counts {
                    let (c, _, name) = self.type_info(t);
                    ui.label(RichText::new(name).color(c));
                    ui.label(n.to_string());
                    if ui.small_button("select").clicked() {
                        sel = Some(t.clone());
                    }
                    let mut vis = !self.hidden_types.contains(t);
                    if ui.checkbox(&mut vis, "").changed() {
                        toggle = Some(t.clone());
                    }
                    ui.end_row();
                }
            });
        let mut pick = None;
        if !shared.is_empty() {
            shared.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
            ui.separator();
            ui.label(RichText::new(format!("Shared entities ({})", shared.len())).strong());
            ui.label(RichText::new(io::SHARED_NOTE).weak());
            for (id, n) in shared.iter().take(100) {
                let e = &self.graph.entities[id];
                let text = format!("{}  ({n})", truncate(&e.value, 40));
                if ui.link(text).on_hover_text(shared_hint(*n)).clicked() {
                    pick = Some(*id);
                }
            }
        }
        if let Some(id) = pick {
            self.selected = HashSet::from([id]);
            self.right = RightTab::Details;
            self.center_on(id);
        }
        if let Some(t) = sel {
            self.select_type(&t);
        }
        if let Some(t) = toggle {
            if !self.hidden_types.remove(&t) {
                self.hidden_types.insert(t);
            }
        }
    }

    fn investigate_ui(&mut self, ui: &mut egui::Ui) {
        let sel = self.sorted_selection();
        let deg = self.graph.degrees();
        let mut rows: Vec<(Id, usize, usize, usize)> = vec![]; // id, distance, links, shared neighbours
        if sel.len() == 1 {
            let focus = sel[0];
            ui.heading("Connection strength");
            ui.label(
                RichText::new(format!(
                    "Entities ranked by closeness to '{}' and shared neighbours.",
                    truncate(&self.graph.entities[&focus].value, 30)
                ))
                .weak(),
            );
            let dist = self.graph.distances(focus);
            let adj = self.graph.adjacency();
            let mine: HashSet<Id> = adj
                .get(&focus)
                .map(|v| v.iter().copied().collect())
                .unwrap_or_default();
            for (id, d) in dist {
                if id == focus {
                    continue;
                }
                let shared = adj
                    .get(&id)
                    .map(|v| v.iter().filter(|x| mine.contains(x)).count())
                    .unwrap_or(0);
                let links = deg.get(&id).map(|x| x.0 + x.1).unwrap_or(0);
                rows.push((id, d, links, shared));
            }
            rows.sort_by_key(|r| (r.1, std::cmp::Reverse(r.3), std::cmp::Reverse(r.2)));
        } else {
            ui.heading("Most connected entities");
            ui.label(
                RichText::new("Select a single entity to rank everything by its connection to it.")
                    .weak(),
            );
            for e in self.graph.entities.values() {
                let links = deg.get(&e.id).map(|x| x.0 + x.1).unwrap_or(0);
                rows.push((e.id, 0, links, 0));
            }
            rows.sort_by_key(|r| std::cmp::Reverse(r.2));
        }
        let mut pick = None;
        egui::Grid::new("inv")
            .striped(true)
            .num_columns(5)
            .show(ui, |ui| {
                ui.strong("Entity");
                ui.strong("Type");
                ui.strong("Hops");
                ui.strong("Links");
                ui.strong("Shared");
                ui.end_row();
                for (id, d, l, s) in rows.iter().take(150) {
                    let e = &self.graph.entities[id];
                    if ui.link(truncate(&e.value, 28)).clicked() {
                        pick = Some(*id);
                    }
                    ui.label(self.type_info(&e.etype).2);
                    ui.label(if sel.len() == 1 {
                        d.to_string()
                    } else {
                        "-".into()
                    });
                    ui.label(l.to_string());
                    ui.label(s.to_string());
                    ui.end_row();
                }
            });
        if let Some(id) = pick {
            self.selected = HashSet::from([id]);
            self.center_on(id);
        }
    }

    fn list_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("Filter");
            ui.add(egui::TextEdit::singleline(&mut self.list_filter).desired_width(260.0));
        });
        let deg = self.graph.degrees();
        let f = self.list_filter.to_lowercase();
        struct Row {
            id: Id,
            ty: String,
            val: String,
            inc: usize,
            out: usize,
            w: i32,
            bm: String,
            props: usize,
        }
        let mut rows: Vec<Row> = self
            .graph
            .entities
            .values()
            .filter(|e| {
                f.is_empty()
                    || e.value.to_lowercase().contains(&f)
                    || e.etype.to_lowercase().contains(&f)
                    || e.props.values().any(|v| v.to_lowercase().contains(&f))
            })
            .map(|e| {
                let (i, o) = deg.get(&e.id).copied().unwrap_or((0, 0));
                Row {
                    id: e.id,
                    ty: self.type_info(&e.etype).2,
                    val: e.value.clone(),
                    inc: i,
                    out: o,
                    w: e.weight,
                    bm: e
                        .bookmark
                        .map(|b| BOOKMARKS[b % 5].0.to_string())
                        .unwrap_or_default(),
                    props: e.props.len(),
                }
            })
            .collect();
        let (col, asc) = self.list_sort;
        rows.sort_by(|a, b| {
            let o = match col {
                0 => {
                    a.ty.cmp(&b.ty)
                        .then(a.val.to_lowercase().cmp(&b.val.to_lowercase()))
                }
                1 => a.val.to_lowercase().cmp(&b.val.to_lowercase()),
                2 => a.inc.cmp(&b.inc),
                3 => a.out.cmp(&b.out),
                4 => a.w.cmp(&b.w),
                5 => a.bm.cmp(&b.bm),
                _ => a.props.cmp(&b.props),
            };
            if asc {
                o
            } else {
                o.reverse()
            }
        });
        ui.label(RichText::new(format!("{} entities", rows.len())).weak());
        let mut sort_click = None;
        let mut clicked: Option<(Id, bool)> = None;
        let ctrl = ui.input(|i| i.modifiers.command);
        let names = ["Type", "Value", "In", "Out", "Weight", "Bookmark", "Props"];
        TableBuilder::new(ui)
            .striped(true)
            .resizable(true)
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
            .column(Column::initial(120.0))
            .column(Column::remainder().at_least(200.0))
            .column(Column::initial(45.0))
            .column(Column::initial(45.0))
            .column(Column::initial(60.0))
            .column(Column::initial(75.0))
            .column(Column::initial(50.0))
            .header(22.0, |mut h| {
                for (i, n) in names.iter().enumerate() {
                    h.col(|ui| {
                        let arrow = if col == i {
                            if asc {
                                " ^"
                            } else {
                                " v"
                            }
                        } else {
                            ""
                        };
                        if ui.button(format!("{}{}", n, arrow)).clicked() {
                            sort_click = Some(i);
                        }
                    });
                }
            })
            .body(|body| {
                body.rows(20.0, rows.len(), |mut row| {
                    let r = &rows[row.index()];
                    let sel = self.selected.contains(&r.id);
                    row.col(|ui| {
                        ui.label(&r.ty);
                    });
                    row.col(|ui| {
                        let resp = ui.selectable_label(sel, truncate(&r.val, 90));
                        if resp.clicked() {
                            clicked = Some((r.id, false));
                        }
                        if resp.double_clicked() {
                            clicked = Some((r.id, true));
                        }
                    });
                    row.col(|ui| {
                        ui.label(r.inc.to_string());
                    });
                    row.col(|ui| {
                        ui.label(r.out.to_string());
                    });
                    row.col(|ui| {
                        ui.label(r.w.to_string());
                    });
                    row.col(|ui| {
                        ui.label(&r.bm);
                    });
                    row.col(|ui| {
                        ui.label(r.props.to_string());
                    });
                });
            });
        if let Some(i) = sort_click {
            self.list_sort = if self.list_sort.0 == i {
                (i, !self.list_sort.1)
            } else {
                (i, true)
            };
        }
        if let Some((id, dbl)) = clicked {
            if ctrl {
                if !self.selected.remove(&id) {
                    self.selected.insert(id);
                }
            } else {
                self.selected = HashSet::from([id]);
            }
            if dbl {
                self.central = CentralTab::Graph;
                self.center_on(id);
            }
        }
    }

    // ---------------- windows ----------------

    fn windows(&mut self, ctx: &egui::Context) {
        self.settings_window(ctx);
        self.tm_window(ctx);
        self.local_window(ctx);
        self.machines_window(ctx);
        self.types_window(ctx);
        self.about_window(ctx);
        self.csv_window(ctx);
        self.text_window(ctx);
        self.password_window(ctx);
    }

    fn password_window(&mut self, ctx: &egui::Context) {
        let Some((path, mut pw)) = self.password_prompt.take() else {
            return;
        };
        let mut open = true;
        let mut go = false;
        egui::Window::new("Password required")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label(format!(
                    "{} is encrypted.",
                    path.file_name()
                        .map(|f| f.to_string_lossy().to_string())
                        .unwrap_or_default()
                ));
                let r = ui.add(
                    egui::TextEdit::singleline(&mut pw)
                        .password(true)
                        .hint_text("password"),
                );
                r.request_focus();
                if (r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                    || ui.button("Open").clicked()
                {
                    go = true;
                }
            });
        if go {
            self.open_path_pw(path, Some(pw));
        } else if open {
            self.password_prompt = Some((path, pw));
        }
    }

    fn settings_window(&mut self, ctx: &egui::Context) {
        let mut open = self.win_settings;
        let mut save = false;
        egui::Window::new("Settings").open(&mut open).default_width(560.0).vscroll(true).show(ctx, |ui| {
            let s = &mut self.settings;
            ui.heading("Transforms");
            egui::Grid::new("set").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                ui.label("DNS-over-HTTPS resolver");
                ui.horizontal(|ui| {
                    egui::ComboBox::from_id_salt("doh").selected_text(s.doh_url.clone()).width(260.0).show_ui(ui, |ui| {
                        ui.selectable_value(&mut s.doh_url, "https://dns.google/resolve".to_string(), "Google");
                        ui.selectable_value(&mut s.doh_url, "https://cloudflare-dns.com/dns-query".to_string(), "Cloudflare");
                        ui.selectable_value(&mut s.doh_url, "https://dns.quad9.net:5053/dns-query".to_string(), "Quad9");
                    });
                });
                ui.end_row();
                ui.label("Max results per transform");
                ui.horizontal(|ui| {
                    for n in [12usize, 50, 256, 1000, 10000] {
                        ui.selectable_value(&mut s.result_limit, n, n.to_string());
                    }
                });
                ui.end_row();
                ui.label("HTTP timeout (s)");
                ui.add(egui::Slider::new(&mut s.timeout_secs, 5..=120));
                ui.end_row();
                ui.label("Parallel transform runs");
                ui.add(egui::Slider::new(&mut s.max_concurrent, 1..=32));
                ui.end_row();
                ui.label("User-Agent");
                ui.add(egui::TextEdit::singleline(&mut s.user_agent).desired_width(320.0));
                ui.end_row();
            });
            ui.separator();
            ui.heading("API keys (optional)");
            ui.label(RichText::new("Keys are stored only in your local settings file. Transforms that need a key are marked '(needs key)'.").weak());
            egui::Grid::new("keys").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                for (label, v) in [
                    ("VirusTotal", &mut s.virustotal_key),
                    ("Shodan", &mut s.shodan_key),
                    ("ipinfo.io token", &mut s.ipinfo_token),
                    ("GitHub token", &mut s.github_token),
                ] {
                    ui.label(label);
                    ui.add(egui::TextEdit::singleline(v).password(true).desired_width(320.0));
                    ui.end_row();
                }
            });
            ui.separator();
            ui.heading("Common subdomain wordlist");
            ui.add(egui::TextEdit::multiline(&mut s.common_subdomains).desired_rows(4).desired_width(f32::INFINITY));
            ui.separator();
            ui.horizontal(|ui| {
                ui.label("Theme");
                for t in theme::Theme::ALL {
                    ui.radio_value(&mut s.theme, t, t.name());
                }
            });
            ui.horizontal(|ui| {
                ui.label("Entity style");
                ui.radio_value(&mut s.node_style, NodeStyle::Icons, "Icons");
                ui.radio_value(&mut s.node_style, NodeStyle::Circles, "Circles");
            });
            ui.horizontal(|ui| {
                ui.label("Flag entities as shared from");
                ui.add(egui::DragValue::new(&mut s.shared_min).range(0..=1000));
                ui.label("different entities leading to them (0 = never)");
            });
            ui.checkbox(&mut s.auto_layout, "Re-layout (organic) when transforms finish");
            ui.checkbox(&mut s.lock_layout, "Lock layout: existing entities don't move on auto re-layout");
            ui.label(RichText::new(format!("Settings file: {}", Settings::dir().join("settings.json").display())).small().weak());
            ui.add_space(6.0);
            if ui.button(RichText::new("Save settings").strong()).clicked() {
                save = true;
            }
        });
        self.win_settings = open;
        if save {
            self.apply_settings();
        }
    }

    fn tm_window(&mut self, ctx: &egui::Context) {
        let mut open = self.win_tm;
        egui::Window::new("Transform manager")
            .open(&mut open)
            .default_size([820.0, 520.0])
            .show(ctx, |ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.tm_filter)
                        .hint_text("filter by name, category, input type or id"),
                );
                let f = self.tm_filter.to_lowercase();
                ui.label(RichText::new(format!("{} transforms available", self.reg.len())).weak());
                egui::ScrollArea::both().id_salt("tm").show(ui, |ui| {
                    egui::Grid::new("tmg")
                        .striped(true)
                        .num_columns(5)
                        .spacing([12.0, 4.0])
                        .show(ui, |ui| {
                            ui.strong("Transform");
                            ui.strong("Category");
                            ui.strong("Input types");
                            ui.strong("Status");
                            ui.strong("Id");
                            ui.end_row();
                            for t in &self.reg {
                                let hay = format!(
                                    "{} {} {} {}",
                                    t.name,
                                    t.category,
                                    t.inputs.join(" "),
                                    t.id
                                )
                                .to_lowercase();
                                if !f.is_empty() && !hay.contains(&f) {
                                    continue;
                                }
                                ui.label(&t.name).on_hover_text(&t.desc);
                                ui.label(&t.category);
                                ui.label(
                                    t.inputs
                                        .iter()
                                        .map(|i| {
                                            if i == "*" {
                                                "any".to_string()
                                            } else {
                                                i.clone()
                                            }
                                        })
                                        .collect::<Vec<_>>()
                                        .join(", "),
                                );
                                match t.key {
                                    Some(k) if self.settings.key(k).trim().is_empty() => ui.label(
                                        RichText::new(format!("needs {} key", k))
                                            .color(Color32::from_rgb(230, 160, 60)),
                                    ),
                                    Some(_) => ui.label(
                                        RichText::new("key set")
                                            .color(Color32::from_rgb(80, 200, 120)),
                                    ),
                                    None => ui.label("ready"),
                                };
                                if ui
                                    .small_button(&t.id)
                                    .on_hover_text("copy id (for machines)")
                                    .clicked()
                                {
                                    ui.ctx().copy_text(t.id.clone());
                                }
                                ui.end_row();
                            }
                        });
                });
            });
        self.win_tm = open;
    }

    fn local_window(&mut self, ctx: &egui::Context) {
        let mut open = self.win_local;
        let mut save = false;
        egui::Window::new("Local transforms").open(&mut open).default_width(640.0).vscroll(true).show(ctx, |ui| {
            ui.label("Run your own programs or scripts as transforms (Python, PowerShell, bash, anything).");
            ui.label(RichText::new(
                "Arguments may use {value}, {type} and {props}. The entity is also passed in the env vars MTHREADS_VALUE, MTHREADS_TYPE, MTHREADS_PROPS.\nPrint one result per line:  Type|Value|Link label   or a JSON object {\"type\":..,\"value\":..,\"label\":..,\"props\":{..}}.",
            )
            .small()
            .weak());
            ui.separator();
            let mut remove = None;
            for (i, lt) in self.settings.local_transforms.iter_mut().enumerate() {
                ui.push_id(i, |ui| {
                    ui.group(|ui| {
                        egui::Grid::new("lt").num_columns(2).show(ui, |ui| {
                            ui.label("Name");
                            ui.text_edit_singleline(&mut lt.name);
                            ui.end_row();
                            ui.label("Category");
                            ui.text_edit_singleline(&mut lt.category);
                            ui.end_row();
                            ui.label("Command");
                            ui.text_edit_singleline(&mut lt.command);
                            ui.end_row();
                            ui.label("Arguments");
                            ui.text_edit_singleline(&mut lt.args);
                            ui.end_row();
                            ui.label("Input types");
                            ui.text_edit_singleline(&mut lt.inputs).on_hover_text("comma-separated type ids, or * for any");
                            ui.end_row();
                            ui.label("Timeout (s)");
                            ui.add(egui::DragValue::new(&mut lt.timeout_secs).range(0..=3600));
                            ui.end_row();
                        });
                        if ui.small_button("Remove").clicked() {
                            remove = Some(i);
                        }
                    });
                });
            }
            if let Some(i) = remove {
                self.settings.local_transforms.remove(i);
            }
            ui.horizontal(|ui| {
                if ui.button("Add local transform").clicked() {
                    let (cmd, args) = if cfg!(windows) {
                        ("powershell", "-NoProfile -Command \"Write-Output ('Phrase|' + '{value}'.ToUpper() + '|Uppercased')\"")
                    } else {
                        ("sh", "-c \"echo Phrase\\|$(echo '{value}' | tr a-z A-Z)\\|Uppercased\"")
                    };
                    self.settings.local_transforms.push(LocalTransform {
                        name: "Example: uppercase".into(),
                        category: "Local".into(),
                        command: cmd.into(),
                        args: args.into(),
                        inputs: "*".into(),
                        timeout_secs: 30,
                    });
                }
                if ui.button(RichText::new("Save & reload").strong()).clicked() {
                    save = true;
                }
            });
        });
        self.win_local = open;
        if save {
            self.apply_settings();
        }
    }

    fn machines_window(&mut self, ctx: &egui::Context) {
        let mut open = self.win_machines;
        let mut save = false;
        let mut copy_builtin: Option<Machine> = None;
        egui::Window::new("Machines").open(&mut open).default_width(680.0).vscroll(true).show(ctx, |ui| {
            ui.label("A machine runs steps in order. Each step lists transform ids (comma-separated); each transform runs on every entity found so far that it accepts. One step per line.");
            ui.label(RichText::new("Find transform ids in Transforms > Transform manager (click an id to copy it).").small().weak());
            ui.separator();
            ui.heading("Built-in");
            for m in machines::builtin() {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&m.name).strong()).on_hover_text(machines::steps_text(&m));
                    ui.label(RichText::new(&m.description).weak());
                    if ui.small_button("copy to custom").clicked() {
                        copy_builtin = Some(m.clone());
                    }
                });
            }
            ui.separator();
            ui.heading("Custom");
            let mut remove = None;
            for (i, b) in self.machine_bufs.iter_mut().enumerate() {
                ui.push_id(i, |ui| {
                    ui.group(|ui| {
                        ui.horizontal(|ui| {
                            ui.label("Name");
                            ui.text_edit_singleline(&mut b.name);
                            if ui.small_button("Remove").clicked() {
                                remove = Some(i);
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label("Description");
                            ui.text_edit_singleline(&mut b.description);
                        });
                        ui.label("Steps (one per line):");
                        ui.add(egui::TextEdit::multiline(&mut b.steps).code_editor().desired_rows(4).desired_width(f32::INFINITY));
                    });
                });
            }
            if let Some(i) = remove {
                self.machine_bufs.remove(i);
            }
            ui.horizontal(|ui| {
                if ui.button("New machine").clicked() {
                    self.machine_bufs.push(MachineBuf { name: "My machine".into(), description: String::new(), steps: "dns.to_ip, dns.to_mx\nnet.routing".into() });
                }
                if ui.button(RichText::new("Save machines").strong()).clicked() {
                    save = true;
                }
            });
        });
        if let Some(m) = copy_builtin {
            self.machine_bufs.push(MachineBuf {
                name: format!("{} (copy)", m.name),
                description: m.description.clone(),
                steps: machines::steps_text(&m),
            });
        }
        self.win_machines = open;
        if save {
            let ids: HashSet<String> = self.reg.iter().map(|t| t.id.clone()).collect();
            let mut unknown = vec![];
            self.settings.custom_machines = self
                .machine_bufs
                .iter()
                .filter(|b| !b.name.trim().is_empty())
                .map(|b| {
                    let steps = machines::parse_steps(&b.steps);
                    for s in steps.iter().flatten() {
                        if !ids.contains(s) {
                            unknown.push(s.clone());
                        }
                    }
                    Machine {
                        name: b.name.trim().to_string(),
                        description: b.description.clone(),
                        steps,
                    }
                })
                .collect();
            if !unknown.is_empty() {
                self.push_log(format!(
                    "Warning: unknown transform ids in machines: {}",
                    unknown.join(", ")
                ));
            }
            self.apply_settings();
        }
    }

    fn types_window(&mut self, ctx: &egui::Context) {
        let mut open = self.win_types;
        let mut save = false;
        egui::Window::new("Custom entity types").open(&mut open).default_width(600.0).vscroll(true).show(ctx, |ui| {
            ui.label("Add your own entity types (or override a built-in one by using its id). Local transforms can output them.");
            ui.separator();
            let mut remove = None;
            for (i, t) in self.settings.custom_types.iter_mut().enumerate() {
                ui.push_id(i, |ui| {
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut t.id).hint_text("id").desired_width(100.0));
                        ui.add(egui::TextEdit::singleline(&mut t.name).hint_text("name").desired_width(120.0));
                        ui.add(egui::TextEdit::singleline(&mut t.category).hint_text("category").desired_width(100.0));
                        ui.add(egui::TextEdit::singleline(&mut t.glyph).hint_text("icon text").desired_width(40.0));
                        ui.color_edit_button_srgb(&mut t.color);
                        if ui.small_button("x").clicked() {
                            remove = Some(i);
                        }
                    });
                });
            }
            if let Some(i) = remove {
                self.settings.custom_types.remove(i);
            }
            ui.horizontal(|ui| {
                if ui.button("Add type").clicked() {
                    self.settings.custom_types.push(EntityType {
                        id: "Vehicle".into(),
                        name: "Vehicle".into(),
                        category: "Custom".into(),
                        color: [100, 120, 220],
                        glyph: "VEH".into(),
                        description: String::new(),
                    });
                }
                if ui.button(RichText::new("Save & reload").strong()).clicked() {
                    save = true;
                }
            });
        });
        self.win_types = open;
        if save {
            self.apply_settings();
        }
    }

    fn about_window(&mut self, ctx: &egui::Context) {
        let mut open = self.win_about;
        egui::Window::new("About mThreads").open(&mut open).default_width(520.0).show(ctx, |ui| {
            ui.heading("mThreads - OSINT link analysis");
            ui.label(format!("Version {} · {} transforms · {} machines", env!("CARGO_PKG_VERSION"), self.reg.len(), self.machines.len()));
            ui.separator();
            ui.strong("Mouse");
            ui.label(keys("Click: select · Ctrl/Shift+click: add to selection · Drag empty space: box select\nDrag entity: move · Shift+drag entity->entity: create link\nRight/middle drag: pan · Wheel: zoom · Right-click: context menu\nDouble-click collection: expand it"));
            ui.strong("Keyboard");
            ui.label(keys("Ctrl+N new · Ctrl+O open · Ctrl+S save · Ctrl+Z / Ctrl+Y undo/redo\nCtrl+A select all · Ctrl+C copy values · Ctrl+V paste text as entities\nCtrl+F search · Delete: delete selection"));
            ui.separator();
            ui.label(RichText::new("Public data sources: DNS-over-HTTPS (Google/Cloudflare/Quad9), crt.sh, rdap.org, RIPEstat, ipinfo.io, Shodan InternetDB & CVEDB, archive.org, Gravatar, GitHub, OpenStreetMap Nominatim, Wikipedia, DuckDuckGo, plus optional VirusTotal/Shodan keys. Respect each service's terms and rate limits, and only investigate targets you are authorised to.").small().weak());
        });
        self.win_about = open;
    }

    fn csv_window(&mut self, ctx: &egui::Context) {
        let Some(mut ci) = self.csv_import.take() else {
            return;
        };
        let mut open = true;
        let mut go = false;
        let types = self.types.clone();
        egui::Window::new("Import table").open(&mut open).default_width(640.0).vscroll(true).show(ctx, |ui| {
            ui.label(format!("{} — {} rows", ci.path, ci.rows.len()));
            ui.label(RichText::new("Choose an entity type for each column. Ignored columns become properties of the row's first entity.").weak());
            egui::Grid::new("csvmap").num_columns(3).striped(true).show(ui, |ui| {
                for (i, h) in ci.headers.iter().enumerate() {
                    ui.label(RichText::new(h).strong());
                    let cur = ci.col_types[i].clone();
                    let shown = if cur.is_empty() { "(ignore -> property)".to_string() } else { types.iter().find(|t| t.id == cur).map(|t| t.name.clone()).unwrap_or(cur.clone()) };
                    egui::ComboBox::from_id_salt(("csvcol", i)).selected_text(shown).show_ui(ui, |ui| {
                        ui.selectable_value(&mut ci.col_types[i], String::new(), "(ignore -> property)");
                        for t in &types {
                            ui.selectable_value(&mut ci.col_types[i], t.id.clone(), &t.name);
                        }
                    });
                    ui.label(RichText::new(ci.rows.first().and_then(|r| r.get(i)).map(|s| truncate(s, 30)).unwrap_or_default()).weak());
                    ui.end_row();
                }
            });
            ui.separator();
            ui.label("Links between entities in the same row:");
            ui.radio_value(&mut ci.link_mode, 0, "none");
            ui.radio_value(&mut ci.link_mode, 1, "chain (col1 -> col2 -> col3 …)");
            ui.radio_value(&mut ci.link_mode, 2, "star (first column -> every other column)");
            if ui.button(RichText::new("Import").strong()).clicked() {
                go = true;
            }
        });
        if go {
            self.do_csv_import(ci);
        } else if open {
            self.csv_import = Some(ci);
        }
    }

    fn text_window(&mut self, ctx: &egui::Context) {
        let Some(mut ti) = self.text_import.take() else {
            return;
        };
        let mut open = true;
        let mut go = false;
        let types = self.types.clone();
        let nsel = self.selected.len();
        egui::Window::new("Import text").open(&mut open).default_width(560.0).show(ctx, |ui| {
            ui.label("Paste any text: emails, domains, IPs, URLs, phones, hashes, CVEs, wallets… are detected automatically.");
            ui.add(egui::TextEdit::multiline(&mut ti.text).desired_rows(12).desired_width(f32::INFINITY));
            ui.checkbox(&mut ti.per_line, "Treat every line as one entity of type:");
            ui.add_enabled_ui(ti.per_line, |ui| {
                egui::ComboBox::from_id_salt("ti_type").selected_text(ti.etype.clone()).show_ui(ui, |ui| {
                    for t in &types {
                        ui.selectable_value(&mut ti.etype, t.id.clone(), &t.name);
                    }
                });
            });
            ui.add_enabled(nsel > 0, egui::Checkbox::new(&mut ti.link_to_selected, format!("Link from the {} selected entities", nsel)));
            if ui.button(RichText::new("Import").strong()).clicked() {
                go = true;
            }
        });
        if go {
            let from: Vec<Id> = if ti.link_to_selected {
                self.sorted_selection()
            } else {
                vec![]
            };
            let forced = if ti.per_line {
                Some(ti.etype.as_str())
            } else {
                None
            };
            let n = self.add_from_text(&ti.text, forced, &from);
            self.push_log(format!("Imported {} entities from text", n));
        } else if open {
            self.text_import = Some(ti);
        }
    }
}

impl eframe::App for App {
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        if self.demo.is_some() {
            demo::ignore_mouse(raw);
        }
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_jobs();
        // files dragged from Explorer / the file manager onto the window
        self.thumbs.poll(ctx);
        let (dropped, drop_pos): (Vec<PathBuf>, Option<Pos2>) = ctx.input(|i| {
            (
                i.raw
                    .dropped_files
                    .iter()
                    .filter_map(|f| f.path.clone())
                    .collect(),
                i.pointer.hover_pos(),
            )
        });
        // graph/table files open; documents, images and videos become file entities
        let (imports, files): (Vec<PathBuf>, Vec<PathBuf>) = dropped
            .into_iter()
            .partition(|p| media::is_graph_or_table(p));
        for p in imports {
            self.open_path(p);
        }
        if !files.is_empty() {
            self.drop_files(files, drop_pos);
        }
        // screenshots requested for image/PDF export
        let ppp = ctx.pixels_per_point();
        let shots: Vec<Arc<egui::ColorImage>> = ctx.input(|i| {
            i.raw
                .events
                .iter()
                .filter_map(|e| {
                    if let egui::Event::Screenshot { image, .. } = e {
                        Some(image.clone())
                    } else {
                        None
                    }
                })
                .collect()
        });
        for s in shots {
            if self.pending_shot.is_some() {
                self.handle_screenshot(&s, ppp);
            } else {
                self.demo_frame(&s);
            }
        }
        self.tick_export(ctx);
        self.demo_tick(ctx);
        self.shortcuts(ctx);
        self.menu_bar(ctx);
        egui::TopBottomPanel::bottom("log")
            .resizable(true)
            .default_height(150.0)
            .min_height(60.0)
            .show(ctx, |ui| self.log_ui(ui));
        egui::SidePanel::left("palette")
            .resizable(true)
            .default_width(210.0)
            .show(ctx, |ui| self.palette_ui(ui));
        egui::SidePanel::right("side")
            .resizable(true)
            .default_width(360.0)
            .show(ctx, |ui| self.side_ui(ui));
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().button_padding = vec2(8.0, 3.0);
                ui.spacing_mut().item_spacing.x = 5.0;
                ui.selectable_value(&mut self.central, CentralTab::Graph, "Graph");
                ui.selectable_value(&mut self.central, CentralTab::List, "Entity list");
                if !self.expanded.is_empty() && ui.small_button("re-collapse").clicked() {
                    self.expanded.clear();
                }
            });
            match self.central {
                CentralTab::Graph => self.canvas(ui),
                CentralTab::List => self.list_ui(ui),
            }
        });
        self.windows(ctx);
        let title = format!(
            "mThreads - {}{}",
            self.path
                .as_ref()
                .and_then(|p| p.file_name())
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "Untitled".into()),
            if self.dirty { " *" } else { "" }
        );
        if title != self.last_title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.last_title = title;
        }
        if !self.jobs.running.is_empty() {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
    }
}

/// Shortcut text for labels and hints: "Ctrl+" on Windows and Linux, "⌘" on macOS, where the
/// same shortcuts use the Command key.
fn keys(text: &str) -> String {
    if cfg!(target_os = "macos") {
        text.replace("Ctrl+click", "⌘-click")
            .replace("Ctrl/", "⌘/")
            .replace("Ctrl+", "⌘")
    } else {
        text.to_owned()
    }
}

/// Associate .mthx and .madhu with this executable for the current user.
fn associate(exe: &std::path::Path) -> Result<(), String> {
    let exe_s = exe.display().to_string();
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let open_cmd = format!("\"{}\" \"%1\"", exe_s);
        let icon = format!("\"{}\",0", exe_s);
        let cmds: Vec<Vec<String>> = vec![
            vec![
                "add".into(),
                r"HKCU\Software\Classes\MThreads.Graph".into(),
                "/ve".into(),
                "/d".into(),
                "mThreads graph".into(),
                "/f".into(),
            ],
            vec![
                "add".into(),
                r"HKCU\Software\Classes\MThreads.Graph\DefaultIcon".into(),
                "/ve".into(),
                "/d".into(),
                icon,
                "/f".into(),
            ],
            vec![
                "add".into(),
                r"HKCU\Software\Classes\MThreads.Graph\shell\open\command".into(),
                "/ve".into(),
                "/d".into(),
                open_cmd,
                "/f".into(),
            ],
            vec![
                "add".into(),
                r"HKCU\Software\Classes\.mthx".into(),
                "/ve".into(),
                "/d".into(),
                "MThreads.Graph".into(),
                "/f".into(),
            ],
            vec![
                "add".into(),
                r"HKCU\Software\Classes\.madhu".into(),
                "/ve".into(),
                "/d".into(),
                "MThreads.Graph".into(),
                "/f".into(),
            ],
        ];
        for c in cmds {
            let st = std::process::Command::new("reg")
                .args(&c)
                .creation_flags(0x0800_0000)
                .status()
                .map_err(|e| e.to_string())?;
            if !st.success() {
                return Err(format!("reg {} failed", c[1]));
            }
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let home = std::env::var("HOME").map_err(|_| "HOME not set".to_string())?;
        let base = std::path::PathBuf::from(home).join(".local/share");
        let mime_dir = base.join("mime/packages");
        let app_dir = base.join("applications");
        std::fs::create_dir_all(&mime_dir).map_err(|e| e.to_string())?;
        std::fs::create_dir_all(&app_dir).map_err(|e| e.to_string())?;
        std::fs::write(
            mime_dir.join("mthreads.xml"),
            "<?xml version=\"1.0\"?>\n<mime-info xmlns=\"http://www.freedesktop.org/standards/shared-mime-info\">\n  <mime-type type=\"application/x-mthreads\">\n    <comment>mThreads graph</comment>\n    <glob pattern=\"*.mthx\"/>\n    <glob pattern=\"*.madhu\"/>\n  </mime-type>\n</mime-info>\n",
        )
        .map_err(|e| e.to_string())?;
        std::fs::write(
            app_dir.join("mthreads.desktop"),
            format!("[Desktop Entry]\nType=Application\nName=mThreads\nComment=OSINT link analysis\nExec=\"{}\" %f\nMimeType=application/x-mthreads;\nCategories=Network;Security;\nTerminal=false\n", exe_s),
        )
        .map_err(|e| e.to_string())?;
        let _ = std::process::Command::new("update-mime-database")
            .arg(base.join("mime"))
            .status();
        let _ = std::process::Command::new("update-desktop-database")
            .arg(&app_dir)
            .status();
        let _ = std::process::Command::new("xdg-mime")
            .args(["default", "mthreads.desktop", "application/x-mthreads"])
            .status();
        Ok(())
    }
}

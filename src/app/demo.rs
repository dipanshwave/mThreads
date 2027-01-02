//! Scripted demo used to record the README animation.
//!
//! `mthreads --record-demo <dir>` opens the normal GUI, plays a short
//! investigation (drop a domain, run a machine, see where a link came from and
//! which entity may be shared, add a fictional person with a photo, a document
//! and social profiles, then show the themes) and saves a PNG of the window
//! every 100 ms.
//! CONTRIBUTING.md shows how to turn them into a GIF. The demo uses default settings
//! (Light theme), so your API keys and theme are not used. The person is made
//! up and their photo is a generated cartoon avatar.

use super::*;
use std::time::Instant;

const FRAME_EVERY: Duration = Duration::from_millis(100);
/// Its network has enough addresses leading to it to be flagged as possibly shared.
const SEED: (&str, &str) = ("Domain", "wikipedia.org");
const MACHINE: &str = "Footprint L1 (fast)";
const PERSON: &str = "Jane Doe";
/// Profiles typed into the Social media picker: (platform, what is typed).
const PROFILES: [(&str, &str); 3] = [
    ("LinkedIn", "jane-doe"),
    ("GitHub", "janedoe-dev"),
    ("X / Twitter", "@janedoe"),
];

/// A simple cartoon avatar (not a real person), saved as a PNG for the demo.
fn write_avatar(path: &std::path::Path) {
    let n = 256u32;
    let img = image::RgbImage::from_fn(n, n, |x, y| {
        let (fx, fy) = (x as f32, y as f32);
        let inside = |cx: f32, cy: f32, rx: f32, ry: f32| {
            ((fx - cx) / rx).powi(2) + ((fy - cy) / ry).powi(2) <= 1.0
        };
        if inside(128.0, 104.0, 50.0, 56.0) && fy < 84.0 {
            image::Rgb([74, 48, 36]) // hair
        } else if inside(128.0, 108.0, 46.0, 52.0) {
            image::Rgb([246, 205, 170]) // face
        } else if inside(128.0, 262.0, 100.0, 92.0) {
            image::Rgb([59, 130, 246]) // shirt
        } else {
            let t = fy / n as f32;
            image::Rgb([(198.0 - 40.0 * t) as u8, (226.0 - 30.0 * t) as u8, 255])
            // sky
        }
    });
    let _ = img.save(path);
}

pub struct Demo {
    dir: PathBuf,
    step: u8,
    step_at: Instant,
    last_shot: Instant,
    last_fit: Instant,
    frames: u32,
}

impl Demo {
    pub fn new(dir: PathBuf) -> Self {
        let now = Instant::now();
        Demo {
            dir,
            step: 0,
            step_at: now,
            last_shot: now,
            last_fit: now,
            frames: 0,
        }
    }
}

/// Keep the real mouse out of the recording: hovering would highlight things at random.
pub fn ignore_mouse(raw: &mut egui::RawInput) {
    use egui::Event::*;
    raw.events.retain(|e| {
        !matches!(
            e,
            PointerMoved(_) | MouseMoved(_) | PointerButton { .. } | MouseWheel { .. }
        )
    });
}

impl App {
    /// Advance the script by one UI frame.
    pub(super) fn demo_tick(&mut self, ctx: &egui::Context) {
        let Some(d) = self.demo.as_mut() else {
            return;
        };
        ctx.request_repaint();
        if d.last_shot.elapsed() >= FRAME_EVERY && self.pending_shot.is_none() {
            d.last_shot = Instant::now();
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
        }
        let t = d.step_at.elapsed().as_secs_f32();
        let refit = d.last_fit.elapsed().as_secs_f32() > 0.8;
        let step = d.step;
        let advance = match step {
            // 0: empty workspace for a moment, then drop the seed entity
            0 if t > 1.2 => {
                self.snapshot();
                let (id, _) = self.graph.add_entity(SEED.0, SEED.1, [0.0, 0.0]);
                self.selected = HashSet::from([id]);
                self.right = RightTab::Details;
                self.pan = Vec2::ZERO;
                self.zoom = 1.3;
                self.push_log(format!("Added {} {}", SEED.0, SEED.1));
                true
            }
            // 1: start the machine
            1 if t > 1.5 => {
                if let Some(i) = self.machines.iter().position(|m| m.name == MACHINE) {
                    self.right = RightTab::Run;
                    self.run_machine(i);
                }
                true
            }
            // 2: results stream in; keep the growing graph in view until the jobs finish
            2 => {
                if refit {
                    self.fit_request = true;
                }
                t > 2.0 && self.jobs.running.is_empty()
            }
            // 3: tidy up and fit the final layout
            3 if t > 0.6 => {
                self.selected.clear();
                self.right = RightTab::Overview;
                self.apply_layout(LayoutKind::Organic);
                self.fit_request = true;
                self.show_link_labels = false; // a full graph reads better without them
                true
            }
            // 4: click a link to show where it came from
            4 if t > 1.4 => {
                self.sel_link = self
                    .graph
                    .links
                    .values()
                    .find(|l| l.label == "A record")
                    .map(|l| l.id);
                self.right = RightTab::Details;
                true
            }
            // 5: click the entity flagged as possibly shared
            5 if t > 2.8 => {
                self.sel_link = None;
                let shared = self.graph.shared(self.settings.shared_min);
                self.selected = shared.keys().next().copied().into_iter().collect();
                true
            }
            // 6: add a person beside the graph, with a photo and a CV attached
            6 if t > 2.2 => {
                let dir = self
                    .demo
                    .as_ref()
                    .map(|d| d.dir.join("assets"))
                    .unwrap_or_default();
                let _ = std::fs::create_dir_all(&dir);
                let photo = dir.join("jane-doe.png");
                let cv = dir.join("jane-doe-cv.pdf");
                write_avatar(&photo);
                let _ = std::fs::write(&cv, b"%PDF-1.4\n% mThreads demo document\n");
                let x0 = self
                    .graph
                    .entities
                    .values()
                    .map(|e| e.pos[0])
                    .fold(0.0_f32, f32::min);
                let (id, _) = self.graph.add_entity("Person", PERSON, [x0 - 420.0, 0.0]);
                self.selected = HashSet::from([id]);
                self.add_files(vec![photo, cv], None, vec![id]);
                self.selected = HashSet::from([id]);
                self.right = RightTab::Details;
                self.ribbon_tab = RibbonTab::Investigate;
                self.zoom = 0.85;
                self.center_on(id);
                self.pan.y += 12.0; // room for the profiles above and the files below
                true
            }
            // 7: open the Social media picker
            7 if t > 1.8 => {
                self.open_social_picker(ctx);
                true
            }
            // 8-10: type each profile into the picker and add it
            8..=10 => {
                let (plat, typed) = PROFILES[(step - 8) as usize];
                if let Some(i) = social::PLATFORMS.iter().position(|p| p.name == plat) {
                    self.social_platform = i;
                }
                let n = ((t - 0.4).max(0.0) * 12.0) as usize;
                self.social_input = typed.chars().take(n).collect();
                if n > typed.chars().count() + 6 {
                    let p = &social::PLATFORMS[self.social_platform];
                    if let Some(prof) = social::parse(typed, p) {
                        self.add_social(prof);
                    }
                    self.social_input.clear();
                    true
                } else {
                    false
                }
            }
            // 11: close the picker and look at the person's details
            11 if t > 1.0 => {
                ctx.memory_mut(|m| m.close_popup());
                true
            }
            // 12-14: the same investigation in the Hacker and Dark themes, then the whole graph
            12 if t > 3.0 => {
                self.settings.theme = theme::Theme::Hacker;
                theme::apply(ctx, self.settings.theme);
                true
            }
            13 if t > 2.2 => {
                self.settings.theme = theme::Theme::Dark;
                theme::apply(ctx, self.settings.theme);
                true
            }
            14 if t > 2.2 => {
                self.settings.theme = theme::Theme::Light;
                theme::apply(ctx, self.settings.theme);
                self.selected.clear();
                self.right = RightTab::Overview;
                self.fit_request = true;
                true
            }
            15 if t > 3.0 => {
                let frames = self.demo.as_ref().map(|d| d.frames).unwrap_or(0);
                println!("demo: saved {frames} frames");
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                true
            }
            _ => false,
        };
        if let Some(d) = self.demo.as_mut() {
            if refit && step == 2 {
                d.last_fit = Instant::now();
            }
            if advance {
                d.step += 1;
                d.step_at = Instant::now();
            }
        }
    }

    /// Save one recorded frame (the whole window) on a background thread.
    pub(super) fn demo_frame(&mut self, image: &egui::ColorImage) {
        let Some(d) = self.demo.as_mut() else {
            return;
        };
        let path = d.dir.join(format!("frame_{:05}_s{}.png", d.frames, d.step));
        d.frames += 1;
        let [w, h] = image.size;
        let rgba: Vec<u8> = image.pixels.iter().flat_map(|c| c.to_array()).collect();
        std::thread::spawn(move || {
            if let Some(img) = image::RgbaImage::from_raw(w as u32, h as u32, rgba) {
                let _ = image::DynamicImage::ImageRgba8(img).to_rgb8().save(&path);
            }
        });
    }
}

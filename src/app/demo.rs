//! Scripted demo used to record the README animation.
//!
//! `mthreads --record-demo <dir>` opens the normal GUI, plays a short
//! investigation (drop a domain, run a machine, inspect the result) and saves
//! a PNG of the window every 100 ms. `tools/make_gif.py` turns them into a GIF.
//! The demo uses default settings, so your API keys and theme are not used.

use super::*;
use std::time::Instant;

const FRAME_EVERY: Duration = Duration::from_millis(100);
const SEED: (&str, &str) = ("Domain", "python.org");
const MACHINE: &str = "Footprint L1 (fast)";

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
            // 3: settle and fit the final layout
            3 if t > 0.6 => {
                self.fit_request = true;
                self.show_link_labels = false; // a full graph reads better without them

                true
            }
            // 4: click an IP address to show its properties
            4 if t > 1.6 => {
                let pick = ["IPv4", "Website", "AS"]
                    .iter()
                    .find_map(|ty| self.graph.entities.values().find(|e| &e.etype == ty))
                    .map(|e| e.id);
                if let Some(id) = pick {
                    self.selected = HashSet::from([id]);
                    self.right = RightTab::Details;
                }
                true
            }
            // 5: overview of the investigation
            5 if t > 3.0 => {
                self.right = RightTab::Overview;
                true
            }
            6 if t > 2.5 => {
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

//! Background execution of transforms and machines.

use crate::machines::Machine;
use crate::transforms::{run_one, Ctx, Origin, Out, Snap, TransformInfo};
use eframe::egui;
use std::collections::{BTreeMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Instant;

pub enum Msg {
    Result {
        src: (String, String),
        outs: Vec<Out>,
        origin: Origin,
    },
    Log(String),
    Done(u64),
}

struct Sem {
    m: Mutex<usize>,
    c: Condvar,
    max: usize,
}

impl Sem {
    fn new(max: usize) -> Self {
        Sem {
            m: Mutex::new(0),
            c: Condvar::new(),
            max: max.max(1),
        }
    }
    fn acquire(&self) {
        let mut g = self.m.lock().unwrap();
        while *g >= self.max {
            g = self.c.wait(g).unwrap();
        }
        *g += 1;
    }
    fn release(&self) {
        *self.m.lock().unwrap() -= 1;
        self.c.notify_one();
    }
}

pub struct Job {
    pub label: String,
    pub cancel: Arc<AtomicBool>,
}

pub struct Jobs {
    tx: Sender<Msg>,
    pub rx: Receiver<Msg>,
    pub running: BTreeMap<u64, Job>,
    next: u64,
}

fn exec(ctx: &Ctx, t: &TransformInfo, e: &Snap, tx: &Sender<Msg>) -> Vec<Out> {
    let start = Instant::now();
    match run_one(ctx, t, e) {
        Ok((outs, origin)) => {
            let n = outs
                .iter()
                .filter(|o| !(o.etype == e.etype && o.value.eq_ignore_ascii_case(&e.value)))
                .count();
            let _ = tx.send(Msg::Log(format!(
                "OK  {} on {} '{}': {} result(s) in {:.1}s",
                t.name,
                e.etype,
                e.value,
                n,
                start.elapsed().as_secs_f32()
            )));
            let _ = tx.send(Msg::Result {
                src: (e.etype.clone(), e.value.clone()),
                outs: outs.clone(),
                origin,
            });
            outs
        }
        Err(er) => {
            let _ = tx.send(Msg::Log(format!("ERR {} on '{}': {}", t.name, e.value, er)));
            vec![]
        }
    }
}

impl Jobs {
    pub fn new() -> Self {
        let (tx, rx) = channel();
        Jobs {
            tx,
            rx,
            running: BTreeMap::new(),
            next: 0,
        }
    }

    fn start(&mut self, label: String) -> (u64, Arc<AtomicBool>) {
        self.next += 1;
        let cancel = Arc::new(AtomicBool::new(false));
        self.running.insert(
            self.next,
            Job {
                label,
                cancel: cancel.clone(),
            },
        );
        (self.next, cancel)
    }

    pub fn stop_all(&mut self) {
        for j in self.running.values() {
            j.cancel.store(true, Ordering::SeqCst);
        }
    }

    pub fn run_tasks(
        &mut self,
        ctx: Arc<Ctx>,
        ui: egui::Context,
        tasks: Vec<(TransformInfo, Snap)>,
        label: String,
    ) {
        if tasks.is_empty() {
            return;
        }
        let (id, cancel) = self.start(label);
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let sem = Sem::new(ctx.s.max_concurrent);
            std::thread::scope(|sc| {
                for (t, e) in &tasks {
                    let (sem, ctx, tx, ui, cancel) = (&sem, &ctx, &tx, &ui, &cancel);
                    sc.spawn(move || {
                        sem.acquire();
                        if !cancel.load(Ordering::SeqCst) {
                            exec(ctx, t, e, tx);
                        }
                        sem.release();
                        ui.request_repaint();
                    });
                }
            });
            let _ = tx.send(Msg::Done(id));
            ui.request_repaint();
        });
    }

    pub fn run_machine(
        &mut self,
        ctx: Arc<Ctx>,
        ui: egui::Context,
        m: Machine,
        reg: Vec<TransformInfo>,
        start: Vec<Snap>,
    ) {
        if start.is_empty() {
            return;
        }
        let (id, cancel) = self.start(format!("Machine: {}", m.name));
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let sem = Sem::new(ctx.s.max_concurrent);
            let mut keys: HashSet<(String, String)> = start
                .iter()
                .map(|e| (e.etype.clone(), e.value.to_lowercase()))
                .collect();
            let mut known = start;
            let mut done: HashSet<(String, String, String)> = HashSet::new();
            let _ = tx.send(Msg::Log(format!(
                "> Machine '{}' started on {} entities",
                m.name,
                known.len()
            )));
            for (si, step) in m.steps.iter().enumerate() {
                if cancel.load(Ordering::SeqCst) {
                    break;
                }
                let ts: Vec<&TransformInfo> = step
                    .iter()
                    .filter_map(|id| reg.iter().find(|t| &t.id == id))
                    .collect();
                let mut tasks: Vec<(&TransformInfo, Snap)> = vec![];
                for e in &known {
                    for t in &ts {
                        if t.accepts(&e.etype)
                            && done.insert((t.id.clone(), e.etype.clone(), e.value.to_lowercase()))
                        {
                            tasks.push((*t, e.clone()));
                        }
                    }
                }
                tasks.truncate(500);
                let _ = tx.send(Msg::Log(format!(
                    "  step {}/{}: {} transform runs",
                    si + 1,
                    m.steps.len(),
                    tasks.len()
                )));
                let results: Vec<Vec<Out>> = std::thread::scope(|sc| {
                    let hs: Vec<_> = tasks
                        .iter()
                        .map(|(t, e)| {
                            let (sem, ctx, tx, ui, cancel) = (&sem, &ctx, &tx, &ui, &cancel);
                            sc.spawn(move || {
                                sem.acquire();
                                let r = if cancel.load(Ordering::SeqCst) {
                                    vec![]
                                } else {
                                    exec(ctx, t, e, tx)
                                };
                                sem.release();
                                ui.request_repaint();
                                r
                            })
                        })
                        .collect();
                    hs.into_iter()
                        .map(|h| h.join().unwrap_or_default())
                        .collect()
                });
                for outs in results {
                    for o in outs {
                        if keys.insert((o.etype.clone(), o.value.to_lowercase())) {
                            known.push(Snap {
                                etype: o.etype,
                                value: o.value,
                                props: o.props.into_iter().collect(),
                                notes: String::new(),
                            });
                        }
                    }
                }
            }
            let _ = tx.send(Msg::Log(format!(
                "Done: Machine '{}' finished ({} entities known)",
                m.name,
                known.len()
            )));
            let _ = tx.send(Msg::Done(id));
            ui.request_repaint();
        });
    }
}

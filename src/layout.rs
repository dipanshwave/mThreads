//! Graph layouts. Each takes the ids to arrange and a set of ids that must not move.

use crate::model::{Graph, Id};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::f32::consts::TAU;

fn centroid(g: &Graph, ids: &[Id]) -> [f32; 2] {
    let n = ids.len().max(1) as f32;
    let (mut x, mut y) = (0.0, 0.0);
    for id in ids {
        if let Some(e) = g.entities.get(id) {
            x += e.pos[0];
            y += e.pos[1];
        }
    }
    [x / n, y / n]
}

fn set(g: &mut Graph, id: Id, p: [f32; 2], fixed: &HashSet<Id>) {
    if fixed.contains(&id) {
        return;
    }
    if let Some(e) = g.entities.get_mut(&id) {
        if !e.pinned {
            e.pos = p;
        }
    }
}

/// Force-directed (Fruchterman-Reingold) layout.
pub fn organic(g: &mut Graph, ids: &[Id], fixed: &HashSet<Id>) {
    let n = ids.len();
    if n < 2 {
        return;
    }
    let idx: HashMap<Id, usize> = ids.iter().enumerate().map(|(i, id)| (*id, i)).collect();
    let mut pos: Vec<[f32; 2]> = ids.iter().map(|id| g.entities[id].pos).collect();
    let frozen: Vec<bool> = ids
        .iter()
        .map(|id| fixed.contains(id) || g.entities[id].pinned)
        .collect();
    // spread out coincident points deterministically
    for i in 0..n {
        for j in 0..i {
            if (pos[i][0] - pos[j][0]).abs() < 0.5
                && (pos[i][1] - pos[j][1]).abs() < 0.5
                && !frozen[i]
            {
                let a = i as f32 * 2.399_963;
                pos[i][0] += a.cos() * (20.0 + i as f32);
                pos[i][1] += a.sin() * (20.0 + i as f32);
            }
        }
    }
    let edges: Vec<(usize, usize)> = g
        .links
        .values()
        .filter_map(|l| Some((*idx.get(&l.from)?, *idx.get(&l.to)?)))
        .collect();
    let k = 110.0f32;
    let iters = (40_000_000 / (n * n).max(1)).clamp(30, 300);
    let mut temp = k * (n as f32).sqrt();
    for _ in 0..iters {
        let mut disp = vec![[0.0f32; 2]; n];
        for i in 0..n {
            for j in (i + 1)..n {
                let dx = pos[i][0] - pos[j][0];
                let dy = pos[i][1] - pos[j][1];
                let d = (dx * dx + dy * dy).max(1.0).sqrt();
                let f = k * k / d;
                let (fx, fy) = (dx / d * f, dy / d * f);
                disp[i][0] += fx;
                disp[i][1] += fy;
                disp[j][0] -= fx;
                disp[j][1] -= fy;
            }
        }
        for &(a, b) in &edges {
            let dx = pos[a][0] - pos[b][0];
            let dy = pos[a][1] - pos[b][1];
            let d = (dx * dx + dy * dy).max(1.0).sqrt();
            let f = d * d / k;
            let (fx, fy) = (dx / d * f, dy / d * f);
            disp[a][0] -= fx;
            disp[a][1] -= fy;
            disp[b][0] += fx;
            disp[b][1] += fy;
        }
        let (cx, cy) = {
            let s = pos.iter().fold((0.0, 0.0), |a, p| (a.0 + p[0], a.1 + p[1]));
            (s.0 / n as f32, s.1 / n as f32)
        };
        for i in 0..n {
            disp[i][0] -= (pos[i][0] - cx) * 0.05;
            disp[i][1] -= (pos[i][1] - cy) * 0.05;
            if frozen[i] {
                continue;
            }
            let l = (disp[i][0].powi(2) + disp[i][1].powi(2)).sqrt().max(0.01);
            let m = l.min(temp);
            pos[i][0] += disp[i][0] / l * m;
            pos[i][1] += disp[i][1] / l * m;
        }
        temp = (temp * 0.95).max(2.0);
    }
    for (i, id) in ids.iter().enumerate() {
        set(g, *id, pos[i], fixed);
    }
}

pub fn circular(g: &mut Graph, ids: &[Id], fixed: &HashSet<Id>) {
    let mut v: Vec<Id> = ids.to_vec();
    v.sort_by_key(|id| {
        let e = &g.entities[id];
        (e.etype.clone(), e.value.to_lowercase())
    });
    let c = centroid(g, ids);
    let n = v.len().max(1) as f32;
    let r = (n * 90.0 / TAU).max(150.0);
    for (i, id) in v.iter().enumerate() {
        let a = i as f32 / n * TAU;
        set(g, *id, [c[0] + a.cos() * r, c[1] + a.sin() * r], fixed);
    }
}

/// Top-down tree layout following link direction.
pub fn hierarchical(g: &mut Graph, ids: &[Id], fixed: &HashSet<Id>) {
    let set_ids: HashSet<Id> = ids.iter().copied().collect();
    let mut children: HashMap<Id, Vec<Id>> = HashMap::new();
    let mut indeg: HashMap<Id, usize> = ids.iter().map(|i| (*i, 0)).collect();
    for l in g.links.values() {
        if set_ids.contains(&l.from) && set_ids.contains(&l.to) {
            children.entry(l.from).or_default().push(l.to);
            *indeg.get_mut(&l.to).unwrap() += 1;
        }
    }
    let mut level: HashMap<Id, usize> = HashMap::new();
    let mut order: Vec<Id> = ids.to_vec();
    order.sort_by_key(|id| {
        (
            indeg[id],
            std::cmp::Reverse(children.get(id).map(|c| c.len()).unwrap_or(0)),
        )
    });
    for root in order {
        if level.contains_key(&root) {
            continue;
        }
        level.insert(root, 0);
        let mut q = VecDeque::from([root]);
        while let Some(n) = q.pop_front() {
            let lv = level[&n];
            for c in children.get(&n).cloned().unwrap_or_default() {
                if let std::collections::hash_map::Entry::Vacant(e) = level.entry(c) {
                    e.insert(lv + 1);
                    q.push_back(c);
                }
            }
        }
    }
    let mut rows: BTreeMap<usize, Vec<Id>> = BTreeMap::new();
    for (id, lv) in &level {
        rows.entry(*lv).or_default().push(*id);
    }
    let c = centroid(g, ids);
    let mut xpos: HashMap<Id, f32> = HashMap::new();
    let parents_of = |id: Id| -> Vec<Id> {
        g.links
            .values()
            .filter(|l| l.to == id)
            .map(|l| l.from)
            .collect()
    };
    let mut placed: Vec<(Id, [f32; 2])> = vec![];
    for (lv, row) in rows.iter_mut() {
        // order by average parent x (barycenter), then type/value
        row.sort_by(|a, b| {
            let bx = |id: &Id| {
                let ps: Vec<f32> = parents_of(*id)
                    .iter()
                    .filter_map(|p| xpos.get(p).copied())
                    .collect();
                if ps.is_empty() {
                    0.0
                } else {
                    ps.iter().sum::<f32>() / ps.len() as f32
                }
            };
            bx(a)
                .partial_cmp(&bx(b))
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| {
                    let (ea, eb) = (&g.entities[a], &g.entities[b]);
                    (ea.etype.clone(), ea.value.to_lowercase())
                        .cmp(&(eb.etype.clone(), eb.value.to_lowercase()))
                })
        });
        let w = 120.0;
        let total = (row.len() as f32 - 1.0) * w;
        for (i, id) in row.iter().enumerate() {
            let x = c[0] - total / 2.0 + i as f32 * w;
            xpos.insert(*id, x);
            placed.push((*id, [x, c[1] + *lv as f32 * 150.0]));
        }
    }
    for (id, p) in placed {
        set(g, id, p, fixed);
    }
}

/// Groups entities by type into blocks (grids).
pub fn block(g: &mut Graph, ids: &[Id], fixed: &HashSet<Id>) {
    let mut groups: BTreeMap<String, Vec<Id>> = BTreeMap::new();
    for id in ids {
        groups
            .entry(g.entities[id].etype.clone())
            .or_default()
            .push(*id);
    }
    let c = centroid(g, ids);
    let gap = 100.0;
    let mut x0 = 0.0f32;
    let mut y0 = 0.0f32;
    let mut row_h = 0.0f32;
    let max_w = 2400.0;
    let mut placed = vec![];
    for (_, mut v) in groups {
        v.sort_by_key(|id| g.entities[id].value.to_lowercase());
        let cols = (v.len() as f32).sqrt().ceil().max(1.0) as usize;
        let rows = v.len().div_ceil(cols);
        let bw = cols as f32 * gap;
        let bh = rows as f32 * gap;
        if x0 > 0.0 && x0 + bw > max_w {
            x0 = 0.0;
            y0 += row_h + 120.0;
            row_h = 0.0;
        }
        for (i, id) in v.iter().enumerate() {
            placed.push((
                *id,
                [x0 + (i % cols) as f32 * gap, y0 + (i / cols) as f32 * gap],
            ));
        }
        x0 += bw + 120.0;
        row_h = row_h.max(bh);
    }
    let (mx, my) = placed
        .iter()
        .fold((0.0f32, 0.0f32), |a, (_, p)| (a.0.max(p[0]), a.1.max(p[1])));
    for (id, p) in placed {
        set(
            g,
            id,
            [c[0] + p[0] - mx / 2.0, c[1] + p[1] - my / 2.0],
            fixed,
        );
    }
}

/// Most-connected entities in the centre, less connected on outer rings.
pub fn centrality(g: &mut Graph, ids: &[Id], fixed: &HashSet<Id>) {
    let deg = g.degrees();
    let mut v: Vec<Id> = ids.to_vec();
    v.sort_by_key(|id| std::cmp::Reverse(deg.get(id).map(|d| d.0 + d.1).unwrap_or(0)));
    let c = centroid(g, ids);
    let mut placed = vec![];
    let mut i = 0usize;
    let mut ring = 0usize;
    while i < v.len() {
        if ring == 0 {
            placed.push((v[0], c));
            i += 1;
        } else {
            let r = ring as f32 * 130.0;
            let cap = ((TAU * r) / 100.0).floor().max(1.0) as usize;
            let take = cap.min(v.len() - i);
            for k in 0..take {
                let a = k as f32 / take as f32 * TAU + ring as f32 * 0.4;
                placed.push((v[i + k], [c[0] + a.cos() * r, c[1] + a.sin() * r]));
            }
            i += take;
        }
        ring += 1;
    }
    for (id, p) in placed {
        set(g, id, p, fixed);
    }
}

/// Position new children around their source on a sunflower spiral.
pub fn place_around(g: &mut Graph, src: Id, new_ids: &[Id], existing_children: usize) {
    let Some(sp) = g.entities.get(&src).map(|e| e.pos) else {
        return;
    };
    for (i, id) in new_ids.iter().enumerate() {
        let k = (existing_children + i) as f32;
        let a = k * 2.399_963 + 0.3;
        let r = 150.0 + 30.0 * k.sqrt();
        if let Some(e) = g.entities.get_mut(id) {
            e.pos = [sp[0] + a.cos() * r, sp[1] + a.sin() * r];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> (Graph, Vec<Id>) {
        let mut g = Graph::default();
        let ids: Vec<Id> = (0..12)
            .map(|i| g.add_entity("Phrase", &format!("n{i}"), [0.0, 0.0]).0)
            .collect();
        for i in 1..12 {
            g.add_link(ids[0], ids[i], "", false);
        }
        (g, ids)
    }

    #[test]
    fn every_layout_produces_finite_distinct_positions() {
        type LayoutFn = fn(&mut Graph, &[Id], &HashSet<Id>);
        let layouts: [(&str, LayoutFn); 5] = [
            ("organic", organic),
            ("circular", circular),
            ("hierarchical", hierarchical),
            ("block", block),
            ("centrality", centrality),
        ];
        for (name, f) in layouts {
            let (mut g, ids) = sample();
            f(&mut g, &ids, &HashSet::new());
            let pos: Vec<[f32; 2]> = ids.iter().map(|i| g.entities[i].pos).collect();
            assert!(
                pos.iter().all(|p| p[0].is_finite() && p[1].is_finite()),
                "{name}: non-finite position"
            );
            for i in 0..pos.len() {
                for j in 0..i {
                    let d =
                        ((pos[i][0] - pos[j][0]).powi(2) + (pos[i][1] - pos[j][1]).powi(2)).sqrt();
                    assert!(d > 1.0, "{name}: entities {i} and {j} overlap");
                }
            }
        }
    }

    #[test]
    fn pinned_and_fixed_entities_do_not_move() {
        let (mut g, ids) = sample();
        g.entities.get_mut(&ids[3]).unwrap().pinned = true;
        g.entities.get_mut(&ids[3]).unwrap().pos = [500.0, 500.0];
        let fixed = HashSet::from([ids[4]]);
        let before4 = g.entities[&ids[4]].pos;
        organic(&mut g, &ids, &fixed);
        assert_eq!(g.entities[&ids[3]].pos, [500.0, 500.0]);
        assert_eq!(g.entities[&ids[4]].pos, before4);
    }
}

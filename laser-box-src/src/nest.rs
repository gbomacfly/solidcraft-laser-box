//! DXF-Export auf Platten: Laser-Layouts (als DXF-Text aus `sketch.export_dxf`) lesen,
//! die Teile auf Platten einer gegebenen Größe verteilen (MaxRects) und je Platte DXF schreiben.

use std::fmt::Write;

use crate::geom::{P, p};
use serde_json::{Value, json};

/// Ein Zeichenelement: Linienzug mit Bögen (Bulge je Knoten, Kante zum nächsten Knoten) oder Kreis.
#[derive(Clone, Debug)]
pub enum Item {
    Poly { pts: Vec<(P, f64)>, closed: bool },
    Circle { c: P, r: f64 },
}

#[derive(Clone, Copy, Debug)]
pub struct BBox {
    pub lo: P,
    pub hi: P,
}

impl BBox {
    fn empty() -> BBox {
        BBox { lo: p(f64::MAX, f64::MAX), hi: p(f64::MIN, f64::MIN) }
    }
    fn add(&mut self, q: P) {
        self.lo = p(self.lo.x.min(q.x), self.lo.y.min(q.y));
        self.hi = p(self.hi.x.max(q.x), self.hi.y.max(q.y));
    }
    fn union(&mut self, o: &BBox) {
        self.add(o.lo);
        self.add(o.hi);
    }
    pub fn w(&self) -> f64 {
        self.hi.x - self.lo.x
    }
    pub fn h(&self) -> f64 {
        self.hi.y - self.lo.y
    }
    fn touches(&self, o: &BBox, eps: f64) -> bool {
        self.lo.x <= o.hi.x + eps && o.lo.x <= self.hi.x + eps && self.lo.y <= o.hi.y + eps && o.lo.y <= self.hi.y + eps
    }
}

/// Mittelpunkt, Radius, Start- und Endwinkel eines Bulge-Bogens von a nach b.
fn bulge_arc(a: P, b: P, bulge: f64) -> (P, f64, f64, f64) {
    let th = 4.0 * bulge.atan();
    let chord = b.sub(a);
    let l = chord.len();
    let mid = a.add(b).mul(0.5);
    let n = p(-chord.y, chord.x).mul(1.0 / l);
    let s = (l / 2.0) / (th / 2.0).tan();
    let c = mid.add(n.mul(s));
    let r = l / (2.0 * (th / 2.0).sin().abs());
    let a0 = (a.y - c.y).atan2(a.x - c.x);
    (c, r, a0, th)
}

impl Item {
    pub fn bbox(&self) -> BBox {
        let mut bb = BBox::empty();
        match self {
            Item::Circle { c, r } => {
                bb.add(p(c.x - r, c.y - r));
                bb.add(p(c.x + r, c.y + r));
            }
            Item::Poly { pts, closed } => {
                let n = pts.len();
                for (i, &(q, b)) in pts.iter().enumerate() {
                    bb.add(q);
                    let last = i + 1 == n;
                    if b.abs() < 1e-12 || (last && !closed) {
                        continue;
                    }
                    let nx = pts[(i + 1) % n].0;
                    if nx.dist(q) < 1e-12 {
                        continue;
                    }
                    let (c, r, a0, th) = bulge_arc(q, nx, b);
                    // Extrempunkte (0°, 90°, 180°, 270°), die der Bogen überstreicht
                    for k in 0..4 {
                        let ang = k as f64 * std::f64::consts::FRAC_PI_2;
                        let mut d = if th > 0.0 { ang - a0 } else { a0 - ang };
                        d = d.rem_euclid(std::f64::consts::TAU);
                        if d <= th.abs() {
                            bb.add(p(c.x + r * ang.cos(), c.y + r * ang.sin()));
                        }
                    }
                }
            }
        }
        bb
    }

    /// Drehen (um 90° gegen den Uhrzeigersinn, wenn `rot`) und verschieben.
    fn moved(&self, rot: bool, d: P) -> Item {
        let f = |q: P| {
            let r = if rot { p(-q.y, q.x) } else { q };
            r.add(d)
        };
        match self {
            Item::Circle { c, r } => Item::Circle { c: f(*c), r: *r },
            Item::Poly { pts, closed } => Item::Poly { pts: pts.iter().map(|&(q, b)| (f(q), b)).collect(), closed: *closed },
        }
    }
}

/// Liest LWPOLYLINE, POLYLINE/VERTEX, LINE, ARC und CIRCLE aus dem ENTITIES-Abschnitt.
pub fn parse_dxf(text: &str) -> Result<Vec<Item>, String> {
    let lines: Vec<&str> = text.lines().collect();
    let mut pairs = Vec::with_capacity(lines.len() / 2);
    let mut i = 0;
    while i + 1 < lines.len() {
        let code: i32 = lines[i].trim().parse().map_err(|_| t!(format!("DXF: Zeile {} ist kein Gruppencode", i + 1), format!("DXF: line {} is not a group code", i + 1)))?;
        pairs.push((code, lines[i + 1].trim()));
        i += 2;
    }
    // in ENTITIES springen
    let mut k = 0;
    let mut found = false;
    while k + 1 < pairs.len() {
        if pairs[k] == (0, "SECTION") && pairs[k + 1] == (2, "ENTITIES") {
            k += 2;
            found = true;
            break;
        }
        k += 1;
    }
    if !found {
        k = 0;
    }
    // Entitäten in Gruppen zerlegen
    let mut ents: Vec<(&str, Vec<(i32, &str)>)> = Vec::new();
    while k < pairs.len() {
        let (c, v) = pairs[k];
        if c == 0 {
            if v == "ENDSEC" || v == "EOF" {
                break;
            }
            ents.push((v, Vec::new()));
        } else if let Some(e) = ents.last_mut() {
            e.1.push((c, v));
        }
        k += 1;
    }
    let f = |s: &str| s.parse::<f64>().unwrap_or(0.0);
    let get = |cs: &[(i32, &str)], code: i32| cs.iter().find(|(c, _)| *c == code).map(|(_, v)| f(v)).unwrap_or(0.0);
    let mut items = Vec::new();
    let mut open_poly: Option<(Vec<(P, f64)>, bool)> = None;
    for (typ, cs) in &ents {
        match *typ {
            "LWPOLYLINE" => {
                let closed = (get(cs, 70) as i64) & 1 == 1;
                let mut pts: Vec<(P, f64)> = Vec::new();
                for &(c, v) in cs {
                    match c {
                        10 => pts.push((p(f(v), 0.0), 0.0)),
                        20 => {
                            if let Some(l) = pts.last_mut() {
                                l.0.y = f(v);
                            }
                        }
                        42 => {
                            if let Some(l) = pts.last_mut() {
                                l.1 = f(v);
                            }
                        }
                        _ => {}
                    }
                }
                push_poly(&mut items, pts, closed);
            }
            "POLYLINE" => open_poly = Some((Vec::new(), (get(cs, 70) as i64) & 1 == 1)),
            "VERTEX" => {
                if let Some((pts, _)) = open_poly.as_mut() {
                    pts.push((p(get(cs, 10), get(cs, 20)), get(cs, 42)));
                }
            }
            "SEQEND" => {
                if let Some((pts, closed)) = open_poly.take() {
                    push_poly(&mut items, pts, closed);
                }
            }
            "LINE" => items.push(Item::Poly { pts: vec![(p(get(cs, 10), get(cs, 20)), 0.0), (p(get(cs, 11), get(cs, 21)), 0.0)], closed: false }),
            "CIRCLE" => items.push(Item::Circle { c: p(get(cs, 10), get(cs, 20)), r: get(cs, 40) }),
            "ARC" => {
                let (c, r) = (p(get(cs, 10), get(cs, 20)), get(cs, 40));
                let (a0, a1) = (get(cs, 50).to_radians(), get(cs, 51).to_radians());
                let sweep = (a1 - a0).rem_euclid(std::f64::consts::TAU);
                let sweep = if sweep < 1e-9 { std::f64::consts::TAU } else { sweep };
                let at = |a: f64| p(c.x + r * a.cos(), c.y + r * a.sin());
                // in zwei Hälften, damit auch ein Vollkreis darstellbar bleibt
                let half = sweep / 2.0;
                let b = (half / 4.0).tan();
                items.push(Item::Poly { pts: vec![(at(a0), b), (at(a0 + half), b), (at(a1), 0.0)], closed: false });
            }
            _ => {}
        }
    }
    Ok(items)
}

fn push_poly(items: &mut Vec<Item>, pts: Vec<(P, f64)>, closed: bool) {
    if pts.len() < 2 {
        return;
    }
    // Ein geschlossener Zweipunkt-Zug mit Bulge ±1 an beiden Knoten ist ein Kreis.
    if closed && pts.len() == 2 && (pts[0].1.abs() - 1.0).abs() < 1e-9 && (pts[1].1.abs() - 1.0).abs() < 1e-9 {
        let c = pts[0].0.add(pts[1].0).mul(0.5);
        items.push(Item::Circle { c, r: pts[0].0.dist(pts[1].0) / 2.0 });
        return;
    }
    items.push(Item::Poly { pts, closed });
}

fn reversed(pts: &[(P, f64)]) -> Vec<(P, f64)> {
    let n = pts.len();
    (0..n).map(|i| {
        let k = n - 1 - i;
        // der Bulge gehört zur Kante ab einem Knoten: rückwärts gehört er zum Vorgänger, mit Vorzeichen gedreht
        let b = if k == 0 { 0.0 } else { -pts[k - 1].1 };
        (pts[k].0, b)
    }).collect()
}

/// Einzelne Kanten (offene Züge) an gemeinsamen Enden zu Konturen verketten; geschlossene
/// Züge und Kreise bleiben, wie sie sind.
pub fn chain(items: Vec<Item>) -> Vec<Item> {
    const TOL: f64 = 1e-4;
    let mut out = Vec::new();
    let mut open: Vec<Vec<(P, f64)>> = Vec::new();
    for it in items {
        match it {
            Item::Poly { pts, closed: false } if pts.len() >= 2 => open.push(pts),
            other => out.push(other),
        }
    }
    // Enden rastern, damit Nachbarn schnell gefunden werden
    let key = |q: P| ((q.x / TOL / 10.0).round() as i64, (q.y / TOL / 10.0).round() as i64);
    let mut ends: std::collections::HashMap<(i64, i64), Vec<usize>> = Default::default();
    for (i, pts) in open.iter().enumerate() {
        for q in [pts[0].0, pts[pts.len() - 1].0] {
            let (kx, ky) = key(q);
            ends.entry((kx, ky)).or_default().push(i);
        }
    }
    let mut used = vec![false; open.len()];
    let find = |q: P, used: &[bool], ends: &std::collections::HashMap<(i64, i64), Vec<usize>>| -> Option<(usize, bool)> {
        let (kx, ky) = key(q);
        for dx in -1..=1 {
            for dy in -1..=1 {
                for &j in ends.get(&(kx + dx, ky + dy)).into_iter().flatten() {
                    if used[j] {
                        continue;
                    }
                    let pts = &open[j];
                    if pts[0].0.dist(q) < TOL {
                        return Some((j, false));
                    }
                    if pts[pts.len() - 1].0.dist(q) < TOL {
                        return Some((j, true));
                    }
                }
            }
        }
        None
    };
    for start in 0..open.len() {
        if used[start] {
            continue;
        }
        used[start] = true;
        let mut cur = open[start].clone();
        let mut closed = false;
        loop {
            let end = cur[cur.len() - 1].0;
            if cur.len() > 2 && end.dist(cur[0].0) < TOL {
                cur.pop();
                closed = true;
                break;
            }
            let Some((j, rev)) = find(end, &used, &ends) else { break };
            used[j] = true;
            let next = if rev { reversed(&open[j]) } else { open[j].clone() };
            cur.pop();
            cur.extend(next);
        }
        out.push(Item::Poly { pts: cur, closed });
    }
    out
}

/// Ein Teil: alles, was sich berührt oder überlappt (Außenkontur, Löcher, gemeinsame Schnitte).
#[derive(Clone, Debug)]
pub struct Part {
    pub items: Vec<Item>,
    pub bbox: BBox,
    /// aus welchem Layout das Teil stammt
    pub source: usize,
}

pub fn cluster(items: Vec<Item>, source: usize) -> Vec<Part> {
    let boxes: Vec<BBox> = items.iter().map(Item::bbox).collect();
    let n = items.len();
    let mut parent: Vec<usize> = (0..n).collect();
    fn find(par: &mut [usize], mut i: usize) -> usize {
        while par[i] != i {
            par[i] = par[par[i]];
            i = par[i];
        }
        i
    }
    // nach x sortiert durchgehen, damit nicht jedes Paar geprüft werden muss
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| boxes[a].lo.x.total_cmp(&boxes[b].lo.x));
    for (ii, &a) in order.iter().enumerate() {
        for &b in &order[ii + 1..] {
            if boxes[b].lo.x > boxes[a].hi.x + 0.01 {
                break;
            }
            if boxes[a].touches(&boxes[b], 0.01) {
                let (ra, rb) = (find(&mut parent, a), find(&mut parent, b));
                if ra != rb {
                    parent[ra] = rb;
                }
            }
        }
    }
    let mut groups: std::collections::BTreeMap<usize, Vec<usize>> = Default::default();
    for i in 0..n {
        let r = find(&mut parent, i);
        groups.entry(r).or_default().push(i);
    }
    groups
        .into_values()
        .map(|idx| {
            let mut bb = BBox::empty();
            for &i in &idx {
                bb.union(&boxes[i]);
            }
            Part { items: idx.iter().map(|&i| items[i].clone()).collect(), bbox: bb, source }
        })
        .collect()
}

#[derive(Clone, Copy, Debug)]
struct Rect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

impl Rect {
    fn contains(&self, o: &Rect) -> bool {
        o.x >= self.x - 1e-9 && o.y >= self.y - 1e-9 && o.x + o.w <= self.x + self.w + 1e-9 && o.y + o.h <= self.y + self.h + 1e-9
    }
}

/// Eine Platte im MaxRects-Verfahren.
struct Bin {
    free: Vec<Rect>,
    placed: Vec<(usize, f64, f64, bool)>,
}

impl Bin {
    fn new(w: f64, h: f64) -> Bin {
        Bin { free: vec![Rect { x: 0.0, y: 0.0, w, h }], placed: Vec::new() }
    }

    /// Beste Lage nach „Best Short Side Fit“: (Bewertung, x, y, gedreht).
    fn best(&self, w: f64, h: f64, rotate: bool) -> Option<(f64, f64, f64, f64, bool)> {
        let mut best: Option<(f64, f64, f64, f64, bool)> = None;
        for f in &self.free {
            for (ww, hh, rot) in [(w, h, false), (h, w, true)] {
                if rot && (!rotate || (w - h).abs() < 1e-9) {
                    continue;
                }
                if ww <= f.w + 1e-9 && hh <= f.h + 1e-9 {
                    let short = (f.w - ww).min(f.h - hh);
                    let long = (f.w - ww).max(f.h - hh);
                    // bei Gleichstand möglichst weit unten links
                    let cand = (short, long, f.x, f.y, rot);
                    let better = match best {
                        None => true,
                        Some(b) => (cand.0, cand.1, cand.3 + cand.2 * 1e-6) < (b.0, b.1, b.3 + b.2 * 1e-6),
                    };
                    if better {
                        best = Some(cand);
                    }
                }
            }
        }
        best
    }

    fn place(&mut self, idx: usize, x: f64, y: f64, w: f64, h: f64, rot: bool) {
        let used = Rect { x, y, w, h };
        let mut next = Vec::new();
        for f in self.free.drain(..) {
            let overlaps = used.x < f.x + f.w - 1e-9 && used.x + used.w > f.x + 1e-9 && used.y < f.y + f.h - 1e-9 && used.y + used.h > f.y + 1e-9;
            if !overlaps {
                next.push(f);
                continue;
            }
            if used.x > f.x + 1e-9 {
                next.push(Rect { x: f.x, y: f.y, w: used.x - f.x, h: f.h });
            }
            if used.x + used.w < f.x + f.w - 1e-9 {
                next.push(Rect { x: used.x + used.w, y: f.y, w: f.x + f.w - used.x - used.w, h: f.h });
            }
            if used.y > f.y + 1e-9 {
                next.push(Rect { x: f.x, y: f.y, w: f.w, h: used.y - f.y });
            }
            if used.y + used.h < f.y + f.h - 1e-9 {
                next.push(Rect { x: f.x, y: used.y + used.h, w: f.w, h: f.y + f.h - used.y - used.h });
            }
        }
        // in anderen enthaltene freie Rechtecke entfernen
        let mut keep = vec![true; next.len()];
        for i in 0..next.len() {
            for j in 0..next.len() {
                if i != j && keep[i] && keep[j] && next[j].contains(&next[i]) && !(next[i].contains(&next[j]) && i < j) {
                    keep[i] = false;
                    break;
                }
            }
        }
        self.free = next.into_iter().zip(keep).filter(|(_, k)| *k).map(|(r, _)| r).collect();
        self.placed.push((idx, x, y, rot));
    }
}

pub struct Layout {
    /// je Platte: (Teil, x, y, gedreht), Lage der linken unteren Ecke der Teil-Box im Nutzbereich
    pub sheets: Vec<Vec<(usize, f64, f64, bool)>>,
}

/// Verteilt Teile der Größe `sizes` auf möglichst wenige Platten `w × h` (Nutzbereich).
/// `gap` ist der Mindestabstand zwischen Teilen. Probiert mehrere Sortierungen und nimmt die beste.
pub fn pack(sizes: &[(f64, f64)], w: f64, h: f64, gap: f64, rotate: bool) -> Result<Layout, usize> {
    // Teile mit Abstand aufblasen; der Nutzbereich wächst um einen Abstand, der am Rand nicht gebraucht wird
    let (bw, bh) = (w + gap, h + gap);
    for (i, &(pw, ph)) in sizes.iter().enumerate() {
        let fits = (pw <= w + 1e-9 && ph <= h + 1e-9) || (rotate && ph <= w + 1e-9 && pw <= h + 1e-9);
        if !fits {
            return Err(i);
        }
    }
    let keys: [fn(f64, f64) -> f64; 5] = [|a, b| a * b, |a, b| a.max(b), |_, b| b, |a, _| a, |a, b| a + b];
    let mut best: Option<(usize, f64, Layout)> = None;
    for key in keys {
        let mut order: Vec<usize> = (0..sizes.len()).collect();
        order.sort_by(|&i, &j| {
            let (a, b) = (key(sizes[i].0, sizes[i].1), key(sizes[j].0, sizes[j].1));
            b.total_cmp(&a).then(i.cmp(&j))
        });
        let mut bins: Vec<Bin> = Vec::new();
        for &i in &order {
            let (pw, ph) = (sizes[i].0 + gap, sizes[i].1 + gap);
            let mut done = false;
            for bin in bins.iter_mut() {
                if let Some((_, _, x, y, rot)) = bin.best(pw, ph, rotate) {
                    let (ww, hh) = if rot { (ph, pw) } else { (pw, ph) };
                    bin.place(i, x, y, ww, hh, rot);
                    done = true;
                    break;
                }
            }
            if !done {
                let mut bin = Bin::new(bw, bh);
                let (_, _, x, y, rot) = bin.best(pw, ph, rotate).ok_or(i)?;
                let (ww, hh) = if rot { (ph, pw) } else { (pw, ph) };
                bin.place(i, x, y, ww, hh, rot);
                bins.push(bin);
            }
        }
        // Bewertung: wenige Platten, dann eine möglichst leere letzte Platte (Rest bleibt am Stück)
        let last_area: f64 = bins.last().map_or(0.0, |b| b.placed.iter().map(|&(i, ..)| sizes[i].0 * sizes[i].1).sum());
        let layout = Layout { sheets: bins.into_iter().map(|b| b.placed).collect() };
        let n = layout.sheets.len();
        if best.as_ref().is_none_or(|(bn, bl, _)| n < *bn || (n == *bn && last_area < *bl - 1e-6)) {
            best = Some((n, last_area, layout));
        }
    }
    Ok(best.map(|b| b.2).unwrap_or(Layout { sheets: Vec::new() }))
}

fn fmt(v: f64) -> String {
    let r = (v * 1e6).round() / 1e6;
    let r = if r == 0.0 { 0.0 } else { r };
    format!("{r}")
}

/// Minimales DXF (nur ENTITIES) für sketch.insert_dxf.
pub fn items_dxf(items: &[Item]) -> String {
    let mut s = String::from("0\nSECTION\n2\nENTITIES\n");
    for it in items {
        match it {
            Item::Circle { c, r } => {
                let _ = write!(s, "0\nCIRCLE\n8\n0\n10\n{}\n20\n{}\n30\n0\n40\n{}\n", fmt(c.x), fmt(c.y), fmt(*r));
            }
            Item::Poly { pts, closed } => {
                let _ = write!(s, "0\nLWPOLYLINE\n8\n0\n90\n{}\n70\n{}\n", pts.len(), if *closed { 1 } else { 0 });
                for &(q, b) in pts {
                    let _ = write!(s, "10\n{}\n20\n{}\n", fmt(q.x), fmt(q.y));
                    if b.abs() > 1e-12 {
                        let _ = write!(s, "42\n{}\n", fmt(b));
                    }
                }
            }
        }
    }
    s.push_str("0\nENDSEC\n0\nEOF\n");
    s
}

/// Kurven aus der Antwort von `sketch.inspect` (Linien, Bögen gegen den Uhrzeigersinn, Kreise;
/// Hilfsgeometrie bleibt draußen). Andere Kurvenarten zählt `skipped`.
pub fn items_from_inspect(v: &Value) -> (Vec<Item>, usize) {
    let pt = |c: &Value, k: &str| -> Option<P> {
        let a = c.get(k)?.as_array()?;
        Some(p(a.first()?.as_f64()?, a.get(1)?.as_f64()?))
    };
    let mut items = Vec::new();
    let mut skipped = 0;
    for c in v.get("curves").and_then(Value::as_array).into_iter().flatten() {
        if c.get("construction").and_then(Value::as_bool).unwrap_or(false) {
            continue;
        }
        match c.get("type").and_then(Value::as_str) {
            Some("line") => match (pt(c, "start_at"), pt(c, "end_at")) {
                (Some(a), Some(b)) => items.push(Item::Poly { pts: vec![(a, 0.0), (b, 0.0)], closed: false }),
                _ => skipped += 1,
            },
            Some("circle") => match (pt(c, "center_at"), c.get("radius").and_then(Value::as_f64)) {
                (Some(m), Some(r)) => items.push(Item::Circle { c: m, r }),
                _ => skipped += 1,
            },
            Some("arc") => match (pt(c, "center_at"), pt(c, "start_at"), pt(c, "end_at")) {
                (Some(m), Some(a), Some(b)) => {
                    let a0 = (a.y - m.y).atan2(a.x - m.x);
                    let a1 = (b.y - m.y).atan2(b.x - m.x);
                    let mut sweep = (a1 - a0).rem_euclid(std::f64::consts::TAU);
                    if sweep < 1e-9 {
                        sweep = std::f64::consts::TAU;
                    }
                    // in zwei Hälften: ein Bulge beschreibt höchstens einen Halbkreis eindeutig
                    let r = a.dist(m);
                    let half = a0 + sweep / 2.0;
                    let mid = p(m.x + r * half.cos(), m.y + r * half.sin());
                    let b4 = (sweep / 8.0).tan();
                    items.push(Item::Poly { pts: vec![(a, b4), (mid, b4), (b, 0.0)], closed: false });
                }
                _ => skipped += 1,
            },
            _ => skipped += 1,
        }
    }
    (items, skipped)
}

/// Ein Element auf einer Platte; `outer`: Außenkontur (sonst innen liegend).
#[derive(Clone, Debug)]
pub struct Placed {
    pub item: Item,
    pub outer: bool,
    /// offene Linie frei innerhalb eines Teils (Beschriftung): gravieren statt schneiden
    pub mark: bool,
}

pub struct Sheet {
    pub items: Vec<Placed>,
    pub parts: usize,
    pub fill: f64,
}

pub struct Nested {
    pub sheets: Vec<Sheet>,
    pub parts: usize,
    /// kleinstes y aller Layouts (für die Lage der Platten-Skizzen)
    pub lowest: f64,
}

/// Teile der Layouts auf Platten verteilen. `layouts`: (Name, Kurven).
pub fn nest(layouts: &[(String, Vec<Item>)], ep: &ExportParams) -> Result<Nested, (String, String)> {
    if layouts.is_empty() {
        return Err(("skizzen".into(), t!("Keine Laser-Layouts gefunden. Erst eine Box mit Laser-Layout erzeugen.", "No laser layouts found. Create a box with a laser layout first.").into()));
    }
    for (k, v) in [("plattenbreite", ep.w), ("plattenhoehe", ep.h)] {
        if !(v.is_finite() && v >= 20.0) {
            return Err((k.into(), t!("Die Platte muss mindestens 20 mm groß sein", "The sheet must be at least 20 mm").into()));
        }
    }
    let (uw, uh) = (ep.w - 2.0 * ep.margin, ep.h - 2.0 * ep.margin);
    if uw < 1.0 || uh < 1.0 {
        return Err(("rand".into(), t!("Der Rand lässt auf der Platte keinen Platz", "The margin leaves no room on the sheet").into()));
    }
    let mut parts: Vec<Part> = Vec::new();
    let mut lowest = 0.0_f64;
    for (li, (name, items)) in layouts.iter().enumerate() {
        if items.is_empty() {
            return Err(("skizzen".into(), t!(format!("{name}: die Skizze enthält nichts zum Schneiden"), format!("{name}: the sketch holds nothing to cut"))));
        }
        let ps = cluster(chain(items.clone()), li);
        for pt in &ps {
            lowest = lowest.min(pt.bbox.lo.y);
        }
        parts.extend(ps);
    }
    let sizes: Vec<(f64, f64)> = parts.iter().map(|pt| (pt.bbox.w(), pt.bbox.h())).collect();
    let layout = pack(&sizes, uw, uh, ep.gap, ep.rotate).map_err(|i| {
        let (w, h) = sizes[i];
        (
            "plattenbreite".to_string(),
            t!(
                format!("Ein Teil aus „{}“ ist {} × {} mm groß und passt nicht auf die Platte (nutzbar {} × {} mm{}).", layouts[parts[i].source].0, r2(w), r2(h), r2(uw), r2(uh), if ep.rotate { ", auch gedreht nicht" } else { "; Drehen ist aus" }),
                format!("A part of \"{}\" is {} × {} mm and does not fit on the sheet (usable {} × {} mm{}).", layouts[parts[i].source].0, r2(w), r2(h), r2(uw), r2(uh), if ep.rotate { ", not even rotated" } else { "; rotating is off" })
            ),
        )
    })?;
    if layout.sheets.len() > 35 {
        return Err(("plattenbreite".into(), t!(format!("Das wären {} Platten; höchstens 35 auf einmal. Größere Platten wählen oder weniger Layouts angeben.", layout.sheets.len()), format!("That would be {} sheets; at most 35 at once. Choose larger sheets or fewer layouts.", layout.sheets.len()))));
    }
    let mut sheets = Vec::new();
    for placed in &layout.sheets {
        let mut items = Vec::new();
        let mut area = 0.0;
        for &(pi, x, y, rot) in placed {
            let pt = &parts[pi];
            // Teil-Box an (margin + x, margin + y) setzen; gedreht: (x, y) → (−y, x)
            let d = if rot { p(ep.margin + x + pt.bbox.hi.y, ep.margin + y - pt.bbox.lo.x) } else { p(ep.margin + x - pt.bbox.lo.x, ep.margin + y - pt.bbox.lo.y) };
            let boxes: Vec<BBox> = pt.items.iter().map(Item::bbox).collect();
            for (k, it) in pt.items.iter().enumerate() {
                // innen liegt, was ganz in der Box eines anderen Elements desselben Teils steckt
                let inner = boxes.iter().enumerate().any(|(j, o)| {
                    j != k
                        && boxes[k].lo.x > o.lo.x + 1e-6
                        && boxes[k].lo.y > o.lo.y + 1e-6
                        && boxes[k].hi.x < o.hi.x - 1e-6
                        && boxes[k].hi.y < o.hi.y - 1e-6
                });
                // Markierung (gravieren): kurze offene Striche innerhalb eines Teils, z. B. die
                // Zahlen des Kerftests. Lange offene Linien (Schlitze des Lebendscharniers) werden geschnitten.
                let short = match it {
                    Item::Poly { pts, closed: false } => pts.windows(2).map(|w| w[0].0.dist(w[1].0)).sum::<f64>() < 6.0,
                    _ => false,
                };
                items.push(Placed { item: it.moved(rot, d), outer: !inner, mark: short && inner });
            }
            area += pt.bbox.w() * pt.bbox.h();
        }
        sheets.push(Sheet { items, parts: placed.len(), fill: area / (ep.w * ep.h) });
    }
    Ok(Nested { sheets, parts: parts.len(), lowest })
}

fn frame_item(w: f64, h: f64, at: P) -> Item {
    Item::Poly { pts: vec![(at, 0.0), (p(at.x + w, at.y), 0.0), (p(at.x + w, at.y + h), 0.0), (p(at.x, at.y + h), 0.0)], closed: true }
}

/// Ein ausgelegtes Blatt als Skizze im Entwurf.
pub struct SheetOut {
    pub sketch: String,
    /// Weltlage der Skizzenebene (linke untere Plattenecke)
    pub origin: [f64; 3],
    pub parts_dxf: String,
    pub frame_dxf: String,
}

pub struct ExportPlan {
    pub delete: Vec<String>,
    pub sheets: Vec<SheetOut>,
    pub reply: Value,
}

pub struct ExportParams {
    pub w: f64,
    pub h: f64,
    pub margin: f64,
    pub gap: f64,
    pub rotate: bool,
    pub roles: bool,
    pub prefix: String,
}

impl ExportParams {
    pub fn from_json(v: &Value) -> ExportParams {
        let num = |k: &str, d: f64| v.get(k).and_then(Value::as_f64).unwrap_or(d);
        ExportParams {
            w: crate::plan::sheet_size(v, 400.0, 300.0).0,
            h: crate::plan::sheet_size(v, 400.0, 300.0).1,
            margin: num("rand", 5.0).max(0.0),
            gap: num("abstand", 3.0).max(0.0),
            rotate: v.get("drehen").and_then(Value::as_bool).unwrap_or(true),
            roles: v.get("ebenen").and_then(Value::as_str) == Some("getrennt"),
            prefix: v.get("name").or_else(|| v.get("datei")).and_then(Value::as_str).unwrap_or("").to_string(),
        }
    }
    fn prefix(&self) -> &str {
        let p = self.prefix.trim();
        if p.is_empty() { "Laser" } else { p }
    }
}

pub fn safe_file_name(s: &str) -> String {
    let mut out = String::new();
    for ch in s.trim().chars() {
        if ch.is_alphanumeric() || ch == '-' || ch == '_' {
            out.push(ch);
        } else if (ch == ' ' || ch == '.') && !out.ends_with('-') {
            out.push('-');
        }
    }
    let out = out.trim_matches('-').to_string();
    if out.is_empty() { "Laser".to_string() } else { out }
}

fn r2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// Name einer Platte; daran erkennt ein späterer Lauf die eigenen Skizzen wieder.
pub fn sheet_sketch_name(prefix: &str, n: usize) -> String {
    format!("{prefix} {} {n}", t!("Platte", "sheet"))
}

/// Welche Skizzen als Layouts gelten: die genannten oder alle `… Laser-Layout` / `… Laser layout`.
pub fn pick_layouts(names: &[String], wanted: &str) -> Result<Vec<String>, (String, String)> {
    let wanted: Vec<String> = wanted.split([',', ';', '\n']).map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
    if wanted.is_empty() {
        return Ok(names.iter().filter(|n| n.ends_with(" Laser-Layout") || n.ends_with(" Laser layout")).cloned().collect());
    }
    for w in &wanted {
        if !names.contains(w) {
            return Err(("skizzen".into(), t!(format!("Keine Skizze „{w}“ im Entwurf"), format!("No sketch \"{w}\" in the design"))));
        }
    }
    Ok(wanted)
}

fn summary(nested: &Nested, ep: &ExportParams, layouts: &[(String, Vec<Item>)]) -> Value {
    json!({
        "platten": nested.sheets.len(),
        "plattengroesse_mm": [r2(ep.w), r2(ep.h)],
        "anzahl_teile": nested.parts,
        "layouts": layouts.iter().map(|l| l.0.clone()).collect::<Vec<_>>(),
        "belegung_prozent": nested.sheets.iter().map(|s| (s.fill * 1000.0).round() / 10.0).collect::<Vec<_>>(),
    })
}

/// Platten als Skizzen im Entwurf (Befehl „Laser-Platten“). `taken`: Namen im Entwurf.
pub fn plan_export(layouts: &[(String, Vec<Item>)], ep: &ExportParams, taken: &[String]) -> Result<ExportPlan, (String, String)> {
    let nested = nest(layouts, ep)?;
    let prefix = ep.prefix();
    // alte Platten-Skizzen desselben Namens ersetzen
    let delete: Vec<String> = taken
        .iter()
        .filter(|n| n.strip_prefix(&format!("{prefix} {} ", t!("Platte", "sheet"))).is_some_and(|rest| !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit())))
        .cloned()
        .collect();
    // Platten unter die Layouts legen (Layouts liegen ab y = −20 nach unten)
    let top = -20.0 + nested.lowest - 40.0;
    let sheets = nested
        .sheets
        .iter()
        .enumerate()
        .map(|(si, sh)| SheetOut {
            sketch: sheet_sketch_name(prefix, si + 1),
            origin: [si as f64 * (ep.w + 20.0), top - ep.h, 0.0],
            parts_dxf: items_dxf(&sh.items.iter().map(|p| p.item.clone()).collect::<Vec<_>>()),
            frame_dxf: items_dxf(&[frame_item(ep.w, ep.h, p(0.0, 0.0))]),
        })
        .collect::<Vec<_>>();
    let mut reply = summary(&nested, ep, layouts);
    reply["skizzen"] = json!(sheets.iter().map(|s| s.sketch.clone()).collect::<Vec<_>>());
    reply["hinweis"] = json!(t!(
        "Die Platten liegen als Skizzen unter den Layouts, der Rahmen ist Hilfsgeometrie. Dateien schreiben: Datei › Exportieren › Laser-Platten (Plugin „Laser-Box Export“), dort Format, Name und Ordner wählen.",
        "The sheets are sketches below the layouts; the frame is construction geometry. To write files: File › Export › Laser sheets (plugin \"Laser-Box Export\"), where you choose the format, name and folder."
    ));
    Ok(ExportPlan { delete, sheets, reply: crate::i18n::reply_keys(reply) })
}

/// Optionen des Exporters (Datei › Exportieren › Laser-Platten).
pub struct FileOptions {
    pub dxf: bool,
    pub svg: bool,
    /// alle Platten nebeneinander in einer Datei
    pub one_file: bool,
    /// Plattenrahmen auf eigener Ebene FRAME mitschreiben
    pub frame: bool,
}

impl FileOptions {
    pub fn from_json(v: &Value) -> FileOptions {
        let fmt = v.get("format").and_then(Value::as_str).unwrap_or("dxf");
        FileOptions {
            dxf: fmt != "svg",
            svg: fmt == "svg" || fmt == "beide",
            one_file: v.get("aufteilung").and_then(Value::as_str) == Some("eine"),
            frame: v.get("rahmen").and_then(Value::as_bool).unwrap_or(false),
        }
    }
}

/// Die Dateien des Exports: (relativer Name, Inhalt).
pub fn export_files(layouts: &[(String, Vec<Item>)], ep: &ExportParams, fo: &FileOptions) -> Result<Vec<(String, Vec<u8>)>, (String, String)> {
    let nested = nest(layouts, ep)?;
    let base = safe_file_name(ep.prefix());
    // Gruppen: (Dateiname ohne Endung, [(Platte, Versatz)])
    let mut groups: Vec<(String, Vec<(&Sheet, P)>)> = Vec::new();
    if fo.one_file {
        groups.push((base.clone(), nested.sheets.iter().enumerate().map(|(i, s)| (s, p(i as f64 * (ep.w + 20.0), 0.0))).collect()));
    } else {
        for (i, s) in nested.sheets.iter().enumerate() {
            groups.push((safe_file_name(&sheet_sketch_name(ep.prefix(), i + 1)), vec![(s, p(0.0, 0.0))]));
        }
    }
    let mut files = Vec::new();
    for (name, sheets) in &groups {
        let total_w = sheets.len() as f64 * (ep.w + 20.0) - 20.0;
        let mut items: Vec<(Item, &str)> = Vec::new();
        for (s, off) in sheets {
            for pl in &s.items {
                let layer = if !ep.roles { "0" } else if pl.mark { "MARK" } else if pl.outer { "OUTLINE" } else { "CUT" };
                items.push((pl.item.moved(false, *off), layer));
            }
            if fo.frame {
                items.push((frame_item(ep.w, ep.h, *off), "FRAME"));
            }
        }
        if fo.dxf {
            files.push((format!("{name}.dxf"), dxf_r12(&items, total_w, ep.h).into_bytes()));
        }
        if fo.svg {
            files.push((format!("{name}.svg"), svg_doc(&items, total_w, ep.h).into_bytes()));
        }
    }
    Ok(files)
}

/// DXF R12 (AC1009) mit LINE, ARC und CIRCLE in mm: liest praktisch jede Laser-Software.
pub fn dxf_r12(items: &[(Item, &str)], w: f64, h: f64) -> String {
    let mut s = String::new();
    let _ = write!(
        s,
        "0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1009\n9\n$INSUNITS\n70\n4\n9\n$MEASUREMENT\n70\n1\n9\n$EXTMIN\n10\n0\n20\n0\n30\n0\n9\n$EXTMAX\n10\n{}\n20\n{}\n30\n0\n0\nENDSEC\n",
        fmt(w),
        fmt(h)
    );
    let mut layers: Vec<&str> = vec!["0"];
    for (_, l) in items {
        if !layers.contains(l) {
            layers.push(l);
        }
    }
    let _ = write!(s, "0\nSECTION\n2\nTABLES\n0\nTABLE\n2\nLAYER\n70\n{}\n", layers.len());
    for l in &layers {
        let color = match *l {
            "OUTLINE" => 1,
            "CUT" => 5,
            "MARK" => 3,
            "FRAME" => 8,
            _ => 7,
        };
        let _ = write!(s, "0\nLAYER\n2\n{l}\n70\n0\n62\n{color}\n6\nCONTINUOUS\n");
    }
    s.push_str("0\nENDTAB\n0\nENDSEC\n0\nSECTION\n2\nENTITIES\n");
    let line = |s: &mut String, a: P, b: P, l: &str| {
        let _ = write!(s, "0\nLINE\n8\n{l}\n10\n{}\n20\n{}\n30\n0\n11\n{}\n21\n{}\n31\n0\n", fmt(a.x), fmt(a.y), fmt(b.x), fmt(b.y));
    };
    for (it, l) in items {
        match it {
            Item::Circle { c, r } => {
                let _ = write!(s, "0\nCIRCLE\n8\n{l}\n10\n{}\n20\n{}\n30\n0\n40\n{}\n", fmt(c.x), fmt(c.y), fmt(*r));
            }
            Item::Poly { pts, closed } => {
                let n = pts.len();
                let segs = if *closed { n } else { n - 1 };
                for i in 0..segs {
                    let (a, b) = (pts[i].0, pts[(i + 1) % n].0);
                    let bulge = pts[i].1;
                    if a.dist(b) < 1e-9 {
                        continue;
                    }
                    if bulge.abs() < 1e-12 {
                        line(&mut s, a, b, l);
                        continue;
                    }
                    let (c, r, a0, th) = bulge_arc(a, b, bulge);
                    // DXF-Bögen laufen gegen den Uhrzeigersinn von Start- zu Endwinkel
                    let (from, to) = if th > 0.0 { (a0, a0 + th) } else { (a0 + th, a0) };
                    let _ = write!(
                        s,
                        "0\nARC\n8\n{l}\n10\n{}\n20\n{}\n30\n0\n40\n{}\n50\n{}\n51\n{}\n",
                        fmt(c.x),
                        fmt(c.y),
                        fmt(r),
                        fmt(from.to_degrees().rem_euclid(360.0)),
                        fmt(to.to_degrees().rem_euclid(360.0))
                    );
                }
            }
        }
    }
    s.push_str("0\nENDSEC\n0\nEOF\n");
    s
}

/// SVG in mm (Breite und Höhe mit Einheit, viewBox 1:1); außen rot, innen blau, Rahmen grau.
pub fn svg_doc(items: &[(Item, &str)], w: f64, h: f64) -> String {
    let mut s = String::new();
    let _ = write!(
        s,
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}mm\" height=\"{}mm\" viewBox=\"0 0 {} {}\" fill=\"none\" stroke-width=\"0.1\">\n",
        fmt(w),
        fmt(h),
        fmt(w),
        fmt(h)
    );
    let y = |v: f64| fmt(h - v);
    for (it, l) in items {
        let color = match *l {
            "CUT" => "#0000ff",
            "MARK" => "#00a000",
            "FRAME" => "#808080",
            _ => "#ff0000",
        };
        match it {
            Item::Circle { c, r } => {
                let _ = writeln!(s, "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" stroke=\"{color}\"/>", fmt(c.x), y(c.y), fmt(*r));
            }
            Item::Poly { pts, closed } => {
                let n = pts.len();
                let mut d = format!("M{} {}", fmt(pts[0].0.x), y(pts[0].0.y));
                let segs = if *closed { n } else { n - 1 };
                for i in 0..segs {
                    let (a, b) = (pts[i].0, pts[(i + 1) % n].0);
                    let bulge = pts[i].1;
                    if bulge.abs() < 1e-12 {
                        let _ = write!(d, " L{} {}", fmt(b.x), y(b.y));
                    } else {
                        let (_, r, _, th) = bulge_arc(a, b, bulge);
                        // y wird gespiegelt: gegen den Uhrzeigersinn ist im SVG sweep = 0
                        let large = if th.abs() > std::f64::consts::PI { 1 } else { 0 };
                        let sweep = if th > 0.0 { 0 } else { 1 };
                        let _ = write!(d, " A{} {} 0 {large} {sweep} {} {}", fmt(r), fmt(r), fmt(b.x), y(b.y));
                    }
                }
                if *closed {
                    d.push_str(" Z");
                }
                let _ = writeln!(s, "<path d=\"{d}\" stroke=\"{color}\"/>");
            }
        }
    }
    s.push_str("</svg>\n");
    s
}

fn crc32(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for (i, t) in table.iter_mut().enumerate() {
        let mut c = i as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
        }
        *t = c;
    }
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc = table[((crc ^ b as u32) & 0xFF) as usize] ^ (crc >> 8);
    }
    crc ^ 0xFFFF_FFFF
}

/// ZIP ohne Kompression (Methode 0), Namen in UTF-8.
pub fn zip_store(files: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    let le16 = |v: &mut Vec<u8>, x: u16| v.extend_from_slice(&x.to_le_bytes());
    let le32 = |v: &mut Vec<u8>, x: u32| v.extend_from_slice(&x.to_le_bytes());
    for (name, data) in files {
        let offset = out.len() as u32;
        let crc = crc32(data);
        let (n, len) = (name.as_bytes(), data.len() as u32);
        // lokaler Kopf
        le32(&mut out, 0x0403_4b50);
        le16(&mut out, 20);
        le16(&mut out, 0x0800);
        le16(&mut out, 0);
        le16(&mut out, 0);
        le16(&mut out, 0x0021);
        le32(&mut out, crc);
        le32(&mut out, len);
        le32(&mut out, len);
        le16(&mut out, n.len() as u16);
        le16(&mut out, 0);
        out.extend_from_slice(n);
        out.extend_from_slice(data);
        // Eintrag im Inhaltsverzeichnis
        le32(&mut central, 0x0201_4b50);
        le16(&mut central, 20);
        le16(&mut central, 20);
        le16(&mut central, 0x0800);
        le16(&mut central, 0);
        le16(&mut central, 0);
        le16(&mut central, 0x0021);
        le32(&mut central, crc);
        le32(&mut central, len);
        le32(&mut central, len);
        le16(&mut central, n.len() as u16);
        le16(&mut central, 0);
        le16(&mut central, 0);
        le16(&mut central, 0);
        le16(&mut central, 0);
        le32(&mut central, 0);
        le32(&mut central, offset);
        central.extend_from_slice(n);
    }
    let cd_offset = out.len() as u32;
    let cd_len = central.len() as u32;
    out.extend_from_slice(&central);
    le32(&mut out, 0x0605_4b50);
    le16(&mut out, 0);
    le16(&mut out, 0);
    le16(&mut out, files.len() as u16);
    le16(&mut out, files.len() as u16);
    le32(&mut out, cd_len);
    le32(&mut out, cd_offset);
    le16(&mut out, 0);
    out
}

/// Layouts aus dem Entwurf lesen: `run(befehl, json)` führt einen SolidCraft-Befehl aus.
pub enum ReadError<E> {
    Host(E),
    Invalid(String, String),
}

pub fn read_layouts<E>(mut run: impl FnMut(&str, &str) -> Result<String, E>, wanted: &str) -> Result<(Vec<(String, Vec<Item>)>, Vec<String>), ReadError<E>> {
    let doc: Value = serde_json::from_str(&run("document.inspect", r#"{"timeline":"summary","bodies":false,"measure":false}"#).map_err(ReadError::Host)?).unwrap_or(Value::Null);
    let mut names: Vec<String> = Vec::new();
    for key in ["timeline", "sketches"] {
        for it in doc.get(key).and_then(Value::as_array).into_iter().flatten() {
            if let Some(n) = it.get("name").and_then(Value::as_str) {
                if !names.iter().any(|m| m == n) {
                    names.push(n.to_string());
                }
            }
        }
    }
    let picked = pick_layouts(&names, wanted).map_err(|(f, m)| ReadError::Invalid(f, m))?;
    let mut layouts = Vec::new();
    for name in picked {
        let v: Value = serde_json::from_str(&run("sketch.inspect", &json!({"sketch": name}).to_string()).map_err(ReadError::Host)?).unwrap_or(Value::Null);
        let (items, skipped) = items_from_inspect(&v);
        if skipped > 0 {
            return Err(ReadError::Invalid(
                "skizzen".into(),
                t!(format!("{name}: {skipped} Kurven sind weder Linie, Bogen noch Kreis (z. B. Splines); diese kann der Export nicht schreiben"), format!("{name}: {skipped} curves are neither lines, arcs nor circles (e.g. splines); the export cannot write them")),
            ));
        }
        layouts.push((name, items));
    }
    Ok((layouts, names))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x: f64, y: f64, w: f64, h: f64) -> Item {
        Item::Poly { pts: vec![(p(x, y), 0.0), (p(x + w, y), 0.0), (p(x + w, y + h), 0.0), (p(x, y + h), 0.0)], closed: true }
    }

    #[test]
    fn bulge_bbox() {
        // Halbkreis von (0,0) nach (10,0) gegen den Uhrzeigersinn: unterhalb der Sehne
        let it = Item::Poly { pts: vec![(p(0.0, 0.0), 1.0), (p(10.0, 0.0), 0.0)], closed: false };
        let bb = it.bbox();
        assert!((bb.lo.y + 5.0).abs() < 1e-9 && bb.hi.y.abs() < 1e-9, "{bb:?}");
    }

    #[test]
    fn clusters_holes_and_touching() {
        let items = vec![rect(0.0, 0.0, 50.0, 30.0), Item::Circle { c: p(10.0, 10.0), r: 2.0 }, rect(60.0, 0.0, 5.0, 20.0), rect(65.0, 0.0, 5.0, 20.0), rect(100.0, 0.0, 10.0, 10.0)];
        let parts = cluster(items, 0);
        let mut n: Vec<usize> = parts.iter().map(|p| p.items.len()).collect();
        n.sort();
        assert_eq!(n, vec![1, 2, 2]);
    }

    #[test]
    fn packs_without_overlap_and_inside() {
        let sizes = vec![(200.0, 100.0), (150.0, 120.0), (90.0, 90.0), (90.0, 90.0), (300.0, 40.0), (60.0, 250.0), (45.0, 45.0)];
        let (w, h, gap) = (390.0, 290.0, 3.0);
        let l = pack(&sizes, w, h, gap, true).unwrap();
        let mut seen = 0;
        for sheet in &l.sheets {
            let rects: Vec<(f64, f64, f64, f64)> = sheet
                .iter()
                .map(|&(i, x, y, rot)| {
                    let (a, b) = if rot { (sizes[i].1, sizes[i].0) } else { sizes[i] };
                    (x, y, a, b)
                })
                .collect();
            for (k, r) in rects.iter().enumerate() {
                assert!(r.0 >= -1e-9 && r.1 >= -1e-9 && r.0 + r.2 <= w + 1e-6 && r.1 + r.3 <= h + 1e-6, "{r:?}");
                for s in &rects[k + 1..] {
                    let apart = r.0 + r.2 + gap <= s.0 + 1e-6 || s.0 + s.2 + gap <= r.0 + 1e-6 || r.1 + r.3 + gap <= s.1 + 1e-6 || s.1 + s.3 + gap <= r.1 + 1e-6;
                    assert!(apart, "{r:?} {s:?}");
                }
            }
            seen += sheet.len();
        }
        assert_eq!(seen, sizes.len());
        assert!(l.sheets.len() <= 2);
    }

    #[test]
    fn too_big_is_reported() {
        assert_eq!(pack(&[(10.0, 10.0), (500.0, 10.0)], 400.0, 300.0, 3.0, true).err(), Some(1));
        assert!(pack(&[(350.0, 50.0)], 100.0, 380.0, 3.0, true).is_ok());
        assert!(pack(&[(350.0, 50.0)], 100.0, 380.0, 3.0, false).is_err());
    }

    #[test]
    fn rotated_placement_lands_in_its_slot() {
        // ein gedrehtes Teil muss exakt in seiner Box landen
        let it = rect(5.0, 7.0, 40.0, 10.0);
        let pt = cluster(vec![it], 0).remove(0);
        let (x, y, m) = (20.0, 30.0, 5.0);
        let d = p(m + x + pt.bbox.hi.y, m + y - pt.bbox.lo.x);
        let bb = pt.items[0].moved(true, d).bbox();
        assert!((bb.lo.x - (m + x)).abs() < 1e-9 && (bb.lo.y - (m + y)).abs() < 1e-9 && (bb.w() - 10.0).abs() < 1e-9 && (bb.h() - 40.0).abs() < 1e-9, "{bb:?}");
    }

    #[test]
    fn dxf_roundtrip() {
        let items = vec![rect(0.0, 0.0, 10.0, 5.0), Item::Circle { c: p(3.0, 3.0), r: 1.0 }, Item::Poly { pts: vec![(p(0.0, 0.0), 0.5), (p(4.0, 0.0), 0.0)], closed: false }];
        let back = parse_dxf(&items_dxf(&items)).unwrap();
        assert_eq!(back.len(), 3);
        assert!(matches!(back[1], Item::Circle { r, .. } if (r - 1.0).abs() < 1e-9));
    }

    #[test]
    fn inspect_arc_is_ccw() {
        // Bogen um (0,0) von (0,-1) nach (0,1) gegen den Uhrzeigersinn: rechts herum, x bis +1
        let v = serde_json::json!({"curves": [{"type": "arc", "center_at": [0.0, 0.0], "start_at": [0.0, -1.0], "end_at": [0.0, 1.0], "construction": false}]});
        let (items, skipped) = items_from_inspect(&v);
        assert_eq!(skipped, 0);
        let bb = items[0].bbox();
        assert!((bb.hi.x - 1.0).abs() < 1e-9 && bb.lo.x.abs() < 1e-9, "{bb:?}");
    }

    #[test]
    fn writers_and_zip() {
        let layouts = vec![("A".to_string(), vec![rect(0.0, 0.0, 50.0, 30.0), Item::Circle { c: p(10.0, 10.0), r: 2.0 }, Item::Poly { pts: vec![(p(40.0, 30.0), 1.0), (p(46.0, 30.0), 0.0)], closed: false }])];
        let ep = ExportParams { w: 100.0, h: 80.0, margin: 5.0, gap: 3.0, rotate: true, roles: true, prefix: "Test Box".into() };
        let fo = FileOptions { dxf: true, svg: true, one_file: false, frame: true };
        let files = export_files(&layouts, &ep, &fo).unwrap();
        let names: Vec<&str> = files.iter().map(|f| f.0.as_str()).collect();
        assert_eq!(names, vec![format!("Test-Box-{}-1.dxf", t!("Platte", "sheet")).as_str(), format!("Test-Box-{}-1.svg", t!("Platte", "sheet")).as_str()]);
        let dxf = String::from_utf8(files[0].1.clone()).unwrap();
        assert!(dxf.contains("AC1009") && dxf.contains("\nOUTLINE\n") && dxf.contains("\nCUT\n") && dxf.contains("\nFRAME\n"));
        // DXF zurücklesen: Halbkreis-Bogen bleibt ein Halbkreis
        let back = parse_dxf(&dxf).unwrap();
        assert!(back.iter().any(|i| matches!(i, Item::Circle { .. })));
        let zip = zip_store(&files);
        assert_eq!(&zip[0..4], &[0x50, 0x4b, 0x03, 0x04]);
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn long_slits_are_cut_short_strokes_are_marked() {
        // Lebendscharnier-Schlitz (lang) wird geschnitten, Kerftest-Ziffernstrich (kurz) graviert
        let line = |a: P, b: P| Item::Poly { pts: vec![(a, 0.0), (b, 0.0)], closed: false };
        let layouts = vec![("A".to_string(), vec![rect(0.0, 0.0, 60.0, 40.0), line(p(10.0, 5.0), p(10.0, 30.0)), line(p(30.0, 5.0), p(30.0, 8.0))])];
        let ep = ExportParams { w: 100.0, h: 80.0, margin: 5.0, gap: 3.0, rotate: false, roles: true, prefix: "T".into() };
        let n = nest(&layouts, &ep).unwrap();
        let marks: Vec<bool> = n.sheets[0].items.iter().filter(|i| matches!(i.item, Item::Poly { closed: false, .. })).map(|i| i.mark).collect();
        assert_eq!(marks.iter().filter(|m| **m).count(), 1, "{marks:?}");
    }

    #[test]
    fn chains_edges_into_loops() {
        // Quadrat aus vier Einzelkanten, eine davon rückwärts, eine als Bogen
        let e = |a: P, b: P, bl: f64| Item::Poly { pts: vec![(a, bl), (b, 0.0)], closed: false };
        let items = vec![e(p(0.0, 0.0), p(10.0, 0.0), 0.0), e(p(10.0, 10.0), p(10.0, 0.0), 0.0), e(p(10.0, 10.0), p(0.0, 10.0), 0.4), e(p(0.0, 10.0), p(0.0, 0.0), 0.0), Item::Circle { c: p(5.0, 5.0), r: 1.0 }];
        let bb_before = items.iter().fold(BBox::empty(), |mut b, i| { b.union(&i.bbox()); b });
        let out = chain(items);
        assert_eq!(out.len(), 2);
        let poly = out.iter().find(|i| matches!(i, Item::Poly { .. })).unwrap();
        assert!(matches!(poly, Item::Poly { closed: true, pts } if pts.len() == 4));
        let bb = poly.bbox();
        assert!((bb.hi.y - bb_before.hi.y).abs() < 1e-9, "{bb:?} {bb_before:?}");
        // Loch und Kontur bilden ein Teil
        assert_eq!(cluster(out, 0).len(), 1);
    }
}

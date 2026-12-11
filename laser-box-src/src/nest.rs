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
    order.sort_by(|&a, &b| boxes[a].lo.x.partial_cmp(&boxes[b].lo.x).unwrap());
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
            b.partial_cmp(&a).unwrap().then(i.cmp(&j))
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

/// Ein ausgelegtes Blatt.
pub struct SheetOut {
    pub sketch: String,
    pub file: String,
    /// Weltlage der Skizzenebene (linke untere Plattenecke)
    pub origin: [f64; 3],
    pub parts_dxf: String,
    pub frame_dxf: String,
    pub parts: usize,
    pub fill: f64,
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
    if out.is_empty() { t!("Laser-Platte", "Laser-sheet").to_string() } else { out }
}

fn r2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// Sheet-Name einer Platte; daran erkennt ein späterer Export die eigenen Skizzen wieder.
pub fn sheet_sketch_name(prefix: &str, n: usize) -> String {
    format!("{prefix} {} {n}", t!("Platte", "sheet"))
}

/// `layouts`: (Skizzenname, DXF-Text). `taken`: Namen im Entwurf (für alte Platten-Skizzen).
pub fn plan_export(layouts: &[(String, String)], ep: &ExportParams, taken: &[String]) -> Result<ExportPlan, (String, String)> {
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
    for (li, (name, dxf)) in layouts.iter().enumerate() {
        let items = parse_dxf(dxf).map_err(|m| ("skizzen".to_string(), format!("{name}: {m}")))?;
        if items.is_empty() {
            return Err(("skizzen".into(), t!(format!("{name}: die Skizze enthält nichts zum Schneiden"), format!("{name}: the sketch holds nothing to cut"))));
        }
        let ps = cluster(items, li);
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

    let prefix = ep.prefix.trim();
    let prefix = if prefix.is_empty() { "Laser" } else { prefix };
    // alte Platten-Skizzen desselben Namens ersetzen
    let delete: Vec<String> = taken
        .iter()
        .filter(|n| {
            n.strip_prefix(&format!("{prefix} {} ", t!("Platte", "sheet"))).is_some_and(|rest| !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit()))
        })
        .cloned()
        .collect();

    // Platten unter die Layouts legen (Layouts liegen ab y = −20 nach unten)
    let top = -20.0 + lowest - 40.0;
    let mut sheets = Vec::new();
    let mut summary = Vec::new();
    for (si, placed) in layout.sheets.iter().enumerate() {
        let mut items = Vec::new();
        let mut area = 0.0;
        for &(pi, x, y, rot) in placed {
            let pt = &parts[pi];
            // Teil-Box an (margin + x, margin + y) setzen, gedreht um 90°
            let d = if rot {
                // gedreht: (x, y) → (−y, x); die Box beginnt dann bei (−hi.y, lo.x)
                p(ep.margin + x + pt.bbox.hi.y, ep.margin + y - pt.bbox.lo.x)
            } else {
                p(ep.margin + x - pt.bbox.lo.x, ep.margin + y - pt.bbox.lo.y)
            };
            items.extend(pt.items.iter().map(|it| it.moved(rot, d)));
            area += pt.bbox.w() * pt.bbox.h();
        }
        let frame = Item::Poly { pts: vec![(p(0.0, 0.0), 0.0), (p(ep.w, 0.0), 0.0), (p(ep.w, ep.h), 0.0), (p(0.0, ep.h), 0.0)], closed: true };
        let n = si + 1;
        let fill = area / (ep.w * ep.h);
        let file = format!("{}.dxf", safe_file_name(&sheet_sketch_name(prefix, n)));
        summary.push(json!({"platte": n, "datei": file, "teile": placed.len(), "belegung_prozent": (fill * 1000.0).round() / 10.0}));
        sheets.push(SheetOut {
            sketch: sheet_sketch_name(prefix, n),
            file,
            origin: [si as f64 * (ep.w + 20.0), top - ep.h, 0.0],
            parts_dxf: items_dxf(&items),
            frame_dxf: items_dxf(&[frame]),
            parts: placed.len(),
            fill,
        });
    }
    let reply = json!({
        "platten": sheets.len(),
        "plattengroesse_mm": [r2(ep.w), r2(ep.h)],
        "anzahl_teile": parts.len(),
        "layouts": layouts.iter().map(|l| l.0.clone()).collect::<Vec<_>>(),
        "ebenen": if ep.roles { "OUTLINE / CUT" } else { "0" },
        "dateien": summary,
        "hinweis": t!(
            "Je Platte eine DXF in mm im Export-Ordner; der Plattenrahmen ist Hilfsgeometrie und wird nicht geschnitten. Die Konturen sind schon kerf-kompensiert, in der Laser-Software keinen Ausgleich mehr einstellen.",
            "One DXF per sheet, in mm, in the export folder; the sheet frame is construction geometry and is not cut. The contours are already kerf-compensated, so set no compensation in the laser software."
        ),
    });
    Ok(ExportPlan { delete, sheets, reply: crate::i18n::reply_keys(reply) })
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
}

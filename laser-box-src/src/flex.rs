//! Flex-Boxen: Die Wand ist ein Streifen, der sich dank Lebendscharnier (versetzte Schlitze) um
//! einen Umriss aus Geraden und Kreisbögen biegen lässt. Boden und Deckel sind flache Platten mit
//! Schlitzen, in die Laschen an der Unter- und Oberkante des Streifens greifen.
//!
//! Der Umriss ist die Innenkante der Wand, gegen den Uhrzeigersinn, tangentenstetig (Ecken sind
//! verrundet). Die Wand reicht von dort um die Materialstärke nach außen. Längen im flachen
//! Streifen werden auf der Mittellinie gemessen, wo sich das Holz beim Biegen nicht dehnt.

use std::f64::consts::{PI, TAU};

use serde_json::json;

use crate::boxes::{Built, Kind, Params};
use crate::geom::{Contour, Node, P, Shape, arc, line, p};
use crate::panel::{Panel, Place, X, Y, Z, v3};

/// Ein Stück des Umrisses.
#[derive(Clone, Copy, Debug)]
pub enum Seg {
    Line(P, P),
    /// Bogen um `c` mit Radius `r` ab Winkel `a0`, Winkel `sw` (positiv: gegen den Uhrzeigersinn,
    /// nach außen gewölbt; negativ: nach innen gewölbt)
    Arc { c: P, r: f64, a0: f64, sw: f64 },
}

impl Seg {
    /// Punkt beim Anteil `f`, um `d` nach außen versetzt.
    pub fn at(&self, f: f64, d: f64) -> P {
        match *self {
            Seg::Line(a, b) => a.add(b.sub(a).mul(f)).add(b.sub(a).norm().right().mul(d)),
            Seg::Arc { c, r, a0, sw } => {
                let rr = r + d * sw.signum();
                let an = a0 + sw * f;
                p(c.x + rr * an.cos(), c.y + rr * an.sin())
            }
        }
    }

    pub fn len(&self, d: f64) -> f64 {
        match *self {
            Seg::Line(a, b) => a.dist(b),
            Seg::Arc { r, sw, .. } => (r + d * sw.signum()) * sw.abs(),
        }
    }

    pub(crate) fn node(&self, f: f64, d: f64, forward: bool) -> Node {
        let pt = self.at(f, d);
        match *self {
            Seg::Line(..) => line(pt),
            Seg::Arc { c, sw, .. } => arc(pt, c, (sw > 0.0) == forward),
        }
    }
}

/// Umriss mit Längen auf einer Versatzlinie (für den Streifen: der Mittellinie).
pub struct Outline {
    pub segs: Vec<Seg>,
    pub(crate) lens: Vec<f64>,
    pub(crate) cum: Vec<f64>,
    pub total: f64,
}

impl Outline {
    pub fn new(segs: Vec<Seg>, d_mid: f64) -> Outline {
        let lens: Vec<f64> = segs.iter().map(|s| s.len(d_mid)).collect();
        let mut cum = vec![0.0];
        for l in &lens {
            cum.push(cum.last().unwrap() + l);
        }
        let total = *cum.last().unwrap();
        Outline { segs, lens, cum, total }
    }

    fn locate(&self, u: f64) -> (usize, f64) {
        let u = u.rem_euclid(self.total);
        let mut i = self.cum.partition_point(|&c| c <= u).saturating_sub(1).min(self.segs.len() - 1);
        let mut f = (u - self.cum[i]) / self.lens[i];
        if f > 1.0 - 1e-12 {
            i = (i + 1) % self.segs.len();
            f = 0.0;
        }
        (i, f.max(0.0))
    }

    /// Stücke (Segment, von, bis) zwischen u0 und u1 (u1 > u0, darf über das Ende laufen).
    pub fn pieces(&self, u0: f64, u1: f64) -> Vec<(usize, f64, f64)> {
        let mut out = Vec::new();
        let mut u = u0;
        let mut guard = 0;
        while u < u1 - 1e-9 && guard < 10_000 {
            guard += 1;
            let (i, f) = self.locate(u);
            let rest = (1.0 - f) * self.lens[i];
            let step = rest.min(u1 - u);
            let f1 = if self.lens[i] > 0.0 { f + step / self.lens[i] } else { 1.0 };
            out.push((i, f, f1.min(1.0)));
            u += step.max(1e-12);
        }
        out
    }

    pub fn at(&self, u: f64, d: f64) -> P {
        let (i, f) = self.locate(u);
        self.segs[i].at(f, d)
    }

    /// Der ganze Umriss, um `d` nach außen versetzt, als geschlossene Kontur.
    pub fn contour(&self, d: f64) -> Contour {
        Contour { nodes: self.pieces(0.0, self.total).iter().map(|&(i, f0, _)| self.segs[i].node(f0, d, true)).collect() }.cleaned()
    }

    /// Außenkante (d = t) mit Aussparungen bis zur Innenkante (d = 0) an den Laschen: so sitzen
    /// die Laschen bündig in der Platte. `tabs` absolut ab `start`, aufsteigend.
    pub fn notched(&self, t: f64, start: f64, tabs: &[(f64, f64)]) -> Contour {
        let mut nodes: Vec<Node> = Vec::new();
        let mut u = start;
        for &(a, b) in tabs {
            nodes.extend(self.pieces(u, a).iter().map(|&(i, f0, _)| self.segs[i].node(f0, t, true)));
            nodes.push(line(self.at(a, t)));
            nodes.extend(self.pieces(a, b).iter().map(|&(i, f0, _)| self.segs[i].node(f0, 0.0, true)));
            nodes.push(line(self.at(b, 0.0)));
            u = b;
        }
        nodes.extend(self.pieces(u, start + self.total).iter().map(|&(i, f0, _)| self.segs[i].node(f0, t, true)));
        Contour { nodes }.cleaned().oriented(true)
    }

    /// Wandband zwischen u0 und u1: innen (d = 0) bis außen (d = t).
    pub fn band(&self, u0: f64, u1: f64, t: f64) -> Contour {
        let ps = self.pieces(u0, u1);
        let mut nodes: Vec<Node> = ps.iter().map(|&(i, f0, _)| self.segs[i].node(f0, 0.0, true)).collect();
        nodes.push(line(self.at(u1, 0.0)));
        nodes.extend(ps.iter().rev().map(|&(i, _, f1)| self.segs[i].node(f1, t, false)));
        nodes.push(line(self.at(u0, t)));
        Contour { nodes }.cleaned().oriented(true)
    }

    /// Bereiche (u von, u bis), in denen der Streifen gebogen wird.
    pub fn bends(&self) -> Vec<(f64, f64)> {
        self.segs
            .iter()
            .enumerate()
            .filter(|(_, s)| matches!(s, Seg::Arc { .. }))
            .map(|(i, _)| (self.cum[i], self.cum[i + 1]))
            .collect()
    }

    /// Mitte der längsten Geraden (dort liegt die erste Stoßfuge), sonst der Anfang.
    pub fn seam_start(&self) -> f64 {
        self.segs
            .iter()
            .enumerate()
            .filter(|(_, s)| matches!(s, Seg::Line(..)))
            .max_by(|a, b| self.lens[a.0].total_cmp(&self.lens[b.0]))
            .map(|(i, _)| self.cum[i] + self.lens[i] / 2.0)
            .unwrap_or(0.0)
    }
}

/// Vieleck mit verrundeten Ecken (Radius je Ecke; positiv nach außen, negativ nach innen gewölbte
/// Ecken entstehen von selbst aus der Drehrichtung). Ecken gegen den Uhrzeigersinn.
pub fn rounded_polygon(v: &[P], r: &[f64]) -> Result<Vec<Seg>, String> {
    let n = v.len();
    let mut corners = Vec::with_capacity(n);
    for i in 0..n {
        let (a, b, c) = (v[(i + n - 1) % n], v[i], v[(i + 1) % n]);
        let din = b.sub(a).norm();
        let dout = c.sub(b).norm();
        let turn = din.cross(dout).atan2(din.dot(dout));
        let tl = r[i] * (turn.abs() / 2.0).tan();
        let t1 = b.sub(din.mul(tl));
        let t2 = b.add(dout.mul(tl));
        // Mittelpunkt links (nach außen gewölbt) bzw. rechts (nach innen gewölbt) der Kante
        let left = p(-din.y, din.x);
        let center = t1.add(left.mul(r[i] * turn.signum()));
        let a0 = (t1.y - center.y).atan2(t1.x - center.x);
        corners.push((t1, t2, tl, center, a0, turn));
    }
    let mut segs = Vec::new();
    for i in 0..n {
        let (_, t2, tl, ..) = corners[i];
        let (n1, _, tl1, ..) = corners[(i + 1) % n];
        let edge = v[(i + 1) % n].dist(v[i]);
        if tl + tl1 > edge + 1e-6 {
            return Err(t!(
                format!("Eckenradius zu groß: Kante {} ist nur {:.1} mm lang", i + 1, edge),
                format!("Corner radius too large: edge {} is only {:.1} mm long", i + 1, edge)
            ));
        }
        if r[i] > 0.0 && corners[i].5.abs() > 1e-9 {
            let (_, _, _, c, a0, turn) = corners[i];
            segs.push(Seg::Arc { c, r: r[i], a0, sw: turn });
        }
        if t2.dist(n1) > 1e-9 {
            segs.push(Seg::Line(t2, n1));
        }
    }
    Ok(segs)
}

/// Kreis mit Mittelpunkt c, in zwei Halbkreisen (Start hinten, bei 90°).
pub fn circle(c: P, r: f64) -> Vec<Seg> {
    vec![Seg::Arc { c, r, a0: PI / 2.0, sw: PI }, Seg::Arc { c, r, a0: 1.5 * PI, sw: PI }]
}

/// Herz der Breite `w`: auf der Spitze stehendes Quadrat mit zwei Halbkreisen, Spitze mit `rt`
/// verrundet, die Kerbe oben mit `rc` (nach innen gewölbt).
pub fn heart(w: f64, rt: f64, rc: f64) -> Result<Vec<Seg>, String> {
    let s2 = 2f64.sqrt();
    let a = w / (1.0 + 1.0 / s2);
    let q = a / (2.0 * s2);
    let (cl, cr) = (p(-q, 3.0 * q), p(q, 3.0 * q));
    let r = a / 2.0;
    // Kerbe: Kreis mit Radius rc, außen an beiden Bögen anliegend, auf der Mittelachse
    let yc = 3.0 * q + ((r + rc).powi(2) - q * q).sqrt();
    let cc = p(0.0, yc);
    let tr = cr.add(cc.sub(cr).norm().mul(r)); // Berührpunkt rechts
    let tlp = cl.add(cc.sub(cl).norm().mul(r));
    // Spitze: zwei Geraden unter 90°, verrundet
    let tip = p(0.0, 0.0);
    let (rv, lv) = (p(a / s2, a / s2), p(-a / s2, a / s2));
    let d1 = rv.sub(tip).norm();
    let tl = rt * (PI / 4.0).tan();
    let t_in = tip.add(p(-d1.x, d1.y).mul(tl)); // auf der linken Geraden
    let t_out = tip.add(d1.mul(tl));
    if tl >= a * 0.8 {
        return Err(t!("Spitzenradius zu groß für das Herz", "Tip radius too large for the heart").into());
    }
    let ang = |c: P, q: P| (q.y - c.y).atan2(q.x - c.x);
    let ar0 = ang(cr, rv);
    let ar1 = ang(cr, tr);
    let al0 = ang(cl, tlp);
    let al1 = ang(cl, lv);
    let ccw = |a0: f64, a1: f64| (a1 - a0).rem_euclid(TAU);
    // Kerbe im Uhrzeigersinn von rechts nach links
    let ac0 = ang(cc, tr);
    let ac1 = ang(cc, tlp);
    let cw = -(ac0 - ac1).rem_euclid(TAU);
    let tip_c = p(0.0, tl * s2);
    let at0 = ang(tip_c, t_in);
    Ok(vec![
        Seg::Line(t_out, rv),
        Seg::Arc { c: cr, r, a0: ar0, sw: ccw(ar0, ar1) },
        Seg::Arc { c: cc, r: rc, a0: ac0, sw: cw },
        Seg::Arc { c: cl, r, a0: al0, sw: ccw(al0, al1) },
        Seg::Line(lv, t_in),
        Seg::Arc { c: tip_c, r: rt, a0: at0, sw: PI / 2.0 },
    ])
}

/// Sargform: Fuß schmal, Schulter breit, Kopf mittel.
pub fn coffin(w: f64, l: f64, r: f64) -> Result<Vec<Seg>, String> {
    let (wf, wh, ys) = (0.55 * w, 0.7 * w, 0.68 * l);
    let v = [p(-wf / 2.0, 0.0), p(wf / 2.0, 0.0), p(w / 2.0, ys), p(wh / 2.0, l), p(-wh / 2.0, l), p(-w / 2.0, ys)];
    rounded_polygon(&v, &[r; 6])
}

/// Regelmäßiges Vieleck mit Umkreis-Durchmesser `d`, eine Kante unten waagrecht.
pub fn regular(n: usize, d: f64, r: f64) -> Result<Vec<Seg>, String> {
    let rad = d / 2.0;
    let start = -PI / 2.0 - PI / n as f64;
    let v: Vec<P> = (0..n).map(|k| {
        let a = start + TAU * k as f64 / n as f64;
        p(rad * a.cos(), rad * a.sin())
    }).collect();
    rounded_polygon(&v, &vec![r; n])
}

/// Rechteck mit runden oder abgeschrägten Ecken.
pub fn rounded_rect(x: f64, y: f64, r: f64, chamfer: bool, bend: f64) -> Result<Vec<Seg>, String> {
    if !chamfer {
        return rounded_polygon(&[p(0.0, 0.0), p(x, 0.0), p(x, y), p(0.0, y)], &[r; 4]);
    }
    let v = [p(r, 0.0), p(x - r, 0.0), p(x, r), p(x, y - r), p(x - r, y), p(r, y), p(0.0, y - r), p(0.0, r)];
    rounded_polygon(&v, &[bend; 8])
}

/// Flache Form eines Wandstücks der Länge `l` und Höhe `h` mit Laschen unten/oben und den
/// Schlitzen des Lebendscharniers in den Biegebereichen.
#[allow(clippy::too_many_arguments)]
fn strip(l: f64, h: f64, t: f64, tabs_bottom: &[(f64, f64)], tabs_top: &[(f64, f64)], bends: &[(f64, f64)], gap: f64, bridge: f64) -> Shape {
    let mut nodes = vec![line(p(0.0, 0.0))];
    for &(a, b) in tabs_bottom {
        nodes.extend([line(p(a, 0.0)), line(p(a, -t)), line(p(b, -t)), line(p(b, 0.0))]);
    }
    nodes.extend([line(p(l, 0.0)), line(p(l, h))]);
    for &(a, b) in tabs_top.iter().rev() {
        nodes.extend([line(p(b, h)), line(p(b, h + t)), line(p(a, h + t)), line(p(a, h))]);
    }
    nodes.push(line(p(0.0, h)));
    // An den Laschen bleiben die Schlitze geschlossen, sonst laufen sie offen durch den Rand
    let near = |s: f64, tabs: &[(f64, f64)]| tabs.iter().any(|&(a, b)| s > a - gap && s < b + gap);
    let lo = |s: f64| if near(s, tabs_bottom) { bridge } else { 0.0 };
    let hi = |s: f64| if near(s, tabs_top) { h - bridge } else { h };
    let lines = slits(l, h, bends, gap, bridge, &lo, &hi);
    Shape { outer: Contour { nodes }, holes: vec![], circles: vec![], lines }
}

/// Schlitze eines Lebendscharniers in einem Streifen der Länge `l` und Breite `h`: Spalten im
/// Abstand `gap` über den Biegebereichen (je 2 mm verlängert), Schlitze mit Stegen `bridge`.
/// Jede zweite Spalte ist um eine halbe Teilung versetzt und läuft offen durch beide Ränder (wie
/// bei boxes.py), damit auch die Randstreifen biegsam bleiben; die anderen enden einen halben Steg
/// vor dem Rand. `lo(s)`/`hi(s)` begrenzen die Schlitze quer: Liegt die Grenze nicht am Rand
/// (0 bzw. h), etwa an einer Lasche oder Aussparung, bleibt der Schlitz dort geschlossen.
pub(crate) fn slits(l: f64, h: f64, bends: &[(f64, f64)], gap: f64, bridge: f64, lo: &dyn Fn(f64) -> f64, hi: &dyn Fn(f64) -> f64) -> Vec<(P, P)> {
    let mut lines = Vec::new();
    let n = (h / (25.0 + bridge)).round().max(1.0);
    let period = h / n;
    // Biegebereiche um 2 mm verlängern und zusammenlegen, wo sie sich berühren
    let mut zones: Vec<(f64, f64)> = bends.iter().map(|&(a, b)| ((a - 2.0).max(1.0), (b + 2.0).min(l - 1.0))).collect();
    zones.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut merged: Vec<(f64, f64)> = Vec::new();
    for z in zones {
        match merged.last_mut() {
            Some(m) if z.0 <= m.1 + gap => m.1 = m.1.max(z.1),
            _ => merged.push(z),
        }
    }
    // über den Rand hinaus, damit der Schnitt sicher durchgeht (die Laserfuge sitzt außen)
    const OVER: f64 = 0.3;
    for (from, to) in merged {
        if to - from < gap {
            continue;
        }
        let cols = ((to - from) / gap).floor() as usize + 1;
        let off = (to - from - (cols - 1) as f64 * gap) / 2.0;
        for k in 0..cols {
            let s = from + off + k as f64 * gap;
            let (vlo, vhi) = (lo(s), hi(s));
            let shift = if k % 2 == 0 { 0.0 } else { period / 2.0 };
            let mut j = -1.0;
            while shift + j * period < h {
                let a = shift + j * period + bridge / 2.0;
                let b = shift + (j + 1.0) * period - bridge / 2.0;
                j += 1.0;
                let a2 = if a < 0.0 && vlo <= 0.0 { -OVER } else { a.max(vlo) };
                let b2 = if b > h && vhi >= h { h + OVER } else { b.min(vhi) };
                if b2 - a2 >= 6.0 {
                    lines.push((p(s, a2), p(s, b2)));
                }
            }
        }
    }
    lines
}

/// Wie der Deckel einer Flex-Box sitzt.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lid {
    /// mit Laschen fest wie der Boden
    Fixed,
    /// aufgelegt, mit einer kleineren Platte darunter, die innen in die Wand greift
    Loose,
    None,
}

pub fn lid_from(s: &str) -> Lid {
    match s {
        "fest" | "fixed" => Lid::Fixed,
        "keiner" | "none" => Lid::None,
        _ => Lid::Loose,
    }
}

pub fn build(pr: &Params) -> Result<Built, String> {
    let t = pr.t;
    let h = pr.h;
    let r = pr.corner_r;
    let need = |c: bool, msg: (&str, &str)| if c { Ok(()) } else { Err(t!(msg.0.to_string(), msg.1.to_string())) };
    need(t > 0.0 && t <= 12.0, ("Materialstärke 0 bis 12 mm", "Material thickness 0 to 12 mm"))?;
    need(h >= 4.0 * t + 10.0, ("Die Höhe ist zu klein für Laschen und Schlitze", "The height is too small for tabs and slits"))?;
    // Umriss (Innenkante der Wand)
    let segs = match pr.kind {
        Kind::Rounded => {
            need(pr.x >= 2.0 * r + 5.0 && pr.y >= 2.0 * r + 5.0, ("Breite und Tiefe müssen größer als zwei Eckenradien sein", "Width and depth must exceed two corner radii"))?;
            rounded_rect(pr.x, pr.y, r, pr.chamfer, (2.0 * t + 2.0).max(4.0))?
        }
        Kind::Round => {
            need(pr.x >= 30.0, ("Durchmesser mindestens 30 mm", "Diameter at least 30 mm"))?;
            circle(p(0.0, 0.0), pr.x / 2.0)
        }
        Kind::Polygon => {
            need((3..=12).contains(&pr.n_sides), ("3 bis 12 Ecken", "3 to 12 corners"))?;
            regular(pr.n_sides as usize, pr.x, r)?
        }
        Kind::Heart => {
            need(pr.x >= 60.0, ("Herz mindestens 60 mm breit", "Heart at least 60 mm wide"))?;
            heart(pr.x, r, (t + 3.0).max(5.0))?
        }
        Kind::Coffin => {
            need(pr.x >= 40.0 && pr.y >= pr.x, ("Sarg: Breite mindestens 40 mm, Länge mindestens so groß wie die Breite", "Coffin: width at least 40 mm, length at least the width"))?;
            coffin(pr.x, pr.y, r)?
        }
        _ => unreachable!(),
    };
    // Bögen: nach außen mindestens 2·t, nach innen größer als t (sonst kein Versatz möglich)
    for s in &segs {
        if let Seg::Arc { r, sw, .. } = *s {
            if sw > 0.0 && r < 2.0 * t - 1e-9 {
                return Err(t!(format!("Biegeradius {r:.1} mm ist zu eng; mindestens 2 × Materialstärke"), format!("Bend radius {r:.1} mm is too tight; at least 2 × the thickness")));
            }
            if sw < 0.0 && r <= t + 1.0 {
                return Err(t!("Die Kerbe ist zu eng für die Materialstärke", "The notch is too tight for the thickness").into());
            }
        }
    }
    let ol = Outline::new(segs, t / 2.0);
    let lid = pr.lid;
    // Wandstücke: so viele, dass jedes höchstens ~380 mm lang ist (passt auf A3), mindestens 2
    let n = if pr.pieces > 0 { pr.pieces as usize } else { ((ol.total / 380.0).ceil() as usize).max(2) };
    need((1..=12).contains(&n), ("1 bis 12 Wandstücke", "1 to 12 wall pieces"))?;
    let l = ol.total / n as f64;
    let u_start = ol.seam_start();
    // Laschen
    let f = if pr.finger > 0.0 { pr.finger } else { 2.0 * t };
    let e = f / 2.0 + 2.0;
    need(l >= 2.0 * e + f, ("Wandstücke zu kurz für Laschen; weniger Stücke wählen", "Wall pieces too short for tabs; choose fewer pieces"))?;
    let k = (((l - 2.0 * e) / (3.0 * f)).floor() as usize + 1).max(2);
    let tabs: Vec<(f64, f64)> = (0..k).map(|j| {
        let c = e + j as f64 * (l - 2.0 * e) / (k - 1) as f64;
        (c - f / 2.0, c + f / 2.0)
    }).collect();
    let tabs_top: &[(f64, f64)] = if lid == Lid::Fixed { &tabs } else { &[] };

    let mut panels = Vec::new();
    // Laschen absolut (u) für die Aussparungen in Boden und Deckel
    let mut notches: Vec<(f64, f64)> = Vec::new();
    let flat_xy = |z: f64| Place { o: v3(0.0, 0.0, z), u: X, v: Y, w: Z };
    for i in 0..n {
        let u0 = u_start + i as f64 * l;
        let u1 = u0 + l;
        // Biegebereiche in Stück-Koordinaten (Umriss evtl. mehrfach umlaufend betrachten)
        let mut bends = Vec::new();
        for &(a, b) in &ol.bends() {
            for wrap in [-1.0, 0.0, 1.0, 2.0] {
                let (a2, b2) = (a + wrap * ol.total - u0, b + wrap * ol.total - u0);
                if b2 > 0.0 && a2 < l {
                    bends.push((a2.max(0.0), b2.min(l)));
                }
            }
        }
        let shape = strip(l, h, t, &tabs, tabs_top, &bends, pr.flex_gap, pr.flex_bridge);
        notches.extend(tabs.iter().map(|&(a, b)| (u0 + a, u0 + b)));
        let tab_shapes: Vec<Shape> = tabs.iter().map(|&(a, b)| Shape { outer: ol.band(u0 + a, u0 + b, t), ..Default::default() }).collect();
        let mut solid = vec![
            (flat_xy(t), vec![Shape { outer: ol.band(u0, u1, t), ..Default::default() }], h),
            (flat_xy(0.0), tab_shapes.clone(), t),
        ];
        if lid == Lid::Fixed {
            solid.push((flat_xy(t + h), tab_shapes, t));
        }
        let name = if n == 1 { t!("Wand", "Wall").to_string() } else { format!("{} {}", t!("Wand", "Wall"), i + 1) };
        let mut pn = Panel::new(&name, l, h, t, flat_xy(0.0));
        pn.custom = Some(shape);
        pn.solid = Some(solid);
        panels.push(pn);
    }
    // Boden und Deckel: Außenkante mit Aussparungen für die Laschen
    let plate = ol.notched(t, u_start, &notches);
    let outer = ol.contour(t);
    let mut bottom = Panel::new(t!("Boden", "Bottom"), 0.0, 0.0, t, flat_xy(0.0));
    bottom.custom = Some(Shape { outer: plate.clone(), ..Default::default() });
    panels.push(bottom);
    match lid {
        Lid::Fixed => {
            let mut top = Panel::new(t!("Deckel", "Lid"), 0.0, 0.0, t, flat_xy(t + h));
            top.custom = Some(Shape { outer: plate.clone(), ..Default::default() });
            panels.push(top);
        }
        Lid::Loose => {
            let mut top = Panel::new(t!("Deckel", "Lid"), 0.0, 0.0, t, flat_xy(t + h));
            top.custom = Some(Shape { outer: outer.clone(), ..Default::default() });
            panels.push(top);
            let mut plug = Panel::new(t!("Deckel-Einsatz", "Lid insert"), 0.0, 0.0, t, flat_xy(h));
            plug.custom = Some(Shape { outer: ol.contour(-pr.clearance.max(0.2)), ..Default::default() });
            panels.push(plug);
        }
        Lid::None => {}
    }
    let mut info = json!({
        "typ": crate::boxes::kind_name(pr.kind),
        "staerke_mm": t,
        "wand": {
            "stuecke": n,
            "laenge_mm": r2(l),
            "umfang_mm": r2(ol.total),
            "laschen_je_kante": k,
            "hinweis": t!(
                "Die Wand ist in Stücke geteilt, die stumpf aneinanderstoßen; die Laschen halten die Enden in Boden und Deckel. Biegebereiche haben Schlitze (Lebendscharnier): schneiden, nicht gravieren. Das Holz vorsichtig vorbiegen; leicht anfeuchten hilft bei engen Radien.",
                "The wall is split into pieces that butt against each other; the tabs hold the ends in the bottom and lid. Bending zones have slits (living hinge): cut them, do not engrave. Pre-bend the wood gently; slightly dampening it helps with tight radii."
            )
        },
    });
    if lid == Lid::Loose {
        info["deckel"] = json!(t!("Aufgelegt: der Einsatz unter dem Deckel greift innen in die Wand und wird an den Deckel geleimt.", "Loose: the insert under the lid fits inside the wall and is glued to the lid."));
    }
    Ok(Built { panels, info, layout: None, hinge: None })
}

fn r2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn closed(segs: &[Seg]) {
        for i in 0..segs.len() {
            let a = segs[i].at(1.0, 0.0);
            let b = segs[(i + 1) % segs.len()].at(0.0, 0.0);
            assert!(a.dist(b) < 1e-6, "Lücke nach Segment {i}: {a:?} → {b:?}");
        }
    }

    #[test]
    fn outlines_are_closed() {
        closed(&rounded_rect(100.0, 80.0, 15.0, false, 6.0).unwrap());
        closed(&rounded_rect(100.0, 80.0, 15.0, true, 6.0).unwrap());
        closed(&circle(p(0.0, 0.0), 40.0));
        closed(&regular(6, 120.0, 10.0).unwrap());
        closed(&heart(120.0, 10.0, 6.0).unwrap());
        closed(&coffin(80.0, 180.0, 8.0).unwrap());
    }

    fn area(c: &Contour) -> f64 {
        let pts = c.polyline(512);
        (0..pts.len()).map(|i| pts[i].cross(pts[(i + 1) % pts.len()])).sum::<f64>().abs() / 2.0
    }

    #[test]
    fn band_area_matches_length() {
        // Fläche des Wandbands = Mittellinienlänge × Stärke
        let ol = Outline::new(rounded_rect(100.0, 80.0, 15.0, false, 6.0).unwrap(), 1.5);
        let c = ol.band(10.0, 10.0 + ol.total / 2.0, 3.0);
        assert!((area(&c) - ol.total / 2.0 * 3.0).abs() < 0.05, "{} vs {}", area(&c), ol.total * 1.5);
        let ol = Outline::new(heart(120.0, 10.0, 6.0).unwrap(), 1.5);
        let c = ol.band(0.0, ol.total / 2.0, 3.0);
        assert!((area(&c) - ol.total / 2.0 * 3.0).abs() < 0.05, "{} vs {}", area(&c), ol.total * 1.5);
    }
}

/// Rollladenbox (wie boxes.py ShutterBox): Der Deckel ist ein biegsamer Rollladen, der in einer
/// Nut der doppelten Seitenwände über die abgerundete Vorderkante nach hinten gleitet und dort
/// innen an der Rückseite nach unten verschwindet.
///
/// Seitenansicht (y nach hinten, z nach oben): Rechteck Tiefe × Höhe, oben vorn und hinten mit
/// dem Eckenradius gerundet. Jede Seite besteht aus einer vollen Außenwand und einer inneren Lage
/// aus Rand (Ring der Breite `m`) und Kern; dazwischen läuft der Rollladen.
pub fn shutter(pr: &Params) -> Result<Built, String> {
    let (t, x, d, h) = (pr.t, pr.x, pr.y, pr.h);
    let c = pr.clearance.max(0.3);
    let m = (2.0 * t).max(6.0);
    let r = pr.corner_r;
    let g = m + t + c; // vom Außenrand bis zum Kern
    let need = |ok: bool, de: String, en: String| if ok { Ok(()) } else { Err(t!(de, en)) };
    need(r >= g + 2.0 * t + 3.0, format!("Eckenradius mindestens {:.0} mm (Rand, Nut und Biegung)", g + 2.0 * t + 3.0), format!("Corner radius at least {:.0} mm (rim, groove and bend)", g + 2.0 * t + 3.0))?;
    need(d >= 2.0 * r + 10.0 && h >= r + 30.0, "Tiefe oder Höhe zu klein für den Eckenradius".into(), "Depth or height too small for the corner radius".into())?;
    let hf = if pr.front_h > 0.0 { pr.front_h } else { h / 3.0 };
    need(hf >= 2.0 * t + 5.0 && hf <= h - r - 10.0, format!("Fronthöhe zwischen {:.0} und {:.0} mm", 2.0 * t + 5.0, h - r - 10.0), format!("Front height between {:.0} and {:.0} mm", 2.0 * t + 5.0, h - r - 10.0))?;
    // Seitenprofile (2D: x = Tiefe y, y = Höhe z)
    let profile = |inset: f64| -> Result<Contour, String> {
        let v = [p(inset, inset), p(d - inset, inset), p(d - inset, h - inset), p(inset, h - inset)];
        let rr = r - inset;
        Ok(Outline::new(rounded_polygon(&v, &[0.0, 0.0, rr, rr])?, 0.0).contour(0.0))
    };
    let outer = profile(0.0)?;
    let rim_in = profile(m)?;
    let core = profile(g)?;
    // Führung: Innenkante des Rands, im Uhrzeigersinn von vorn unten über oben nach hinten unten;
    // positiver Versatz zeigt nach innen
    let rt = r - m;
    let track = vec![
        Seg::Line(p(m, m), p(m, h - r)),
        Seg::Arc { c: p(r, h - r), r: rt, a0: PI, sw: -PI / 2.0 },
        Seg::Line(p(r, h - m), p(d - r, h - m)),
        Seg::Arc { c: p(d - r, h - r), r: rt, a0: PI / 2.0, sw: -PI / 2.0 },
        Seg::Line(p(d - m, h - r), p(d - m, m)),
    ];
    let mid = c / 2.0 + t / 2.0;
    let ol = Outline::new(track, mid);
    let u0 = hf - m;
    let ls = (h - r - hf) + (rt - mid) * PI / 2.0 + (d - 2.0 * r);
    let u1 = u0 + ls;
    // Band des Rollladens: d von c/2 bis c/2 + t (Outline::band rechnet ab d = 0, darum verschoben)
    let shifted: Vec<Seg> = ol.segs.iter().map(|s| match *s {
        Seg::Line(a, b) => {
            let n = b.sub(a).norm().right().mul(c / 2.0);
            Seg::Line(a.add(n), b.add(n))
        }
        Seg::Arc { c: cc, r: rr, a0, sw } => Seg::Arc { c: cc, r: rr - c / 2.0, a0, sw },
    }).collect();
    let band = Outline::new(shifted, t / 2.0).band(u0, u1, t);
    let yz = |xo: f64| Place { o: v3(xo, 0.0, 0.0), u: Y, v: Z, w: X };
    let mut panels = Vec::new();
    for (side, x_out, x_in) in [(t!("links", "left"), -2.0 * t, -t), (t!("rechts", "right"), x + t, x)] {
        let mut w = Panel::new(&format!("{} {side}", t!("Seite", "Side")), d, h, t, yz(x_out));
        w.custom = Some(Shape { outer: outer.clone(), ..Default::default() });
        panels.push(w);
        let mut rim = Panel::new(&format!("{} {side}", t!("Rand", "Rim")), d, h, t, yz(x_in));
        rim.custom = Some(Shape { outer: outer.clone(), holes: vec![rim_in.clone()], ..Default::default() });
        panels.push(rim);
        let mut k = Panel::new(&format!("{} {side}", t!("Kern", "Core")), d, h, t, yz(x_in));
        k.custom = Some(Shape { outer: core.clone(), ..Default::default() });
        panels.push(k);
    }
    // Boden, Front (in der Ebene des Rollladens), Rückwand (innen vor der Nut)
    let yf = m + c / 2.0;
    let yb = d - g;
    panels.push(Panel::new(t!("Boden", "Bottom"), x, yb - yf, t, Place { o: v3(0.0, yf, 0.0), u: X, v: Y, w: Z }));
    panels.push(Panel::new(t!("Front", "Front"), x, hf - t, t, Place { o: v3(0.0, yf, t), u: X, v: Z, w: Y }));
    panels.push(Panel::new(t!("Rückwand", "Back"), x, h - r - t, t, Place { o: v3(0.0, yb - t, t), u: X, v: Z, w: Y }));
    // Rollladen: flach ein Streifen mit Schlitzen über die ganze Länge
    let width = x + 2.0 * t - 2.0 * c;
    let mut sh = Panel::new(t!("Rollladen", "Shutter"), ls, width, t, yz(-t + c));
    sh.custom = Some(strip(ls, width, t, &[], &[], &[(0.0, ls)], pr.flex_gap, pr.flex_bridge));
    sh.solid = Some(vec![(yz(-t + c), vec![Shape { outer: band, ..Default::default() }], width)]);
    panels.push(sh);
    let info = json!({
        "typ": crate::boxes::kind_name(pr.kind),
        "staerke_mm": t,
        "innenmass_mm": [r2(x), r2(yb - t - yf - t), r2(h - t)],
        "rollladen": {
            "laenge_mm": r2(ls),
            "breite_mm": r2(width),
            "nut_mm": r2(t + c),
            "hinweis": t!(
                "Kern und Rand jeder Seite auf die Außenwand leimen; dazwischen bleibt die Nut. Den Rollladen von hinten unten einfädeln und nach vorn schieben, bis er auf der Front aufsitzt. Eine kleine Griffleiste vorn auf den Rollladen leimen.",
                "Glue the core and rim of each side onto the outer wall; the groove stays between them. Thread the shutter in from the back bottom and push it forward until it rests on the front. Glue a small grip strip onto the front of the shutter."
            )
        }
    });
    Ok(Built { panels, info, layout: None, hinge: None })
}

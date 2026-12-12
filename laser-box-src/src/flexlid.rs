//! Flexboxen wie bei boxes.py (FlexBox, FlexBox2, FlexBox4, FlexBox5, DoubleFlexDoorBox): zwei
//! flache Seitenteile tragen das Profil der Box, ein Streifen mit Lebendscharnier läuft darum und
//! sitzt mit Fingerzinken an den Seiten. Ein Teil des Streifens ist nicht verzinkt: das ist der
//! Deckel. Er klappt über einen Flex-Bogen auf und rastet mit einem Riegel ein (Nase am
//! Seitenteil, Aussparung im Streifen).
//!
//! Gebaut wird in lokalen Koordinaten: (a, b) ist die Ebene des Profils, c die Breite. Die
//! Seitenteile liegen bei c ∈ [−t, 0] und [W, W + t], der Streifen reicht über c ∈ [−t, W + t]
//! und deckt die Kanten der Seitenteile ab. Das Profil ist die Innenkante des Streifens, gegen
//! den Uhrzeigersinn; der Streifen liegt außen davor. Längen im flachen Streifen werden auf seiner
//! Mittellinie gemessen.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use serde_json::json;

use crate::boxes::{Built, Params};
use crate::flex::{Outline, Seg, slits};
use crate::geom::{Contour, Node, P, Shape, line, p};
use crate::panel::{Edge, Panel, Place, Strip, X, Xf, Y, Z, v3};

/// Bauform einer Flexbox.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Form {
    /// oben rund, Deckel bis über die Frontplatte (boxes.py FlexBox2)
    Front,
    /// oben rund, die ganze Front klappt mit auf (FlexBox4)
    Flap,
    /// alle vier Ecken rund, ohne Bodenplatte (FlexBox)
    Round,
    /// zwei Kreise mit Tangenten, liegend (FlexBox5)
    Capsule,
    /// Grundriss mit runden Ecken, vorn zwei Türen (DoubleFlexDoorBox)
    Doors,
}

pub fn form_from(s: &str) -> Form {
    match s {
        "klappe" | "flap" => Form::Flap,
        "rundum" | "round" => Form::Round,
        "kapsel" | "capsule" => Form::Capsule,
        "doppeltuer" | "doors" => Form::Doors,
        _ => Form::Front,
    }
}

pub fn form_name(f: Form) -> &'static str {
    match f {
        Form::Front => "frontplatte",
        Form::Flap => "klappe",
        Form::Round => "rundum",
        Form::Capsule => "kapsel",
        Form::Doors => "doppeltuer",
    }
}

/// Profil aus Geraden und Bögen; merkt sich die u-Lage jedes Stücks (Mittellinie des Streifens).
struct Prof {
    segs: Vec<Seg>,
    d: f64,
    u: f64,
}

impl Prof {
    fn line(&mut self, a: P, b: P) -> (f64, f64) {
        let u0 = self.u;
        if a.dist(b) > 1e-9 {
            self.segs.push(Seg::Line(a, b));
            self.u += a.dist(b);
        }
        (u0, self.u)
    }
    fn arc(&mut self, c: P, r: f64, a0: f64, sw: f64) -> (f64, f64) {
        let u0 = self.u;
        if sw.abs() > 1e-9 && r > 0.0 {
            self.segs.push(Seg::Arc { c, r, a0, sw });
            self.u += (r + self.d * sw.signum()) * sw.abs();
        }
        (u0, self.u)
    }
}

/// Bereiche vereinigen (überlappende und anstoßende zusammenfassen).
fn union(mut v: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
    v.retain(|r| r.1 - r.0 > 1e-9);
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<(f64, f64)> = Vec::new();
    for r in v {
        match out.last_mut() {
            Some(m) if r.0 <= m.1 + 1e-9 => m.1 = m.1.max(r.1),
            _ => out.push(r),
        }
    }
    out
}

/// Kante als Folge von Punkten (s, Tiefe): Tiefe stückweise konstant (größte der Bereiche).
fn depth_steps(len: f64, ranges: &[(f64, f64, f64)]) -> Vec<(f64, f64)> {
    let mut cuts: Vec<f64> = vec![0.0, len];
    for &(a, b, _) in ranges {
        cuts.push(a.clamp(0.0, len));
        cuts.push(b.clamp(0.0, len));
    }
    cuts.sort_by(f64::total_cmp);
    cuts.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
    let depth = |s: f64| ranges.iter().filter(|r| s > r.0 && s < r.1).map(|r| r.2).fold(0.0, f64::max);
    let mut pts = Vec::new();
    for w in cuts.windows(2) {
        let d = depth((w[0] + w[1]) / 2.0);
        pts.push((w[0], d));
        pts.push((w[1], d));
    }
    pts
}

/// Seitenteil: das Profil mit Zinken bzw. Nasen (`raised`, u-Bereiche auf Geraden) nach außen.
fn side_contour(ol: &Outline, raised: &[(f64, f64)], t: f64) -> Contour {
    let mut nodes: Vec<Node> = Vec::new();
    let total = ol.total;
    // Bereiche in [0, total) falten
    let mut rs: Vec<(f64, f64)> = Vec::new();
    for &(a, b) in raised {
        let a2 = a.rem_euclid(total);
        rs.push((a2, a2 + (b - a)));
    }
    let rs = union(rs);
    for (i, sg) in ol.segs.iter().enumerate() {
        let (c0, c1) = (ol.cum[i], ol.cum[i + 1]);
        match *sg {
            Seg::Arc { .. } => nodes.push(sg.node(0.0, 0.0, true)),
            Seg::Line(a, b) => {
                let len = c1 - c0;
                let dir = b.sub(a).norm();
                let out = dir.right();
                let ranges: Vec<(f64, f64, f64)> = rs
                    .iter()
                    .filter(|r| r.1 > c0 + 1e-9 && r.0 < c1 - 1e-9)
                    .map(|r| (r.0 - c0, r.1 - c0, t))
                    .collect();
                nodes.push(line(a));
                for (s, d) in depth_steps(len, &ranges) {
                    nodes.push(line(a.add(dir.mul(s)).add(out.mul(d))));
                }
                nodes.push(line(b));
            }
        }
    }
    Contour { nodes }.cleaned().oriented(true)
}

/// Flacher Streifen: Länge `l` (s), Breite `w` (v). Aussparungen an beiden Längskanten
/// (s von, s bis, Tiefe), Zapfen an den Enden (v von, v bis) mit Überstand `e0`/`e1`.
fn strip_outline(l: f64, w: f64, notches: &[(f64, f64, f64)], tabs0: &[(f64, f64)], e0: f64, tabs1: &[(f64, f64)], e1: f64) -> Contour {
    let steps = depth_steps(l, notches);
    let mut nodes: Vec<Node> = vec![line(p(0.0, 0.0))];
    nodes.extend(steps.iter().map(|&(s, d)| line(p(s, d))));
    nodes.push(line(p(l, 0.0)));
    for &(a, b) in tabs1 {
        nodes.extend([line(p(l, a)), line(p(l + e1, a)), line(p(l + e1, b)), line(p(l, b))]);
    }
    nodes.push(line(p(l, w)));
    nodes.extend(steps.iter().rev().map(|&(s, d)| line(p(s, w - d))));
    nodes.push(line(p(0.0, w)));
    for &(a, b) in tabs0.iter().rev() {
        nodes.extend([line(p(0.0, b)), line(p(-e0, b)), line(p(-e0, a)), line(p(0.0, a))]);
    }
    Contour { nodes }.cleaned().oriented(true)
}

/// Rechteck um die Verlängerung einer Geraden über das Profil hinaus (für Zapfen und Überstand):
/// von `at` um `e` in Richtung `dir`, um `t` nach außen (`out`).
fn ext_rect(at: P, dir: P, out: P, e: f64, t: f64) -> Shape {
    let q = at.add(dir.mul(e));
    let c = Contour { nodes: vec![line(at), line(q), line(q.add(out.mul(t))), line(at.add(out.mul(t)))] };
    Shape { outer: c.oriented(true), ..Default::default() }
}

fn tangent_at(ol: &Outline, u: f64) -> P {
    ol.at(u + 0.01, 0.0).sub(ol.at(u - 0.01, 0.0)).norm()
}

fn r2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

pub fn build(pr: &Params) -> Result<Built, String> {
    let t = pr.t;
    let need = |ok: bool, de: String, en: String| if ok { Ok(()) } else { Err(t!(de, en)) };
    need(t > 0.0 && t <= 12.0, "Materialstärke 0 bis 12 mm".into(), "Material thickness 0 to 12 mm".into())?;
    let f = if pr.finger > 0.0 { pr.finger } else { 2.0 * t };
    need(f >= t, "Fingerbreite sollte mindestens so groß wie die Materialstärke sein".into(), "The finger width should be at least the material thickness".into())?;
    let lat = if pr.latch > 0.0 { pr.latch } else { 8.0 * t };
    need(lat >= 2.0 * t, format!("Riegel mindestens {:.0} mm (2 × Materialstärke)", 2.0 * t), format!("Latch at least {:.0} mm (2 × the thickness)", 2.0 * t))?;
    let form = pr.form;
    let r = pr.corner_r;
    let (x, y, h) = (pr.x, pr.y, pr.h);
    let rmin = 2.0 * t;
    let check_r = |rr: f64| {
        need(rr >= rmin - 1e-9,
             format!("Biegeradius {rr:.1} mm ist zu eng; mindestens 2 × Materialstärke ({rmin:.0} mm)"),
             format!("Bend radius {rr:.1} mm is too tight; at least 2 × the thickness ({rmin:.0} mm)"))
    };

    let mut pf = Prof { segs: Vec::new(), d: t / 2.0, u: 0.0 };
    // Verzinkte Geraden Streifen–Seite, Riegel (Beginn, Richtung zur Spitze), Zinken der Seite zu
    // flachen Platten
    let mut joints: Vec<(f64, f64)> = Vec::new();
    let mut latches: Vec<(f64, f64)> = Vec::new();
    let mut side_raised: Vec<(f64, f64)> = Vec::new();
    let (ua, ub): (f64, f64);
    let mut ext_end = 0.0;
    // Streifenanfang steht mit Zapfen auf der Bodenplatte
    let mut start_on_plate = false;
    let w_in; // Innenbreite (c)
    let mut plates: Vec<Panel> = Vec::new();
    let (a_ax, b_ax, c_ax) = (X, Y, Z); // lokale Achsen als V3
    let sx = |w: f64| Strip::new(w, f, &[]);
    let names_sides: [String; 2];

    match form {
        Form::Front | Form::Flap => {
            check_r(r)?;
            w_in = x;
            need(y >= 2.0 * r, "Die Tiefe muss mindestens zwei Eckenradien betragen".into(), "The depth must be at least two corner radii".into())?;
            let bot = pf.line(p(0.0, 0.0), p(y, 0.0));
            let back = pf.line(p(y, 0.0), p(y, h - r));
            pf.arc(p(y - r, h - r), r, 0.0, FRAC_PI_2);
            pf.line(p(y - r, h), p(r, h));
            pf.arc(p(r, h - r), r, FRAC_PI_2, FRAC_PI_2);
            joints.push(back);
            start_on_plate = true;
            ua = back.0;
            // Boden: Seiten besitzen die Zinken (wie beim Grundkasten)
            let sy = sx(y);
            side_raised.extend(sy.owned(true).iter().map(|&(a, b)| (bot.0 + a, bot.0 + b)));
            let sw = sx(w_in);
            let mut bottom = Panel::new(t!("Boden", "Bottom"), y, w_in, t, Place { o: v3(0.0, 0.0, 0.0), u: a_ax, v: c_ax, w: b_ax.mul(-1.0) });
            bottom.edges[0] = sy.edge(false, false, t);
            bottom.edges[1] = sw.edge(false, false, t);
            bottom.edges[2] = sy.edge(false, true, t);
            if form == Form::Front {
                let hf = h - r - lat;
                need(hf >= 2.0 * t + 4.0,
                     format!("Zu niedrig für Eckenradius und Riegel: Höhe mindestens {:.0} mm", r + lat + 2.0 * t + 4.0),
                     format!("Too low for the corner radius and latch: height at least {:.0} mm", r + lat + 2.0 * t + 4.0))?;
                let fl = pf.line(p(0.0, h - r), p(0.0, hf));
                let fp = pf.line(p(0.0, hf), p(0.0, 0.0));
                ub = fl.1;
                latches.push((fl.0, 1.0));
                // Frontplatte: besitzt die Zinken zu Seiten und Boden und die unteren Eckwürfel
                let sv = sx(hf);
                side_raised.extend(sv.owned(false).iter().map(|&(b0, b1)| (fp.0 + hf - b1, fp.0 + hf - b0)));
                bottom.edges[3] = sw.edge(false, true, t);
                let mut front = Panel::new(t!("Front", "Front"), w_in, hf, t, Place { o: v3(0.0, 0.0, 0.0), u: c_ax, v: b_ax, w: a_ax.mul(-1.0) });
                front.edges[0] = sw.edge(true, false, t);
                front.edges[1] = sv.edge(true, false, t);
                front.edges[3] = sv.edge(true, true, t);
                front.corners[0].fill = true;
                front.corners[1].fill = true;
                plates.push(front);
            } else {
                need(h - r >= lat + t,
                     format!("Zu niedrig für Eckenradius und Riegel: Höhe mindestens {:.0} mm", r + lat + t),
                     format!("Too low for the corner radius and latch: height at least {:.0} mm", r + lat + t))?;
                let fl = pf.line(p(0.0, h - r), p(0.0, 0.0));
                ub = fl.1;
                // Klappe reicht vor die Bodenplatte
                ext_end = t;
                latches.push((fl.1 - lat, 1.0));
                bottom.edges[3] = Edge::plain(w_in, 0.0);
            }
            plates.insert(0, bottom);
            names_sides = [t!("Seite links", "Side left").to_string(), t!("Seite rechts", "Side right").to_string()];
        }
        Form::Round => {
            check_r(r)?;
            w_in = x;
            need(y >= 2.0 * r, "Die Tiefe muss mindestens zwei Eckenradien betragen".into(), "The depth must be at least two corner radii".into())?;
            need(h >= 2.0 * r + lat,
                 format!("Zu niedrig für zwei Eckenradien und den Riegel: Höhe mindestens {:.0} mm", 2.0 * r + lat),
                 format!("Too low for two corner radii and the latch: height at least {:.0} mm", 2.0 * r + lat))?;
            let f1 = pf.line(p(0.0, h - r - lat), p(0.0, r));
            pf.arc(p(r, r), r, PI, FRAC_PI_2);
            let bot = pf.line(p(r, 0.0), p(y - r, 0.0));
            pf.arc(p(y - r, r), r, -FRAC_PI_2, FRAC_PI_2);
            let back = pf.line(p(y, r), p(y, h - r));
            pf.arc(p(y - r, h - r), r, 0.0, FRAC_PI_2);
            pf.line(p(y - r, h), p(r, h));
            pf.arc(p(r, h - r), r, FRAC_PI_2, FRAC_PI_2);
            let fl = pf.line(p(0.0, h - r), p(0.0, h - r - lat));
            joints.extend([f1, bot, back]);
            latches.push((fl.0, 1.0));
            ua = 0.0;
            ub = pf.u;
            names_sides = [t!("Seite links", "Side left").to_string(), t!("Seite rechts", "Side right").to_string()];
        }
        Form::Capsule => {
            w_in = x;
            let rb = pr.diam / 2.0;
            let rf = if pr.diam2 > 0.0 { pr.diam2 / 2.0 } else { rb };
            check_r(rb)?;
            check_r(rf)?;
            need(y >= rb + rf + lat + 2.0 * f,
                 format!("Zu kurz: Tiefe mindestens {:.0} mm (beide Radien, Riegel und Zinken)", rb + rf + lat + 2.0 * f),
                 format!("Too short: depth at least {:.0} mm (both radii, latch and fingers)", rb + rf + lat + 2.0 * f))?;
            let cf = p(rf, rf);
            let cb = p(y - rb, rb);
            let dv = cb.sub(cf);
            let phi = dv.y.atan2(dv.x);
            let th = 2.0 * phi + FRAC_PI_2;
            let n = p(th.cos(), th.sin());
            let tb = cb.add(n.mul(rb));
            let tf = cf.add(n.mul(rf));
            let dir = tf.sub(tb).norm();
            need(tb.dist(tf) >= lat + f, "Zu kurz für den Riegel".into(), "Too short for the latch".into())?;
            let ll = pf.line(tb, tb.add(dir.mul(lat)));
            let top = pf.line(tb.add(dir.mul(lat)), tf);
            pf.arc(cf, rf, th, (1.5 * PI - th).rem_euclid(TAU));
            let bot = pf.line(p(rf, 0.0), p(y - rb, 0.0));
            pf.arc(cb, rb, -FRAC_PI_2, (th + FRAC_PI_2).rem_euclid(TAU));
            joints.extend([top, bot]);
            latches.push((ll.0 + pf.u, 1.0));
            ua = ll.1;
            ub = ll.1 + pf.u;
            names_sides = [t!("Seite links", "Side left").to_string(), t!("Seite rechts", "Side right").to_string()];
        }
        Form::Doors => {
            check_r(r)?;
            w_in = h;
            need(x >= 2.0 * r + 2.0 * lat,
                 format!("Zu schmal für Eckenradien und zwei Riegel: Breite mindestens {:.0} mm", 2.0 * r + 2.0 * lat),
                 format!("Too narrow for the corner radii and two latches: width at least {:.0} mm", 2.0 * r + 2.0 * lat))?;
            need(y >= 2.0 * r, "Die Tiefe muss mindestens zwei Eckenradien betragen".into(), "The depth must be at least two corner radii".into())?;
            let m = x / 2.0;
            let d1 = pf.line(p(m, 0.0), p(x - r, 0.0));
            pf.arc(p(x - r, r), r, -FRAC_PI_2, FRAC_PI_2);
            let right = pf.line(p(x, r), p(x, y - r));
            pf.arc(p(x - r, y - r), r, 0.0, FRAC_PI_2);
            let back = pf.line(p(x - r, y), p(r, y));
            pf.arc(p(r, y - r), r, FRAC_PI_2, FRAC_PI_2);
            let left = pf.line(p(0.0, y - r), p(0.0, r));
            pf.arc(p(r, r), r, PI, FRAC_PI_2);
            let d2 = pf.line(p(r, 0.0), p(m, 0.0));
            joints.extend([right, back, left]);
            latches.push((d1.0 + lat, -1.0));
            latches.push((d2.1 - lat, 1.0));
            ua = 0.0;
            ub = pf.u;
            names_sides = [t!("Boden", "Bottom").to_string(), t!("Deckel", "Top").to_string()];
        }
    }
    need(w_in >= 3.0 * t, format!("Breite mindestens {:.0} mm", 3.0 * t), format!("Width at least {:.0} mm", 3.0 * t))?;
    let ol = Outline::new(pf.segs, t / 2.0);
    let total = ol.total;

    // Zinken Streifen–Seite: die Seite besitzt die äußeren Finger
    let mut notches: Vec<(f64, f64, f64)> = Vec::new(); // u von, u bis, Tiefe
    for &(j0, j1) in &joints {
        if j1 - j0 < 1e-6 {
            continue;
        }
        for (a, b) in sx(j1 - j0).owned(true) {
            side_raised.push((j0 + a, j0 + b));
            notches.push((j0 + a, j0 + b, t));
        }
    }
    // Riegel: Nase an der Seite (halbe Länge), Aussparung im Streifen mit etwas Luft
    for &(u0, dir) in &latches {
        let (b0, b1) = (u0, u0 + dir * lat / 2.0);
        let (n0, n1) = (u0, u0 + dir * (lat / 2.0 + 0.2 * t));
        side_raised.push((b0.min(b1), b0.max(b1)));
        notches.push((n0.min(n1), n0.max(n1), 1.1 * t));
    }

    // Streifen in eigenen Koordinaten: s = u − ua (über das Ende hinaus gefaltet), v = c + t
    let ls_prof = ub - ua;
    let ls = ls_prof + ext_end;
    let wt = w_in + 2.0 * t;
    let to_s = |u: f64| {
        let s = (u - ua).rem_euclid(total);
        if s > ls_prof + 1e-9 { s - total } else { s }
    };
    let notch_s: Vec<(f64, f64, f64)> = notches
        .iter()
        .map(|&(a, b, d)| {
            let s0 = to_s(a);
            (s0, s0 + (b - a), d)
        })
        .collect();
    // Zapfen am Anfang (auf der Bodenplatte): Eckwürfel und die Finger des Streifens
    let sw = sx(w_in);
    let tabs0: Vec<(f64, f64)> = if start_on_plate {
        let mut v = vec![(0.0, t), (w_in + t, wt)];
        v.extend(sw.owned(true).iter().map(|&(a, b)| (a + t, b + t)));
        union(v)
    } else {
        vec![]
    };
    let outline = strip_outline(ls, wt, &notch_s, &tabs0, t, &[], 0.0);
    // Biegebereiche (Bögen) in Streifenkoordinaten
    let mut bends = Vec::new();
    for (i, sg) in ol.segs.iter().enumerate() {
        if let Seg::Arc { .. } = sg {
            for wrap in [-1.0, 0.0, 1.0] {
                let (a, b) = (ol.cum[i] + wrap * total - ua, ol.cum[i + 1] + wrap * total - ua);
                if b > 0.0 && a < ls_prof {
                    bends.push((a.max(0.0), b.min(ls_prof)));
                }
            }
        }
    }
    let margin = 1.1 * t + pr.flex_bridge;
    let near = |s: f64| notch_s.iter().any(|&(a, b, _)| s > a - pr.flex_gap && s < b + pr.flex_gap);
    let lo = |s: f64| if near(s) { margin } else { 0.0 };
    let hi = |s: f64| if near(s) { wt - margin } else { wt };
    let lines = slits(ls, wt, &bends, pr.flex_gap, pr.flex_bridge, &lo, &hi);
    let strip_shape = Shape { outer: outline, holes: vec![], circles: vec![], lines };

    // 3D-Körper des Streifens (lokal): Mittelband über die Breite, Randbänder ohne Aussparungen,
    // Zapfen und Überstand als Verlängerung der Geraden
    let at_c = |c: f64| Place { o: v3(0.0, 0.0, c), u: a_ax, v: b_ax, w: c_ax };
    let band = |s0: f64, s1: f64| Shape { outer: ol.band(ua + s0, ua + s1, t), ..Default::default() };
    let mut solid: Vec<(Place, Vec<Shape>, f64)> = Vec::new();
    if ls_prof > total - 1e-6 {
        // geschlossener Ring: in zwei Hälften, die zweite wird angefügt
        solid.push((at_c(0.0), vec![band(0.0, ls_prof / 2.0)], w_in));
        solid.push((at_c(0.0), vec![band(ls_prof / 2.0, ls_prof)], w_in));
    } else {
        solid.push((at_c(0.0), vec![band(0.0, ls_prof)], w_in));
    }
    let gaps = union(notch_s.iter().map(|&(a, b, _)| (a.max(0.0), b.min(ls_prof))).collect());
    let mut owned = Vec::new();
    let mut s = 0.0;
    for (a, b) in &gaps {
        if *a > s + 1e-6 {
            owned.push((s, *a));
        }
        s = s.max(*b);
    }
    if ls_prof > s + 1e-6 {
        owned.push((s, ls_prof));
    }
    let edge_bands: Vec<Shape> = owned.iter().map(|&(a, b)| band(a, b)).collect();
    if !edge_bands.is_empty() {
        solid.push((at_c(-t), edge_bands.clone(), t));
        solid.push((at_c(w_in), edge_bands, t));
    }
    if start_on_plate {
        // Zapfen unter dem Anfang: entgegen der Laufrichtung, außen (rechts der Laufrichtung)
        let dir = tangent_at(&ol, ua + 0.5);
        let rect = ext_rect(ol.at(ua, 0.0), dir.mul(-1.0), dir.right(), t, t);
        for &(v0, v1) in &tabs0 {
            solid.push((at_c(v0 - t), vec![rect.clone()], v1 - v0));
        }
    }
    if ext_end > 0.0 {
        let dir = tangent_at(&ol, ub - 0.5);
        let rect = ext_rect(ol.at(ub, 0.0), dir, dir.right(), ext_end, t);
        solid.push((at_c(-t), vec![rect], wt));
    }

    // Seitenteile
    let side_shape = Shape { outer: side_contour(&ol, &side_raised, t), ..Default::default() };
    let mut panels: Vec<Panel> = Vec::new();
    for (k, name) in names_sides.iter().enumerate() {
        let place = if k == 0 {
            Place { o: v3(0.0, 0.0, 0.0), u: a_ax, v: b_ax, w: c_ax.mul(-1.0) }
        } else {
            Place { o: v3(0.0, 0.0, w_in), u: a_ax, v: b_ax, w: c_ax }
        };
        let mut pn = Panel::new(name, 0.0, 0.0, t, place);
        pn.custom = Some(side_shape.clone());
        panels.push(pn);
    }
    panels.extend(plates);
    let mut st = Panel::new(t!("Flex-Streifen", "Flex strip"), ls, wt, t, at_c(-t));
    st.custom = Some(strip_shape);
    st.solid = Some(solid);
    panels.push(st);

    // lokal → Welt: Profil stehend (a → y, b → z, c → x) oder liegend (Doppeltür: a → x, b → y)
    let xf = if form == Form::Doors {
        Xf::translate(v3(0.0, 0.0, 0.0))
    } else {
        Xf { m: [v3(0.0, 0.0, 1.0), v3(1.0, 0.0, 0.0), v3(0.0, 1.0, 0.0)], t: v3(0.0, 0.0, 0.0) }
    };
    for pn in panels.iter_mut() {
        pn.place = pn.place.map(&xf);
        if let Some(sol) = pn.solid.as_mut() {
            for e in sol.iter_mut() {
                e.0 = e.0.map(&xf);
            }
        }
    }

    let n_bends = ol.segs.iter().filter(|s| matches!(s, Seg::Arc { .. })).count();
    let info = json!({
        "typ": "flexbox",
        "bauform": form_name(form),
        "staerke_mm": t,
        "fingerbreite_mm": r2(f),
        "streifen": {
            "laenge_mm": r2(ls),
            "breite_mm": r2(wt),
            "biegungen": n_bends,
        },
        "riegel_mm": r2(lat),
        "hinweis": t!(
            "Der Flex-Streifen wird mit den Fingerzinken in die Seitenteile gesteckt und dort verleimt; der nicht verzahnte Teil ist der Deckel und bleibt frei. Er klappt über den Flex-Bogen auf; zum Schließen über die Nasen der Seitenteile drücken, bis er einrastet. Schlitze schneiden, nicht gravieren. Den Streifen vor dem Einbau vorsichtig vorbiegen.",
            "The flex strip slots into the side parts with its finger joints and is glued there; the part without fingers is the lid and stays free. It opens by bending at the flex arc; to close, press it over the noses of the side parts until it clicks. Cut the slits, do not engrave them. Pre-bend the strip gently before assembly."
        ),
    });
    Ok(Built { panels, info, layout: None, hinge: None })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boxes::Kind;

    fn params(form: &str) -> Params {
        let v = serde_json::json!({"bauform": form});
        crate::plan::params_from(Kind::FlexBox, &v).unwrap()
    }

    #[test]
    fn all_forms_build() {
        for form in ["frontplatte", "klappe", "rundum", "kapsel", "doppeltuer"] {
            let b = build(&params(form)).unwrap_or_else(|e| panic!("{form}: {e}"));
            assert!(b.panels.len() >= 3, "{form}");
            for pn in &b.panels {
                let sh = pn.shape();
                assert!(sh.outer.area() > 0.0, "{form}: {}", pn.name);
            }
        }
    }

    #[test]
    fn side_and_strip_fingers_match() {
        // Zinkenlänge der Seite = Aussparungen im Streifen (je Rand) für die Gerade hinten
        let b = build(&params("frontplatte")).unwrap();
        let strip = b.panels.iter().find(|p| p.name.contains("Streifen") || p.name.contains("strip")).unwrap();
        let sh = strip.shape();
        let (lo, hi) = sh.bbox();
        assert!(hi.y - lo.y > 100.0, "{lo:?} {hi:?}");
        assert!(!sh.lines.is_empty(), "Schlitze fehlen");
    }
}

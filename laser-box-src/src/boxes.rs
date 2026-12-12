//! Die Boxtypen: geschlossen, offen (Schublade), Schiebedeckel, Scharnierdeckel; alle mit Fächern.

use crate::geom::{Contour, Shape, p, rect, slot_h};
use crate::panel::{Bump, Corner, Edge, Panel, Place, Seg, Strip, X, Xf, Y, Z, v3};
use crate::geom::{arc, line};
use serde_json::{Value, json};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Closed,
    Open,
    Sliding,
    Hinge,
    KerfTest,
    TwoPiece,
    Based,
    Crate,
    DividerTray,
    Insert,
    Half,
    Uneven,
    Enclosure,
    Rack,
    SbcRack,
    Gridfinity,
    Rounded,
    Round,
    Polygon,
    Heart,
    Coffin,
    RampTray,
    BinTray,
    Shutter,
    /// Flexbox nach boxes.py: Seitenteile mit Profil, Flex-Streifen als Deckel
    FlexBox,
}

#[derive(Clone, Debug)]
pub struct Params {
    pub kind: Kind,
    pub x: f64,
    pub y: f64,
    pub h: f64,
    pub outside: bool,
    pub t: f64,
    pub finger: f64,
    pub sx: Vec<f64>,
    pub sy: Vec<f64>,
    pub divider_h: f64,
    pub grip: bool,
    pub clearance: f64,
    pub rail_h: f64,
    pub pin: f64,
    pub lid_h: f64,
    pub kerf_from: f64,
    pub kerf_to: f64,
    pub kerf_step: f64,
    pub strip: bool,
    /// Sockel: Überstand der Grundplatte
    pub overhang: f64,
    /// Kiste: Griffe in den Seitenwänden
    pub handles: bool,
    /// Winkel: Seitenwände
    pub sides: bool,
    /// schräge Box: Eckhöhen vorne links, vorne rechts, hinten rechts, hinten links
    pub corner_h: Option<[f64; 4]>,
    /// Rack: 19″ (sonst 10″) und Höheneinheiten
    pub rack19: bool,
    pub units: u32,
    /// SBC-Rack: Board, Etagen, Etagenabstand
    pub board: String,
    pub levels: u32,
    pub level_pitch: f64,
    /// Gehäuse: Schraube (m2.5, m3, m4), Schraubenlänge, Befestigungslöcher im Boden
    pub screw: String,
    pub screw_len: f64,
    pub mount_holes: bool,
    /// Gridfinity: Raster, Öffnung, Bodenplatte, Magnetlöcher
    pub grid: (u32, u32),
    pub opening: f64,
    pub base_plate: bool,
    pub magnets: bool,
    /// Ausschnitte in den Wänden
    pub cutouts: Vec<crate::cutouts::Cutout>,
    /// Flex-Boxen: Eckenradius, abgeschrägte Ecken, Deckel, Schlitzabstand, Steg, Wandstücke, Ecken
    pub corner_r: f64,
    pub chamfer: bool,
    pub lid: crate::flex::Lid,
    pub flex_gap: f64,
    pub flex_bridge: f64,
    pub pieces: u32,
    pub n_sides: u32,
    /// Rampenschale / Fächerregal: Winkel, Höhe (0 = automatisch), Lage der Rampen, Reihenhöhen
    pub ramp_angle: f64,
    pub ramp_h: f64,
    pub ramps: String,
    pub rows: Vec<f64>,
    /// Rollladenbox: Höhe der festen Front (0 = ein Drittel)
    pub front_h: f64,
    /// Flexbox: Bauform, Riegellänge (0 = 8 × Stärke), Durchmesser hinten und vorn (Kapsel)
    pub form: crate::flexlid::Form,
    pub latch: f64,
    pub diam: f64,
    pub diam2: f64,
}

pub struct Built {
    pub panels: Vec<Panel>,
    pub info: Value,
    /// eigenes Laser-Layout (schon vorkompensiert, ohne weiteren Kerf-Ausgleich)
    pub layout: Option<Vec<(String, crate::geom::Shape)>>,
    /// Scharnier: Drehachse und welche Platten zum Deckel gehören (für Komponenten und Gelenk)
    pub hinge: Option<Hinge>,
}

/// Drehgelenk eines Scharnierdeckels, in Box-Koordinaten.
#[derive(Clone, Copy, Debug)]
pub struct Hinge {
    /// Punkt auf der Stiftachse (Mitte zwischen den Seitenwänden)
    pub at: crate::panel::V3,
    /// Platten ab diesem Index gehören zum Deckel
    pub lid_from: usize,
    /// größter Öffnungswinkel in Grad
    pub open_max: f64,
}

/// Fächermaße lesen: "50*3", "30:40:30", "30, 40 30" oder Mischformen wie "20*2:50".
pub fn parse_sections(s: &str) -> Result<Vec<f64>, String> {
    let mut out = Vec::new();
    for part in s.split(|c: char| c == ':' || c == ',' || c == ';' || c.is_whitespace()) {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let (v, n) = match part.split_once(['*', 'x', 'X']) {
            Some((a, b)) => (a.trim(), b.trim().parse::<usize>().map_err(|_| t!(format!("„{part}“: Anzahl nach * ist keine ganze Zahl"), format!("\"{part}\": the count after * is not a whole number")))?),
            None => (part, 1),
        };
        let v: f64 = v.replace(',', ".").parse().map_err(|_| t!(format!("„{part}“ ist keine Zahl"), format!("\"{part}\" is not a number")))?;
        if !(v > 0.0) {
            return Err(t!(format!("„{part}“: Fachmaße müssen größer als 0 sein"), format!("\"{part}\": compartment sizes must be greater than 0")));
        }
        if n == 0 || n > 50 {
            return Err(t!(format!("„{part}“: Anzahl muss zwischen 1 und 50 liegen"), format!("\"{part}\": the count must be between 1 and 50")));
        }
        out.extend(std::iter::repeat_n(v, n));
    }
    Ok(out)
}

pub(crate) struct BoxCfg {
    pub x: f64,
    pub y: f64,
    pub h: f64,
    pub t: f64,
    pub f: f64,
    pub bottom: bool,
    pub top: bool,
    pub front: bool,
    pub back: bool,
    pub left: bool,
    pub right: bool,
    /// Innenhöhe der Vorderwand (< h für den Schiebedeckel)
    pub front_h: f64,
    /// z-Bereiche, in denen die Kante Rückwand–Seitenwand ganz der Seitenwand gehört
    pub back_forced: Vec<(f64, f64)>,
    pub names: [&'static str; 6], // Boden, Deckel, Vorne, Hinten, Links, Rechts
    /// Höhen der senkrechten Kanten (vorne links, vorne rechts, hinten rechts, hinten links), sonst h
    pub corner_h: Option<[f64; 4]>,
}

impl BoxCfg {
    /// Ein Kasten mit allen Wänden außer den genannten Abweichungen.
    pub fn new(x: f64, y: f64, h: f64, t: f64, f: f64, names: [&'static str; 6]) -> BoxCfg {
        BoxCfg {
            x, y, h, t, f,
            bottom: true, top: true, front: true, back: true, left: true, right: true,
            front_h: h, back_forced: vec![], names, corner_h: None,
        }
    }
}

pub(crate) struct Walls {
    pub bottom: Option<Panel>,
    pub top: Option<Panel>,
    pub front: Option<Panel>,
    pub back: Option<Panel>,
    pub left: Option<Panel>,
    pub right: Option<Panel>,
}

impl Walls {
    pub fn into_vec(self) -> Vec<Panel> {
        [self.bottom, self.top, self.front, self.back, self.left, self.right].into_iter().flatten().collect()
    }
    /// Die Platten als Wände der Box kennzeichnen (Ziel für Ausschnitte).
    pub fn mark(&mut self) {
        use crate::panel::Wall;
        for (pn, r) in [
            (&mut self.bottom, Wall::Bottom),
            (&mut self.top, Wall::Top),
            (&mut self.front, Wall::Front),
            (&mut self.back, Wall::Back),
            (&mut self.left, Wall::Left),
            (&mut self.right, Wall::Right),
        ] {
            if let Some(p) = pn.as_mut() {
                p.role = Some(r);
            }
        }
    }
    pub fn none() -> Walls {
        Walls { bottom: None, top: None, front: None, back: None, left: None, right: None }
    }
}

/// Strip-Kante auf die volle Länge `total` auffüllen (oben bündig weiter).
fn fill_up(e: Edge, total: f64) -> Edge {
    let rest = total - e.len();
    if rest > 1e-9 { e.then(Edge::plain(rest, 0.0)) } else { e }
}

/// Wie fill_up, aber für abwärts laufende Kanten: der bündige Teil kommt zuerst.
fn fill_down(e: Edge, total: f64) -> Edge {
    let rest = total - e.len();
    if rest > 1e-9 { Edge::plain(rest, 0.0).then(e) } else { e }
}

/// Grundkasten im lokalen System: Innenraum [0,x]×[0,y]×[0,h], Wände außen herum.
pub(crate) fn walls(c: &BoxCfg) -> Walls {
    let (x, y, h, t, f) = (c.x, c.y, c.h, c.t, c.f);
    let hf = if c.front { c.front_h } else { h };
    let st = |len: f64| Strip::new(len, f, &[]);
    // Kanten Boden/Deckel–Wand: gerade Segmente gehören der Wand (A)
    let (s_bf, s_bb, s_bl, s_br) = (st(x), st(x), st(y), st(y));
    let (s_tf, s_tb, s_tl, s_tr) = (st(x), st(x), st(y), st(y));
    // senkrechte Kanten: A = Vorder-/Rückwand
    let ch = c.corner_h.unwrap_or([hf, hf, h, h]);
    let s_fl = st(ch[0]);
    let s_fr = st(ch[1]);
    let forced: Vec<(f64, f64, bool)> = c.back_forced.iter().map(|&(a, b)| (a, b, false)).collect();
    let s_kl = if c.corner_h.is_some() { st(ch[3]) } else { Strip::new(h, f, &forced) };
    let s_kr = if c.corner_h.is_some() { st(ch[2]) } else { Strip::new(h, f, &forced) };
    let full_front = (hf - h).abs() < 1e-9;
    let pl = Edge::plain;

    let mk_fb = |name: &str, o, w, s_b: &Strip, s_t: &Strip, s_r: &Strip, s_l: &Strip, hh: f64, full: bool| {
        let mut pn = Panel::new(name, x, hh, t, Place { o, u: X, v: Z, w });
        pn.edges[0] = if c.bottom { s_b.edge(true, false, t) } else { pl(x, 0.0) };
        pn.edges[1] = if c.right { fill_up(s_r.edge(true, false, t), hh) } else { pl(hh, 0.0) };
        pn.edges[2] = if c.top && full { s_t.edge(true, true, t) } else { pl(x, 0.0) };
        pn.edges[3] = if c.left { fill_down(s_l.edge(true, true, t), hh) } else { pl(hh, 0.0) };
        pn.corners[0].fill = c.bottom && c.left;
        pn.corners[1].fill = c.bottom && c.right;
        pn.corners[2].fill = c.top && c.right && full;
        pn.corners[3].fill = c.top && c.left && full;
        pn
    };
    let front = c.front.then(|| mk_fb(c.names[2], v3(0.0, 0.0, 0.0), Y.mul(-1.0), &s_bf, &s_tf, &s_fr, &s_fl, hf, full_front));
    let back = c.back.then(|| mk_fb(c.names[3], v3(0.0, y, 0.0), Y, &s_bb, &s_tb, &s_kr, &s_kl, h, true));

    let mk_side = |name: &str, o, w, s_b: &Strip, s_t: &Strip, s_k: &Strip, s_f: &Strip| {
        let mut pn = Panel::new(name, y, h, t, Place { o, u: Y, v: Z, w });
        pn.edges[0] = if c.bottom { s_b.edge(true, false, t) } else { pl(y, 0.0) };
        pn.edges[1] = if c.back { fill_up(s_k.edge(false, false, t), h) } else { pl(h, 0.0) };
        pn.edges[2] = if c.top { s_t.edge(true, true, t) } else { pl(y, 0.0) };
        pn.edges[3] = if c.front {
            let lf: f64 = s_f.segs.iter().map(|s| s.0).sum();
            // über einer niedrigeren Vorderwand (Schiebedeckel) deckt die Seitenwand die Ecke ab
            let n_up = if c.corner_h.is_some() { 0.0 } else { t };
            let upper = if h - lf > 1e-9 { pl(h - lf, n_up) } else { Edge::default() };
            upper.then(s_f.edge(false, true, t))
        } else {
            pl(h, 0.0)
        };
        pn
    };
    let left = c.left.then(|| mk_side(c.names[4], v3(0.0, 0.0, 0.0), X.mul(-1.0), &s_bl, &s_tl, &s_kl, &s_fl));
    let right = c.right.then(|| mk_side(c.names[5], v3(x, 0.0, 0.0), X, &s_br, &s_tr, &s_kr, &s_fr));

    let mk_bt = |name: &str, o, w, s_f: &Strip, s_r: &Strip, s_k: &Strip, s_l: &Strip, front_ok: bool| {
        let mut pn = Panel::new(name, x, y, t, Place { o, u: X, v: Y, w });
        pn.edges[0] = if front_ok { s_f.edge(false, false, t) } else { pl(x, 0.0) };
        pn.edges[1] = if c.right { s_r.edge(false, false, t) } else { pl(y, 0.0) };
        pn.edges[2] = if c.back { s_k.edge(false, true, t) } else { pl(x, 0.0) };
        pn.edges[3] = if c.left { s_l.edge(false, true, t) } else { pl(y, 0.0) };
        pn
    };
    let bottom = c.bottom.then(|| mk_bt(c.names[0], v3(0.0, 0.0, 0.0), Z.mul(-1.0), &s_bf, &s_br, &s_bb, &s_bl, c.front));
    let top = c.top.then(|| mk_bt(c.names[1], v3(0.0, 0.0, h), Z, &s_tf, &s_tr, &s_tb, &s_tl, c.front && full_front));
    Walls { bottom, top, front, back, left, right }
}

/// Positionen (Innenkoordinate der Unterkante) der Teiler aus Fachmaßen.
pub(crate) fn divider_positions(sec: &[f64], t: f64) -> Vec<f64> {
    let mut out = Vec::new();
    let mut pos = 0.0;
    for (i, s) in sec.iter().enumerate() {
        pos += s;
        if i + 1 < sec.len() {
            out.push(pos);
            pos += t;
        }
    }
    out
}

/// Unterkante eines Teilers: zwischen den Kreuzungen je ein Zapfen in den Boden.
/// `cross`: Kreuzungsbereiche (Start), dort entweder bündig (n=0) oder Schlitz von unten (n<0).
/// Gibt die Kante und die Zapfenbereiche (für die Bodenlöcher) zurück.
fn divider_bottom(len: f64, cross: &[f64], t: f64, f: f64, cross_n: f64, tabs: bool) -> (Edge, Vec<(f64, f64)>) {
    let mut segs = Vec::new();
    let mut tabs_out = Vec::new();
    let mut start = 0.0;
    let mut bounds: Vec<(f64, f64)> = cross.iter().map(|&c| (c, c + t)).collect();
    bounds.push((len, len));
    for (a, b) in bounds {
        let span = a - start;
        if span > 1e-9 {
            if tabs && span >= 3.0 * t {
                // Zapfen der Länge f, etwa alle 5 f einer, gleichmäßig verteilt
                let tl = f.min(span / 3.0);
                let k = ((span / (5.0 * f)).round() as usize).max(1);
                let pitch = span / k as f64;
                let mut pos = 0.0;
                for i in 0..k {
                    let c0 = pitch * (i as f64 + 0.5) - tl / 2.0;
                    segs.push(Seg { len: c0 - pos, n: 0.0 });
                    segs.push(Seg { len: tl, n: t });
                    tabs_out.push((start + c0, start + c0 + tl));
                    pos = c0 + tl;
                }
                segs.push(Seg { len: span - pos, n: 0.0 });
            } else {
                segs.push(Seg { len: span, n: 0.0 });
            }
        }
        if b > a {
            segs.push(Seg { len: b - a, n: cross_n });
        }
        start = b;
    }
    (Edge { segs, bumps: vec![] }, tabs_out)
}

/// Oberkante eines Teilers mit Kerben von oben an den Kreuzungen (in Raumrichtung aufgebaut, dann umgedreht).
fn divider_top(len: f64, cross: &[f64], t: f64, depth: f64) -> Edge {
    let mut segs = Vec::new();
    let mut start = 0.0;
    for &c in cross {
        segs.push(Seg { len: c - start, n: 0.0 });
        segs.push(Seg { len: t, n: -depth });
        start = c + t;
    }
    segs.push(Seg { len: len - start, n: 0.0 });
    segs.retain(|s| s.len > 1e-9);
    segs.reverse();
    Edge { segs, bumps: vec![] }
}

/// Teiler einbauen: Teilerplatten erzeugen und Löcher in Boden und Wände schneiden.
pub(crate) fn add_dividers(w: &mut Walls, x: f64, y: f64, hd: f64, t: f64, f: f64, xs: &[f64], ys: &[f64], out: &mut Vec<Panel>) {
    if xs.is_empty() && ys.is_empty() {
        return;
    }
    let ds = Strip::new(hd, f, &[]);
    // Teiler-Zapfen in den Wänden: ungerade Segmente (gehören B = Teiler), nie an den Enden
    let wall_tabs = ds.owned(false);
    let half = hd / 2.0;
    // Teiler parallel zu X (trennen in Y-Richtung), Positionen ys
    for (j, &yj) in ys.iter().enumerate() {
        let mut pn = Panel::new(&format!("{} X{}", t!("Teiler", "Divider"), j + 1), x, hd, t, Place { o: v3(0.0, yj, 0.0), u: X, v: Z, w: Y });
        let (be, tabs) = divider_bottom(x, xs, t, f, 0.0, w.bottom.is_some());
        pn.edges[0] = be;
        pn.edges[1] = if w.right.is_some() { ds.edge(false, false, t) } else { Edge::plain(hd, 0.0) };
        pn.edges[2] = divider_top(x, xs, t, half);
        pn.edges[3] = if w.left.is_some() { ds.edge(false, true, t) } else { Edge::plain(hd, 0.0) };
        if let Some(b) = w.bottom.as_mut() {
            for (a, e) in tabs {
                b.holes.push(rect(a, yj, e, yj + t));
            }
        }
        for side in [w.left.as_mut(), w.right.as_mut()].into_iter().flatten() {
            for &(a, e) in &wall_tabs {
                side.holes.push(rect(yj, a, yj + t, e));
            }
        }
        out.push(pn);
    }
    // Teiler parallel zu Y, Positionen xs
    for (i, &xi) in xs.iter().enumerate() {
        let mut pn = Panel::new(&format!("{} Y{}", t!("Teiler", "Divider"), i + 1), y, hd, t, Place { o: v3(xi, 0.0, 0.0), u: Y, v: Z, w: X });
        let (be, tabs) = divider_bottom(y, ys, t, f, -half, w.bottom.is_some());
        pn.edges[0] = be;
        pn.edges[1] = if w.back.is_some() { ds.edge(false, false, t) } else { Edge::plain(hd, 0.0) };
        pn.edges[2] = Edge::plain(y, 0.0);
        pn.edges[3] = if w.front.is_some() { ds.edge(false, true, t) } else { Edge::plain(hd, 0.0) };
        if let Some(b) = w.bottom.as_mut() {
            for (a, e) in tabs {
                b.holes.push(rect(xi, a, xi + t, e));
            }
        }
        for wall in [w.front.as_mut(), w.back.as_mut()].into_iter().flatten() {
            for &(a, e) in &wall_tabs {
                wall.holes.push(rect(xi, a, xi + t, e));
            }
        }
        out.push(pn);
    }
}

pub(crate) fn r2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// Kerf-Wert so, wie er ins Formular gehört (Punkt als Dezimaltrenner, 2 oder 3 Stellen).
pub(crate) fn kerf_label(k: f64) -> String {
    let s3 = format!("{k:.3}");
    if s3.ends_with('0') { format!("{k:.2}") } else { s3 }
}

/// Ziffern als einzelne Striche (Siebensegment, Segmente mit kleinen Lücken, damit beim
/// Schneiden keine Inseln herausfallen). `cx`: Mitte, `top`: Oberkante, `hgt`: Ziffernhöhe.
pub(crate) fn digit_strokes(text: &str, cx: f64, top: f64, hgt: f64, max_w: f64) -> Vec<(crate::geom::P, crate::geom::P)> {
    let width = |h: f64| -> f64 {
        let (w, g, dw) = (0.6 * h, 0.25 * h, 0.2 * h);
        let n = text.chars().count();
        text.chars().map(|c| match c { '.' => dw, '1' => 0.2 * h, _ => w }).sum::<f64>() + g * (n.max(1) - 1) as f64
    };
    let h = if width(hgt) > max_w { hgt * max_w / width(hgt) } else { hgt };
    let (w, g, dw, e) = (0.6 * h, 0.25 * h, 0.2 * h, 0.1 * h);
    let mut x = cx - width(h) / 2.0;
    let (bot, mid) = (top - h, top - h / 2.0);
    let mut out = Vec::new();
    for ch in text.chars() {
        if ch == '.' {
            out.push((p(x + 0.25 * dw, bot), p(x + 0.75 * dw, bot)));
            x += dw + g;
            continue;
        }
        // die Eins ist schmal: nur die rechten Segmente, ohne Leerraum davor
        let cw = if ch == '1' { 0.2 * h } else { w };
        let (x0, x1) = (x, x + cw);
        let seg = |k: char| match k {
            'a' => (p(x0 + e, top), p(x1 - e, top)),
            'b' => (p(x1, top - e), p(x1, mid + e)),
            'c' => (p(x1, mid - e), p(x1, bot + e)),
            'd' => (p(x0 + e, bot), p(x1 - e, bot)),
            'e' => (p(x0, mid - e), p(x0, bot + e)),
            'f' => (p(x0, top - e), p(x0, mid + e)),
            _ => (p(x0 + e, mid), p(x1 - e, mid)),
        };
        let segs = match ch {
            '0' => "abcdef",
            '1' => "bc",
            '2' => "abged",
            '3' => "abgcd",
            '4' => "fgbc",
            '5' => "afgcd",
            '6' => "afgedc",
            '7' => "abc",
            '8' => "abcdefg",
            '9' => "abcdfg",
            _ => "",
        };
        out.extend(segs.chars().map(seg));
        x += cw + g;
    }
    out
}

/// Schritt-für-Schritt-Anleitung zum Kerftest, mit den Werten dieses Kamms.
fn anleitung(t: f64, ks: &[f64], strip: bool) -> Vec<String> {
    let n = ks.len();
    let tab = ks.iter().enumerate().map(|(i, k)| format!("{} = {}", i + 1, kerf_label(*k))).collect::<Vec<_>>().join(", ");
    let th = format!("{t}");
    let mut a: Vec<String> = if crate::i18n::EN {
        vec![
            format!("1. Measure the material with calipers first and enter exactly that thickness ({th} mm); the test checks the fit in exactly this material."),
            "2. Export the laser layout and cut it with your normal cutting settings. Turn any kerf compensation in the laser software OFF, or it is compensated twice. The numbers are thin marking lines: engrave or score them at low power (exported with \"separate layers\" they sit on layer MARK); cut through they only leave thin slits.".to_string(),
            format!("3. The test comb has {n} slots along its top. Each is drawn for a different kerf value: slot 1 (left) at the full material thickness, each next one a little narrower. After cutting they are therefore tight to a different degree."),
            format!("4. Under each slot stands its kerf value in mm, written exactly as you enter it in the \"Kerf (cut width)\" field. Slots from left to right: {tab}."),
            format!("5. Push an offcut of the same material with a cleanly cut edge into the slots one after another, from the left (loosest) to the right (tightest)."),
            "6. Judge the fit: too loose = the piece falls out or wobbles. Right = it slides in with light thumb pressure, holds and does not wobble. Too tight = it only goes in by force or not at all.".to_string(),
            "7. Read the value under the slot that fits. If the best fit lies between two slots (one a little loose, the next a little tight), take the average of the two.".to_string(),
        ]
    } else {
        vec![
            format!("1. Material vorher mit dem Messschieber messen und genau diese Stärke ({th} mm) eintragen; der Test misst die Passung in genau diesem Material."),
            "2. Das Laser-Layout exportieren und mit deinen normalen Schneide-Einstellungen schneiden. Einen Kerf-Ausgleich in der Laser-Software dabei AUSschalten, sonst wird doppelt ausgeglichen. Die Zahlen sind dünne Markierungslinien: mit wenig Leistung gravieren oder ritzen (beim Export mit „getrennten Ebenen“ liegen sie auf der Ebene MARK); durchgeschnitten bleiben nur feine Schlitze.".to_string(),
            format!("3. Der Prüfkamm hat oben {n} Schlitze. Jeder ist für einen anderen Kerf-Wert gezeichnet: Schlitz 1 (links) in voller Materialstärke, jeder weitere etwas schmaler. Nach dem Schneiden sind sie dadurch unterschiedlich stramm."),
            format!("4. Unter jedem Schlitz steht sein Kerf-Wert in mm, genau so geschrieben, wie du ihn im Feld „Schnittbreite (Kerf)“ einträgst. Schlitze von links nach rechts: {tab}."),
            "5. Ein Reststück desselben Materials mit sauber geschnittener Kante nacheinander in die Schlitze stecken, von links (am lockersten) nach rechts (am strammsten).".to_string(),
            "6. Bewerten: zu locker = das Stück fällt heraus oder wackelt. Passend = es lässt sich mit leichtem Daumendruck einschieben, sitzt fest und wackelt nicht. Zu stramm = geht nur mit Gewalt oder gar nicht hinein.".to_string(),
            "7. Den Wert unter dem passenden Schlitz ablesen. Liegt die beste Passung zwischen zwei Schlitzen (einer etwas zu locker, der nächste etwas zu stramm), den Mittelwert der beiden nehmen.".to_string(),
        ]
    };
    if strip {
        a.push(t!(
            "8. Gegenprobe mit dem Messstreifen: die 10 Stäbe (je 5 mm gezeichnet) herauslösen, flach und ohne Lücke mit den Schnittkanten dicht aneinanderlegen und die Gesamtlänge L mit dem Messschieber messen. Kerf = (50 − L) / 10. Beispiel: L = 48.2 mm → Kerf = 0.18 mm.",
            "8. Cross-check with the measuring strip: take out the 10 bars (each drawn 5 mm wide), lay them flat with their cut edges pressed together without gaps, and measure the total length L with calipers. Kerf = (50 − L) / 10. Example: L = 48.2 mm → kerf = 0.18 mm."
        ).to_string());
        a.push(t!(
            "9. Der Messstreifen zeigt die reine Breite der Laserfuge, der Kamm die Passung im echten Material. Weichen beide ab, für Boxen den Wert vom Kamm nehmen; er berücksichtigt auch Materialtoleranz und verkohlte Kanten.",
            "9. The measuring strip shows the pure width of the laser cut, the comb shows the fit in the real material. If they differ, use the comb's value for boxes; it also accounts for material tolerance and charred edges."
        ).to_string());
    }
    let last = a.len() + 1;
    a.push(t!(
        format!("{last}. Den gefundenen Wert bei den Boxen im Feld „Schnittbreite (Kerf)“ eintragen. Gilt für dieses Material, diese Stärke und diese Laser-Einstellungen; bei anderem Holz oder anderer Leistung neu testen."),
        format!("{last}. Enter the value you found in the boxes' \"Kerf (cut width)\" field. It applies to this material, this thickness and these laser settings; test again for other wood or other power.")
    ));
    a
}

/// Kerf-Prüfkamm und Messstreifen.
fn kerf_test(pr: &Params) -> Result<Built, String> {
    let t = pr.t;
    let (a, b, st) = (pr.kerf_from, pr.kerf_to, pr.kerf_step);
    if !(a >= 0.0 && b >= a && b <= 1.0) {
        return Err(t!("Kerf-Bereich: 0 ≤ von ≤ bis ≤ 1 mm", "Kerf range: 0 ≤ from ≤ to ≤ 1 mm").into());
    }
    if !(st >= 0.005) {
        return Err(t!("Kerf-Schritt muss mindestens 0,005 mm sein", "The kerf step must be at least 0.005 mm").into());
    }
    let n = ((b - a) / st + 1e-6).floor() as usize + 1;
    if !(2..=12).contains(&n) {
        return Err(t!(format!("Der Bereich ergibt {n} Schlitze; erlaubt sind 2 bis 12 (Schritt anpassen)"), format!("The range gives {n} slots; 2 to 12 are allowed (adjust the step)")));
    }
    let ks: Vec<f64> = (0..n).map(|i| ((a + st * i as f64) * 1000.0).round() / 1000.0).collect();
    if t - ks[n - 1] < 0.2 {
        return Err(t!("Der größte Kerf-Wert ist für diese Materialstärke zu groß", "The largest kerf value is too large for this material thickness").into());
    }
    let pitch = (t + 6.0).max(12.0);
    let m = 6.0;
    let sd = 10.0_f64.max(2.5 * t);
    let text_h = 3.0;
    let w = 2.0 * m + pitch * n as f64;
    let h = sd + 3.0 + text_h + 4.0;
    let mut nodes = vec![crate::geom::line(p(0.0, 0.0)), crate::geom::line(p(w, 0.0)), crate::geom::line(p(w, h))];
    for i in (0..n).rev() {
        let cx = m + pitch * (i as f64 + 0.5);
        let sw = t - ks[i];
        nodes.push(crate::geom::line(p(cx + sw / 2.0, h)));
        nodes.push(crate::geom::line(p(cx + sw / 2.0, h - sd)));
        nodes.push(crate::geom::line(p(cx - sw / 2.0, h - sd)));
        nodes.push(crate::geom::line(p(cx - sw / 2.0, h)));
    }
    nodes.push(crate::geom::line(p(0.0, h)));
    // unter jedem Schlitz sein Kerf-Wert als Markierungslinien (nur im Laser-Layout)
    let mut marks = Vec::new();
    for (i, k) in ks.iter().enumerate() {
        let cx = m + pitch * (i as f64 + 0.5);
        marks.extend(digit_strokes(&kerf_label(*k), cx, h - sd - 3.0, text_h, pitch - 2.0));
    }
    let circles: Vec<(crate::geom::P, f64)> = Vec::new();
    let comb = Shape { outer: Contour { nodes }, holes: vec![], circles, lines: vec![] };
    let comb_marked = Shape { lines: marks, ..comb.clone() };
    let flat = |o: crate::panel::V3| Place { o, u: X, v: Y, w: Z };
    let mut comb_panel = Panel::plate(t!("Kerf-Kamm", "Kerf comb"), w, h, t, flat(v3(0.0, 0.0, 0.0)));
    comb_panel.custom = Some(comb.clone());
    let mut panels = vec![comb_panel];
    let mut layout = vec![(t!("Kerf-Kamm", "Kerf comb").to_string(), comb_marked)];
    let (bw, bh, nb) = (5.0, 15.0, 10usize);
    if pr.strip {
        let x0 = w + 5.0;
        for i in 0..nb {
            panels.push(Panel::plate(&format!("{} {}", t!("Messstab", "Measuring bar"), i + 1), bw, bh, t, flat(v3(x0 + bw * i as f64, 0.0, 0.0))));
        }
        let lines = (1..nb).map(|i| (p(bw * i as f64, 0.0), p(bw * i as f64, bh))).collect();
        layout.push((t!("Messstreifen", "Measuring strip").to_string(), Shape { outer: rect(0.0, 0.0, bw * nb as f64, bh), holes: vec![], circles: vec![], lines }));
    }
    let slots: Vec<Value> = ks.iter().enumerate().map(|(i, k)| json!({"schlitz": i + 1, "beschriftung": kerf_label(*k), "kerf_mm": k, "gezeichnete_breite_mm": r2(t - k)})).collect();
    let info = json!({
        "typ": "kerftest",
        "staerke_mm": t,
        "schlitze": slots,
        "anleitung": anleitung(t, &ks, pr.strip),
    });
    Ok(Built { panels, info, layout: Some(layout), hinge: None })
}

/// Umschließender Quader aller Platten (Welt- bzw. Box-Koordinaten): (min, max).
pub fn extent(panels: &[Panel]) -> (crate::panel::V3, crate::panel::V3) {
    let mut lo = v3(f64::MAX, f64::MAX, f64::MAX);
    let mut hi = v3(f64::MIN, f64::MIN, f64::MIN);
    for pn in panels {
        for (pl, shs, d) in pn.solids() {
            for (a, b) in shs.iter().map(Shape::bbox) {
                for q in [p(a.x, a.y), p(b.x, a.y), p(a.x, b.y), p(b.x, b.y)] {
                    for k in [0.0, 1.0] {
                        let w = pl.o.add(pl.u.mul(q.x)).add(pl.v.mul(q.y)).add(pl.w.mul(k * d));
                        lo = v3(lo.x.min(w.x), lo.y.min(w.y), lo.z.min(w.z));
                        hi = v3(hi.x.max(w.x), hi.y.max(w.y), hi.z.max(w.z));
                    }
                }
            }
        }
    }
    (lo, hi)
}

/// Box bauen. Mit „Maße sind Außenmaße“ wird zuerst mit den Zahlen als Innenmaß gebaut, das
/// Übermaß gemessen (Wände, Deckel, Lagerauge, Grundplatte …) und dann so gebaut, dass das ganze
/// Teil genau in Breite × Tiefe × Höhe passt. Fachmaße ersetzen Breite bzw. Tiefe weiterhin.
pub fn build(pr: &Params) -> Result<Built, String> {
    let sized = !matches!(pr.kind, Kind::KerfTest | Kind::Gridfinity | Kind::Rack | Kind::SbcRack | Kind::Insert | Kind::Polygon);
    // Typen, bei denen die Tiefe nicht vorkommt (Dose, Herz: alles hängt an der Breite)
    let uses_y = !matches!(pr.kind, Kind::Round | Kind::Heart);
    // Kapsel: die Höhe ergibt sich aus den Durchmessern
    let uses_h = !(pr.kind == Kind::FlexBox && pr.form == crate::flexlid::Form::Capsule);
    if !(pr.outside && sized) {
        return build_inner(pr);
    }
    let mut q = pr.clone();
    q.outside = false;
    let probe = build_inner(&q)?;
    let (lo, hi) = extent(&probe.panels);
    let inner_h = match q.corner_h {
        Some(ch) if q.kind == Kind::Uneven => ch.iter().cloned().fold(0.0, f64::max),
        _ if q.kind == Kind::BinTray && !q.rows.is_empty() => q.rows.iter().sum::<f64>() + (q.rows.len() as f64 - 1.0) * q.t,
        _ => q.h,
    };
    let inner_x = if q.sx.is_empty() { q.x } else { q.sx.iter().sum::<f64>() + (q.sx.len() as f64 - 1.0) * q.t };
    let inner_y = if q.sy.is_empty() { q.y } else { q.sy.iter().sum::<f64>() + (q.sy.len() as f64 - 1.0) * q.t };
    let (dx, dy, dh) = (hi.x - lo.x - inner_x, hi.y - lo.y - inner_y, hi.z - lo.z - inner_h);
    q.x = pr.x - dx;
    if uses_y {
        q.y = pr.y - dy;
    }
    if uses_h {
        q.h = pr.h - dh;
    }
    if let (Kind::Uneven, Some(ch)) = (q.kind, q.corner_h) {
        q.corner_h = Some(ch.map(|c| c - dh));
    }
    let min = 3.0 * q.t;
    if (q.sx.is_empty() && q.x < min) || (q.sy.is_empty() && q.y < min) || (q.kind != Kind::Uneven && q.h < min) {
        return Err(t!(
            format!("Außenmaße zu klein: innen blieben {:.1} × {:.1} × {:.1} mm (Wände, Deckel usw. brauchen {:.1} × {:.1} × {:.1} mm)", q.x, q.y, q.h, dx, dy, dh),
            format!("Outer size too small: {:.1} × {:.1} × {:.1} mm would be left inside (walls, lid etc. take {:.1} × {:.1} × {:.1} mm)", q.x, q.y, q.h, dx, dy, dh)
        ));
    }
    // Formen, deren Übermaß von der Größe abhängt (Sarg): nachmessen und nachstellen
    let mut built = build_inner(&q)?;
    for _ in 0..4 {
        let (lo, hi) = extent(&built.panels);
        let (ex, ey) = (hi.x - lo.x - pr.x, hi.y - lo.y - pr.y);
        let fix_x = q.sx.is_empty() && ex.abs() > 1e-7;
        let fix_y = uses_y && q.sy.is_empty() && ey.abs() > 1e-7;
        if !fix_x && !fix_y {
            break;
        }
        if fix_x {
            q.x -= ex;
        }
        if fix_y {
            q.y -= ey;
        }
        built = build_inner(&q)?;
    }
    Ok(built)
}

fn build_inner(pr: &Params) -> Result<Built, String> {
    if matches!(pr.kind, Kind::Rounded | Kind::Round | Kind::Polygon | Kind::Heart | Kind::Coffin) {
        return crate::flex::build(pr);
    }
    match pr.kind {
        Kind::RampTray => return crate::trays::ramp_tray(pr),
        Kind::BinTray => return crate::trays::bin_tray(pr),
        Kind::Shutter => return crate::flex::shutter(pr),
        Kind::FlexBox => return crate::flexlid::build(pr),
        _ => {}
    }
    let t = pr.t;
    if !(t >= 0.5 && t <= 20.0) {
        return Err(t!("Materialstärke muss zwischen 0,5 und 20 mm liegen", "Material thickness must be between 0.5 and 20 mm").into());
    }
    if pr.kind == Kind::KerfTest {
        return kerf_test(pr);
    }
    if pr.kind == Kind::Gridfinity {
        let mut info = json!({"typ": "gridfinity", "staerke_mm": t});
        let panels = crate::extra::gridfinity(pr, t, &mut info)?;
        return Ok(Built { panels, info, layout: None, hinge: None });
    }
    let f = if pr.finger > 0.0 { pr.finger } else { 2.0 * t };
    if f < t {
        return Err(t!("Fingerbreite sollte mindestens so groß wie die Materialstärke sein", "The finger width should be at least the material thickness").into());
    }
    let c = pr.clearance.max(0.0);
    let (mut x, mut y, h) = (pr.x, pr.y, pr.h);
    if !pr.sx.is_empty() {
        x = pr.sx.iter().sum::<f64>() + (pr.sx.len() as f64 - 1.0) * t;
    }
    if !pr.sy.is_empty() {
        y = pr.sy.iter().sum::<f64>() + (pr.sy.len() as f64 - 1.0) * t;
    }
    let min = 3.0 * t;
    let fixed_size = matches!(pr.kind, Kind::Rack | Kind::SbcRack | Kind::Uneven);
    if !fixed_size && (x < min || y < min || h < min) || (pr.kind == Kind::Rack && y < min) {
        return Err(t!(
            format!("Innenmaße {:.1} × {:.1} × {:.1} mm sind zu klein für {t} mm Material (mindestens {min:.1} mm)", x, y, h),
            format!("Inner size {:.1} × {:.1} × {:.1} mm is too small for {t} mm material (at least {min:.1} mm)", x, y, h)
        ));
    }
    if x > 5000.0 || y > 5000.0 || h > 5000.0 {
        return Err(t!("Maße über 5 m werden nicht unterstützt", "Sizes above 5 m are not supported").into());
    }
    let xs = divider_positions(&pr.sx, t);
    let ys = divider_positions(&pr.sy, t);
    if xs.len() + ys.len() > 30 {
        return Err(t!("Höchstens 30 Teiler", "At most 30 dividers").into());
    }

    let names_body: [&'static str; 6] = t!(["Boden", "Deckel", "Vorne", "Hinten", "Links", "Rechts"], ["Bottom", "Top", "Front", "Back", "Left", "Right"]);
    let mut panels: Vec<Panel> = Vec::new();
    let mut hinge: Option<Hinge> = None;
    let mut info = json!({
        "typ": kind_name(pr.kind),
        "innenmass_mm": [r2(x), r2(y), r2(h)],
        "staerke_mm": t,
        "fingerbreite_mm": r2(f),
    });

    match pr.kind {
        Kind::Closed | Kind::Open => {
            let closed = pr.kind == Kind::Closed;
            let cfg = BoxCfg {
                x, y, h, t, f,
                bottom: true, top: closed, front: true, back: true, left: true, right: true,
                front_h: h, back_forced: vec![], names: names_body, corner_h: None,
            };
            let mut w = walls(&cfg);
            w.mark();
            let hd = if pr.divider_h > 0.0 { pr.divider_h.min(h) } else { h };
            let mut divs = Vec::new();
            add_dividers(&mut w, x, y, hd, t, f, &xs, &ys, &mut divs);
            if pr.grip && !closed {
                if let Some(fr) = w.front.as_mut() {
                    let gh = (h * 0.3).min(15.0);
                    let gl = (x * 0.5).min(45.0).max(gh);
                    let top_gap = (2.0 * t).max(5.0);
                    if gh >= 6.0 && h - gh - top_gap > 2.0 * t {
                        let g = slot_h(x / 2.0, h - top_gap - gh / 2.0, gl, gh);
                        let (ga, gb) = g.bbox();
                        let clash = fr.holes.iter().any(|o| {
                            let (a, b) = o.bbox();
                            a.x < gb.x + t && b.x > ga.x - t && a.y < gb.y + t && b.y > ga.y - t
                        });
                        if clash {
                            info["hinweis"] = json!(t!("Griffloch entfällt: es würde einen Teiler-Schlitz in der Vorderwand schneiden.", "No grip hole: it would cut through a divider slot in the front wall."));
                        } else {
                            fr.holes.push(g);
                            info["griffloch_mm"] = json!([r2(gl), r2(gh)]);
                        }
                    }
                }
            }
            panels.extend(w.into_vec());
            panels.extend(divs);
        }
        Kind::Sliding => {
            let hu = t; // obere Schiene
            let hr = if pr.rail_h > 0.0 { pr.rail_h } else { 2.0 * t };
            let zl = h - hu - t - c; // Unterkante des Deckels
            if zl - hr < t {
                return Err(t!(
                    format!("Für Schiebedeckel ist die Box zu niedrig: Innenhöhe mindestens {:.1} mm", hu + t + c + hr + t),
                    format!("The box is too low for a sliding lid: inner height at least {:.1} mm", hu + t + c + hr + t)
                ));
            }
            let cfg = BoxCfg {
                x, y, h, t, f,
                bottom: true, top: false, front: true, back: true, left: true, right: true,
                front_h: zl, back_forced: vec![], names: names_body, corner_h: None,
            };
            let mut w = walls(&cfg);
            w.mark();
            let hd_max = zl - hr;
            let hd = if pr.divider_h > 0.0 { pr.divider_h.min(hd_max) } else { hd_max };
            let mut divs = Vec::new();
            add_dividers(&mut w, x, y, hd, t, f, &xs, &ys, &mut divs);
            panels.extend(w.into_vec());
            panels.extend(divs);
            // Deckel
            let lw = x - c;
            let ll = y + t - c;
            let mut lid = Panel::plate(t!("Schiebedeckel", "Sliding lid"), lw, ll, t, Place { o: v3(c / 2.0, -t, zl), u: X, v: Y, w: Z });
            lid.role = Some(crate::panel::Wall::Top);
            if pr.grip {
                let gh = 12.0_f64.min(ll * 0.25);
                let gl = 30.0_f64.min(lw * 0.5).max(gh);
                if gh >= 6.0 {
                    lid.holes.push(slot_h(lw / 2.0, t + 4.0 + gh / 2.0, gl, gh));
                }
            }
            panels.push(lid);
            // Schienen (geleimt)
            for (name, z0, hh) in [(t!("unten", "lower"), zl - hr, hr), (t!("oben", "upper"), h - hu, hu)] {
                panels.push(Panel::plate(&t!(format!("Schiene {name} links"), format!("Rail {name} left")), y, hh, t, Place { o: v3(0.0, 0.0, z0), u: Y, v: Z, w: X }));
                panels.push(Panel::plate(&t!(format!("Schiene {name} rechts"), format!("Rail {name} right")), y, hh, t, Place { o: v3(x, 0.0, z0), u: Y, v: Z, w: X.mul(-1.0) }));
                panels.push(Panel::plate(&t!(format!("Schiene {name} hinten"), format!("Rail {name} back")), x - 2.0 * t, hh, t, Place { o: v3(t, y, z0), u: X, v: Z, w: Y.mul(-1.0) }));
            }
            info["deckel_mm"] = json!([r2(lw), r2(ll)]);
            info["hinweis"] = json!(t!("Schienen innen an die Wände leimen: untere Schienen tragen den Deckel, obere halten ihn. Der Deckel wird über die niedrigere Vorderwand eingeschoben.", "Glue the rails to the inside of the walls: the lower rails carry the lid, the upper ones hold it down. The lid slides in over the lower front wall."));
        }
        Kind::Hinge => {
            let d = pr.pin;
            let d_max = 3.0 * t + 10.0;
            if !(d >= 1.0 && d <= d_max) {
                return Err(t!(
                    format!("Stiftdurchmesser muss zwischen 1 und {d_max:.1} mm liegen"),
                    format!("The pin diameter must be between 1 and {d_max:.1} mm")
                ));
            }
            let rl = d / 2.0 + (0.75 * t).max(2.5); // Radius Lagerauge
            let hl_min = t + 2.0 * rl + c + 0.5;
            let hl = if pr.lid_h > 0.0 { pr.lid_h } else { hl_min.max(15.0) };
            if hl < hl_min {
                return Err(t!(format!("Deckelhöhe muss für {d} mm Stift mindestens {:.1} mm sein", hl_min), format!("With a {d} mm pin the lid height must be at least {:.1} mm", hl_min)));
            }
            let hlid = hl - t; // Wangenhöhe unter der Deckelplatte
            if hlid > h {
                return Err(t!("Deckelhöhe darf nicht größer als die Box sein", "The lid must not be taller than the box").into());
            }
            let zp = h - hlid + rl; // Drehpunkt (lokal)
            let g = d / 2.0 + c + 0.5; // Drehpunkt hinter der Rückwand
            let yp = y + t + g;
            let lo = (zp - rl - 0.5).max(0.0);
            let hi = (zp + rl + 0.5).min(h);
            let cfg = BoxCfg {
                x, y, h, t, f,
                bottom: true, top: false, front: true, back: true, left: true, right: true,
                front_h: h, back_forced: vec![(lo, hi)], names: names_body, corner_h: None,
            };
            let mut w = walls(&cfg);
            w.mark();
            let hole_r = (d + 0.2) / 2.0;
            for side in [w.left.as_mut(), w.right.as_mut()].into_iter().flatten() {
                let n0 = y + t;
                side.edges[1].bumps.push(Bump {
                    s0: zp - rl,
                    nodes: vec![
                        line(p(n0, zp - rl)),
                        arc(p(yp, zp - rl), p(yp, zp), true),
                        line(p(yp, zp + rl)),
                        line(p(n0, zp + rl)),
                    ],
                });
                side.circles.push((p(yp, zp), hole_r));
            }
            let hd = if pr.divider_h > 0.0 { pr.divider_h.min(h) } else { h };
            let mut divs = Vec::new();
            add_dividers(&mut w, x, y, hd, t, f, &xs, &ys, &mut divs);
            panels.extend(w.into_vec());
            panels.extend(divs);

            // Deckel als eigener, kopfstehender Kasten ohne Rückwand
            let xl = x + 2.0 * t + 2.0 * c;
            let yl = yp + rl + t + c;
            let lcfg = BoxCfg {
                x: xl, y: yl, h: hlid, t, f,
                bottom: true, top: false, front: true, back: false, left: true, right: true,
                front_h: hlid, back_forced: vec![], corner_h: None,
                names: t!(["Deckel", "-", "Deckel vorne", "-", "Deckel-Wange links", "Deckel-Wange rechts"], ["Lid", "-", "Lid front", "-", "Lid cheek left", "Lid cheek right"]),
            };
            let mut lw = walls(&lcfg);
            if let Some(top) = lw.bottom.as_mut() {
                top.role = Some(crate::panel::Wall::Top);
            }
            for cheek in [lw.left.as_mut(), lw.right.as_mut()].into_iter().flatten() {
                cheek.corners[2] = Corner { fill: false, radius: rl };
                cheek.circles.push((p(yl - rl, hlid - rl), hole_r));
            }
            // Deckel-Koordinaten → Box: x' − t − c, y' − t − c, h − z'
            let xf = Xf { m: [X, Y, Z.mul(-1.0)], t: v3(-t - c, -t - c, h) };
            hinge = Some(Hinge { at: v3(x / 2.0, yp, zp), lid_from: panels.len(), open_max: HINGE_OPEN });
            for mut pn in lw.into_vec() {
                pn.place = pn.place.map(&xf);
                panels.push(pn);
            }
            info["stift"] = json!({
                "durchmesser_mm": d,
                "bohrung_mm": r2(d + 0.2),
                "laenge_mm": r2(x + 4.0 * t + 2.0 * c),
                "hinweis": t!("Ein durchgehender Stift (z. B. Rundstab, Filament oder Gewindestange) hinter der Rückwand durch Wangen und Lageraugen, oder zwei kurze Stifte je Seite.", "One pin through cheeks and lugs behind the back wall (e.g. dowel, filament or threaded rod), or two short pins, one per side.")
            });
            info["deckelhoehe_mm"] = json!(r2(hl));
        }
        Kind::KerfTest | Kind::Gridfinity => unreachable!(),
        other => {
            let d = crate::extra::Dims { x, y, h, t, f, c, xs: &xs, ys: &ys, names: names_body };
            panels = match other {
                Kind::TwoPiece => crate::extra::two_piece(pr, &d, &mut info)?,
                Kind::Based => crate::extra::based(pr, &d, &mut info)?,
                Kind::Crate => crate::extra::crate_box(pr, &d, &mut info)?,
                Kind::DividerTray => crate::extra::divider_tray(pr, &d, &mut info)?,
                Kind::Insert => crate::extra::insert(pr, &d, &mut info)?,
                Kind::Half => crate::extra::half(pr, &d, &mut info)?,
                Kind::Uneven => crate::extra::uneven(pr, &d, &mut info)?,
                Kind::Enclosure => crate::extra::enclosure(pr, &d, &mut info)?,
                Kind::Rack => crate::extra::rack(pr, &d, &mut info)?,
                Kind::SbcRack => crate::extra::sbc_rack(pr, &d, &mut info)?,
                _ => unreachable!(),
            };
        }
    }
    // Ausschnitte (die schräge Box schneidet sie selbst vor dem Beschnitt)
    if pr.kind != Kind::Uneven {
        crate::cutouts::apply_all(&mut panels, &pr.cutouts)?;
    }
    if !pr.cutouts.is_empty() {
        info["ausschnitte"] = json!(pr.cutouts.len());
    }
    // Typen mit fester bzw. eigener Größe: Breite/Tiefe/Höhe aus dem Formular gelten nicht
    match pr.kind {
        Kind::Rack | Kind::SbcRack => {
            if let Some(o) = info.as_object_mut() {
                o.remove("innenmass_mm");
            }
        }
        Kind::Uneven => {
            if let Some(ch) = pr.corner_h {
                let hm = ch.iter().cloned().fold(0.0, f64::max);
                info["innenmass_mm"] = json!([r2(x), r2(y), r2(hm)]);
            }
        }
        _ => {}
    }
    Ok(Built { panels, info, layout: None, hinge })
}

/// Öffnungswinkel des Scharnierdeckels für die Gelenkgrenze (Grad).
pub const HINGE_OPEN: f64 = 100.0;

/// Formularname eines Typs.
pub fn kind_name(k: Kind) -> &'static str {
    match k {
        Kind::Closed => "geschlossen",
        Kind::Open => "offen",
        Kind::Sliding => "schiebedeckel",
        Kind::Hinge => "scharnier",
        Kind::KerfTest => "kerftest",
        Kind::TwoPiece => "stuelp",
        Kind::Based => "sockel",
        Kind::Crate => "kiste",
        Kind::DividerTray => "trennschale",
        Kind::Insert => "einsatz",
        Kind::Half => "winkel",
        Kind::Uneven => "schraeg",
        Kind::Enclosure => "gehaeuse",
        Kind::Rack => "rack",
        Kind::SbcRack => "pirack",
        Kind::Gridfinity => "gridfinity",
        Kind::Rounded => "rundbox",
        Kind::FlexBox => "flexbox",
        Kind::Round => "dose",
        Kind::Polygon => "vieleck",
        Kind::Heart => "herz",
        Kind::Coffin => "sarg",
        Kind::RampTray => "rampenschale",
        Kind::BinTray => "faecherregal",
        Kind::Shutter => "rollladen",
    }
}

/// Typ zu einem Formularnamen.
pub fn kind_from(name: &str) -> Option<Kind> {
    [
        Kind::Closed, Kind::Open, Kind::Sliding, Kind::Hinge, Kind::KerfTest, Kind::TwoPiece, Kind::Based, Kind::Crate,
        Kind::DividerTray, Kind::Insert, Kind::Half, Kind::Uneven, Kind::Enclosure, Kind::Rack, Kind::SbcRack, Kind::Gridfinity,
        Kind::Rounded, Kind::Round, Kind::Polygon, Kind::Heart, Kind::Coffin, Kind::RampTray, Kind::BinTray, Kind::Shutter,
        Kind::FlexBox,
    ]
    .into_iter()
    .find(|k| kind_name(*k) == name)
}

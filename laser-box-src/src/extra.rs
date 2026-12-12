//! Weitere Boxtypen: Stülpdeckel, Sockel, Kiste, Trennschale, Fach-Einsatz, Winkel, schräge Box,
//! Elektronikgehäuse, Rack-Gehäuse (10″/19″), SBC-Rack und Gridfinity-Grundplatte.

use crate::boxes::{BoxCfg, Params, Walls, add_dividers, r2, walls};
use crate::geom::{Contour, Node, P, Shape, arc, line, p, rect, slot_h};
use crate::panel::{Bump, Corner, Edge, Panel, Place, Strip, Wall, X, Xf, Y, Z, v3};
use serde_json::{Value, json};

/// Gemeinsame Maße aller Kastentypen (Innenraum, schon aus Außenmaßen umgerechnet).
pub struct Dims<'a> {
    pub x: f64,
    pub y: f64,
    pub h: f64,
    pub t: f64,
    pub f: f64,
    pub c: f64,
    pub xs: &'a [f64],
    pub ys: &'a [f64],
    pub names: [&'static str; 6],
}

fn divider_h(pr: &Params, max: f64) -> f64 {
    if pr.divider_h > 0.0 { pr.divider_h.min(max) } else { max }
}

/// Zapfen entlang einer Kante (nie an den Enden) und ihre Lage entlang der Raumachse.
fn tabs(len: f64, f: f64, t: f64, rev: bool) -> (Edge, Vec<(f64, f64)>) {
    let s = Strip::new(len, f, &[]);
    (s.edge(false, rev, t), s.owned(false))
}

/// Abgerundetes Rechteck (Außenkontur oder Loch).
pub fn rounded_rect(x0: f64, y0: f64, x1: f64, y1: f64, r: f64) -> Contour {
    let r = r.min((x1 - x0) / 2.0).min((y1 - y0) / 2.0).max(0.0);
    if r < 1e-6 {
        return rect(x0, y0, x1, y1);
    }
    // ein Bogen-Knoten beschreibt die Kante von diesem Punkt zum nächsten
    Contour {
        nodes: vec![
            line(p(x0 + r, y0)),
            arc(p(x1 - r, y0), p(x1 - r, y0 + r), true),
            line(p(x1, y0 + r)),
            arc(p(x1, y1 - r), p(x1 - r, y1 - r), true),
            line(p(x1 - r, y1)),
            arc(p(x0 + r, y1), p(x0 + r, y1 - r), true),
            line(p(x0, y1 - r)),
            arc(p(x0, y0 + r), p(x0 + r, y0 + r), true),
        ],
    }
}

/// Kerbe von oben in die Oberkante einer Platte (Kante 2 läuft von rechts nach links).
fn top_notch(pn: &mut Panel, ua: f64, ub: f64, depth: f64) {
    let (w, h) = (pn.w, pn.h);
    pn.edges[2].bumps.push(Bump {
        s0: w - ub,
        nodes: vec![line(p(ub, h)), line(p(ub, h - depth)), line(p(ua, h - depth)), line(p(ua, h))],
    });
}

/// Box mit Stülpdeckel: offener Unterteil, darüber ein kopfstehender, etwas größerer Kasten.
pub fn two_piece(pr: &Params, d: &Dims, info: &mut Value) -> Result<Vec<Panel>, String> {
    let (x, y, h, t, f, c) = (d.x, d.y, d.h, d.t, d.f, d.c);
    let hl = if pr.lid_h > 0.0 { pr.lid_h } else { (h * 0.35).max(15.0).min(h + t) };
    let hlid = hl - t;
    if hlid < 2.0 * t {
        return Err(t!(format!("Deckelhöhe muss mindestens {:.1} mm sein", 3.0 * t), format!("The lid height must be at least {:.1} mm", 3.0 * t)));
    }
    if hlid > h + 1e-9 {
        return Err(t!("Der Deckel darf nicht höher als der Unterteil sein", "The lid must not be taller than the bottom part").into());
    }
    let mut cfg = BoxCfg::new(x, y, h, t, f, d.names);
    cfg.top = false;
    let mut w = walls(&cfg);
    w.mark();
    let mut panels = Vec::new();
    add_dividers(&mut w, x, y, divider_h(pr, h), t, f, d.xs, d.ys, &mut panels);
    let mut out = w.into_vec();
    out.extend(panels);
    let (xl, yl) = (x + 2.0 * t + 2.0 * c, y + 2.0 * t + 2.0 * c);
    let mut lcfg = BoxCfg::new(xl, yl, hlid, t, f, t!(["Deckel", "-", "Deckel vorne", "Deckel hinten", "Deckel links", "Deckel rechts"], ["Lid", "-", "Lid front", "Lid back", "Lid left", "Lid right"]));
    lcfg.top = false;
    let mut lw = walls(&lcfg);
    if let Some(top) = lw.bottom.as_mut() {
        top.role = Some(Wall::Top);
    }
    // Deckel-Koordinaten → Box: x' − t − c, y' − t − c, z = h − z' (Deckelplatte liegt auf den Wänden)
    let xf = Xf { m: [X, Y, Z.mul(-1.0)], t: v3(-t - c, -t - c, h) };
    for mut pn in lw.into_vec() {
        pn.place = pn.place.map(&xf);
        out.push(pn);
    }
    info["deckelhoehe_mm"] = json!(r2(hl));
    info["hinweis"] = json!(t!(
        format!("Der Deckel ist ein eigener Kasten, {c} mm Spiel rundum, und wird über den Unterteil gestülpt."),
        format!("The lid is a box of its own with {c} mm clearance all round and slips over the bottom part.")
    ));
    Ok(out)
}

/// Geschlossene Box auf einer überstehenden Grundplatte; die Wände stehen mit Zapfen in Schlitzen.
pub fn based(pr: &Params, d: &Dims, info: &mut Value) -> Result<Vec<Panel>, String> {
    let (x, y, h, t, f) = (d.x, d.y, d.h, d.t, d.f);
    let m = pr.overhang.max(0.0);
    let mut cfg = BoxCfg::new(x, y, h, t, f, d.names);
    cfg.bottom = false;
    let mut w = walls(&cfg);
    w.mark();
    let mut slots: Vec<Contour> = Vec::new();
    if let Some(pn) = w.front.as_mut() {
        let (e, own) = tabs(x, f, t, false);
        pn.edges[0] = e;
        slots.extend(own.iter().map(|&(a, b)| rect(a, -t, b, 0.0)));
    }
    if let Some(pn) = w.back.as_mut() {
        let (e, own) = tabs(x, f, t, false);
        pn.edges[0] = e;
        slots.extend(own.iter().map(|&(a, b)| rect(a, y, b, y + t)));
    }
    if let Some(pn) = w.left.as_mut() {
        let (e, own) = tabs(y, f, t, false);
        pn.edges[0] = e;
        slots.extend(own.iter().map(|&(a, b)| rect(-t, a, 0.0, b)));
    }
    if let Some(pn) = w.right.as_mut() {
        let (e, own) = tabs(y, f, t, false);
        pn.edges[0] = e;
        slots.extend(own.iter().map(|&(a, b)| rect(x, a, x + t, b)));
    }
    // Teiler bekommen ihre Zapfen in die Grundplatte: Löcher über einen Platzhalter-Boden sammeln
    w.bottom = Some(Panel::plate("-", x, y, t, Place { o: v3(0.0, 0.0, 0.0), u: X, v: Y, w: Z.mul(-1.0) }));
    let mut divs = Vec::new();
    add_dividers(&mut w, x, y, divider_h(pr, h), t, f, d.xs, d.ys, &mut divs);
    slots.extend(w.bottom.take().map(|b| b.holes).unwrap_or_default());
    let (bx, by) = (x + 2.0 * t + 2.0 * m, y + 2.0 * t + 2.0 * m);
    let mut base = Panel::plate(t!("Grundplatte", "Base plate"), bx, by, t, Place { o: v3(-t - m, -t - m, 0.0), u: X, v: Y, w: Z.mul(-1.0) });
    base.holes = slots.iter().map(|s| s.translated(p(t + m, t + m))).collect();
    let r = m.min(6.0);
    base.corners = [Corner { fill: false, radius: r }; 4];
    base.role = Some(Wall::Bottom);
    let mut out = vec![base];
    out.extend(w.into_vec());
    out.extend(divs);
    info["grundplatte_mm"] = json!([r2(bx), r2(by)]);
    Ok(out)
}

/// Offene Kiste mit Griffen in den Seitenwänden.
pub fn crate_box(pr: &Params, d: &Dims, info: &mut Value) -> Result<Vec<Panel>, String> {
    let (x, y, h, t, f) = (d.x, d.y, d.h, d.t, d.f);
    let mut cfg = BoxCfg::new(x, y, h, t, f, d.names);
    cfg.top = false;
    let mut w = walls(&cfg);
    w.mark();
    let mut divs = Vec::new();
    add_dividers(&mut w, x, y, divider_h(pr, h), t, f, d.xs, d.ys, &mut divs);
    if pr.handles {
        let gh = (h * 0.3).min(30.0);
        let gl = (y * 0.5).min(100.0).max(2.0 * gh);
        let top_gap = (2.0 * t).max(8.0);
        if gh < 10.0 || gl > y - 4.0 * t || h - gh - top_gap < 2.0 * t {
            info["hinweis"] = json!(t!("Keine Griffe: die Seitenwände sind dafür zu klein.", "No handles: the side walls are too small."));
        } else {
            let g = slot_h(y / 2.0, h - top_gap - gh / 2.0, gl, gh);
            let (ga, gb) = g.bbox();
            let mut skipped = false;
            for side in [w.left.as_mut(), w.right.as_mut()].into_iter().flatten() {
                let clash = side.holes.iter().any(|o| {
                    let (a, b) = o.bbox();
                    a.x < gb.x + t && b.x > ga.x - t && a.y < gb.y + t && b.y > ga.y - t
                });
                if clash {
                    skipped = true;
                } else {
                    side.holes.push(g.clone());
                }
            }
            if skipped {
                info["hinweis"] = json!(t!("Ein Griff entfällt: er würde einen Teiler-Schlitz schneiden (Teilerhöhe verringern).", "A handle is left out: it would cut a divider slot (lower the divider height)."));
            }
            info["griffe_mm"] = json!([r2(gl), r2(gh)]);
        }
    }
    let mut out = w.into_vec();
    out.extend(divs);
    Ok(out)
}

/// Schale mit herausnehmbaren Trennwänden: Kerben in den Seitenwänden, Trenner mit Ohren.
pub fn divider_tray(_pr: &Params, d: &Dims, info: &mut Value) -> Result<Vec<Panel>, String> {
    let (x, y, h, t, f, c) = (d.x, d.y, d.h, d.t, d.f, d.c);
    if d.ys.is_empty() {
        return Err(t!("Fächer in der Tiefe angeben, z. B. 30*4: dort sitzen die Trennwände", "Give compartments along the depth, e.g. 30*4: that is where the dividers sit").into());
    }
    let mut cfg = BoxCfg::new(x, y, h, t, f, d.names);
    cfg.top = false;
    let mut w = walls(&cfg);
    w.mark();
    let depth = (h * 0.4).clamp(2.0 * t, 25.0).min(h - 2.0 * t);
    for side in [w.left.as_mut(), w.right.as_mut()].into_iter().flatten() {
        for &yj in d.ys {
            top_notch(side, yj - c / 2.0, yj + t + c / 2.0, depth);
        }
    }
    let mut out = w.into_vec();
    let r = (x / 5.0).min(12.0).min(depth);
    let mid = x / 2.0;
    for (j, &yj) in d.ys.iter().enumerate() {
        // Körper zwischen den Wänden, oben Ohren durch die Kerben; Griffmulde oben in der Mitte
        let nodes: Vec<Node> = vec![
            line(p(c / 2.0, c)),
            line(p(x - c / 2.0, c)),
            line(p(x - c / 2.0, h - depth)),
            line(p(x + t, h - depth)),
            line(p(x + t, h)),
            arc(p(mid + r, h), p(mid, h), false),
            line(p(mid - r, h)),
            line(p(-t, h)),
            line(p(-t, h - depth)),
            line(p(c / 2.0, h - depth)),
        ];
        let mut pn = Panel::plate(&format!("{} {}", t!("Trennwand", "Divider"), j + 1), x, h, t, Place { o: v3(0.0, yj, 0.0), u: X, v: Z, w: Y });
        pn.custom = Some(Shape { outer: Contour { nodes }, holes: vec![], circles: vec![], lines: vec![] });
        out.push(pn);
    }
    info["kerbtiefe_mm"] = json!(r2(depth));
    info["hinweis"] = json!(t!(
        "Die Trennwände werden von oben in die Kerben der Seitenwände gesteckt und lassen sich jederzeit herausnehmen oder umsetzen.",
        "The dividers drop into the notches of the side walls from above and can be taken out or moved at any time."
    ));
    Ok(out)
}

/// Nur das Fachgitter: Teiler über Kreuz, ohne Boden und Außenwände (Einsatz für Schubladen).
pub fn insert(pr: &Params, d: &Dims, info: &mut Value) -> Result<Vec<Panel>, String> {
    if d.xs.is_empty() && d.ys.is_empty() {
        return Err(t!("Fächer in der Breite und/oder Tiefe angeben, z. B. 40*3", "Give compartments along the width and/or depth, e.g. 40*3").into());
    }
    let mut w = Walls::none();
    let mut out = Vec::new();
    add_dividers(&mut w, d.x, d.y, divider_h(pr, d.h), d.t, d.f, d.xs, d.ys, &mut out);
    info["hinweis"] = json!(t!(
        "Einsatz ohne Boden und Außenwände: Breite und Tiefe sind das Innenmaß der Schublade, die Teiler stecken über Kreuz ineinander.",
        "Insert without floor or outer walls: width and depth are the drawer's inner size; the dividers slot into each other crosswise."
    ));
    Ok(out)
}

/// Winkel aus Boden und Rückwand, wahlweise mit Seitenwänden (Buchstütze, Regalecke, Spannhilfe).
pub fn half(pr: &Params, d: &Dims, _info: &mut Value) -> Result<Vec<Panel>, String> {
    let (x, y, h, t, f) = (d.x, d.y, d.h, d.t, d.f);
    let mut cfg = BoxCfg::new(x, y, h, t, f, d.names);
    cfg.top = false;
    cfg.front = false;
    cfg.left = pr.sides;
    cfg.right = pr.sides;
    let mut w = walls(&cfg);
    w.mark();
    let mut divs = Vec::new();
    add_dividers(&mut w, x, y, divider_h(pr, h), t, f, d.xs, &[], &mut divs);
    let mut out = w.into_vec();
    out.extend(divs);
    Ok(out)
}

/// Außenkontur oberhalb der Linie (0, y0)–(w, y1) abschneiden (alle Knoten darüber entfallen).
fn clip_top(s: &Shape, w: f64, y0: f64, y1: f64) -> Shape {
    let at = |x: f64| y0 + (y1 - y0) * (x.clamp(0.0, w) / w);
    let nodes = s.outer.nodes.iter().filter(|n| n.p.y <= at(n.p.x) + 1e-6).cloned().collect();
    Shape { outer: Contour { nodes }, holes: s.holes.clone(), circles: s.circles.clone(), lines: s.lines.clone() }
}

/// Offene Box mit unterschiedlich hohen Ecken (schräge Oberkante).
pub fn uneven(pr: &Params, d: &Dims, _info: &mut Value) -> Result<Vec<Panel>, String> {
    let (x, y, t, f) = (d.x, d.y, d.t, d.f);
    let ch = pr.corner_h.ok_or_else(|| t!("Eckhöhen angeben, z. B. 60, 60, 30, 30", "Give the corner heights, e.g. 60, 60, 30, 30").to_string())?;
    let h = ch.iter().cloned().fold(0.0, f64::max);
    let low = ch.iter().cloned().fold(f64::MAX, f64::min);
    if low < 3.0 * t {
        return Err(t!(format!("Jede Eckhöhe muss mindestens {:.1} mm sein", 3.0 * t), format!("Every corner height must be at least {:.1} mm", 3.0 * t)));
    }
    let mut cfg = BoxCfg::new(x, y, h, t, f, d.names);
    cfg.top = false;
    cfg.corner_h = Some(ch);
    let mut w = walls(&cfg);
    w.mark();
    let mut divs = Vec::new();
    add_dividers(&mut w, x, y, divider_h(pr, low), t, f, d.xs, d.ys, &mut divs);
    crate::cutouts::apply(&mut [w.front.as_mut(), w.back.as_mut(), w.left.as_mut(), w.right.as_mut(), w.bottom.as_mut()], &pr.cutouts)?;
    for (pn, y0, y1) in [(w.front.as_mut(), ch[0], ch[1]), (w.back.as_mut(), ch[3], ch[2]), (w.left.as_mut(), ch[0], ch[3]), (w.right.as_mut(), ch[1], ch[2])] {
        if let Some(pn) = pn {
            let s = clip_top(&pn.shape(), pn.w, y0, y1);
            let line_at = |xx: f64| y0 + (y1 - y0) * (xx.clamp(0.0, pn.w) / pn.w);
            let above = s.holes.iter().any(|hc| hc.nodes.iter().any(|n| n.p.y > line_at(n.p.x) - t)) || s.circles.iter().any(|&(cc, r)| cc.y + r > line_at(cc.x) - t);
            if above {
                return Err(t!(format!("Ein Ausschnitt in „{}“ ragt über die schräge Oberkante", pn.name), format!("A cutout in \"{}\" reaches above the sloped top edge", pn.name)));
            }
            pn.custom = Some(s);
        }
    }
    let mut out = w.into_vec();
    out.extend(divs);
    Ok(out)
}

/// Mutterabmessungen (Gewinde, Schlüsselweite, Mutterhöhe).
fn screw_dims(name: &str) -> Result<(f64, f64, f64), String> {
    Ok(match name.to_ascii_lowercase().replace(',', ".").as_str() {
        "m2.5" => (2.5, 5.0, 2.0),
        "m3" => (3.0, 5.5, 2.4),
        "m4" => (4.0, 7.0, 3.2),
        "m5" => (5.0, 8.0, 4.0),
        _ => return Err(t!(format!("unbekannte Schraube `{name}`"), format!("unknown screw `{name}`"))),
    })
}

/// T-Schlitz von oben: Schraubenschlitz mit Querschlitz für die Mutter.
fn t_slot(pn: &mut Panel, cx: f64, d: f64, s: f64, m: f64, depth: f64, n_top: f64) {
    let (w, h) = (pn.w, pn.h);
    let (dh, sh) = ((d + 0.2) / 2.0, (s + 0.2) / 2.0);
    let mm = m + 0.2;
    pn.edges[2].bumps.push(Bump {
        s0: w - (cx + dh),
        nodes: vec![
            line(p(cx + dh, h)),
            line(p(cx + dh, h - n_top)),
            line(p(cx + sh, h - n_top)),
            line(p(cx + sh, h - n_top - mm)),
            line(p(cx + dh, h - n_top - mm)),
            line(p(cx + dh, h - depth)),
            line(p(cx - dh, h - depth)),
            line(p(cx - dh, h - n_top - mm)),
            line(p(cx - sh, h - n_top - mm)),
            line(p(cx - sh, h - n_top)),
            line(p(cx - dh, h - n_top)),
            line(p(cx - dh, h)),
        ],
    });
}

/// Gehäuse mit aufgeschraubtem Deckel: Schrauben durch den Deckel in Muttern in T-Schlitzen der Wände.
pub fn enclosure(pr: &Params, d: &Dims, info: &mut Value) -> Result<Vec<Panel>, String> {
    let (x, y, h, t, f) = (d.x, d.y, d.h, d.t, d.f);
    let (sd, sw, sm) = screw_dims(&pr.screw)?;
    let len = pr.screw_len;
    let depth = len - t + 1.0;
    let n_top = len - t - sm - 1.5;
    if n_top < 1.5 {
        return Err(t!(format!("Schraube zu kurz: für {} mindestens {:.0} mm", pr.screw, t + sm + 3.0), format!("Screw too short: at least {:.0} mm for {}", t + sm + 3.0, pr.screw)));
    }
    if depth > h - 2.0 * t {
        return Err(t!("Schraube zu lang für diese Höhe", "The screw is too long for this height").into());
    }
    if sw + 2.0 > x.min(y) / 2.0 {
        return Err(t!("Die Box ist für diese Schraube zu klein", "The box is too small for this screw").into());
    }
    let mut cfg = BoxCfg::new(x, y, h, t, f, d.names);
    cfg.top = false;
    let mut w = walls(&cfg);
    w.mark();
    let mut divs = Vec::new();
    // Teiler bleiben unter den T-Schlitzen
    let hd = divider_h(pr, h - depth - 3.0);
    if (!d.xs.is_empty() || !d.ys.is_empty()) && hd < 2.0 * t {
        return Err(t!("Für Teiler ist das Gehäuse zu niedrig (die Schrauben brauchen den oberen Teil der Wände)", "The enclosure is too low for dividers (the screws need the upper part of the walls)").into());
    }
    add_dividers(&mut w, x, y, hd, t, f, d.xs, d.ys, &mut divs);
    let spots = |len: f64| if len < 100.0 { vec![len / 2.0] } else { vec![len * 0.25, len * 0.75] };
    let mut lid = Panel::plate(t!("Deckel", "Lid"), x + 2.0 * t, y + 2.0 * t, t, Place { o: v3(-t, -t, h), u: X, v: Y, w: Z });
    lid.role = Some(Wall::Top);
    let hr = (sd + 0.3) / 2.0;
    let mut count = 0;
    // Lochmitte im Deckel (Deckel beginnt bei −t, −t) über der Wandmitte
    let lid_pos = |k: usize, s: f64| -> P {
        match k {
            0 => p(s + t, t / 2.0),
            1 => p(s + t, y + 1.5 * t),
            2 => p(t / 2.0, s + t),
            _ => p(x + 1.5 * t, s + t),
        }
    };
    for (k, pn) in [w.front.as_mut(), w.back.as_mut(), w.left.as_mut(), w.right.as_mut()].into_iter().enumerate() {
        if let Some(pn) = pn {
            for cx in spots(if k < 2 { x } else { y }) {
                t_slot(pn, cx, sd, sw, sm, depth, n_top);
                lid.circles.push((lid_pos(k, cx), hr));
                count += 1;
            }
        }
    }
    if pr.mount_holes {
        if let Some(b) = w.bottom.as_mut() {
            let i = (sd * 2.0).max(8.0);
            for q in [p(i, i), p(x - i, i), p(x - i, y - i), p(i, y - i)] {
                b.circles.push((q, (sd + 0.4) / 2.0));
            }
        }
    }
    let mut out = w.into_vec();
    out.push(lid);
    out.extend(divs);
    info["schrauben"] = json!({"anzahl": count, "groesse": pr.screw, "laenge_mm": len,
        "hinweis": t!("Muttern seitlich in die T-Schlitze der Wände schieben, Deckel auflegen und von oben verschrauben.", "Slide the nuts sideways into the T-slots of the walls, put the lid on and screw it down from above.")});
    Ok(out)
}

/// Rack-Gehäuse: Frontplatte mit Rack-Ohren, Gehäuse mit Zapfen in Schlitzen der Frontplatte.
pub fn rack(pr: &Params, d: &Dims, info: &mut Value) -> Result<Vec<Panel>, String> {
    let (t, f) = (d.t, d.f);
    let u = pr.units.clamp(1, 12) as f64;
    // Frontplatte, Rack-Öffnung, Lochabstand (Mitte–Mitte)
    let (wp, opening, holes) = if pr.rack19 { (482.6, 450.0, 465.1) } else { (254.0, 222.25, 236.525) };
    let hp = u * 44.45 - 0.8;
    let rim = 2.0; // Material unter/über den Schlitzen der Frontplatte
    let x = opening - 1.5 - 2.0 * t;
    let h = hp - 2.0 * t - 2.0 * rim;
    let y = d.y;
    if h < 3.0 * t {
        return Err(t!("Material zu dick für diese Höhe", "The material is too thick for this height").into());
    }
    let mut cfg = BoxCfg::new(x, y, h, t, f, d.names);
    cfg.front = false;
    let mut w = walls(&cfg);
    w.mark();
    let u0 = x / 2.0 - wp / 2.0;
    let z0 = -t - rim;
    let mut slots: Vec<Contour> = Vec::new();
    for (pn, zb) in [(w.bottom.as_mut(), -t), (w.top.as_mut(), h)] {
        if let Some(pn) = pn {
            let (e, own) = tabs(x, f, t, false);
            pn.edges[0] = e;
            slots.extend(own.iter().map(|&(a, b)| rect(a - u0, zb - z0, b - u0, zb + t - z0)));
        }
    }
    for (pn, xa) in [(w.left.as_mut(), -t), (w.right.as_mut(), x)] {
        if let Some(pn) = pn {
            let (e, own) = tabs(h, f, t, true);
            pn.edges[3] = e;
            slots.extend(own.iter().map(|&(a, b)| rect(xa - u0, a - z0, xa + t - u0, b - z0)));
        }
    }
    let mut front = Panel::plate(t!("Frontplatte", "Front panel"), wp, hp, t, Place { o: v3(u0, 0.0, z0), u: X, v: Z, w: Y.mul(-1.0) });
    front.holes = slots;
    for k in 0..(u as usize) {
        for pos in [6.35, 38.1] {
            let cy = k as f64 * 44.45 + pos - 0.4;
            for cx in [wp / 2.0 - holes / 2.0, wp / 2.0 + holes / 2.0] {
                front.holes.push(slot_h(cx, cy, 10.0, 6.5));
            }
        }
    }
    front.role = Some(Wall::Front);
    let mut divs = Vec::new();
    add_dividers(&mut w, x, y, divider_h(pr, h), t, f, d.xs, d.ys, &mut divs);
    let mut out = vec![front];
    out.extend(w.into_vec());
    out.extend(divs);
    info["rack"] = json!({
        "zoll": if pr.rack19 { 19 } else { 10 },
        "hoeheneinheiten": u as u32,
        "frontplatte_mm": [wp, r2(hp)],
        "gehaeuse_aussen_mm": [r2(x + 2.0 * t), r2(y + t), r2(h + 2.0 * t)],
        "hinweis": t!("Die Frontplatte hat Langlöcher für Käfigmuttern; das Gehäuse dahinter passt zwischen die Rack-Schienen.", "The front panel has slots for cage nuts; the housing behind it fits between the rack rails.")
    });
    Ok(out)
}

/// Board-Maße (Breite, Tiefe) und Lochbild (Abstand x, y, Randabstand, Lochdurchmesser).
fn board_dims(name: &str) -> Result<((f64, f64), (f64, f64, f64, f64)), String> {
    Ok(match name {
        "pi" => ((85.0, 56.0), (58.0, 49.0, 3.5, 2.75)),
        "pizero" => ((65.0, 30.0), (58.0, 23.0, 3.5, 2.75)),
        _ => return Err(t!(format!("unbekanntes Board `{name}`"), format!("unknown board `{name}`"))),
    })
}

/// Stapelbares Rack für Einplatinencomputer: Etagenböden mit Zapfen in Seiten- und Rückwand.
pub fn sbc_rack(pr: &Params, d: &Dims, info: &mut Value) -> Result<Vec<Panel>, String> {
    let (t, f) = (d.t, d.f);
    let ((bw, bd), (hx, hy, edge, hd)) = board_dims(&pr.board)?;
    let n = pr.levels.clamp(1, 12) as usize;
    let pitch = pr.level_pitch;
    if pitch < 15.0 + t {
        return Err(t!(format!("Etagenabstand mindestens {:.0} mm", 15.0 + t), format!("Level spacing at least {:.0} mm", 15.0 + t)));
    }
    let (x, y) = (bw + 20.0, bd + 20.0);
    let z0 = 3.0 + t; // Oberseite der untersten Etage
    let h = z0 + (n - 1) as f64 * pitch + pitch;
    let mut cfg = BoxCfg::new(x, y, h, t, f, d.names);
    cfg.bottom = false;
    cfg.top = false;
    cfg.front = false;
    let mut w = walls(&cfg);
    w.mark();
    let mut out = Vec::new();
    for k in 0..n {
        let zk = z0 + k as f64 * pitch;
        let mut sh = Panel::plate(&format!("{} {}", t!("Etage", "Level"), k + 1), x, y, t, Place { o: v3(0.0, 0.0, zk), u: X, v: Y, w: Z.mul(-1.0) });
        let (er, own_r) = tabs(y, f, t, false);
        let (el, own_l) = tabs(y, f, t, true);
        let (eb, own_b) = tabs(x, f, t, true);
        sh.edges[1] = er;
        sh.edges[3] = el;
        sh.edges[2] = eb;
        if let Some(l) = w.left.as_mut() {
            l.holes.extend(own_l.iter().map(|&(a, b)| rect(a, zk - t, b, zk)));
        }
        if let Some(r) = w.right.as_mut() {
            r.holes.extend(own_r.iter().map(|&(a, b)| rect(a, zk - t, b, zk)));
        }
        if let Some(bk) = w.back.as_mut() {
            bk.holes.extend(own_b.iter().map(|&(a, b)| rect(a, zk - t, b, zk)));
        }
        let (bx, by) = ((x - bw) / 2.0, (y - bd) / 2.0);
        for (ox, oy) in [(edge, edge), (edge + hx, edge), (edge + hx, edge + hy), (edge, edge + hy)] {
            sh.circles.push((p(bx + ox, by + oy), hd / 2.0));
        }
        out.push(sh);
    }
    out.extend(w.into_vec());
    info["sbc_rack"] = json!({
        "board": pr.board, "etagen": n, "etagenabstand_mm": pitch,
        "hinweis": t!("Boards mit Abstandshaltern (M2.5) auf die Etagen schrauben; vorne bleibt offen für Kabel.", "Screw the boards onto the levels with standoffs (M2.5); the front stays open for cables.")
    });
    Ok(out)
}

/// Gridfinity-Grundplatte: Rasterplatte mit Öffnungen für die Füße der Bins, darunter wahlweise eine Bodenplatte.
pub fn gridfinity(pr: &Params, t: f64, info: &mut Value) -> Result<Vec<Panel>, String> {
    let (nx, ny) = pr.grid;
    if !(1..=20).contains(&nx) || !(1..=20).contains(&ny) {
        return Err(t!("Raster: 1 bis 20 Felder je Richtung", "Grid: 1 to 20 cells per direction").into());
    }
    let pitch = 42.0;
    let o = pr.opening;
    if !(30.0..=41.0).contains(&o) {
        return Err(t!("Öffnung zwischen 30 und 41 mm", "Opening between 30 and 41 mm").into());
    }
    if pr.magnets && !pr.base_plate {
        return Err(t!("Magnetlöcher sitzen in der Bodenplatte: „Bodenplatte darunter“ einschalten", "The magnet holes are in the base plate: turn on \"Base plate underneath\"").into());
    }
    let (w, h) = (nx as f64 * pitch, ny as f64 * pitch);
    let outer = rounded_rect(0.0, 0.0, w, h, 4.0);
    let mut holes = Vec::new();
    let mut magnets = Vec::new();
    for i in 0..nx {
        for j in 0..ny {
            let (cx, cy) = ((i as f64 + 0.5) * pitch, (j as f64 + 0.5) * pitch);
            holes.push(rounded_rect(cx - o / 2.0, cy - o / 2.0, cx + o / 2.0, cy + o / 2.0, 2.0));
            for (dx, dy) in [(-13.0, -13.0), (13.0, -13.0), (13.0, 13.0), (-13.0, 13.0)] {
                magnets.push((p(cx + dx, cy + dy), 3.25));
            }
        }
    }
    let flat = |z: f64| Place { o: v3(0.0, 0.0, z), u: X, v: Y, w: Z };
    let mut out = Vec::new();
    let z_grid = if pr.base_plate { t } else { 0.0 };
    if pr.base_plate {
        let mut b = Panel::plate(t!("Bodenplatte", "Base plate"), w, h, t, flat(0.0));
        b.custom = Some(Shape { outer: outer.clone(), holes: vec![], circles: if pr.magnets { magnets } else { vec![] }, lines: vec![] });
        out.push(b);
    }
    let mut g = Panel::plate(t!("Rasterplatte", "Grid plate"), w, h, t, flat(z_grid));
    g.custom = Some(Shape { outer, holes, circles: vec![], lines: vec![] });
    out.push(g);
    info["gridfinity"] = json!({
        "raster": [nx, ny], "groesse_mm": [w, h], "oeffnung_mm": o,
        "hinweis": match (pr.base_plate, pr.magnets) {
            (true, true) => t!("Rasterplatte auf die Bodenplatte leimen. Magnetlöcher: 6 × 2 mm Magnete von unten einkleben.", "Glue the grid plate onto the base plate. Magnet holes: glue 6 × 2 mm magnets in from below."),
            (true, false) => t!("Rasterplatte auf die Bodenplatte leimen.", "Glue the grid plate onto the base plate."),
            _ => t!("Die Rasterplatte ohne Bodenplatte direkt auf eine ebene Unterlage legen oder schrauben.", "Lay or screw the grid plate straight onto a flat surface, without a base plate."),
        }
    });
    Ok(out)
}

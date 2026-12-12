//! Schalen mit schrägen Böden: Kleinteile-Schale mit Rampen (wie boxes.py SmallPartsTray) und
//! Fächerregal mit schrägen Fronten (wie boxes.py BinTray). Beide bauen auf der offenen Box mit
//! Fächern auf; die schrägen Platten liegen lose zwischen den Teilern und werden eingeleimt.

use serde_json::json;

use crate::boxes::{Built, Kind, Params, divider_positions};
use crate::panel::{Panel, Place, V3, X, Xf, Y, Z, v3};

/// Zellen entlang einer Achse: (Anfang, Ende) des Innenraums jeder Zelle.
fn cells(sec: &[f64], total: f64, t: f64) -> Vec<(f64, f64)> {
    if sec.is_empty() {
        return vec![(0.0, total)];
    }
    let pos = divider_positions(sec, t);
    let mut out = Vec::new();
    let mut a = 0.0;
    for p in pos {
        out.push((a, p));
        a = p + t;
    }
    out.push((a, a + sec[sec.len() - 1]));
    out
}

/// Schräge Platte von A (unten) nach B (oben), Breite `w` entlang X ab `x0`; das Material liegt auf
/// der Seite `n` der Linie A–B (Einheitsvektor in der YZ-Ebene).
fn slope_plate(name: &str, x0: f64, w: f64, a: V3, b: V3, n: V3, t: f64) -> Panel {
    let d = b.add(a.mul(-1.0));
    let l = d.dot(d).sqrt();
    Panel::new(name, w, l, t, Place { o: v3(x0, a.y, a.z), u: X, v: d.mul(1.0 / l), w: n })
}

/// Kleinteile-Schale: offene Box mit Fächern, in jedem Fach eine Rampe an der Vorder- und/oder
/// Hinterseite, über die sich Schrauben und Spielsteine herausschieben lassen.
pub fn ramp_tray(pr: &Params) -> Result<Built, String> {
    let t = pr.t;
    let mut q = pr.clone();
    q.kind = Kind::Open;
    q.grip = false;
    q.outside = false;
    let mut b = crate::boxes::build(&q)?;
    let x = if pr.sx.is_empty() { pr.x } else { pr.sx.iter().sum::<f64>() + (pr.sx.len() - 1) as f64 * t };
    let y = if pr.sy.is_empty() { pr.y } else { pr.sy.iter().sum::<f64>() + (pr.sy.len() - 1) as f64 * t };
    let hd = if pr.divider_h > 0.0 { pr.divider_h.min(pr.h) } else { pr.h };
    let ang = pr.ramp_angle.clamp(15.0, 75.0).to_radians();
    let (front, back) = match pr.ramps.as_str() {
        "hinten" | "back" => (false, true),
        "beide" | "both" => (true, true),
        _ => (true, false),
    };
    let xc = cells(&pr.sx, x, t);
    let yc = cells(&pr.sy, y, t);
    let mut n_ramps = 0;
    let mut rz_used = f64::MAX;
    for (j, &(y0, y1)) in yc.iter().enumerate() {
        let depth = y1 - y0;
        // Rampenhöhe: vorgegeben oder halbe Teilerhöhe; der Fuß bleibt in der Zelle
        let share = if front && back { 0.45 } else { 0.7 };
        let mut rz = if pr.ramp_h > 0.0 { pr.ramp_h } else { hd * 0.5 };
        rz = rz.min(hd - t).min(depth * share * ang.tan());
        if rz < 2.0 * t {
            return Err(t!(
                format!("Fach {} ist zu klein für eine Rampe (Tiefe {:.0} mm)", j + 1, depth),
                format!("Compartment {} is too small for a ramp (depth {:.0} mm)", j + 1, depth)
            ));
        }
        rz_used = rz_used.min(rz);
        let ry = rz / ang.tan();
        let l = (ry * ry + rz * rz).sqrt();
        for (i, &(x0, x1)) in xc.iter().enumerate() {
            let label = |side: &str| {
                if xc.len() * yc.len() == 1 { format!("{} {side}", t!("Rampe", "Ramp")) } else { format!("{} {}.{} {side}", t!("Rampe", "Ramp"), i + 1, j + 1) }
            };
            if front {
                let a = v3(0.0, y0 + ry, 0.0);
                let bb = v3(0.0, y0, rz);
                b.panels.push(slope_plate(&label(t!("vorne", "front")), x0, x1 - x0, a, bb, v3(0.0, rz / l, ry / l), t));
                n_ramps += 1;
            }
            if back {
                let a = v3(0.0, y1 - ry, 0.0);
                let bb = v3(0.0, y1, rz);
                b.panels.push(slope_plate(&label(t!("hinten", "back")), x0, x1 - x0, a, bb, v3(0.0, -rz / l, ry / l), t));
                n_ramps += 1;
            }
        }
    }
    b.info["typ"] = json!(crate::boxes::kind_name(pr.kind));
    b.info["rampen"] = json!({
        "anzahl": n_ramps,
        "winkel_grad": r2(ang.to_degrees()),
        "hoehe_mm": r2(rz_used),
        "hinweis": t!("Die Rampen liegen lose auf dem Boden und lehnen an der Wand bzw. am Teiler; einleimen.", "The ramps rest on the bottom and lean against the wall or divider; glue them in.")
    });
    Ok(b)
}

/// Fächerregal: eine aufrecht stehende Fächerschale (Rückwand statt Boden), jede Zelle mit einer
/// schräg nach vorn geneigten Front, damit nichts herausfällt und man trotzdem hineingreifen kann.
pub fn bin_tray(pr: &Params) -> Result<Built, String> {
    let t = pr.t;
    // als liegende Schale bauen: x = Breite, y = Höhe (Reihen), h = Tiefe
    let mut q = pr.clone();
    q.kind = Kind::Open;
    q.grip = false;
    q.outside = false;
    q.y = pr.h;
    q.h = pr.y;
    q.sy = pr.rows.clone();
    q.divider_h = 0.0;
    let mut b = crate::boxes::build(&q)?;
    let width = if q.sx.is_empty() { q.x } else { q.sx.iter().sum::<f64>() + (q.sx.len() - 1) as f64 * t };
    let height = if q.sy.is_empty() { q.y } else { q.sy.iter().sum::<f64>() + (q.sy.len() - 1) as f64 * t };
    let depth = q.h;
    // aufstellen: Schalenboden wird Rückwand, die Öffnung zeigt nach vorn (−y)
    let xf = Xf { m: [X, Z.mul(-1.0), Y], t: v3(0.0, 0.0, 0.0) };
    let rename = |n: &str| -> String {
        let pairs: [(&str, &str); 3] = t!(
            [("Boden", "Rückwand"), ("Vorne", "Boden"), ("Hinten", "Oben")],
            [("Bottom", "Back"), ("Front", "Bottom"), ("Back", "Top")]
        );
        for (a, z) in pairs {
            if n == a {
                return z.to_string();
            }
        }
        if let Some(rest) = n.strip_prefix(&format!("{} X", t!("Teiler", "Divider"))) {
            return format!("{} {rest}", t!("Fachboden", "Shelf"));
        }
        if let Some(rest) = n.strip_prefix(&format!("{} Y", t!("Teiler", "Divider"))) {
            return format!("{} {rest}", t!("Trennwand", "Partition"));
        }
        n.to_string()
    };
    for pn in b.panels.iter_mut() {
        pn.place = pn.place.map(&xf);
        pn.name = rename(&pn.name);
        pn.role = None;
    }
    // schräge Fronten je Zelle
    let ang = pr.ramp_angle.clamp(0.0, 45.0).to_radians();
    let xc = cells(&q.sx, width, t);
    let zc = cells(&q.sy, height, t);
    let front_y = -depth;
    let mut lip_h = f64::MAX;
    for (j, &(z0, z1)) in zc.iter().enumerate() {
        let hl = if pr.ramp_h > 0.0 { pr.ramp_h } else { (z1 - z0) * 0.35 };
        let hl = hl.min((z1 - z0) * 0.8);
        if hl < 2.0 * t {
            return Err(t!(format!("Reihe {} ist zu niedrig für eine Front", j + 1), format!("Row {} is too low for a front", j + 1)));
        }
        lip_h = lip_h.min(hl);
        for (i, &(x0, x1)) in xc.iter().enumerate() {
            // Innenfläche von A (auf dem Fachboden an der Vorderkante) schräg nach vorn oben
            let a = v3(0.0, front_y, z0);
            let dir = v3(0.0, -ang.sin(), ang.cos());
            let bb = a.add(dir.mul(hl));
            let n = v3(0.0, ang.cos(), ang.sin());
            let name = if xc.len() * zc.len() == 1 { t!("Front", "Front").to_string() } else { format!("{} {}.{}", t!("Front", "Front"), i + 1, j + 1) };
            b.panels.push(slope_plate(&name, x0, x1 - x0, a, bb, n, t));
        }
    }
    b.info = json!({
        "typ": crate::boxes::kind_name(pr.kind),
        "innenmass_mm": [r2(width), r2(depth), r2(height)],
        "staerke_mm": t,
        "fronten": {
            "anzahl": xc.len() * zc.len(),
            "neigung_grad": r2(ang.to_degrees()),
            "hoehe_mm": r2(lip_h),
            "hinweis": t!("Die Fronten stehen auf den Fachböden an deren Vorderkante und werden dort eingeleimt.", "The fronts stand on the shelves at their front edge and are glued there.")
        }
    });
    Ok(b)
}

fn r2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

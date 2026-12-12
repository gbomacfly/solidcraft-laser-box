//! Ausschnitte in den Wänden: Rundlöcher, Rechtecke, Lüfter und NEMA-Motoren.
//!
//! Schreibweise, mehrere durch `;` getrennt: `<Wand> <Art> <Maß> [@ x,y]`, z. B.
//! `hinten luefter 80; vorne rund 12 @ -30,0; links rechteck 30x15 @ 0,10; deckel nema 17`.
//! x/y ist der Versatz von der Wandmitte in mm, von außen auf die Wand gesehen (x nach rechts,
//! y nach oben; Deckel und Boden von oben gesehen, y nach hinten).

use crate::geom::{Contour, P, p, rect};
use crate::panel::{Panel, Wall};

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Round(f64),
    Rect(f64, f64),
    Fan(f64),
    Nema(u32),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Cutout {
    pub wall: Wall,
    pub kind: Kind,
    pub dx: f64,
    pub dy: f64,
}

/// Lüftergrößen und Lochabstand der Befestigungsschrauben (Mitte–Mitte).
const FANS: [(f64, f64); 10] = [(25.0, 20.0), (30.0, 24.0), (40.0, 32.0), (50.0, 40.0), (60.0, 50.0), (70.0, 61.5), (80.0, 71.5), (92.0, 82.5), (120.0, 105.0), (140.0, 124.5)];

fn wall_of(w: &str) -> Option<Wall> {
    Some(match w {
        "vorne" | "front" => Wall::Front,
        "hinten" | "back" => Wall::Back,
        "links" | "left" => Wall::Left,
        "rechts" | "right" => Wall::Right,
        "deckel" | "oben" | "top" | "lid" => Wall::Top,
        "boden" | "unten" | "bottom" => Wall::Bottom,
        _ => return None,
    })
}

fn wall_name(w: Wall) -> &'static str {
    match w {
        Wall::Front => t!("vorne", "front"),
        Wall::Back => t!("hinten", "back"),
        Wall::Left => t!("links", "left"),
        Wall::Right => t!("rechts", "right"),
        Wall::Top => t!("deckel", "top"),
        Wall::Bottom => t!("boden", "bottom"),
    }
}

fn num(s: &str, item: &str) -> Result<f64, String> {
    s.trim()
        .replace(',', ".")
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
        .ok_or_else(|| t!(format!("„{item}“: „{s}“ ist keine Zahl"), format!("\"{item}\": \"{s}\" is not a number")))
}

pub fn parse(text: &str) -> Result<Vec<Cutout>, String> {
    let mut out = Vec::new();
    for item in text.split([';', '\n']) {
        let item = item.trim();
        if item.is_empty() {
            continue;
        }
        let lower = item.to_lowercase().replace('ü', "ue");
        let (spec, pos) = match lower.split_once('@') {
            Some((a, b)) => (a.trim().to_string(), Some(b.trim().to_string())),
            None => (lower.clone(), None),
        };
        let words: Vec<&str> = spec.split_whitespace().collect();
        let usage = || t!(
            format!("„{item}“: erwartet z. B. „hinten luefter 80“, „vorne rund 12 @ -30,0“, „links rechteck 30x15“ oder „deckel nema 17“"),
            format!("\"{item}\": expected e.g. \"back fan 80\", \"front round 12 @ -30,0\", \"left rect 30x15\" or \"top nema 17\"")
        );
        if words.len() != 3 {
            return Err(usage());
        }
        let wall = wall_of(words[0]).ok_or_else(|| t!(
            format!("„{item}“: Wand „{}“ unbekannt (vorne, hinten, links, rechts, deckel, boden)", words[0]),
            format!("\"{item}\": unknown wall \"{}\" (front, back, left, right, top, bottom)", words[0])
        ))?;
        let kind = match words[1] {
            "rund" | "loch" | "round" | "hole" => {
                let d = num(words[2], item)?;
                if !(0.5..=500.0).contains(&d) {
                    return Err(t!(format!("„{item}“: Durchmesser 0,5 bis 500 mm"), format!("\"{item}\": diameter 0.5 to 500 mm")));
                }
                Kind::Round(d)
            }
            "rechteck" | "eckig" | "rect" | "rectangle" => {
                let (a, b) = words[2].split_once(['x', '*']).ok_or_else(usage)?;
                let (w, h) = (num(a, item)?, num(b, item)?);
                if !(0.5..=2000.0).contains(&w) || !(0.5..=2000.0).contains(&h) {
                    return Err(t!(format!("„{item}“: Seiten 0,5 bis 2000 mm"), format!("\"{item}\": sides 0.5 to 2000 mm")));
                }
                Kind::Rect(w, h)
            }
            "luefter" | "lufter" | "fan" => {
                let s = num(words[2], item)?;
                if !FANS.iter().any(|f| f.0 == s) {
                    return Err(t!(
                        format!("„{item}“: Lüftergröße 25, 30, 40, 50, 60, 70, 80, 92, 120 oder 140"),
                        format!("\"{item}\": fan size 25, 30, 40, 50, 60, 70, 80, 92, 120 or 140")
                    ));
                }
                Kind::Fan(s)
            }
            "nema" => match words[2] {
                "17" => Kind::Nema(17),
                "23" => Kind::Nema(23),
                _ => return Err(t!(format!("„{item}“: NEMA 17 oder 23"), format!("\"{item}\": NEMA 17 or 23"))),
            },
            _ => return Err(usage()),
        };
        let (dx, dy) = match pos {
            None => (0.0, 0.0),
            Some(ps) => {
                let (a, b) = ps.split_once([',', ' ']).ok_or_else(usage)?;
                (num(a, item)?, num(b, item)?)
            }
        };
        out.push(Cutout { wall, kind, dx, dy });
    }
    if out.len() > 40 {
        return Err(t!("Höchstens 40 Ausschnitte", "At most 40 cutouts").into());
    }
    Ok(out)
}

/// Konturen und Kreise eines Ausschnitts um die Mitte `m`.
fn geometry(k: &Kind, m: P) -> (Vec<Contour>, Vec<(P, f64)>) {
    match *k {
        Kind::Round(d) => (vec![], vec![(m, d / 2.0)]),
        Kind::Rect(w, h) => (vec![rect(m.x - w / 2.0, m.y - h / 2.0, m.x + w / 2.0, m.y + h / 2.0)], vec![]),
        Kind::Fan(s) => {
            let sp = FANS.iter().find(|f| f.0 == s).map(|f| f.1).unwrap_or(s * 0.8);
            let hole = if s <= 40.0 { 3.4 } else { 4.4 };
            let mut c = vec![(m, (s - (s * 0.05).max(2.0)) / 2.0)];
            for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                c.push((p(m.x + a * sp / 2.0, m.y + b * sp / 2.0), hole / 2.0));
            }
            (vec![], c)
        }
        Kind::Nema(n) => {
            let (boss, sp, hole) = if n == 23 { (39.0, 47.14, 5.2) } else { (23.0, 31.0, 3.4) };
            let mut c = vec![(m, boss / 2.0)];
            for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                c.push((p(m.x + a * sp / 2.0, m.y + b * sp / 2.0), hole / 2.0));
            }
            (vec![], c)
        }
    }
}

fn bbox_of(holes: &[Contour], circles: &[(P, f64)]) -> (P, P) {
    let mut lo = p(f64::MAX, f64::MAX);
    let mut hi = p(f64::MIN, f64::MIN);
    for h in holes {
        let (a, b) = h.bbox();
        lo = p(lo.x.min(a.x), lo.y.min(a.y));
        hi = p(hi.x.max(b.x), hi.y.max(b.y));
    }
    for &(c, r) in circles {
        lo = p(lo.x.min(c.x - r), lo.y.min(c.y - r));
        hi = p(hi.x.max(c.x + r), hi.y.max(c.y + r));
    }
    (lo, hi)
}

/// Ausschnitte in die gekennzeichneten Wände schneiden.
pub fn apply(panels: &mut [Option<&mut Panel>], cuts: &[Cutout]) -> Result<(), String> {
    for cut in cuts {
        let Some(pn) = panels.iter_mut().flatten().find(|pn| pn.role == Some(cut.wall)) else {
            return Err(t!(
                format!("Diese Box hat keine Wand „{}“ für einen Ausschnitt", wall_name(cut.wall)),
                format!("This box has no \"{}\" wall for a cutout", wall_name(cut.wall))
            ));
        };
        // von außen gesehen läuft u bei Rückwand und linker Wand nach links
        let mirror = matches!(cut.wall, Wall::Back | Wall::Left);
        let u = pn.w / 2.0 + if mirror { -cut.dx } else { cut.dx };
        let v = pn.h / 2.0 + cut.dy;
        let (holes, circles) = geometry(&cut.kind, p(u, v));
        let (lo, hi) = bbox_of(&holes, &circles);
        let m = 1.0;
        if lo.x < m || lo.y < m || hi.x > pn.w - m || hi.y > pn.h - m {
            return Err(t!(
                format!("Ausschnitt in „{}“ ragt über die Wand hinaus (Wand innen {:.1} × {:.1} mm)", wall_name(cut.wall), pn.w, pn.h),
                format!("A cutout in \"{}\" reaches beyond the wall (wall inside {:.1} × {:.1} mm)", wall_name(cut.wall), pn.w, pn.h)
            ));
        }
        let clash = pn.holes.iter().map(|h| h.bbox()).chain(pn.circles.iter().map(|&(c, r)| (p(c.x - r, c.y - r), p(c.x + r, c.y + r)))).any(|(a, b)| a.x < hi.x && b.x > lo.x && a.y < hi.y && b.y > lo.y);
        if clash {
            return Err(t!(
                format!("Ausschnitt in „{}“ überschneidet ein anderes Loch oder einen Teiler-Schlitz", wall_name(cut.wall)),
                format!("A cutout in \"{}\" overlaps another hole or a divider slot", wall_name(cut.wall))
            ));
        }
        pn.holes.extend(holes);
        pn.circles.extend(circles);
    }
    Ok(())
}

/// Wie `apply`, für eine fertige Teileliste.
pub fn apply_all(panels: &mut [Panel], cuts: &[Cutout]) -> Result<(), String> {
    let mut refs: Vec<Option<&mut Panel>> = panels.iter_mut().map(Some).collect();
    apply(&mut refs, cuts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_items() {
        let c = parse("hinten luefter 80; vorne rund 12 @ -30,5 ; links rechteck 30x15@0,10; deckel nema 17").unwrap();
        assert_eq!(c.len(), 4);
        assert_eq!(c[0], Cutout { wall: Wall::Back, kind: Kind::Fan(80.0), dx: 0.0, dy: 0.0 });
        assert_eq!(c[1].dx, -30.0);
        assert_eq!(c[2].kind, Kind::Rect(30.0, 15.0));
        assert_eq!(c[3].kind, Kind::Nema(17));
        assert!(parse("seite rund 3").is_err());
        assert!(parse("hinten luefter 81").is_err());
        assert!(parse("back fan 120").is_ok());
    }
}

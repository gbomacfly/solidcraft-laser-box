//! Formularwerte lesen, Box bauen und die SolidCraft-Befehle dafür zusammenstellen.

use crate::boxes::{self, Kind, Params};
use crate::geom::{P, Shape, p, svg_document_at};
use crate::panel::{V3, v3};
use serde_json::{Value, json};

pub struct Plan {
    /// rechter Rand von allem, was dieser Lauf erzeugt (Welt-x)
    pub right: f64,
    pub commands: Vec<(String, Value)>,
    pub reply: Value,
    pub layout_svg: Option<String>,
}

fn num(v: &Value, key: &str, default: f64) -> Result<f64, String> {
    match v.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(x) => x.as_f64().filter(|f| f.is_finite()).ok_or_else(|| t!(format!("{key}: keine Zahl"), format!("{key}: not a number"))),
    }
}

fn flag(v: &Value, key: &str, default: bool) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(default)
}

fn text<'a>(v: &'a Value, key: &str, default: &'a str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or(default)
}

pub fn kind_of(entry: &str) -> Option<Kind> {
    Some(match entry {
        "kerftest" => Kind::KerfTest,
        "geschlossen" => Kind::Closed,
        "offen" => Kind::Open,
        "schiebedeckel" => Kind::Sliding,
        "scharnier" => Kind::Hinge,
        _ => return None,
    })
}

pub fn params_from(kind: Kind, v: &Value) -> Result<Params, (String, String)> {
    fn e(field: &'static str) -> impl Fn(String) -> (String, String) { move |m| (field.to_string(), m) }
    let t = num(v, "staerke", 3.0).map_err(e("staerke"))?;
    let sx = boxes::parse_sections(text(v, "faecher_x", "")).map_err(e("faecher_x"))?;
    let sy = boxes::parse_sections(text(v, "faecher_y", "")).map_err(e("faecher_y"))?;
    Ok(Params {
        kind,
        x: num(v, "breite", 100.0).map_err(e("breite"))?,
        y: num(v, "tiefe", 80.0).map_err(e("tiefe"))?,
        h: num(v, "hoehe", 60.0).map_err(e("hoehe"))?,
        outside: flag(v, "aussenmasse", false),
        t,
        finger: num(v, "fingerbreite", 0.0).map_err(e("fingerbreite"))?,
        sx,
        sy,
        divider_h: num(v, "teilerhoehe", 0.0).map_err(e("teilerhoehe"))?,
        grip: flag(v, "griffloch", kind == Kind::Sliding),
        clearance: num(v, "spiel", 0.5).map_err(e("spiel"))?,
        rail_h: num(v, "schienenhoehe", 0.0).map_err(e("schienenhoehe"))?,
        pin: num(v, "stift", 3.0).map_err(e("stift"))?,
        lid_h: num(v, "deckelhoehe", 0.0).map_err(e("deckelhoehe"))?,
        kerf_from: num(v, "kerf_von", 0.0).map_err(e("kerf_von"))?,
        kerf_to: num(v, "kerf_bis", 0.3).map_err(e("kerf_bis"))?,
        kerf_step: num(v, "kerf_schritt", 0.05).map_err(e("kerf_schritt"))?,
        strip: flag(v, "messstreifen", true),
    })
}

/// Einfaches Regal-Packen: Teile nach Höhe sortiert in Reihen bis zur Plattenbreite.
fn pack(shapes: &[(String, Shape)], sheet_w: f64, gap: f64) -> (Vec<(String, Shape)>, P) {
    let mut idx: Vec<usize> = (0..shapes.len()).collect();
    let size = |s: &Shape| {
        let (a, b) = s.bbox();
        (b.x - a.x, b.y - a.y)
    };
    idx.sort_by(|&i, &j| size(&shapes[j].1).1.partial_cmp(&size(&shapes[i].1).1).unwrap());
    let mut out = Vec::new();
    let (mut cx, mut cy, mut row_h, mut max_x) = (0.0_f64, 0.0_f64, 0.0_f64, 0.0_f64);
    for i in idx {
        let (name, s) = &shapes[i];
        let (a, _) = s.bbox();
        let (w, h) = size(s);
        if cx > 0.0 && cx + w > sheet_w {
            cx = 0.0;
            cy += row_h + gap;
            row_h = 0.0;
        }
        // Reihen wachsen nach unten (negatives y), damit oben links der Anfang ist
        let moved = s.translated(p(cx - a.x, -cy - h - a.y));
        out.push((name.clone(), moved));
        cx += w + gap;
        max_x = max_x.max(cx - gap);
        row_h = row_h.max(h);
    }
    (out, p(max_x, cy + row_h))
}

fn r2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// Was im offenen Entwurf schon da ist: belegte Namen und rechter Rand der vorhandenen Körper.
#[derive(Default)]
pub struct Ctx {
    pub names: Vec<String>,
    pub right_edge: Option<f64>,
    /// Lauf der Live-Vorschau (ohne Befehlsgruppen)
    pub preview: bool,
    /// so viele Befehle darf die Vorschau höchstens absetzen
    pub max_commands: usize,
}

#[derive(Clone, Copy)]
enum Draw {
    /// SVG-Text einfügen (exakte Bögen, ein Befehl je Skizze; braucht die Gruppe `file`)
    Svg,
    /// Konturen als geschlossene Linienzüge, Bögen angenähert (für die Vorschau)
    Lines { detail: bool },
}

fn r4(v: f64) -> f64 {
    let r = (v * 10000.0).round() / 10000.0;
    if r == 0.0 { 0.0 } else { r }
}

fn draw(commands: &mut Vec<(String, Value)>, shapes: &[Shape], mode: Draw) {
    match mode {
        Draw::Svg => {
            let (doc, at) = svg_document_at(shapes);
            commands.push(("sketch.insert_svg".into(), json!({"text": doc, "at": at})));
        }
        Draw::Lines { detail } => {
            let poly = |c: &crate::geom::Contour| -> Value {
                let pts: Vec<[f64; 2]> = c.cleaned().polyline(6).into_iter().map(|q| [r4(q.x), r4(q.y)]).collect();
                json!({"points": pts, "closed": true, "infer": false})
            };
            for s in shapes {
                commands.push(("sketch.line".into(), poly(&s.outer)));
                if detail {
                    for h in &s.holes {
                        commands.push(("sketch.line".into(), poly(h)));
                    }
                    for &(c, r) in &s.circles {
                        commands.push(("sketch.circle.center".into(), json!({"center": [r4(c.x), r4(c.y)], "radius": r4(r)})));
                    }
                }
            }
        }
    }
}

fn unique_name(base: &str, taken: &[String]) -> String {
    let used = |n: &str| taken.iter().any(|t| t == n || t.starts_with(&format!("{n} ")));
    if !used(base) {
        return base.to_string();
    }
    (2..1000).map(|i| format!("{base} {i}")).find(|n| !used(n)).unwrap_or_else(|| format!("{base} {}", t!("neu", "new")))
}

pub fn plan(entry: &str, v: &Value, ctx: &Ctx) -> Result<Plan, (String, String)> {
    let typ = if entry == "box" { text(v, "typ", "geschlossen") } else { entry };
    let kind = kind_of(typ).ok_or_else(|| ("typ".to_string(), t!(format!("unbekannter Typ `{typ}`"), format!("unknown type `{typ}`"))))?;
    let pr = params_from(kind, v)?;
    let built = boxes::build(&pr).map_err(|m| ("parameter".to_string(), m))?;
    let default_name = if kind == Kind::KerfTest { t!("Kerftest", "Kerf test") } else { "Box" };
    let name = text(v, "name", default_name).trim().to_string();
    let name = if name.is_empty() { default_name.to_string() } else { name };
    let name = unique_name(&name, &ctx.names);
    // neben vorhandene Körper setzen
    let off_x = ctx.right_edge.map(|r| r + 20.0).unwrap_or(0.0);
    let kerf = num(v, "kerf", 0.2).map_err(|m| ("kerf".to_string(), m))?;
    if !(0.0..=1.0).contains(&kerf) {
        return Err(("kerf".into(), t!("Kerf muss zwischen 0 und 1 mm liegen", "The kerf must be between 0 and 1 mm").into()));
    }
    let output = text(v, "ausgabe", "beides");
    let (want_3d, want_flat) = match output {
        "3d" => (true, false),
        "laser" => (false, true),
        _ => (true, true),
    };
    let gap = num(v, "abstand", 3.0).map_err(|m| ("abstand".to_string(), m))?.max(0.0);
    let sheet_w = num(v, "plattenbreite", 400.0).map_err(|m| ("plattenbreite".to_string(), m))?.max(20.0);
    let t = pr.t;

    // Formen und Raumlage
    let shapes: Vec<(String, Shape)> = built.panels.iter().map(|pn| (pn.name.clone(), pn.shape())).collect();
    // Weltverschiebung: alles in den positiven Oktanten
    let mut lo = v3(f64::MAX, f64::MAX, f64::MAX);
    for (pn, (_, s)) in built.panels.iter().zip(&shapes) {
        let (a, b) = s.bbox();
        for q in [p(a.x, a.y), p(b.x, a.y), p(a.x, b.y), p(b.x, b.y)] {
            for k in [0.0, 1.0] {
                let wv = pn.place.o.add(pn.place.u.mul(q.x)).add(pn.place.v.mul(q.y)).add(pn.place.w.mul(k * t));
                lo = v3(lo.x.min(wv.x), lo.y.min(wv.y), lo.z.min(wv.z));
            }
        }
    }
    let shift = v3(off_x - lo.x, -lo.y, -lo.z);
    let mut hi = v3(f64::MIN, f64::MIN, f64::MIN);
    for (pn, (_, s)) in built.panels.iter().zip(&shapes) {
        let (a, b) = s.bbox();
        for q in [p(a.x, a.y), p(b.x, a.y), p(a.x, b.y), p(b.x, b.y)] {
            for k in [0.0, 1.0] {
                let wv = pn.place.o.add(pn.place.u.mul(q.x)).add(pn.place.v.mul(q.y)).add(pn.place.w.mul(k * t));
                hi = v3(hi.x.max(wv.x), hi.y.max(wv.y), hi.z.max(wv.z));
            }
        }
    }

    let mut parts = Vec::new();
    for (pname, s) in &shapes {
        let (a, b) = s.bbox();
        parts.push(json!({"teil": pname, "mass_mm": [r2(b.x - a.x), r2(b.y - a.y)]}));
    }

    // Laser-Layout vorbereiten
    let mut right = if want_3d { off_x + (hi.x - lo.x) } else { off_x };
    let mut layout: Option<(Vec<Shape>, P)> = None;
    if want_flat {
        let kerfed: Vec<(String, Shape)> = match &built.layout {
            Some(own) => own.clone(),
            None => shapes.iter().map(|(n, s)| (n.clone(), s.with_kerf(kerf / 2.0))).collect(),
        };
        let (packed, size) = pack(&kerfed, sheet_w, gap.max(kerf * 2.0));
        right = right.max(off_x + size.x);
        layout = Some((packed.into_iter().map(|(_, s)| s).collect(), size));
    }
    let layout_svg = layout.as_ref().map(|(sh, _)| svg_document_at(sh).0);

    // Befehle erzeugen. Die Live-Vorschau des Dialogs läuft ohne Befehlsgruppen und darf daher
    // kein sketch.insert_svg nutzen: dort werden die Konturen direkt mit sketch.line gezeichnet,
    // bei Platzmangel ohne Löcher und ohne Layout.
    let emit = |mode: Draw, with_flat: bool| -> Vec<(String, Value)> {
        let mut commands: Vec<(String, Value)> = Vec::new();
        if want_3d {
            for (pn, (pname, s)) in built.panels.iter().zip(&shapes) {
                let full = format!("{name} {pname}");
                let pl = pn.place;
                let n: V3 = pl.u.cross(pl.v);
                let dir = if n.dot(pl.w) > 0.0 { "positive" } else { "negative" };
                commands.push((
                    "sketch.create".into(),
                    json!({"plane": {"origin": pl.o.add(shift).arr(), "x_dir": pl.u.arr(), "y_dir": pl.v.arr()}, "name": full}),
                ));
                draw(&mut commands, std::slice::from_ref(s), mode);
                commands.push(("sketch.finish".into(), json!({})));
                commands.push((
                    "solid.extrude".into(),
                    json!({"distance": t, "direction": dir, "operation": "new_body", "body_name": full, "name": full}),
                ));
            }
        }
        if let (Some((sh, _)), true) = (&layout, with_flat) {
            // Layout vor die Box legen (in −y), oben links an x = 0
            let origin = if want_3d { [off_x, -20.0, 0.0] } else { [off_x, 0.0, 0.0] };
            commands.push((
                "sketch.create".into(),
                json!({"plane": {"origin": origin, "x_dir": [1.0, 0.0, 0.0], "y_dir": [0.0, 1.0, 0.0]}, "name": format!("{name} {}", t!("Laser-Layout", "Laser layout"))}),
            ));
            draw(&mut commands, sh, mode);
            commands.push(("sketch.finish".into(), json!({})));
        }
        commands
    };
    let commands = if ctx.preview {
        let budget = ctx.max_commands;
        [(Draw::Lines { detail: true }, true), (Draw::Lines { detail: false }, true), (Draw::Lines { detail: false }, false)]
            .into_iter()
            .map(|(m, f)| emit(m, f))
            .find(|c| c.len() <= budget)
            .unwrap_or_else(|| emit(Draw::Lines { detail: false }, false))
    } else {
        emit(Draw::Svg, true)
    };
    let layout_size = layout.as_ref().map(|(_, size)| [r2(size.x), r2(size.y)]);

    let mut reply = built.info;
    reply["aussenmass_mm"] = json!([r2(hi.x - lo.x), r2(hi.y - lo.y), r2(hi.z - lo.z)]);
    reply["name"] = json!(name);
    reply["teile"] = json!(parts);
    reply["anzahl_teile"] = json!(built.panels.len());
    if let Some(sz) = layout_size {
        reply["laser_layout"] = json!({
            "skizze": format!("{name} {}", t!("Laser-Layout", "Laser layout")),
            "groesse_mm": sz,
            "kerf_mm": if built.layout.is_some() { json!(t!("im Kamm vorkompensiert", "pre-compensated in the comb")) } else { json!(kerf) },
            "export": t!("Skizze markieren → sketch.export_svg / sketch.export_dxf (oder Rechtsklick › Exportieren)", "Select the sketch → sketch.export_svg / sketch.export_dxf (or right-click › Export)")
        });
    }
    reply["befehle"] = json!(commands.len());
    let reply = crate::i18n::reply_keys(reply);
    Ok(Plan { right, commands, reply, layout_svg })
}

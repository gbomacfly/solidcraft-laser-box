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
    /// Name des Scharnier-Gelenks; das Plugin setzt danach dessen Grenze auf den echten Anschlag
    pub hinge_joint: Option<String>,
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
    boxes::kind_from(entry)
}

/// Plattenformate (Breite × Höhe, quer).
pub const SHEETS: [(&str, f64, f64); 9] = [
    ("a5", 210.0, 148.0),
    ("a4", 297.0, 210.0),
    ("a3", 420.0, 297.0),
    ("a2", 594.0, 420.0),
    ("a1", 841.0, 594.0),
    ("300x200", 300.0, 200.0),
    ("400x300", 400.0, 300.0),
    ("600x400", 600.0, 400.0),
    ("600x300", 600.0, 300.0),
];

/// Plattengröße aus Vorlage oder freien Feldern.
pub fn sheet_size(v: &Value, dw: f64, dh: f64) -> (f64, f64) {
    let fmt = text(v, "plattenformat", "frei");
    if let Some(&(_, w, h)) = SHEETS.iter().find(|s| s.0 == fmt) {
        return (w, h);
    }
    let get = |k: &str, d: f64| v.get(k).and_then(Value::as_f64).unwrap_or(d);
    (get("plattenbreite", dw), get("plattenhoehe", dh))
}

pub fn params_from(kind: Kind, v: &Value) -> Result<Params, (String, String)> {
    fn e(field: &'static str) -> impl Fn(String) -> (String, String) { move |m| (field.to_string(), m) }
    let t = num(v, "staerke", 3.0).map_err(e("staerke"))?;
    // dieselben Vorgaben wie im Formular, falls ein Programm das Feld weglässt
    let (fx, fy) = match kind {
        Kind::Insert => ("40*3", "30*2"),
        Kind::DividerTray => ("", "30*3"),
        _ => ("", ""),
    };
    let sx = boxes::parse_sections(text(v, "faecher_x", fx)).map_err(e("faecher_x"))?;
    let sy = boxes::parse_sections(text(v, "faecher_y", fy)).map_err(e("faecher_y"))?;
    Ok(Params {
        kind,
        x: match kind {
            Kind::Round => num(v, "durchmesser", 80.0).map_err(e("durchmesser"))?,
            Kind::Polygon => num(v, "durchmesser", 120.0).map_err(e("durchmesser"))?,
            Kind::Heart => num(v, "breite", 120.0).map_err(e("breite"))?,
            Kind::Coffin => num(v, "breite", 80.0).map_err(e("breite"))?,
            _ => num(v, "breite", 100.0).map_err(e("breite"))?,
        },
        y: num(v, "tiefe", match kind { Kind::Coffin => 180.0, Kind::Shutter => 150.0, Kind::FlexBox => 100.0, _ => 80.0 }).map_err(e("tiefe"))?,
        h: num(v, "hoehe", match kind { Kind::Shutter => 90.0, Kind::FlexBox => 80.0, _ => 60.0 }).map_err(e("hoehe"))?,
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
        overhang: num(v, "ueberstand", 10.0).map_err(e("ueberstand"))?,
        handles: flag(v, "griffe", true),
        sides: flag(v, "seitenwaende", true),
        corner_h: corner_heights(text(v, "eckhoehen", "60, 60, 30, 30")).map_err(e("eckhoehen"))?,
        rack19: text(v, "rackbreite", "19") != "10",
        units: num(v, "einheiten", 1.0).map_err(e("einheiten"))?.round().clamp(1.0, 12.0) as u32,
        board: text(v, "board", "pi").to_string(),
        levels: num(v, "etagen", 3.0).map_err(e("etagen"))?.round().clamp(1.0, 12.0) as u32,
        level_pitch: num(v, "etagenabstand", 30.0).map_err(e("etagenabstand"))?,
        screw: text(v, "schraube", "m3").to_string(),
        screw_len: num(v, "schraubenlaenge", 12.0).map_err(e("schraubenlaenge"))?,
        mount_holes: flag(v, "befestigung", false),
        grid: (
            num(v, "raster_x", 3.0).map_err(e("raster_x"))?.round().max(0.0) as u32,
            num(v, "raster_y", 2.0).map_err(e("raster_y"))?.round().max(0.0) as u32,
        ),
        opening: num(v, "oeffnung", 38.0).map_err(e("oeffnung"))?,
        base_plate: flag(v, "bodenplatte", true),
        magnets: flag(v, "magnete", false),
        cutouts: crate::cutouts::parse(text(v, "ausschnitte", "")).map_err(e("ausschnitte"))?,
        corner_r: num(v, "eckenradius", match kind { Kind::Heart => 10.0, Kind::Coffin => 8.0, Kind::Polygon => 10.0, Kind::Shutter => 40.0, _ => 15.0 }).map_err(e("eckenradius"))?,
        chamfer: text(v, "eckenform", "rund") == "schraeg",
        lid: crate::flex::lid_from(text(v, "deckel", "abnehmbar")),
        flex_gap: num(v, "flex_abstand", 1.5).map_err(e("flex_abstand"))?,
        flex_bridge: num(v, "flex_steg", 3.0).map_err(e("flex_steg"))?,
        pieces: num(v, "wandteile", 0.0).map_err(e("wandteile"))?.round().clamp(0.0, 12.0) as u32,
        n_sides: num(v, "ecken", 6.0).map_err(e("ecken"))?.round().clamp(0.0, 64.0) as u32,
        ramp_angle: num(v, "rampenwinkel", if kind == Kind::BinTray { 20.0 } else { 45.0 }).map_err(e("rampenwinkel"))?,
        ramp_h: num(v, "rampenhoehe", 0.0).map_err(e("rampenhoehe"))?,
        ramps: text(v, "rampen", "vorne").to_string(),
        front_h: num(v, "fronthoehe", 0.0).map_err(e("fronthoehe"))?,
        form: crate::flexlid::form_from(text(v, "bauform", "frontplatte")),
        latch: num(v, "riegel", 0.0).map_err(e("riegel"))?,
        diam: num(v, "durchmesser_hinten", 60.0).map_err(e("durchmesser_hinten"))?,
        diam2: num(v, "durchmesser_vorn", 0.0).map_err(e("durchmesser_vorn"))?,
        rows: boxes::parse_sections(text(v, "reihen", if kind == Kind::BinTray { "60*3" } else { "" })).map_err(e("reihen"))?,
    })
}

/// Eckhöhen „vorne links, vorne rechts, hinten rechts, hinten links“, z. B. „60, 60, 30, 30“.
fn corner_heights(s: &str) -> Result<Option<[f64; 4]>, String> {
    if s.trim().is_empty() {
        return Ok(None);
    }
    let v: Vec<f64> = s
        .split([',', ';', ' '])
        .filter(|x| !x.trim().is_empty())
        .map(|x| x.trim().parse::<f64>().map_err(|_| t!(format!("„{x}“ ist keine Zahl"), format!("\"{x}\" is not a number"))))
        .collect::<Result<_, _>>()?;
    if v.len() != 4 {
        return Err(t!("Vier Eckhöhen angeben: vorne links, vorne rechts, hinten rechts, hinten links", "Give four corner heights: front left, front right, back right, back left").into());
    }
    Ok(Some([v[0], v[1], v[2], v[3]]))
}

/// Einfaches Regal-Packen: Teile nach Höhe sortiert in Reihen bis zur Plattenbreite.
fn pack(shapes: &[(String, Shape)], sheet_w: f64, gap: f64) -> (Vec<(String, Shape)>, P) {
    let mut idx: Vec<usize> = (0..shapes.len()).collect();
    let size = |s: &Shape| {
        let (a, b) = s.bbox();
        (b.x - a.x, b.y - a.y)
    };
    idx.sort_by(|&i, &j| size(&shapes[j].1).1.total_cmp(&size(&shapes[i].1).1));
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

/// Komponenten- und Gelenkbefehle für den Scharnierdeckel.
/// Korpus (geerdet) und Deckel werden je eine Komponente; das Drehgelenk sitzt auf der Stiftachse,
/// z zeigt in −X, damit ein positiver Winkel den Deckel vorne anhebt.
pub fn hinge_names(name: &str) -> (String, String, String) {
    (
        format!("{name} {}", t!("Korpus", "Body")),
        format!("{name} {}", t!("Deckel", "Lid")),
        format!("{name} {}", t!("Scharnier", "Hinge")),
    )
}

fn hinge_commands(name: &str, panels: &[crate::panel::Panel], shapes: &[(String, Shape)], hg: &boxes::Hinge, shift: V3) -> Vec<(String, Value)> {
    let (body, lid, joint) = hinge_names(name);
    let full = |i: usize| format!("{name} {}", shapes[i].0);
    let body_parts: Vec<String> = (0..hg.lid_from.min(panels.len())).map(full).collect();
    let lid_parts: Vec<String> = (hg.lid_from..panels.len()).map(full).collect();
    let at = hg.at.add(shift);
    vec![
        ("component.create".into(), json!({"name": body, "parent": "root", "activate": false, "grounded": true})),
        ("component.move_bodies".into(), json!({"bodies": body_parts, "component": body})),
        ("component.create".into(), json!({"name": lid, "parent": "root", "activate": false, "grounded": false})),
        ("component.move_bodies".into(), json!({"bodies": lid_parts, "component": lid})),
        (
            "joint.as_built".into(),
            json!({
                "type": "revolute", "a": body, "b": lid, "name": joint,
                "at": {"occurrence": body, "point": [r4(at.x), r4(at.y), r4(at.z)], "z": [-1.0, 0.0, 0.0]},
                "limits": [[0.0, hg.open_max]]
            }),
        ),
    ]
}

pub fn plan(entry: &str, v: &Value, ctx: &Ctx) -> Result<Plan, (String, String)> {
    let typ = if entry == "box" { text(v, "typ", "geschlossen") } else { entry };
    let kind = kind_of(typ).ok_or_else(|| ("typ".to_string(), t!(format!("unbekannter Typ `{typ}`"), format!("unknown type `{typ}`"))))?;
    let pr = params_from(kind, v)?;
    let built = boxes::build(&pr).map_err(|m| ("parameter".to_string(), m))?;
    let default_name = match kind {
        Kind::KerfTest => t!("Kerftest", "Kerf test"),
        Kind::Gridfinity => "Gridfinity",
        Kind::Rack => "Rack",
        Kind::SbcRack => t!("SBC-Rack", "SBC rack"),
        Kind::Insert => t!("Einsatz", "Insert"),
        Kind::Enclosure => t!("Gehäuse", "Enclosure"),
        Kind::Round => t!("Dose", "Tin"),
        Kind::Heart => t!("Herz", "Heart"),
        Kind::Coffin => t!("Sarg", "Coffin"),
        Kind::RampTray => t!("Schale", "Tray"),
        Kind::BinTray => t!("Regal", "Bins"),
        Kind::Shutter => t!("Rollladenbox", "Shutter box"),
        Kind::FlexBox => "Flexbox",
        _ => "Box",
    };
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
    let sheet_w = sheet_size(v, 400.0, 300.0).0.max(20.0);

    // Formen und Raumlage
    let shapes: Vec<(String, Shape)> = built.panels.iter().map(|pn| (pn.name.clone(), pn.shape())).collect();
    // Weltverschiebung: alles in den positiven Oktanten
    let (lo, hi) = boxes::extent(&built.panels);
    let shift = v3(off_x - lo.x, -lo.y, -lo.z);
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
            for (pn, (pname, _)) in built.panels.iter().zip(&shapes) {
                let full = format!("{name} {pname}");
                for (k, (pl, s, depth)) in pn.solids().into_iter().enumerate() {
                    let n: V3 = pl.u.cross(pl.v);
                    let dir = if n.dot(pl.w) > 0.0 { "positive" } else { "negative" };
                    let feat = if k == 0 { full.clone() } else { format!("{full} {}", k + 1) };
                    commands.push((
                        "sketch.create".into(),
                        json!({"plane": {"origin": pl.o.add(shift).arr(), "x_dir": pl.u.arr(), "y_dir": pl.v.arr()}, "name": feat}),
                    ));
                    draw(&mut commands, &s, mode);
                    commands.push(("sketch.finish".into(), json!({})));
                    let ex = if k == 0 {
                        json!({"distance": r4(depth), "direction": dir, "operation": "new_body", "body_name": full, "name": feat})
                    } else {
                        json!({"distance": r4(depth), "direction": dir, "operation": "join", "targets": [full], "touching": "one_body", "name": feat})
                    };
                    commands.push(("solid.extrude".into(), ex));
                }
            }
            // Scharnier: Korpus und Deckel als Komponenten, dazu das Drehgelenk auf der Stiftachse.
            // Nicht in der Live-Vorschau (dort gibt es keine Befehlsgruppen und nur Linienzüge).
            if let (Some(hg), false) = (built.hinge, ctx.preview) {
                commands.extend(hinge_commands(&name, &built.panels, &shapes, &hg, shift));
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
    let mut hinge_joint = None;
    if let (Some(hg), true) = (built.hinge, want_3d) {
        let (body, lid, joint) = hinge_names(&name);
        reply["gelenk"] = json!({
            "name": joint, "korpus": body, "deckel": lid, "oeffnung_grad": hg.open_max,
            "hinweis": t!(
                "Korpus und Deckel sind Komponenten, verbunden durch ein Drehgelenk auf der Stiftachse. Öffnen: Zusammenbau › Gelenke antreiben (Drive Joints) oder joint.drive.",
                "Body and lid are components joined by a revolute joint on the pin axis. To open it: Assemble › Drive Joints, or joint.drive."
            )
        });
        if !ctx.preview {
            hinge_joint = Some(joint);
        }
    }
    reply["befehle"] = json!(commands.len());
    let reply = crate::i18n::reply_keys(reply);
    Ok(Plan { right, commands, reply, layout_svg, hinge_joint })
}

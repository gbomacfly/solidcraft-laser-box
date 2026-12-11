//! Testhilfe: erzeugt aus Eintrag + Parametern ein solidcraft-cli-Skript und die Layout-SVG.
//!
//! `plan <eintrag> '<json>'` baut eine Box; `plan dxf '<json>' <layout.dxf>…` verteilt die
//! Layouts auf Platten und schreibt ein Skript, das die Platten-Skizzen anlegt und je Platte
//! eine DXF nach `sheets/` exportiert (der Plattenrahmen bleibt dort normale Geometrie).
use serde_json::{Value, json};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let entry = &args[1];
    let params: Value = serde_json::from_str(args.get(2).map(String::as_str).unwrap_or("{}")).unwrap();
    if entry == "dxf" {
        dxf(&params, &args[3..]);
        return;
    }
    match laser_box::plan::plan(entry, &params, &laser_box::plan::Ctx { preview: std::env::var("PREVIEW").is_ok(), max_commands: 245, ..Default::default() }) {
        Ok(p) => {
            let cmds: Vec<Value> = p.commands.iter().map(|(c, a)| json!({"command": c, "params": a})).collect();
            std::fs::write("script.json", serde_json::to_string(&json!({"commands": cmds})).unwrap()).unwrap();
            if let Some(svg) = p.layout_svg {
                std::fs::write("layout.svg", svg).unwrap();
            }
            println!("{}", serde_json::to_string_pretty(&p.reply).unwrap());
        }
        Err((f, m)) => {
            eprintln!("Fehler {f}: {m}");
            std::process::exit(1);
        }
    }
}

fn dxf(v: &Value, files: &[String]) {
    let ep = laser_box::nest::ExportParams::from_json(v);
    let fo = laser_box::nest::FileOptions::from_json(v);
    // Eingaben: Antworten von sketch.inspect (.json) oder DXF-Text (.dxf)
    let layouts: Vec<(String, Vec<laser_box::nest::Item>)> = files
        .iter()
        .map(|f| {
            let text = std::fs::read_to_string(f).unwrap();
            let items = if f.ends_with(".json") {
                let (items, skipped) = laser_box::nest::items_from_inspect(&serde_json::from_str(&text).unwrap());
                assert_eq!(skipped, 0, "{f}: unbekannte Kurven");
                items
            } else {
                laser_box::nest::parse_dxf(&text).unwrap()
            };
            (f.clone(), items)
        })
        .collect();
    match (laser_box::nest::plan_export(&layouts, &ep, &[]), laser_box::nest::export_files(&layouts, &ep, &fo)) {
        (Ok(plan), Ok(out)) => {
            std::fs::create_dir_all("sheets").unwrap();
            let mut cmds = Vec::new();
            for sh in &plan.sheets {
                cmds.push(json!({"command": "sketch.create", "params": {"name": sh.sketch, "plane": {"origin": sh.origin, "x_dir": [1.0, 0.0, 0.0], "y_dir": [0.0, 1.0, 0.0]}}}));
                cmds.push(json!({"command": "sketch.insert_dxf", "params": {"text": sh.parts_dxf, "at": [0.0, 0.0]}}));
                cmds.push(json!({"command": "sketch.finish", "params": {}}));
            }
            std::fs::write("script.json", serde_json::to_string(&json!({"commands": cmds})).unwrap()).unwrap();
            for (name, data) in &out {
                std::fs::write(format!("sheets/{name}"), data).unwrap();
            }
            std::fs::write("sheets/export.zip", laser_box::nest::zip_store(&out)).unwrap();
            println!("{}", serde_json::to_string_pretty(&plan.reply).unwrap());
            println!("{}", out.iter().map(|(n, d)| format!("{n} ({} Bytes)", d.len())).collect::<Vec<_>>().join("\n"));
        }
        (Err((f, m)), _) | (_, Err((f, m))) => {
            eprintln!("Fehler {f}: {m}");
            std::process::exit(1);
        }
    }
}

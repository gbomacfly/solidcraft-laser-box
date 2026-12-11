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
    let num = |k: &str, d: f64| v.get(k).and_then(Value::as_f64).unwrap_or(d);
    let ep = laser_box::nest::ExportParams {
        w: num("plattenbreite", 400.0),
        h: num("plattenhoehe", 300.0),
        margin: num("rand", 5.0),
        gap: num("abstand", 3.0),
        rotate: v.get("drehen").and_then(Value::as_bool).unwrap_or(true),
        roles: v.get("ebenen").and_then(Value::as_str) == Some("getrennt"),
        prefix: v.get("datei").and_then(Value::as_str).unwrap_or("").to_string(),
    };
    let layouts: Vec<(String, String)> = files.iter().map(|f| (f.clone(), std::fs::read_to_string(f).unwrap())).collect();
    match laser_box::nest::plan_export(&layouts, &ep, &[]) {
        Ok(plan) => {
            std::fs::create_dir_all("sheets").unwrap();
            let mut cmds = Vec::new();
            for sh in &plan.sheets {
                cmds.push(json!({"command": "sketch.create", "params": {"name": sh.sketch, "plane": {"origin": sh.origin, "x_dir": [1.0, 0.0, 0.0], "y_dir": [0.0, 1.0, 0.0]}}}));
                cmds.push(json!({"command": "sketch.insert_dxf", "params": {"text": sh.parts_dxf, "at": [0.0, 0.0]}}));
                cmds.push(json!({"command": "sketch.finish", "params": {}}));
                let path = std::fs::canonicalize("sheets").unwrap().join(&sh.file);
                cmds.push(json!({"command": "sketch.export_dxf", "params": {"sketch": sh.sketch, "path": path, "units": "mm", "join": true, "layers": if ep.roles { "roles" } else { "single" }}}));
                std::fs::write(format!("sheets/{}.frame.dxf", sh.file), &sh.frame_dxf).unwrap();
                std::fs::write(format!("sheets/{}.parts.dxf", sh.file), &sh.parts_dxf).unwrap();
            }
            std::fs::write("script.json", serde_json::to_string(&json!({"commands": cmds})).unwrap()).unwrap();
            println!("{}", serde_json::to_string_pretty(&plan.reply).unwrap());
        }
        Err((f, m)) => {
            eprintln!("Fehler {f}: {m}");
            std::process::exit(1);
        }
    }
}

//! Testhilfe: erzeugt aus Eintrag + Parametern ein solidcraft-cli-Skript und die Layout-SVG.
use serde_json::{Value, json};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let entry = &args[1];
    let params: Value = serde_json::from_str(args.get(2).map(String::as_str).unwrap_or("{}")).unwrap();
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

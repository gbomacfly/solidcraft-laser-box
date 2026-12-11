//! Laser-Box: Fingerzinken-Boxen für den Lasercutter, nach dem Vorbild von boxes.py.

#[macro_use]
pub mod i18n;
pub mod boxes;
pub mod geom;
pub mod panel;
pub mod plan;

#[cfg(target_arch = "wasm32")]
mod component {
    wit_bindgen::generate!({ path: "wit", world: "command-plugin" });

    use craft::plugin::commands;
    use craft::plugin::control;
    use craft::plugin::forms;
    use craft::plugin::types::{FieldFailure, PluginError};
    use exports::craft::plugin::entry::Guest;
    use serde_json::Value;

    struct Plugin;

    impl Guest for Plugin {
        fn execute(entry: String, params: String) -> Result<String, PluginError> {
            let params: Value = serde_json::from_str(&params).map_err(|e| invalid("params", e))?;
            if entry == "box" {
                // Auswahl-Dialog: Er schickt nur `typ`, dann öffnet sich das Formular dieses Typs.
                // Mit weiteren Werten (Skripte, MCP) wird direkt gebaut.
                let typ = params.get("typ").and_then(Value::as_str).unwrap_or("geschlossen").to_string();
                if crate::plan::kind_of(&typ).is_none() {
                    return Err(invalid("typ", t!(format!("unbekannter Typ `{typ}`"), format!("unknown type `{typ}`"))));
                }
                let only_typ = params.as_object().is_none_or(|m| m.keys().all(|k| k == "typ"));
                if only_typ {
                    forms::open(&typ, "{}")?;
                    return Ok(crate::i18n::reply_keys(serde_json::json!({"formular": typ})).to_string());
                }
            }
            let ctx = context()?;
            let plan = crate::plan::plan(&entry, &params, &ctx).map_err(|(f, m)| invalid(&f, m))?;
            let total = plan.commands.len();
            if total > 250 {
                return Err(PluginError::LimitExceeded(t!(
                    format!("Diese Box braucht {total} Befehle, erlaubt sind 250. Weniger Teiler wählen oder 3D und Laser-Layout getrennt erzeugen."),
                    format!("This box needs {total} commands; 250 are allowed. Choose fewer dividers, or make the 3D model and the laser layout separately.")
                )));
            }
            for (i, (cmd, args)) in plan.commands.iter().enumerate() {
                if control::cancelled() {
                    return Err(PluginError::Cancelled);
                }
                control::progress(i as f32 / total.max(1) as f32, &t!(format!("Schritt {} von {total}", i + 1), format!("Step {} of {total}", i + 1)));
                commands::run(cmd, &args.to_string())?;
            }
            // rechten Rand merken, damit die nächste Box (samt Layout) daneben landet
            let prev = ctx.right_edge.unwrap_or(f64::MIN);
            let patch = serde_json::json!({"patch": {"rechter_rand_mm": plan.right.max(prev)}});
            commands::run("storage.patch", &patch.to_string())?;
            Ok(plan.reply.to_string())
        }
    }

    /// Belegte Namen und rechten Rand der vorhandenen Körper lesen.
    fn context() -> Result<crate::plan::Ctx, PluginError> {
        let doc: Value = serde_json::from_str(&commands::run(
            "document.inspect",
            r#"{"timeline":"summary","bodies":"names","measure":false,"sketch_counts":false}"#,
        )?)
        .unwrap_or(Value::Null);
        let mut names = Vec::new();
        for key in ["timeline", "bodies", "sketches"] {
            if let Some(items) = doc.get(key).and_then(Value::as_array) {
                for it in items {
                    if let Some(n) = it.get("name").and_then(Value::as_str) {
                        names.push(n.to_string());
                    } else if let Some(n) = it.as_str() {
                        names.push(n.to_string());
                    }
                }
            }
        }
        let has_bodies = doc.get("bodies").and_then(Value::as_array).is_some_and(|b| !b.is_empty());
        let mut right_edge = None;
        if has_bodies {
            let m: Value = serde_json::from_str(&commands::run("inspect.measure", "{}")?).unwrap_or(Value::Null);
            if let Some(bodies) = m.get("bodies").and_then(Value::as_array) {
                for b in bodies {
                    if let Some(x) = b.pointer("/bbox/max/0").and_then(Value::as_f64) {
                        right_edge = Some(right_edge.map_or(x, |r: f64| r.max(x)));
                    }
                }
            }
        }
        let stored: Value = serde_json::from_str(&commands::run("storage.get", "{}")?).unwrap_or(Value::Null);
        if let Some(r) = stored.pointer("/document/rechter_rand_mm").and_then(Value::as_f64) {
            right_edge = Some(right_edge.map_or(r, |e: f64| e.max(r)));
        }
        let preview: Value = serde_json::from_str(&commands::run("plugin.preview", "{}")?).unwrap_or(Value::Null);
        let preview = preview.get("preview").and_then(Value::as_bool).unwrap_or(false);
        // Lesebefehle vorher/nachher abziehen: inspect, measure, storage.get, preview, storage.patch
        Ok(crate::plan::Ctx { names, right_edge, preview, max_commands: 245 })
    }

    fn invalid(field: &str, reason: impl ToString) -> PluginError {
        PluginError::InvalidInput(FieldFailure { field: field.into(), reason: reason.to_string() })
    }

    export!(Plugin);
}

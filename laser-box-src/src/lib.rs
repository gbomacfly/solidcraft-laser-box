//! Laser-Box: Fingerzinken-Boxen für den Lasercutter, nach dem Vorbild von boxes.py.

#[macro_use]
pub mod i18n;
pub mod boxes;
pub mod geom;
pub mod cutouts;
pub mod extra;
pub mod flex;
pub mod flexlid;
pub mod trays;
pub mod nest;
pub mod panel;
pub mod plan;

#[cfg(all(target_arch = "wasm32", not(feature = "exporter")))]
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
            if entry == "platten" {
                return lay_out_sheets(&params);
            }
            if entry == "box" {
                // Auswahl-Dialog: Er schickt nur `typ`, dann öffnet sich das Formular dieses Typs.
                // Mit weiteren Werten (Skripte, MCP) wird direkt gebaut.
                let typ = params.get("typ").and_then(Value::as_str).unwrap_or("geschlossen").to_string();
                if typ != "platten" && crate::plan::kind_of(&typ).is_none() {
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
            let mut reply = plan.reply.clone();
            if let Some(joint) = &plan.hinge_joint {
                // Grenze des Scharniers auf den echten Anschlag setzen (Deckel trifft Korpus)
                let lim: Value = serde_json::from_str(&commands::run("joint.find_limits", &serde_json::json!({"joint": joint}).to_string())?).unwrap_or(Value::Null);
                if let Some(max) = lim.pointer("/values/0/max").and_then(Value::as_f64).filter(|m| *m > 1.0) {
                    let max = ((max - 0.25) * 2.0).floor() / 2.0;
                    commands::run("joint.limits", &serde_json::json!({"joint": joint, "min": 0.0, "max": max}).to_string())?;
                    for ptr in ["/gelenk/oeffnung_grad", "/joint/opening_deg"] {
                        if let Some(v) = reply.pointer_mut(ptr) {
                            *v = serde_json::json!(max);
                        }
                    }
                }
            }
            // rechten Rand merken, damit die nächste Box (samt Layout) daneben landet
            let prev = ctx.right_edge.unwrap_or(f64::MIN);
            let patch = serde_json::json!({"patch": {"rechter_rand_mm": plan.right.max(prev)}});
            commands::run("storage.patch", &patch.to_string())?;
            Ok(reply.to_string())
        }
    }

    /// Laser-Layouts lesen, auf Platten verteilen und je Platte eine Skizze anlegen (ohne Dateien).
    fn lay_out_sheets(v: &Value) -> Result<String, PluginError> {
        let ep = crate::nest::ExportParams::from_json(v);
        let wanted = v.get("skizzen").and_then(Value::as_str).unwrap_or("");
        let (layouts, names) = crate::nest::read_layouts(|c, a| commands::run(c, a), wanted).map_err(|e| match e {
            crate::nest::ReadError::Host(e) => e,
            crate::nest::ReadError::Invalid(f, m) => invalid(&f, m),
        })?;
        let plan = crate::nest::plan_export(&layouts, &ep, &names).map_err(|(f, m)| invalid(&f, m))?;
        if !plan.delete.is_empty() {
            commands::run("timeline.delete", &serde_json::json!({"features": plan.delete}).to_string())?;
        }
        let total = plan.sheets.len();
        for (i, sh) in plan.sheets.iter().enumerate() {
            if control::cancelled() {
                return Err(PluginError::Cancelled);
            }
            control::progress(i as f32 / total.max(1) as f32, &t!(format!("Platte {} von {total}", i + 1), format!("Sheet {} of {total}", i + 1)));
            let plane = serde_json::json!({"origin": sh.origin, "x_dir": [1.0, 0.0, 0.0], "y_dir": [0.0, 1.0, 0.0]});
            commands::run("sketch.create", &serde_json::json!({"plane": plane, "name": sh.sketch}).to_string())?;
            commands::run("sketch.insert_dxf", &serde_json::json!({"text": sh.parts_dxf, "at": [0.0, 0.0]}).to_string())?;
            let frame: Value = serde_json::from_str(&commands::run("sketch.insert_dxf", &serde_json::json!({"text": sh.frame_dxf, "at": [0.0, 0.0]}).to_string())?).unwrap_or(Value::Null);
            if let Some(curves) = frame.pointer("/created/curves").filter(|c| c.as_array().is_some_and(|a| !a.is_empty())) {
                commands::run("sketch.construction", &serde_json::json!({"curves": curves, "value": true}).to_string())?;
            }
            commands::run("sketch.finish", "{}")?;
        }
        Ok(plan.reply.to_string())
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

/// Das Export-Plugin (Datei › Exportieren › Laser-Platten): eigenes Paket, da SolidCraft je Plugin
/// nur eine Art von Einträgen erlaubt. Es liest den Entwurf nur und gibt die Dateien als ZIP zurück;
/// den Ordner bzw. die ZIP-Datei wählt der Nutzer im Speichern-Dialog.
#[cfg(all(target_arch = "wasm32", feature = "exporter"))]
mod exporter {
    wit_bindgen::generate!({ path: "wit", world: "exporter-plugin" });

    use craft::plugin::commands;
    use craft::plugin::types::{FieldFailure, PluginError};
    use exports::craft::plugin::formats_provider::Guest;
    use serde_json::Value;

    struct Exporter;

    impl Guest for Exporter {
        fn export_file(slot: String, options: String) -> Result<Vec<u8>, PluginError> {
            let v: Value = serde_json::from_str(&options).map_err(|e| invalid("options", e))?;
            let ep = crate::nest::ExportParams::from_json(&v);
            let mut fo = crate::nest::FileOptions::from_json(&v);
            // „dxf“ / „svg“: eine Datei mit allen Platten; Name und Ort wählt der Speichern-Dialog
            let single = slot == "dxf" || slot == "svg";
            if single {
                fo = crate::nest::FileOptions { dxf: slot == "dxf", svg: slot == "svg", one_file: true, frame: fo.frame };
            }
            let wanted = v.get("skizzen").and_then(Value::as_str).unwrap_or("");
            let (layouts, _) = crate::nest::read_layouts(|c, a| commands::run(c, a), wanted).map_err(|e| match e {
                crate::nest::ReadError::Host(e) => e,
                crate::nest::ReadError::Invalid(f, m) => invalid(&f, m),
            })?;
            let mut files = crate::nest::export_files(&layouts, &ep, &fo).map_err(|(f, m)| invalid(&f, m))?;
            if single {
                return Ok(files.pop().map(|f| f.1).unwrap_or_default());
            }
            Ok(crate::nest::zip_store(&files))
        }
    }

    fn invalid(field: &str, reason: impl ToString) -> PluginError {
        PluginError::InvalidInput(FieldFailure { field: field.into(), reason: reason.to_string() })
    }

    export!(Exporter);
}

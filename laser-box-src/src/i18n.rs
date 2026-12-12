//! Sprache der Ausgabe. SolidCraft gibt Plugins die App-Sprache nicht weiter; deshalb wird jedes
//! Paket in einer Sprache gebaut: Deutsch (Standard) oder Englisch (Cargo-Feature `en`).

/// Englische Texte (Paket `laser-box-en`)?
pub const EN: bool = cfg!(feature = "en");

/// `t!(deutsch, englisch)`: der Text in der Sprache dieses Pakets.
#[macro_export]
macro_rules! t {
    ($de:expr, $en:expr) => {
        if $crate::i18n::EN { $en } else { $de }
    };
}

/// Zahl mit zwei Nachkommastellen, im Deutschen mit Komma.
pub fn num2(v: f64) -> String {
    let s = format!("{v:.2}");
    if EN { s } else { s.replace('.', ",") }
}

/// Schlüssel der Rückmeldung auf Englisch umbenennen (rekursiv).
pub fn reply_keys(v: serde_json::Value) -> serde_json::Value {
    use serde_json::Value;
    if !EN {
        return v;
    }
    const MAP: &[(&str, &str)] = &[
        ("typ", "type"), ("innenmass_mm", "inner_size_mm"), ("aussenmass_mm", "outer_size_mm"),
        ("staerke_mm", "thickness_mm"), ("fingerbreite_mm", "finger_width_mm"), ("hinweis", "note"),
        ("griffloch_mm", "grip_hole_mm"), ("deckel_mm", "lid_mm"), ("stift", "pin"),
        ("durchmesser_mm", "diameter_mm"), ("bohrung_mm", "hole_mm"), ("laenge_mm", "length_mm"),
        ("deckelhoehe_mm", "lid_height_mm"), ("teile", "parts"), ("teil", "part"), ("mass_mm", "size_mm"),
        ("anzahl_teile", "part_count"), ("skizze", "sketch"), ("groesse_mm", "size_mm"),
        ("befehle", "commands"), ("schlitze", "slots"), ("schlitz", "slot"), ("punkte", "holes"),
        ("gezeichnete_breite_mm", "drawn_width_mm"), ("anleitung", "instructions"), ("formular", "form"),
        ("platten", "sheets"), ("beschriftung", "label"), ("grundplatte_mm", "base_plate_mm"), ("griffe_mm", "handles_mm"), ("kerbtiefe_mm", "notch_depth_mm"), ("schrauben", "screws"), ("anzahl", "count"), ("groesse", "size"), ("zoll", "inch"), ("hoeheneinheiten", "rack_units"), ("frontplatte_mm", "front_panel_mm"), ("gehaeuse_aussen_mm", "housing_outer_mm"), ("etagen", "levels"), ("etagenabstand_mm", "level_spacing_mm"), ("raster", "grid"), ("oeffnung_mm", "opening_mm"), ("ausschnitte", "cutouts"), ("platte", "sheet"), ("plattengroesse_mm", "sheet_size_mm"), ("ebenen", "layers"),
        ("dateien", "files"), ("datei", "file"), ("belegung_prozent", "fill_percent"), ("ordner", "folder"), ("skizzen", "sketches"),
        ("gelenk", "joint"), ("korpus", "body"), ("deckel", "lid"), ("oeffnung_grad", "opening_deg"),
        ("wand", "wall"), ("stuecke", "pieces"), ("umfang_mm", "perimeter_mm"), ("laschen_je_kante", "tabs_per_edge"),
        ("rampen", "ramps"), ("winkel_grad", "angle_deg"), ("hoehe_mm", "height_mm"), ("fronten", "fronts"),
        ("neigung_grad", "tilt_deg"), ("rollladen", "shutter"), ("breite_mm", "width_mm"), ("nut_mm", "groove_mm"),
        ("bauform", "design"), ("streifen", "strip"), ("biegungen", "bends"), ("riegel_mm", "latch_mm"),
    ];
    match v {
        Value::Object(m) => Value::Object(
            m.into_iter()
                .map(|(k, v)| {
                    let k = MAP.iter().find(|(de, _)| *de == k).map(|(_, en)| en.to_string()).unwrap_or(k);
                    (k, reply_keys(v))
                })
                .collect(),
        ),
        Value::Array(a) => Value::Array(a.into_iter().map(reply_keys).collect()),
        other => other,
    }
}

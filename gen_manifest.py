import json, os
HERE = os.path.dirname(os.path.abspath(__file__))
VERSION = "0.3.2"

def mm(title, default, minimum=None, maximum=None, section=None, desc=None, when=None):
    d = {"type": "number", "title": title, "default": default, "minimum": minimum, "maximum": maximum,
         "unit": "mm", "x-solidcraft-section": section, "description": desc, "x-solidcraft-visible-when": when}
    return {k: v for k, v in d.items() if v is not None}

BOX = {"not": {"field": "typ", "eq": "kerftest"}}
def only(*types):
    return {"field": "typ", "in": list(types)} if len(types) > 1 else {"field": "typ", "eq": types[0]}

TYPES = [
    ("geschlossen", "Geschlossene Box"),
    ("offen", "Offene Box / Schublade"),
    ("schiebedeckel", "Box mit Schiebedeckel"),
    ("scharnier", "Box mit Scharnierdeckel"),
    ("kerftest", "Kerftest (Prüfkamm + Messstreifen)"),
]

props = {
    "typ": {"type": "string", "title": "Was bauen?", "default": "geschlossen",
            "oneOf": [{"const": c, "title": t, "x-solidcraft-swatch": f"pictures/{c}.png"} for c, t in TYPES]},
    "name": {"type": "string", "title": "Name", "default": "Box", "maxLength": 40,
             "description": "Vorsilbe für Körper und Skizzen; ist sie schon vergeben, wird nummeriert.",
             "x-solidcraft-defaults": [{"when": only("kerftest"), "value": "Kerftest"}]},
    "breite": mm("Breite (X)", 100, 6, 2000, "Maße", when=BOX),
    "tiefe": mm("Tiefe (Y)", 80, 6, 2000, "Maße", when=BOX),
    "hoehe": mm("Höhe (Z)", 60, 6, 2000, "Maße", when=BOX),
    "aussenmasse": {"type": "boolean", "title": "Maße sind Außenmaße", "default": False, "x-solidcraft-section": "Maße",
                    "description": "Aus: Breite, Tiefe und Höhe sind der nutzbare Innenraum (wie boxes.py).",
                    "x-solidcraft-visible-when": BOX},
    "staerke": mm("Materialstärke", 3, 0.5, 20, "Material & Zinken"),
    "fingerbreite": mm("Fingerbreite", 0, 0, 200, "Material & Zinken", "0 = doppelte Materialstärke", BOX),
    "kerf": mm("Schnittbreite (Kerf)", 0.2, 0, 1, "Material & Zinken",
               "Breite der Laserfuge; mit dem Kerftest ermitteln. Nur das Laser-Layout wird um die halbe Fuge vergrößert, das 3D-Modell bleibt maßhaltig.", BOX),
    "faecher_x": {"type": "string", "title": "Fächer in der Breite", "default": "", "maxLength": 200, "x-solidcraft-section": "Fächer",
                  "description": "Fachbreiten in mm, z. B. 40*3 oder 30:50:30. Leer = keine Teiler. Ersetzt die Breite.",
                  "x-solidcraft-visible-when": BOX},
    "faecher_y": {"type": "string", "title": "Fächer in der Tiefe", "default": "", "maxLength": 200, "x-solidcraft-section": "Fächer",
                  "description": "Fachtiefen in mm, z. B. 25*4. Leer = keine Teiler. Ersetzt die Tiefe.",
                  "x-solidcraft-visible-when": BOX},
    "teilerhoehe": mm("Teilerhöhe", 0, 0, 2000, "Fächer", "0 = so hoch wie möglich", BOX),
    "griffloch": {"type": "boolean", "title": "Griffloch", "default": False, "x-solidcraft-section": "Deckel & Extras",
                  "description": "Offene Box: in der Vorderwand. Schiebedeckel: im Deckel.",
                  "x-solidcraft-visible-when": only("offen", "schiebedeckel"),
                  "x-solidcraft-defaults": [{"when": only("schiebedeckel"), "value": True}]},
    "spiel": mm("Spiel", 0.5, 0, 3, "Deckel & Extras", "Luft zwischen Deckel und Schienen bzw. Box", only("schiebedeckel", "scharnier")),
    "schienenhoehe": mm("Höhe untere Schiene", 0, 0, 100, "Deckel & Extras", "0 = doppelte Materialstärke", only("schiebedeckel")),
    "stift": mm("Stiftdurchmesser", 3, 1, 20, "Deckel & Extras", "Rundstab, Filament, Schraube; gebohrt wird mit +0,2 mm", only("scharnier")),
    "deckelhoehe": mm("Deckelhöhe", 0, 0, 500, "Deckel & Extras", "Gesamthöhe des Deckels; 0 = automatisch (mind. 15 mm)", only("scharnier")),
    "kerf_von": mm("Kerf von", 0.0, 0, 1, "Kerftest", "Kerf-Wert von Schlitz 1 (1 Loch darunter)", only("kerftest")),
    "kerf_bis": mm("Kerf bis", 0.3, 0, 1, "Kerftest", "Kerf-Wert des letzten Schlitzes (meiste Löcher)", only("kerftest")),
    "kerf_schritt": mm("Schritt", 0.05, 0.005, 1, "Kerftest", "Kerf-Unterschied von Schlitz zu Schlitz; jedes Loch mehr = ein Schritt mehr. 2 bis 12 Schlitze", only("kerftest")),
    "messstreifen": {"type": "boolean", "title": "Messstreifen (10 × 5 mm)", "default": True, "x-solidcraft-section": "Kerftest",
                     "description": "Stäbe zusammenschieben, Länge L messen: Kerf = (50 − L) / 10",
                     "x-solidcraft-visible-when": only("kerftest")},
    "ausgabe": {"type": "string", "title": "Erzeugen", "default": "beides", "x-solidcraft-section": "Ausgabe", "oneOf": [
        {"const": "beides", "title": "3D-Modell + Laser-Layout"},
        {"const": "3d", "title": "Nur 3D-Modell"},
        {"const": "laser", "title": "Nur Laser-Layout"}]},
    "plattenbreite": mm("Plattenbreite", 400, 20, 5000, "Ausgabe", "Breite des Materials, auf das das Layout verteilt wird"),
    "abstand": mm("Abstand der Teile", 3, 0, 50, "Ausgabe"),
}

HELP = "https://github.com/gbomacfly/solidcraft-laser-box#kerftest"
for key in ("kerf", "kerf_von", "kerf_bis", "kerf_schritt", "messstreifen"):
    props[key]["x-solidcraft-help"] = HELP

def matches(cond, t):
    if cond is None:
        return True
    if "not" in cond:
        return not matches(cond["not"], t)
    if "eq" in cond:
        return t == cond["eq"]
    if "in" in cond:
        return t in cond["in"]
    raise ValueError(cond)

# Gemeinsame Felddefinitionen (ohne Bedingungen) einmal unter $defs, je Typ nur die passenden Felder
defs = {}
for key, p in props.items():
    if key == "typ":
        continue
    d = {k: v for k, v in p.items() if k not in ("x-solidcraft-visible-when", "x-solidcraft-defaults")}
    defs[key] = d

DESC = {
    "geschlossen": "Rundum geschlossene Box mit Fingerzinken an allen Kanten.",
    "offen": "Box ohne Deckel, z. B. Schublade oder Sortierkasten.",
    "schiebedeckel": "Deckel gleitet zwischen eingeleimten Schienen und lässt sich nach vorn herausziehen.",
    "scharnier": "Stülpdeckel mit Wangen außen, drehbar auf einem Stift hinter der Rückwand. Öffnet bis über 100°.",
    "kerftest": ("Ermittelt die Schnittbreite (Kerf) deines Lasers. So gehst du vor: Materialstärke messen und eintragen, "
                 "das Laser-Layout ohne Kerf-Ausgleich in der Laser-Software schneiden. Der Prüfkamm hat oben Schlitze, "
                 "jeder für einen anderen Kerf-Wert gezeichnet. Die kleinen Löcher darunter sind nur die Nummer des Schlitzes: "
                 "1 Loch = Schlitz 1 = „Kerf von“, jedes weitere Loch = ein „Schritt“ mehr (Standard: 1 Loch 0,00 mm, 2 Löcher 0,05 mm … 7 Löcher 0,30 mm). "
                 "Ein Reststück desselben Materials in die Schlitze stecken: Der Schlitz, in dem es mit leichtem Druck fest sitzt und nicht wackelt, "
                 "nennt deinen Kerf. Messstreifen zur Gegenprobe: die 10 Stäbe dicht aneinanderlegen, Länge L messen, Kerf = (50 − L) / 10. "
                 "Den Wert dann bei den Boxen unter „Schnittbreite (Kerf)“ eintragen."),
}

def type_entry(t, title):
    fields = {}
    for key, p in props.items():
        if key == "typ" or not matches(p.get("x-solidcraft-visible-when"), t):
            continue
        f = {"$ref": f"#/$defs/{key}"}
        for rule in p.get("x-solidcraft-defaults", []):
            if matches(rule["when"], t):
                f["default"] = rule["value"]
                break
        fields[key] = f
    return {
        "name": t,
        "effect": "edit",
        "model_group": False,
        "input_schema": {"type": "object", "title": title, "description": DESC[t],
                         "x-solidcraft-icon": "icons/laser-box.svg",
                         "x-solidcraft-field-order": "declared",
                         "x-solidcraft-sections": "collapsible",
                         "x-solidcraft-submit-label": "Erzeugen",
                         "properties": fields},
    }

chooser = {
    "name": "box",
    "effect": "edit",
    "input_schema": {"type": "object", "title": "Laser-Box",
                     "description": "Wähle, was du bauen willst. Weiter öffnet die Einstellungen dazu.",
                     "x-solidcraft-icon": "icons/laser-box.svg",
                     "x-solidcraft-preview": False,
                     "x-solidcraft-submit-label": "Weiter",
                     "properties": {"typ": props["typ"]},
                     "additionalProperties": True},
    "slots": [{"kind": "ribbon", "name": "Model", "label": "Laser-Box"}],
}

manifest = {
    "id": "laser-box",
    "name": "Laser-Box",
    "version": VERSION,
    "description": "Fingerzinken-Boxen für den Lasercutter nach dem Vorbild von boxes.py (geschlossen, offen, Schiebe- und Scharnierdeckel, mit Fächern) und ein Kerftest; als 3D-Modell und Laser-Layout.",
    "min_host_version": "0.61.0",
    "updates": {"github": "gbomacfly/solidcraft-laser-box"},
    "capabilities": ["commands@0.2", "storage@0.1", "forms@0.1"],
    "$defs": defs,
    "runtime": {
        "module": "laser-box.wasm",
        "data_format": 1,
        "commands": ["document.inspect", "inspect.measure", "storage.get", "storage.patch", "plugin.preview",
                     "sketch.line", "sketch.circle.center",
                     "sketch.create", "sketch.insert_svg", "sketch.finish", "solid.extrude"],
        "entries": [chooser] + [type_entry(t, title) for t, title in TYPES],
        "permissions": {"command_groups": ["file"]},
        "limits": {"fuel": 20000000000, "memory_mib": 64, "deadline_ms": 30000, "host_calls": 256},
    },
}
out = os.path.join(HERE, "laser-box", "plugin.json")
json.dump(manifest, open(out, "w"), ensure_ascii=False, separators=(",", ":"))
print(len(open(out, "rb").read()), "bytes")

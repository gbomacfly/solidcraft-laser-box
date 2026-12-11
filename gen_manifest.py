"""Writes plugin.json for both packages: laser-box (German) and laser-box-en (English).

SolidCraft has no translation fields for plugin manifests and does not tell plugins the app
language, so each language is its own package. Usage: python3 gen_manifest.py [de|en|all]
"""
import json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
VERSION = "0.6.1"
REPO = "gbomacfly/solidcraft-laser-box"

LANG = "de"


def T(de, en):
    return en if LANG == "en" else de


def mm(title, default, minimum=None, maximum=None, section=None, desc=None, when=None):
    d = {"type": "number", "title": title, "default": default, "minimum": minimum, "maximum": maximum,
         "unit": "mm", "x-solidcraft-section": section, "description": desc, "x-solidcraft-visible-when": when}
    return {k: v for k, v in d.items() if v is not None}


BOX = {"not": {"field": "typ", "eq": "kerftest"}}


def only(*types):
    return {"field": "typ", "in": list(types)} if len(types) > 1 else {"field": "typ", "eq": types[0]}


def sheet_props(with_name):
    S_SHEET = T("Platte", "Sheet")
    S_LAY = T("Layouts", "Layouts")
    props = {}
    if with_name:
        props["name"] = {"type": "string", "title": "Name", "default": "Laser", "maxLength": 40,
                         "description": T("„Laser“ ergibt die Skizzen „Laser Platte 1 …“; gleichnamige alte Platten werden ersetzt.",
                                          "\"Laser\" gives the sketches \"Laser sheet 1 …\"; old sheets of that name are replaced.")}
    props.update({
        "plattenbreite": mm(T("Plattenbreite", "Sheet width"), 400, 20, 5000, S_SHEET),
        "plattenhoehe": mm(T("Plattenhöhe", "Sheet height"), 300, 20, 5000, S_SHEET),
        "rand": mm(T("Randabstand", "Edge margin"), 5, 0, 100, S_SHEET,
                   T("Freier Rand an allen vier Plattenkanten", "Free margin along all four sheet edges")),
        "abstand": mm(T("Abstand der Teile", "Gap between parts"), 3, 0, 50, S_SHEET,
                      T("Mindestabstand zwischen zwei Teilen", "Minimum distance between two parts")),
        "drehen": {"type": "boolean", "title": T("Teile um 90° drehen erlaubt", "Allow turning parts by 90°"), "default": True,
                   "x-solidcraft-section": S_SHEET,
                   "description": T("Aus bei Holz mit Maserrichtung", "Turn off for wood with a grain direction")},
        "skizzen": {"type": "string", "title": T("Laser-Layouts", "Laser layouts"), "default": "", "maxLength": 500,
                    "x-solidcraft-section": S_LAY,
                    "description": T("Skizzennamen, durch Komma getrennt. Leer = alle Laser-Layouts im Entwurf.",
                                     "Sketch names, separated by commas. Empty = every laser layout in the design.")},
    })
    return props


def thinned(props):
    first_sections(props)
    return props


def build_exporter():
    S_OUT = T("Ausgabe", "Output")
    props = {
        "format": {"type": "string", "title": T("Dateiformat", "File format"), "default": "dxf", "x-solidcraft-section": S_OUT, "oneOf": [
            {"const": "dxf", "title": T("DXF (R12, Linien und Bögen)", "DXF (R12, lines and arcs)")},
            {"const": "svg", "title": T("SVG (in mm)", "SVG (in mm)")},
            {"const": "beide", "title": T("DXF und SVG", "DXF and SVG")}]},
        "name": {"type": "string", "title": T("Dateiname", "File name"), "default": "Laser", "maxLength": 40, "x-solidcraft-section": S_OUT,
                 "description": T("„Laser“ ergibt Laser-Platte-1.dxf, Laser-Platte-2.dxf … oder bei einer Datei Laser.dxf",
                                  "\"Laser\" gives Laser-sheet-1.dxf, Laser-sheet-2.dxf … or Laser.dxf for one file")},
        "aufteilung": {"type": "string", "title": T("Dateien", "Files"), "default": "je_platte", "x-solidcraft-section": S_OUT, "oneOf": [
            {"const": "je_platte", "title": T("Eine Datei je Platte", "One file per sheet")},
            {"const": "eine", "title": T("Alle Platten nebeneinander in einer Datei", "All sheets side by side in one file")}]},
        "ebenen": {"type": "string", "title": T("Ebenen / Farben", "Layers / colours"), "default": "eine", "x-solidcraft-section": S_OUT, "oneOf": [
            {"const": "eine", "title": T("Alles auf einer Ebene (rot)", "Everything on one layer (red)")},
            {"const": "getrennt", "title": T("Außen OUTLINE (rot), innen CUT (blau)", "Outside OUTLINE (red), inside CUT (blue)")}]},
        "rahmen": {"type": "boolean", "title": T("Plattenrahmen mitschreiben", "Include the sheet frame"), "default": False,
                   "x-solidcraft-section": S_OUT,
                   "description": T("Auf eigener Ebene FRAME (grau), zum Ausrichten; nicht schneiden",
                                    "On its own layer FRAME (grey), for alignment; do not cut it")},
    }
    props.update(sheet_props(with_name=False))

    def single(fmt, label):
        # eine Datei mit allen Platten nebeneinander; Name und Ort im Speichern-Dialog
        own = {k: dict(v) for k, v in props.items() if k in ("ebenen", "rahmen")}
        own.update(sheet_props(with_name=False))
        return {
            "name": fmt,
            "kind": "exporter",
            "extensions": [fmt],
            "label": T("Laser-Platten", "Laser sheets"),
            "output": "file",
            "input_schema": {
                "type": "object", "title": T(f"Laser-Platten als {label}", f"Laser sheets as {label}"),
                "description": T(
                    f"Verteilt die Teile aller Laser-Layouts platzsparend auf Platten der angegebenen Größe und schreibt alle Platten "
                    f"nebeneinander in eine {label}-Datei in mm. Danach wählst du Dateiname und Ordner. Die Konturen sind schon kerf-kompensiert.",
                    f"Lays the parts of all laser layouts out on as few sheets of the given size as possible and writes all sheets "
                    f"side by side into one {label} file, in mm. Then you choose the file name and folder. The contours are already kerf-compensated."),
                "x-solidcraft-icon": "icons/laser-box.svg",
                "x-solidcraft-field-order": "declared",
                "x-solidcraft-sections": "collapsible",
                "properties": thinned(own),
            },
        }

    pid = "laser-box-export" if LANG == "de" else "laser-box-export-en"
    return pid, {
        "id": pid,
        "name": T("Laser-Box Export", "Laser-Box Export (English)"),
        "version": VERSION,
        "description": T(
            "Schreibt die Laser-Layouts der Laser-Box verteilt auf Platten deiner Größe als DXF oder SVG: Datei › Exportieren › Laser-Platten. Format, Dateiname und Ordner wählst du im Dialog.",
            "Writes the Laser-Box laser layouts, laid out on sheets of your size, as DXF or SVG: File › Export › Laser sheets. You choose the format, file name and folder in the dialog."),
        "min_host_version": "0.61.0",
        "updates": {"github": REPO},
        "capabilities": ["formats@0.2"],
        "runtime": {
            "module": "laser-box-export.wasm",
            "commands": ["document.inspect", "sketch.inspect"],
            "entries": [single("dxf", "DXF"), single("svg", "SVG"), {
                "name": "platten",
                "kind": "exporter",
                "extensions": ["zip"],
                "label": T("Laser-Platten, mehrere Dateien", "Laser sheets, several files"),
                "output": "files",
                "input_schema": {
                    "type": "object", "title": T("Laser-Platten exportieren", "Export laser sheets"),
                    "description": T(
                        "Verteilt die Teile aller Laser-Layouts platzsparend auf Platten der angegebenen Größe und schreibt sie in mm. "
                        "Danach wählst du einen leeren Ordner oder eine ZIP-Datei. Die Konturen sind schon kerf-kompensiert: in der Laser-Software keinen Ausgleich mehr einstellen.",
                        "Lays the parts of all laser layouts out on as few sheets of the given size as possible and writes them in mm. "
                        "Then you choose an empty folder or a ZIP file. The contours are already kerf-compensated: set no compensation in the laser software."),
                    "x-solidcraft-icon": "icons/laser-box.svg",
                    "x-solidcraft-field-order": "declared",
                    "x-solidcraft-sections": "collapsible",
                    "properties": thinned(props),
                },
            }],
            "limits": {"fuel": 20000000000, "memory_mib": 64, "deadline_ms": 30000, "host_calls": 64},
        },
    }


def build():
    S_DIM = T("Maße", "Size")
    S_MAT = T("Material & Zinken", "Material & fingers")
    S_DIV = T("Fächer", "Compartments")
    S_LID = T("Deckel & Extras", "Lid & extras")
    S_KERF = T("Kerftest", "Kerf test")
    S_OUT = T("Ausgabe", "Output")
    help_url = f"https://github.com/{REPO}" + T("/blob/main/README.de.md#kerftest", "#kerf-test")

    types = [
        ("geschlossen", T("Geschlossene Box", "Closed box")),
        ("offen", T("Offene Box / Schublade", "Open box / drawer")),
        ("schiebedeckel", T("Box mit Schiebedeckel", "Box with sliding lid")),
        ("scharnier", T("Box mit Scharnierdeckel", "Box with hinged lid")),
        ("kerftest", T("Kerftest (Prüfkamm + Messstreifen)", "Kerf test (test comb + measuring strip)")),
    ]

    props = {
        "typ": {"type": "string", "title": T("Was bauen?", "What to build?"), "default": "geschlossen",
                "oneOf": [{"const": c, "title": t, "x-solidcraft-swatch": f"pictures/{c}.png"} for c, t in types]},
        "name": {"type": "string", "title": "Name", "default": "Box", "maxLength": 40,
                 "description": T("Vorsilbe für Körper und Skizzen; ist sie schon vergeben, wird nummeriert.",
                                  "Prefix for bodies and sketches; numbered when already taken."),
                 "x-solidcraft-defaults": [{"when": only("kerftest"), "value": T("Kerftest", "Kerf test")}]},
        "breite": mm(T("Breite (X)", "Width (X)"), 100, 6, 2000, S_DIM, when=BOX),
        "tiefe": mm(T("Tiefe (Y)", "Depth (Y)"), 80, 6, 2000, S_DIM, when=BOX),
        "hoehe": mm(T("Höhe (Z)", "Height (Z)"), 60, 6, 2000, S_DIM, when=BOX),
        "aussenmasse": {"type": "boolean", "title": T("Maße sind Außenmaße", "Sizes are outer sizes"), "default": False,
                        "x-solidcraft-section": S_DIM,
                        "description": T("Aus: Breite, Tiefe und Höhe sind der nutzbare Innenraum (wie boxes.py).",
                                         "Off: width, depth and height are the usable inside (as in boxes.py)."),
                        "x-solidcraft-visible-when": BOX},
        "staerke": mm(T("Materialstärke", "Material thickness"), 3, 0.5, 20, S_MAT),
        "fingerbreite": mm(T("Fingerbreite", "Finger width"), 0, 0, 200, S_MAT,
                           T("0 = doppelte Materialstärke", "0 = twice the material thickness"), BOX),
        "kerf": mm(T("Schnittbreite (Kerf)", "Kerf (cut width)"), 0.2, 0, 1, S_MAT,
                   T("Breite der Laserfuge; mit dem Kerftest ermitteln. Nur das Laser-Layout wird um die halbe Fuge vergrößert, das 3D-Modell bleibt maßhaltig.",
                     "Width of the laser cut; find it with the kerf test. Only the laser layout grows by half of it, the 3D model keeps its exact size."), BOX),
        "faecher_x": {"type": "string", "title": T("Fächer in der Breite", "Compartments across the width"), "default": "",
                      "maxLength": 200, "x-solidcraft-section": S_DIV,
                      "description": T("Fachbreiten in mm, z. B. 40*3 oder 30:50:30. Leer = keine Teiler. Ersetzt die Breite.",
                                       "Compartment widths in mm, e.g. 40*3 or 30:50:30. Empty = no dividers. Replaces the width."),
                      "x-solidcraft-visible-when": BOX},
        "faecher_y": {"type": "string", "title": T("Fächer in der Tiefe", "Compartments across the depth"), "default": "",
                      "maxLength": 200, "x-solidcraft-section": S_DIV,
                      "description": T("Fachtiefen in mm, z. B. 25*4. Leer = keine Teiler. Ersetzt die Tiefe.",
                                       "Compartment depths in mm, e.g. 25*4. Empty = no dividers. Replaces the depth."),
                      "x-solidcraft-visible-when": BOX},
        "teilerhoehe": mm(T("Teilerhöhe", "Divider height"), 0, 0, 2000, S_DIV,
                          T("0 = so hoch wie möglich", "0 = as high as possible"), BOX),
        "griffloch": {"type": "boolean", "title": T("Griffloch", "Grip hole"), "default": False, "x-solidcraft-section": S_LID,
                      "description": T("Offene Box: in der Vorderwand. Schiebedeckel: im Deckel.",
                                       "Open box: in the front wall. Sliding lid: in the lid."),
                      "x-solidcraft-visible-when": only("offen", "schiebedeckel"),
                      "x-solidcraft-defaults": [{"when": only("schiebedeckel"), "value": True}]},
        "spiel": mm(T("Spiel", "Clearance"), 0.5, 0, 3, S_LID,
                    T("Luft zwischen Deckel und Schienen bzw. Box", "Play between the lid and the rails or the box"),
                    only("schiebedeckel", "scharnier")),
        "schienenhoehe": mm(T("Höhe untere Schiene", "Lower rail height"), 0, 0, 100, S_LID,
                            T("0 = doppelte Materialstärke", "0 = twice the material thickness"), only("schiebedeckel")),
        "stift": mm(T("Stiftdurchmesser", "Pin diameter"), 3, 1, 20, S_LID,
                    T("Rundstab, Filament, Schraube; gebohrt wird mit +0,2 mm", "Dowel, filament, screw; the hole is +0.2 mm"),
                    only("scharnier")),
        "deckelhoehe": mm(T("Deckelhöhe", "Lid height"), 0, 0, 500, S_LID,
                          T("Gesamthöhe des Deckels; 0 = automatisch (mind. 15 mm)", "Total height of the lid; 0 = automatic (at least 15 mm)"),
                          only("scharnier")),
        "kerf_von": mm(T("Kerf von", "Kerf from"), 0.0, 0, 1, S_KERF,
                       T("Kerf-Wert von Schlitz 1 (1 Loch darunter)", "Kerf value of slot 1 (1 hole below it)"), only("kerftest")),
        "kerf_bis": mm(T("Kerf bis", "Kerf to"), 0.3, 0, 1, S_KERF,
                       T("Kerf-Wert des letzten Schlitzes (meiste Löcher)", "Kerf value of the last slot (most holes)"), only("kerftest")),
        "kerf_schritt": mm(T("Schritt", "Step"), 0.05, 0.005, 1, S_KERF,
                           T("Kerf-Unterschied von Schlitz zu Schlitz; jedes Loch mehr = ein Schritt mehr. 2 bis 12 Schlitze",
                             "Kerf difference from slot to slot; each extra hole = one more step. 2 to 12 slots"), only("kerftest")),
        "messstreifen": {"type": "boolean", "title": T("Messstreifen (10 × 5 mm)", "Measuring strip (10 × 5 mm)"), "default": True,
                         "x-solidcraft-section": S_KERF,
                         "description": T("Stäbe zusammenschieben, Länge L messen: Kerf = (50 − L) / 10",
                                          "Push the bars together, measure the length L: kerf = (50 − L) / 10"),
                         "x-solidcraft-visible-when": only("kerftest")},
        "ausgabe": {"type": "string", "title": T("Erzeugen", "Create"), "default": "beides", "x-solidcraft-section": S_OUT, "oneOf": [
            {"const": "beides", "title": T("3D-Modell + Laser-Layout", "3D model + laser layout")},
            {"const": "3d", "title": T("Nur 3D-Modell", "3D model only")},
            {"const": "laser", "title": T("Nur Laser-Layout", "Laser layout only")}]},
        "plattenbreite": mm(T("Plattenbreite", "Sheet width"), 400, 20, 5000, S_OUT,
                            T("Breite des Materials, auf das das Layout verteilt wird", "Width of the sheet the layout is laid out on")),
        "abstand": mm(T("Abstand der Teile", "Gap between parts"), 3, 0, 50, S_OUT),
    }
    for key in ("kerf", "kerf_von", "kerf_bis", "kerf_schritt", "messstreifen"):
        props[key]["x-solidcraft-help"] = help_url

    desc = {
        "geschlossen": T("Rundum geschlossene Box mit Fingerzinken an allen Kanten.",
                         "Box closed on all sides, with finger joints on every edge."),
        "offen": T("Box ohne Deckel, z. B. Schublade oder Sortierkasten.",
                   "Box without a lid, e.g. a drawer or a sorting tray."),
        "schiebedeckel": T("Deckel gleitet zwischen eingeleimten Schienen und lässt sich nach vorn herausziehen.",
                           "The lid slides between glued-in rails and pulls out to the front."),
        "scharnier": T("Stülpdeckel mit Wangen außen, drehbar auf einem Stift hinter der Rückwand. Öffnet bis über 100°.",
                       "Overlapping lid with cheeks outside, turning on a pin behind the back wall. Opens beyond 100°."),
        "kerftest": T(
            "Ermittelt die Schnittbreite (Kerf) deines Lasers. So gehst du vor: Materialstärke messen und eintragen, "
            "das Laser-Layout ohne Kerf-Ausgleich in der Laser-Software schneiden. Der Prüfkamm hat oben Schlitze, "
            "jeder für einen anderen Kerf-Wert gezeichnet. Die kleinen Löcher darunter sind nur die Nummer des Schlitzes: "
            "1 Loch = Schlitz 1 = „Kerf von“, jedes weitere Loch = ein „Schritt“ mehr (Standard: 1 Loch 0,00 mm, 2 Löcher 0,05 mm … 7 Löcher 0,30 mm). "
            "Ein Reststück desselben Materials in die Schlitze stecken: Der Schlitz, in dem es mit leichtem Druck fest sitzt und nicht wackelt, "
            "nennt deinen Kerf. Messstreifen zur Gegenprobe: die 10 Stäbe dicht aneinanderlegen, Länge L messen, Kerf = (50 − L) / 10. "
            "Den Wert dann bei den Boxen unter „Schnittbreite (Kerf)“ eintragen.",
            "Finds the kerf (cut width) of your laser. How to: measure the material thickness and enter it, then cut the laser layout "
            "with kerf compensation in the laser software turned off. The test comb has slots along its top, each drawn for a different kerf value. "
            "The small holes below are only the slot's number: 1 hole = slot 1 = \"Kerf from\", each extra hole = one \"Step\" more "
            "(default: 1 hole 0.00 mm, 2 holes 0.05 mm … 7 holes 0.30 mm). Push an offcut of the same material into the slots: "
            "the slot where it holds with light pressure and does not wobble gives your kerf. Measuring strip as a cross-check: "
            "push the 10 bars together, measure the length L, kerf = (50 − L) / 10. Then enter the value in the boxes' \"Kerf (cut width)\" field."),
    }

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

    sections = {k: p.get("x-solidcraft-section") for k, p in props.items()}
    defs = {k: {kk: vv for kk, vv in p.items() if kk not in ("x-solidcraft-visible-when", "x-solidcraft-defaults", "x-solidcraft-section")}
            for k, p in props.items() if k != "typ"}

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
            if sections.get(key):
                f["x-solidcraft-section"] = sections[key]
            fields[key] = f
        first_sections(fields)
        return {
            "name": t,
            "effect": "edit",
            "model_group": False,
            "input_schema": {"type": "object", "title": title, "description": desc[t],
                             "x-solidcraft-icon": "icons/laser-box.svg",
                             "x-solidcraft-field-order": "declared",
                             "x-solidcraft-sections": "collapsible",
                             "x-solidcraft-submit-label": T("Erzeugen", "Create"),
                             "properties": fields},
        }

    chooser = {
        "name": "box",
        "effect": "edit",
        "input_schema": {"type": "object", "title": "Laser-Box",
                         "description": T("Wähle, was du bauen willst. Weiter öffnet die Einstellungen dazu.",
                                          "Choose what to build. Next opens its settings."),
                         "x-solidcraft-icon": "icons/laser-box.svg",
                         "x-solidcraft-preview": False,
                         "x-solidcraft-submit-label": T("Weiter", "Next"),
                         "properties": {"typ": props["typ"]},
                         "additionalProperties": True},
        "slots": [{"kind": "ribbon", "name": "Model", "label": "Laser-Box"}],
    }

    export = {
        "name": "platten",
        "effect": "edit",
        "input_schema": {
            "type": "object", "title": T("Laser-Platten anlegen", "Lay out laser sheets"),
            "description": T(
                "Verteilt die Teile der Laser-Layouts platzsparend auf Platten der angegebenen Größe und legt je Platte eine Skizze "
                "unter den Layouts an (Plattenrahmen als Hilfslinie). Dateien schreibt Datei › Exportieren › Laser-Platten "
                "(Plugin „Laser-Box Export“): dort wählst du Format, Name und Ordner.",
                "Lays the parts of the laser layouts out on as few sheets of the given size as possible and adds one sketch per sheet "
                "below the layouts (the sheet frame as construction geometry). Files are written by File › Export › Laser sheets "
                "(plugin \"Laser-Box Export\"), where you choose the format, name and folder."),
            "x-solidcraft-icon": "icons/laser-box.svg",
            "x-solidcraft-preview": False,
            "x-solidcraft-field-order": "declared",
            "x-solidcraft-sections": "collapsible",
            "x-solidcraft-submit-label": T("Anlegen", "Lay out"),
            "properties": thinned(sheet_props(with_name=True)),
        },
        "slots": [{"kind": "ribbon", "name": "Model", "label": T("Laser-Platten", "Laser sheets")}],
    }

    pid = "laser-box" if LANG == "de" else "laser-box-en"
    return pid, {
        "id": pid,
        "name": T("Laser-Box", "Laser-Box (English)"),
        "version": VERSION,
        "description": T(
            "Fingerzinken-Boxen für den Lasercutter nach dem Vorbild von boxes.py (geschlossen, offen, Schiebe- und Scharnierdeckel, mit Fächern) und ein Kerftest; als 3D-Modell und Laser-Layout.",
            "Finger-jointed boxes for the laser cutter, modelled on boxes.py (closed, open, sliding and hinged lid, with compartments) and a kerf test; as a 3D model and a laser layout."),
        "min_host_version": "0.61.0",
        "updates": {"github": REPO},
        "capabilities": ["commands@0.2", "storage@0.1", "forms@0.1"],
        "$defs": defs,
        "runtime": {
            "module": "laser-box.wasm",
            "data_format": 1,
            "commands": ["document.inspect", "inspect.measure", "storage.get", "storage.patch", "plugin.preview",
                         "sketch.line", "sketch.circle.center",
                         "sketch.create", "sketch.insert_svg", "sketch.finish", "solid.extrude",
                         "sketch.inspect", "sketch.insert_dxf", "sketch.construction", "timeline.delete"],
            "entries": [chooser] + [type_entry(t, title) for t, title in types] + [export],
            "permissions": {"command_groups": ["file"]},
            "limits": {"fuel": 20000000000, "memory_mib": 64, "deadline_ms": 30000, "host_calls": 256},
        },
    }


def first_sections(props, defs=None):
    """SolidCraft zeichnet die Überschrift über jedem Feld, das x-solidcraft-section trägt.
    Deshalb bleibt sie nur am ersten Feld eines Abschnitts (in der deklarierten Reihenfolge)."""
    last = None
    for key, p in props.items():
        sec = p.get("x-solidcraft-section")
        if sec is None and "$ref" in p and defs is not None:
            sec = defs[p["$ref"].split("/")[-1]].get("x-solidcraft-section")
        if sec is None:
            # ein Feld ohne Abschnitt (z. B. Name oben) beendet nichts
            continue
        if sec == last:
            p.pop("x-solidcraft-section", None)
            if "$ref" in p:
                p["x-solidcraft-section"] = None  # Platzhalter, unten entfernt
        else:
            p["x-solidcraft-section"] = sec
        last = sec
    for p in props.values():
        if p.get("x-solidcraft-section", "") is None:
            del p["x-solidcraft-section"]


def write(lang):
    global LANG
    LANG = lang
    for pid, manifest in (build(), build_exporter()):
        folder = os.path.join(HERE, pid)
        os.makedirs(folder, exist_ok=True)
        out = os.path.join(folder, "plugin.json")
        json.dump(manifest, open(out, "w"), ensure_ascii=False, separators=(",", ":"))
        print(pid, len(open(out, "rb").read()), "bytes")


if __name__ == "__main__":
    which = sys.argv[1] if len(sys.argv) > 1 else "all"
    for lang in (["de", "en"] if which == "all" else [which]):
        write(lang)

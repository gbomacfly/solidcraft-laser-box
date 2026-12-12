"""Writes plugin.json for both packages: laser-box (German) and laser-box-en (English).

SolidCraft has no translation fields for plugin manifests and does not tell plugins the app
language, so each language is its own package. Usage: python3 gen_manifest.py [de|en|all]
"""
import json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
VERSION = "0.9.0"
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


SHEETS = [("a5", "DIN A5 (210 × 148)"), ("a4", "DIN A4 (297 × 210)"), ("a3", "DIN A3 (420 × 297)"),
          ("a2", "DIN A2 (594 × 420)"), ("a1", "DIN A1 (841 × 594)"), ("300x200", "300 × 200"),
          ("400x300", "400 × 300"), ("600x400", "600 × 400"), ("600x300", "600 × 300")]
FREE = {"field": "plattenformat", "eq": "frei"}


def sheet_format(section, default="frei"):
    return {"type": "string", "title": T("Plattenformat", "Sheet size"), "default": default, "x-solidcraft-section": section,
            "description": T("Vorlage oder frei; Maße in mm, quer", "A preset or free; sizes in mm, landscape"),
            "oneOf": [{"const": "frei", "title": T("Frei (Maße eingeben)", "Free (enter the size)")}]
                     + [{"const": c, "title": t} for c, t in SHEETS]}


def sheet_props(with_name):
    S_SHEET = T("Platte", "Sheet")
    S_LAY = T("Layouts", "Layouts")
    props = {}
    if with_name:
        props["name"] = {"type": "string", "title": "Name", "default": "Laser", "maxLength": 40,
                         "description": T("„Laser“ ergibt die Skizzen „Laser Platte 1 …“; gleichnamige alte Platten werden ersetzt.",
                                          "\"Laser\" gives the sketches \"Laser sheet 1 …\"; old sheets of that name are replaced.")}
    props.update({
        "plattenformat": sheet_format(S_SHEET),
        "plattenbreite": mm(T("Plattenbreite", "Sheet width"), 400, 20, 5000, S_SHEET, when=FREE),
        "plattenhoehe": mm(T("Plattenhöhe", "Sheet height"), 300, 20, 5000, S_SHEET, when=FREE),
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
            {"const": "getrennt", "title": T("Außen OUTLINE (rot), innen CUT (blau), Markierungen MARK (grün)", "Outside OUTLINE (red), inside CUT (blue), markings MARK (green)")}]},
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
            "model_group": False,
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
                "model_group": False,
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

    S_EXT = T("Bauart", "Design")
    S_CUT = T("Ausschnitte", "Cutouts")
    types = [
        ("geschlossen", T("Geschlossene Box", "Closed box")),
        ("offen", T("Offene Box / Schublade", "Open box / drawer")),
        ("schiebedeckel", T("Box mit Schiebedeckel", "Box with sliding lid")),
        ("scharnier", T("Box mit Scharnierdeckel", "Box with hinged lid")),
        ("stuelp", T("Box mit Stülpdeckel", "Box with slip-over lid")),
        ("sockel", T("Box auf Sockelplatte", "Box on a base plate")),
        ("kiste", T("Kiste mit Griffen", "Crate with handles")),
        ("trennschale", T("Schale mit Trennwänden", "Tray with removable dividers")),
        ("einsatz", T("Fach-Einsatz für Schubladen", "Drawer insert")),
        ("winkel", T("Winkel / Buchstütze", "Corner / bookend")),
        ("schraeg", T("Box mit schräger Oberkante", "Box with sloped top")),
        ("gehaeuse", T("Elektronikgehäuse (verschraubt)", "Electronics enclosure (screwed)")),
        ("rack", T("Rack-Gehäuse 10″ / 19″", "Rack enclosure 10″ / 19″")),
        ("pirack", T("Rack für Raspberry Pi & Co.", "Rack for Raspberry Pi & co.")),
        ("gridfinity", T("Gridfinity-Grundplatte", "Gridfinity base plate")),
        ("flexbox", T("Flexbox mit Flex-Deckel", "Flex box with flex lid")),
        ("rundbox", T("Box mit runden Ecken (Flex)", "Box with rounded corners (flex)")),
        ("dose", T("Runde Dose (Flex)", "Round tin (flex)")),
        ("vieleck", T("Vieleck-Box (Flex)", "Polygon box (flex)")),
        ("herz", T("Herz-Box (Flex)", "Heart box (flex)")),
        ("sarg", T("Sarg-Box (Flex)", "Coffin box (flex)")),
        ("rollladen", T("Rollladenbox", "Shutter box")),
        ("rampenschale", T("Kleinteile-Schale mit Rampen", "Small parts tray with ramps")),
        ("faecherregal", T("Fächerregal mit schrägen Fronten", "Bin shelf with sloped fronts")),
        ("kerftest", T("Kerftest (Prüfkamm + Messstreifen)", "Kerf test (test comb + measuring strip)")),
    ]
    WALLED = ["geschlossen", "offen", "schiebedeckel", "scharnier", "stuelp", "sockel", "kiste", "trennschale", "winkel", "schraeg", "gehaeuse", "rack"]
    DIVX = ["geschlossen", "offen", "schiebedeckel", "scharnier", "stuelp", "sockel", "kiste", "einsatz", "winkel", "schraeg", "gehaeuse", "rack",
            "rampenschale", "faecherregal"]
    DIVY = [k for k in DIVX if k not in ("winkel", "faecherregal")] + ["trennschale"]
    DIVH = [k for k in DIVX if k != "faecherregal"]
    NO_SIZE = ["kerftest", "rack", "pirack", "gridfinity"]
    FLEX = ["rundbox", "dose", "vieleck", "herz", "sarg"]
    KAPSEL = {"field": "bauform", "eq": "kapsel"}
    NICHT_KAPSEL = {"field": "bauform", "in": ["frontplatte", "klappe", "rundum", "doppeltuer"]}
    S_FLEX = T("Lebendscharnier", "Living hinge")

    def integer(title, default, minimum, maximum, section, desc=None, when=None):
        d = {"type": "integer", "title": title, "default": default, "minimum": minimum, "maximum": maximum,
             "x-solidcraft-section": section, "description": desc, "x-solidcraft-visible-when": when}
        return {k: v for k, v in d.items() if v is not None}

    def flag(title, default, section, desc, when):
        d = {"type": "boolean", "title": title, "default": default, "x-solidcraft-section": section, "description": desc, "x-solidcraft-visible-when": when}
        return {k: v for k, v in d.items() if v is not None}

    def choice(title, default, section, options, when):
        return {"type": "string", "title": title, "default": default, "x-solidcraft-section": section,
                "oneOf": [{"const": c, "title": t} for c, t in options], "x-solidcraft-visible-when": when}

    def notin(*types):
        return {"not": {"field": "typ", "in": list(types)}}

    props = {
        "typ": {"type": "string", "title": T("Was bauen?", "What to build?"), "default": "geschlossen",
                "oneOf": [{"const": c, "title": t, "x-solidcraft-swatch": f"pictures/{c}.png"} for c, t in types]},
        "name": {"type": "string", "title": "Name", "default": "Box", "maxLength": 40,
                 "description": T("Vorsilbe für Körper und Skizzen; ist sie schon vergeben, wird nummeriert.",
                                  "Prefix for bodies and sketches; numbered when already taken."),
                 "x-solidcraft-defaults": [
                     {"when": only("kerftest"), "value": T("Kerftest", "Kerf test")},
                     {"when": only("gridfinity"), "value": "Gridfinity"},
                     {"when": only("rack"), "value": "Rack"},
                     {"when": only("pirack"), "value": T("SBC-Rack", "SBC rack")},
                     {"when": only("einsatz"), "value": T("Einsatz", "Insert")},
                     {"when": only("gehaeuse"), "value": T("Gehäuse", "Enclosure")},
                     {"when": only("dose"), "value": T("Dose", "Tin")},
                     {"when": only("flexbox"), "value": "Flexbox"},
                     {"when": only("herz"), "value": T("Herz", "Heart")},
                     {"when": only("sarg"), "value": T("Sarg", "Coffin")},
                     {"when": only("rollladen"), "value": T("Rollladenbox", "Shutter box")},
                     {"when": only("rampenschale"), "value": T("Schale", "Tray")},
                     {"when": only("faecherregal"), "value": T("Regal", "Bins")}]},
        "bauform": choice(T("Bauform", "Design"), "frontplatte", S_DIM, [
            ("frontplatte", T("Oben rund, Deckel bis zur Frontplatte (FlexBox2)", "Rounded top, lid down to the front panel (FlexBox2)")),
            ("klappe", T("Oben rund, ganze Front klappt auf (FlexBox4)", "Rounded top, the whole front opens (FlexBox4)")),
            ("rundum", T("Alle Ecken rund, ohne Boden (FlexBox)", "All corners round, no bottom plate (FlexBox)")),
            ("kapsel", T("Kapsel aus zwei Bögen (FlexBox5)", "Capsule of two arcs (FlexBox5)")),
            ("doppeltuer", T("Zwei Flex-Türen vorn (DoubleFlexDoorBox)", "Two flex doors at the front (DoubleFlexDoorBox)"))], only("flexbox")),
        "breite": dict(mm(T("Breite (X)", "Width (X)"), 100, 6, 2000, S_DIM, when=notin(*NO_SIZE, "dose", "vieleck")),
                       **{"x-solidcraft-defaults": [{"when": only("herz"), "value": 120}, {"when": only("sarg"), "value": 80}]}),
        "reihen": {"type": "string", "title": T("Reihen", "Rows"), "default": "60*3", "maxLength": 200, "x-solidcraft-section": S_DIM,
                   "description": T("Fachhöhen von unten nach oben in mm, z. B. 60*3 oder 80:60:40. Ergibt die Höhe.",
                                    "Bin heights from bottom to top in mm, e.g. 60*3 or 80:60:40. Gives the height."),
                   "x-solidcraft-visible-when": only("faecherregal")},
        "tiefe": dict(mm(T("Tiefe (Y)", "Depth (Y)"), 80, 6, 2000, S_DIM, when=notin("kerftest", "pirack", "gridfinity", "dose", "vieleck", "herz")),
                      **{"x-solidcraft-defaults": [{"when": only("sarg"), "value": 180}, {"when": only("rollladen"), "value": 150},
                                                   {"when": only("flexbox"), "value": 100}]}),
        "durchmesser": dict(mm(T("Durchmesser", "Diameter"), 80, 30, 2000, S_DIM,
                               T("Dose: innen. Vieleck: Kreis durch die Ecken (vor dem Verrunden).", "Tin: inside. Polygon: circle through the corners (before rounding)."),
                               only("dose", "vieleck")),
                            **{"x-solidcraft-defaults": [{"when": only("vieleck"), "value": 120}]}),
        "hoehe": dict(mm(T("Höhe (Z)", "Height (Z)"), 60, 6, 2000, S_DIM, when=notin(*NO_SIZE, "schraeg", "faecherregal")),
                      **{"x-solidcraft-defaults": [{"when": only("rollladen"), "value": 90}, {"when": only("flexbox"), "value": 80}],
                         "rt_rules": [(only("flexbox"), NICHT_KAPSEL)]}),
        "durchmesser_hinten": dict(mm(T("Durchmesser hinten", "Back diameter"), 60, 12, 2000, S_DIM,
                                      T("Kapsel: Bogen hinten, um den der Deckel aufklappt", "Capsule: back arc the lid opens around"), only("flexbox")),
                                   rt_rules=[(only("flexbox"), KAPSEL)]),
        "durchmesser_vorn": dict(mm(T("Durchmesser vorn", "Front diameter"), 0, 0, 2000, S_DIM,
                                    T("Kapsel: 0 = wie hinten", "Capsule: 0 = same as the back"), only("flexbox")),
                                 rt_rules=[(only("flexbox"), KAPSEL)]),
        "eckhoehen": {"type": "string", "title": T("Eckhöhen", "Corner heights"), "default": "60, 60, 30, 30", "maxLength": 80,
                      "x-solidcraft-section": S_DIM,
                      "description": T("Innenhöhen in mm: vorne links, vorne rechts, hinten rechts, hinten links",
                                       "Inner heights in mm: front left, front right, back right, back left"),
                      "x-solidcraft-visible-when": only("schraeg")},
        "aussenmasse": flag(T("Maße sind Außenmaße", "Sizes are outer sizes"), False, S_DIM,
                            T("Ein: das ganze Teil passt genau in Breite × Tiefe × Höhe (mit Wänden, Deckel, Lagerauge, Grundplatte). Aus: die Maße sind der nutzbare Innenraum (wie boxes.py).",
                              "On: the whole part fits exactly into width × depth × height (with walls, lid, hinge lugs, base plate). Off: the sizes are the usable inside (as in boxes.py)."),
                            notin(*NO_SIZE, "einsatz", "vieleck")),
        "staerke": mm(T("Materialstärke", "Material thickness"), 3, 0.5, 20, S_MAT),
        "fingerbreite": mm(T("Fingerbreite", "Finger width"), 0, 0, 200, S_MAT,
                           T("0 = doppelte Materialstärke. Runde Flex-Boxen: Breite der Laschen.", "0 = twice the material thickness. Round flex boxes: width of the tabs."), notin("kerftest", "gridfinity", "rollladen")),
        "kerf": mm(T("Schnittbreite (Kerf)", "Kerf (cut width)"), 0.2, 0, 1, S_MAT,
                   T("Breite der Laserfuge; mit dem Kerftest ermitteln. Nur das Laser-Layout wird um die halbe Fuge vergrößert, das 3D-Modell bleibt maßhaltig.",
                     "Width of the laser cut; find it with the kerf test. Only the laser layout grows by half of it, the 3D model keeps its exact size."), BOX),
        "faecher_x": {"type": "string", "title": T("Fächer in der Breite", "Compartments across the width"), "default": "",
                      "maxLength": 200, "x-solidcraft-section": S_DIV,
                      "description": T("Fachbreiten in mm, z. B. 40*3 oder 30:50:30. Leer = keine Teiler. Ersetzt die Breite.",
                                       "Compartment widths in mm, e.g. 40*3 or 30:50:30. Empty = no dividers. Replaces the width."),
                      "x-solidcraft-visible-when": only(*DIVX),
                      "x-solidcraft-defaults": [{"when": only("einsatz"), "value": "40*3"}]},
        "faecher_y": {"type": "string", "title": T("Fächer in der Tiefe", "Compartments across the depth"), "default": "",
                      "maxLength": 200, "x-solidcraft-section": S_DIV,
                      "description": T("Fachtiefen in mm, z. B. 25*4. Leer = keine Teiler. Ersetzt die Tiefe. Bei der Schale mit Trennwänden: die Abstände der Trennwände.",
                                       "Compartment depths in mm, e.g. 25*4. Empty = no dividers. Replaces the depth. For the tray with dividers: the divider spacing."),
                      "x-solidcraft-visible-when": only(*DIVY),
                      "x-solidcraft-defaults": [{"when": only("einsatz"), "value": "30*2"}, {"when": only("trennschale"), "value": "30*3"}]},
        "teilerhoehe": mm(T("Teilerhöhe", "Divider height"), 0, 0, 2000, S_DIV,
                          T("0 = so hoch wie möglich", "0 = as high as possible"), only(*DIVH)),
        "griffloch": {"type": "boolean", "title": T("Griffloch", "Grip hole"), "default": False, "x-solidcraft-section": S_LID,
                      "description": T("Offene Box: in der Vorderwand. Schiebedeckel: im Deckel.",
                                       "Open box: in the front wall. Sliding lid: in the lid."),
                      "x-solidcraft-visible-when": only("offen", "schiebedeckel"),
                      "x-solidcraft-defaults": [{"when": only("schiebedeckel"), "value": True}]},
        "deckel": choice(T("Deckel", "Lid"), "abnehmbar", S_LID,
                         [("abnehmbar", T("Aufgelegt, abnehmbar", "Loose, removable")), ("fest", T("Fest, mit Laschen", "Fixed, with tabs")),
                          ("keiner", T("Ohne Deckel", "No lid"))], only(*FLEX)),
        "spiel": mm(T("Spiel", "Clearance"), 0.5, 0, 3, S_LID,
                    T("Luft zwischen Deckel und Box, Schienen oder Trennwand", "Play between the lid and the box, the rails or a divider"),
                    only("schiebedeckel", "scharnier", "stuelp", "trennschale", "rollladen", *FLEX)),
        "schienenhoehe": mm(T("Höhe untere Schiene", "Lower rail height"), 0, 0, 100, S_LID,
                            T("0 = doppelte Materialstärke", "0 = twice the material thickness"), only("schiebedeckel")),
        "stift": mm(T("Stiftdurchmesser", "Pin diameter"), 3, 1, 20, S_LID,
                    T("Rundstab, Filament, Schraube; gebohrt wird mit +0,2 mm. Höchstens 3 × Materialstärke + 10 mm.", "Dowel, filament, screw; the hole is +0.2 mm. At most 3 × the material thickness + 10 mm."),
                    only("scharnier")),
        "deckelhoehe": mm(T("Deckelhöhe", "Lid height"), 0, 0, 500, S_LID,
                          T("Gesamthöhe des Deckels; 0 = automatisch", "Total height of the lid; 0 = automatic"),
                          only("scharnier", "stuelp")),
        "ueberstand": mm(T("Überstand der Grundplatte", "Base plate overhang"), 10, 0, 200, S_EXT,
                         T("So weit steht die Grundplatte rundum über", "How far the base plate sticks out all round"), only("sockel")),
        "griffe": flag(T("Griffe in den Seitenwänden", "Handles in the side walls"), True, S_EXT, None, only("kiste")),
        "seitenwaende": flag(T("Seitenwände", "Side walls"), True, S_EXT,
                             T("Aus: nur Boden und Rückwand", "Off: only the bottom and back wall"), only("winkel")),
        "rackbreite": choice(T("Rack", "Rack"), "19", S_EXT, [("19", "19″"), ("10", "10″")], only("rack")),
        "einheiten": integer(T("Höheneinheiten (HE)", "Rack units (U)"), 1, 1, 12, S_EXT, None, only("rack")),
        "board": choice("Board", "pi", S_EXT, [("pi", T("Raspberry Pi 3/4/5 (85 × 56)", "Raspberry Pi 3/4/5 (85 × 56)")),
                                                ("pizero", T("Raspberry Pi Zero (65 × 30)", "Raspberry Pi Zero (65 × 30)"))], only("pirack")),
        "etagen": integer(T("Etagen", "Levels"), 3, 1, 12, S_EXT, None, only("pirack")),
        "etagenabstand": mm(T("Etagenabstand", "Level spacing"), 30, 18, 200, S_EXT,
                            T("Von Etage zu Etage; Platz für Board, Abstandshalter und Kühlkörper", "Level to level; room for the board, standoffs and heat sink"), only("pirack")),
        "schraube": choice(T("Schraube", "Screw"), "m3", S_EXT, [("m2.5", "M2.5"), ("m3", "M3"), ("m4", "M4"), ("m5", "M5")], only("gehaeuse")),
        "schraubenlaenge": mm(T("Schraubenlänge", "Screw length"), 12, 6, 60, S_EXT,
                              T("Länge unter dem Kopf; die Mutter sitzt in einem T-Schlitz der Wand", "Length under the head; the nut sits in a T-slot of the wall"), only("gehaeuse")),
        "befestigung": flag(T("Befestigungslöcher im Boden", "Mounting holes in the bottom"), False, S_EXT, None, only("gehaeuse")),
        "raster_x": integer(T("Felder in der Breite", "Cells across"), 3, 1, 20, S_EXT, T("je 42 mm", "42 mm each"), only("gridfinity")),
        "raster_y": integer(T("Felder in der Tiefe", "Cells deep"), 2, 1, 20, S_EXT, T("je 42 mm", "42 mm each"), only("gridfinity")),
        "oeffnung": mm(T("Öffnung je Feld", "Opening per cell"), 38, 30, 41, S_EXT,
                       T("Quadratische Öffnung für die Füße der Bins", "Square opening for the feet of the bins"), only("gridfinity")),
        "bodenplatte": flag(T("Bodenplatte darunter", "Base plate underneath"), True, S_EXT, None, only("gridfinity")),
        "magnete": flag(T("Magnetlöcher (6 × 2 mm)", "Magnet holes (6 × 2 mm)"), False, S_EXT,
                        T("Vier Löcher je Feld in der Bodenplatte", "Four holes per cell in the base plate"), only("gridfinity")),
        "ecken": integer(T("Ecken", "Corners"), 6, 3, 12, S_EXT, None, only("vieleck")),
        "riegel": mm(T("Riegellänge", "Latch length"), 0, 0, 200, S_EXT,
                     T("Länge der Riegelzone am Deckelende; die Nase am Seitenteil ist halb so lang. 0 = 8 × Materialstärke.",
                       "Length of the latch zone at the end of the lid; the nose on the side part is half as long. 0 = 8 × the thickness."), only("flexbox")),
        "eckenradius": dict(mm(T("Eckenradius", "Corner radius"), 15, 0, 500, S_EXT,
                               T("Biegeradius der Ecken, mindestens 2 × Materialstärke. Beim Herz: Rundung der Spitze.",
                                 "Bend radius of the corners, at least 2 × the thickness. For the heart: rounding of the tip."),
                               only("flexbox", "rundbox", "vieleck", "herz", "sarg", "rollladen")),
                            rt_rules=[(only("flexbox"), NICHT_KAPSEL)],
                            **{"x-solidcraft-defaults": [{"when": only("herz"), "value": 10}, {"when": only("vieleck"), "value": 10},
                                                         {"when": only("sarg"), "value": 8}, {"when": only("rollladen"), "value": 40}]}),
        "fronthoehe": mm(T("Fronthöhe", "Front height"), 0, 0, 2000, S_EXT,
                         T("Höhe der festen Front unter dem Rollladen; 0 = ein Drittel der Höhe", "Height of the fixed front below the shutter; 0 = a third of the height"),
                         only("rollladen")),
        "rampen": choice(T("Rampen", "Ramps"), "vorne", S_EXT, [("vorne", T("Vorn in jedem Fach", "At the front of each compartment")),
                                                                  ("hinten", T("Hinten in jedem Fach", "At the back of each compartment")),
                                                                  ("beide", T("Vorn und hinten", "Front and back"))], only("rampenschale")),
        "rampenwinkel": dict(integer(T("Winkel", "Angle"), 45, 0, 75, S_EXT,
                                     T("Rampenschale: Neigung der Rampen (15–75°). Fächerregal: Neigung der Fronten nach vorn (0–45°).",
                                       "Ramp tray: slope of the ramps (15–75°). Bin shelf: forward tilt of the fronts (0–45°)."),
                                     only("rampenschale", "faecherregal")),
                             **{"x-solidcraft-defaults": [{"when": only("faecherregal"), "value": 20}]}),
        "rampenhoehe": mm(T("Rampen- / Fronthöhe", "Ramp / front height"), 0, 0, 2000, S_EXT,
                          T("0 = automatisch (Rampe: halbe Höhe, Front: gut ein Drittel der Reihe)", "0 = automatic (ramp: half the height, front: a third of the row)"),
                          only("rampenschale", "faecherregal")),
        "eckenform": choice(T("Ecken", "Corners"), "rund", S_EXT, [("rund", T("Rund", "Round")), ("schraeg", T("Abgeschrägt", "Chamfered"))], only("rundbox")),
        "flex_abstand": mm(T("Abstand der Schlitzreihen", "Slit row spacing"), 1.5, 0.5, 10, S_FLEX,
                           T("Kleiner = biegsamer. Für 3-mm-Sperrholz etwa 1,5 mm.", "Smaller = more flexible. About 1.5 mm for 3 mm plywood."), only(*FLEX, "flexbox", "rollladen")),
        "flex_steg": mm(T("Stegbreite", "Bridge width"), 3, 1, 20, S_FLEX,
                        T("Ungeschnittenes Stück zwischen zwei Schlitzen", "Uncut length between two slits"), only(*FLEX, "flexbox", "rollladen")),
        "wandteile": integer(T("Wandstücke", "Wall pieces"), 0, 0, 12, S_FLEX,
                             T("0 = automatisch: mindestens 2, je Stück höchstens etwa 38 cm (passt auf A3)", "0 = automatic: at least 2, each at most about 38 cm (fits A3)"), only(*FLEX)),
        "kerf_von": mm(T("Kerf von", "Kerf from"), 0.0, 0, 1, S_KERF,
                       T("Kerf-Wert des ersten Schlitzes (links)", "Kerf value of the first slot (left)"), only("kerftest")),
        "kerf_bis": mm(T("Kerf bis", "Kerf to"), 0.3, 0, 1, S_KERF,
                       T("Kerf-Wert des letzten Schlitzes (rechts)", "Kerf value of the last slot (right)"), only("kerftest")),
        "kerf_schritt": mm(T("Schritt", "Step"), 0.05, 0.005, 1, S_KERF,
                           T("Kerf-Unterschied von Schlitz zu Schlitz; 2 bis 12 Schlitze", "Kerf difference from slot to slot; 2 to 12 slots"), only("kerftest")),
        "messstreifen": {"type": "boolean", "title": T("Messstreifen (10 × 5 mm)", "Measuring strip (10 × 5 mm)"), "default": True,
                         "x-solidcraft-section": S_KERF,
                         "description": T("Stäbe zusammenschieben, Länge L messen: Kerf = (50 − L) / 10",
                                          "Push the bars together, measure the length L: kerf = (50 − L) / 10"),
                         "x-solidcraft-visible-when": only("kerftest")},
        "ausschnitte": {"type": "string", "title": T("Ausschnitte", "Cutouts"), "default": "", "maxLength": 500,
                        "x-solidcraft-section": S_CUT,
                        "description": T("Mehrere mit ; trennen. Wand: vorne, hinten, links, rechts, deckel, boden. Art: rund Ø, rechteck BxH, luefter 25–140, nema 17/23. "
                                         "Optional @ x,y = Versatz von der Wandmitte, von außen gesehen. Beispiel: hinten luefter 80; vorne rund 12 @ -30,0",
                                         "Separate several with ;. Wall: front, back, left, right, top, bottom. Kind: round Ø, rect WxH, fan 25–140, nema 17/23. "
                                         "Optional @ x,y = offset from the wall centre, seen from outside. Example: back fan 80; front round 12 @ -30,0"),
                        "x-solidcraft-visible-when": only(*WALLED)},
        "ausgabe": {"type": "string", "title": T("Erzeugen", "Create"), "default": "beides", "x-solidcraft-section": S_OUT, "oneOf": [
            {"const": "beides", "title": T("3D-Modell + Laser-Layout", "3D model + laser layout")},
            {"const": "3d", "title": T("Nur 3D-Modell", "3D model only")},
            {"const": "laser", "title": T("Nur Laser-Layout", "Laser layout only")}]},
        "plattenformat": sheet_format(S_OUT),
        "plattenbreite": dict(mm(T("Plattenbreite", "Sheet width"), 400, 20, 5000, S_OUT,
                            T("Breite des Materials, auf das das Layout verteilt wird", "Width of the sheet the layout is laid out on")), rt_when=FREE),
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
        "scharnier": T("Stülpdeckel mit Wangen außen, drehbar auf einem Stift hinter der Rückwand. Im 3D-Modell sind Korpus und Deckel Komponenten mit einem Drehgelenk bis zum echten Anschlag.",
                       "Overlapping lid with cheeks outside, turning on a pin behind the back wall. In the 3D model body and lid are components joined by a revolute joint up to the real stop."),
        "stuelp": T("Offener Unterteil und ein etwas größerer, kopfstehender Deckel-Kasten, der darübergestülpt wird.",
                    "An open bottom part and a slightly larger, upside-down lid box that slips over it."),
        "sockel": T("Geschlossene Box auf einer überstehenden Grundplatte; die Wände stehen mit Zapfen in Schlitzen.",
                    "Closed box on an overhanging base plate; the walls stand in slots with tabs."),
        "kiste": T("Offene Kiste mit Griffen in den Seitenwänden.", "Open crate with handles in the side walls."),
        "trennschale": T("Offene Schale; die Trennwände stecken von oben in Kerben der Seitenwände und lassen sich herausnehmen.",
                         "Open tray; the dividers drop into notches in the side walls from above and can be taken out."),
        "einsatz": T("Nur das Fachgitter ohne Boden und Außenwände, für vorhandene Schubladen. Breite und Tiefe = Innenmaß der Schublade.",
                     "Only the compartment grid without floor or outer walls, for existing drawers. Width and depth = the drawer's inner size."),
        "winkel": T("Boden und Rückwand, wahlweise mit Seitenwänden: Buchstütze, Regalecke oder Winkel für Spannvorrichtungen.",
                    "Bottom and back wall, optionally with side walls: bookend, shelf corner or square for jigs."),
        "schraeg": T("Offene Box mit unterschiedlich hohen Ecken, z. B. für Stifte oder als Ablage.",
                     "Open box with corners of different heights, e.g. for pens or as a tray."),
        "gehaeuse": T("Gehäuse mit aufgeschraubtem Deckel: Muttern sitzen in T-Schlitzen der Wände, die Schrauben gehen durch den Deckel.",
                      "Enclosure with a screwed-on lid: nuts sit in T-slots of the walls, the screws go through the lid."),
        "rack": T("Gehäuse für 10″- oder 19″-Racks: Frontplatte mit Rack-Ohren und Langlöchern, das Gehäuse dahinter passt zwischen die Schienen.",
                  "Enclosure for 10″ or 19″ racks: a front panel with rack ears and slots; the housing behind it fits between the rails."),
        "pirack": T("Offenes Rack mit Etagen für Einplatinencomputer; jede Etage hat das Lochbild des Boards.",
                    "Open rack with levels for single-board computers; each level has the board's hole pattern."),
        "gridfinity": T("Gridfinity-Grundplatte (42-mm-Raster) aus Holz für 3D-gedruckte Bins: Rasterplatte mit Öffnungen, darunter eine Bodenplatte.",
                        "Gridfinity base plate (42 mm grid) in wood for 3D-printed bins: a grid plate with openings and a base plate below."),
        "flexbox": T("Flexbox wie bei boxes.py: zwei Seitenteile mit dem Profil der Box, darum ein Streifen mit Lebendscharnier, der mit Fingerzinken an den Seiten sitzt. "
                     "Der nicht verzahnte Teil des Streifens ist der Deckel: Er klappt über den Flex-Bogen auf und rastet mit einem Riegel ein.",
                     "Flex box as in boxes.py: two side parts with the box profile and around them a strip with a living hinge, joined to the sides with finger joints. "
                     "The part of the strip without fingers is the lid: it opens by bending at the flex arc and clicks shut with a latch."),
        "rundbox": T("Box mit gebogener Wand (wie boxes.py RoundedBox): runde oder abgeschrägte senkrechte Ecken über Lebendscharniere. Die Wand greift mit Laschen in Boden und Deckel.",
                     "Box with a bent wall (like boxes.py RoundedBox): round or chamfered vertical corners via living hinges. The wall's tabs sit in the bottom and lid."),
        "dose": T("Runde Dose; die ganze Wand ist Lebendscharnier.", "Round tin; the whole wall is a living hinge."),
        "vieleck": T("Regelmäßiges Vieleck (3 bis 12 Ecken) mit gebogenen Ecken.", "Regular polygon (3 to 12 corners) with bent corners."),
        "herz": T("Herzförmige Box; die Wand biegt sich um die Bögen und in die Kerbe.", "Heart-shaped box; the wall bends around the lobes and into the notch."),
        "sarg": T("Sechseckige Sargform mit gebogenen Ecken.", "Hexagonal coffin shape with bent corners."),
        "rollladen": T("Box, deren Deckel ein biegsamer Rollladen ist: Er läuft in einer Nut der doppelten Seitenwände über die runde Vorderkante und schiebt sich nach hinten weg.",
                       "Box whose lid is a flexible shutter: it runs in a groove of the double side walls over the rounded front edge and slides away to the back."),
        "rampenschale": T("Offene Schale mit Fächern; eine schräge Rampe in jedem Fach lässt Schrauben und Spielsteine leicht herausschieben.",
                          "Open tray with compartments; a sloped ramp in each compartment lets you slide out screws and game pieces easily."),
        "faecherregal": T("Aufrecht stehendes Regal aus Fächern, jedes mit einer schräg nach vorn geneigten Front, damit nichts herausfällt.",
                          "Upright shelf of bins, each with a forward-tilted front so nothing falls out."),
        "kerftest": T(
            "Ermittelt die Schnittbreite (Kerf) deines Lasers. Materialstärke messen und eintragen, das Laser-Layout ohne Kerf-Ausgleich "
            "in der Laser-Software schneiden. Der Prüfkamm hat oben Schlitze, jeder für einen anderen Kerf-Wert gezeichnet; darunter steht "
            "jeweils der Wert, genau so, wie du ihn später im Feld „Schnittbreite (Kerf)“ einträgst. Die Zahlen sind Markierungslinien zum "
            "Gravieren oder Ritzen. Ein Reststück desselben Materials in die Schlitze stecken: Der Wert unter dem Schlitz, in dem es mit "
            "leichtem Druck fest sitzt und nicht wackelt, ist dein Kerf. Messstreifen zur Gegenprobe: die 10 Stäbe dicht aneinanderlegen, "
            "Länge L messen, Kerf = (50 − L) / 10.",
            "Finds the kerf (cut width) of your laser. Measure the material thickness and enter it, then cut the laser layout with kerf "
            "compensation in the laser software turned off. The test comb has slots along its top, each drawn for a different kerf value; "
            "below each stands its value, exactly as you later enter it in the \"Kerf (cut width)\" field. The numbers are marking lines to "
            "engrave or score. Push an offcut of the same material into the slots: the value under the slot where it holds with light "
            "pressure and does not wobble is your kerf. Measuring strip as a cross-check: push the 10 bars together, measure the length L, "
            "kerf = (50 − L) / 10."),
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
        if "all" in cond:
            return all(matches(c, t) for c in cond["all"])
        raise ValueError(cond)

    sections = {k: p.get("x-solidcraft-section") for k, p in props.items()}
    defs = {k: {kk: vv for kk, vv in p.items() if kk not in ("x-solidcraft-visible-when", "x-solidcraft-defaults", "x-solidcraft-section", "rt_when", "rt_rules")}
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
            if p.get("rt_when"):
                f["x-solidcraft-visible-when"] = p["rt_when"]
            for tc, rc in p.get("rt_rules", []):
                if matches(tc, t):
                    f["x-solidcraft-visible-when"] = rc
                    break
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

    # Ein Fenster für alles: die Auswahl bietet neben den Boxtypen auch die Laser-Platten an
    chooser_typ = dict(props["typ"])
    chooser_typ["oneOf"] = list(props["typ"]["oneOf"]) + [
        {"const": "platten", "title": T("Laser-Platten anlegen (alle Layouts auf Plattengröße verteilen)",
                                        "Lay out laser sheets (spread all layouts over your sheet size)"),
         "x-solidcraft-swatch": "pictures/platten.png"}]

    chooser = {
        "name": "box",
        "effect": "edit",
        "input_schema": {"type": "object", "title": "Laser-Box",
                         "description": T("Wähle, was du bauen willst, oder die Laser-Platten. Weiter öffnet die Einstellungen dazu. "
                                          "Dateien für den Laser schreibt Datei › Exportieren › Laser-Platten.",
                                          "Choose what to build, or the laser sheets. Next opens its settings. "
                                          "Files for the laser are written by File › Export › Laser sheets."),
                         "x-solidcraft-icon": "icons/laser-box.svg",
                         "x-solidcraft-preview": False,
                         "x-solidcraft-submit-label": T("Weiter", "Next"),
                         "properties": {"typ": chooser_typ},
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
        "model_group": False,
    }

    pid = "laser-box" if LANG == "de" else "laser-box-en"
    return pid, {
        "id": pid,
        "name": T("Laser-Box", "Laser-Box (English)"),
        "version": VERSION,
        "description": T(
            "Fingerzinken-Boxen für den Lasercutter nach dem Vorbild von boxes.py: 15 Bauarten von der Schublade bis zum Rack-Gehäuse, mit Fächern und Ausschnitten, dazu ein Kerftest und die Verteilung auf Platten; als 3D-Modell und Laser-Layout.",
            "Finger-jointed boxes for the laser cutter, modelled on boxes.py: 15 designs from a drawer to a rack enclosure, with compartments and cutouts, plus a kerf test and layout on sheets; as a 3D model and a laser layout."),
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
                         "sketch.inspect", "sketch.insert_dxf", "sketch.construction", "timeline.delete",
                         "component.create", "component.move_bodies", "joint.as_built", "joint.find_limits", "joint.limits"],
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

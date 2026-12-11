# Laser-Box – boxes.py-Plugin für SolidCraft

*Finger-jointed laser-cut boxes (closed, open/drawer, sliding lid, hinged lid, with dividers) and a kerf test,
as a plugin for [SolidCraft](https://solidcraft.io): a true-to-size 3D model plus a flat, kerf-compensated laser
layout. Inspired by boxes.py; the UI is in German.*

![Die vier Boxtypen](docs/vorschau.png)

Fingerzinken-Boxen für den Lasercutter, nach dem Vorbild von [boxes.py](https://boxes.hackerspace-bamberg.de),
direkt in SolidCraft: als maßhaltiges 3D-Modell (jede Platte ein eigener Körper, zusammengesteckt)
und als flaches Laser-Layout in einer Skizze, mit Kerf-Ausgleich.

## Installieren

In SolidCraft (ab 0.61) **Einstellungen › Plugins** öffnen und von GitHub installieren:
`gbomacfly/solidcraft-laser-box`. Oder `laser-box.zip` aus den
[Releases](https://github.com/gbomacfly/solidcraft-laser-box/releases) laden und mit
**Install plugin…** wählen. Neue Releases bietet SolidCraft danach selbst als Update an.

## Bedienung

Im Model-Tab gibt es einen Knopf **Laser-Box**. Er öffnet zuerst ein kleines Fenster mit
**Was bauen?** und Vorschaubildern; **Weiter** öffnet das Formular des gewählten Typs mit genau
seinen Feldern (Abschnitte lassen sich zuklappen). **Erzeugen** baut ihn, die Vorschau zeigt ihn
schon beim Eintippen.

Im Plugins-Menü stehen die Typen zusätzlich einzeln, für den direkten Weg. (Ab einer SolidCraft-Version
mit `host_ui` lassen sie sich dort ausblenden; 0.61 kennt das noch nicht.)

Für Skripte und MCP ist jeder Typ ein eigener Befehl: `laser-box.geschlossen`, `laser-box.offen`,
`laser-box.schiebedeckel`, `laser-box.scharnier`, `laser-box.kerftest`.

| Typ | Was entsteht |
|---|---|
| **Geschlossene Box** | Boden, Deckel und vier Wände, alle Kanten gezinkt (ClosedBox) |
| **Offene Box / Schublade** | ohne Deckel, optional Griffloch in der Vorderwand (OpenBox / TypeTray) |
| **Box mit Schiebedeckel** | Deckel gleitet zwischen eingeleimten Schienen, Vorderwand niedriger, Griffloch im Deckel |
| **Box mit Scharnierdeckel** | Stülpdeckel mit Wangen außen, Stift hinter der Rückwand, öffnet über 100° |
| **Kerftest** | Prüfkamm mit vorkompensierten Schlitzen und Messstreifen aus 10 Stäben |

Alle Typen können **Fächer** bekommen: Teiler mit Zapfen in Boden und Wänden, über Kreuz halb
eingeschlitzt.

## Kerftest

![Kerftest-Layout](docs/kerftest-layout.png)

Erst den Kerftest schneiden, dann den gefundenen Wert bei den Boxen als **Schnittbreite (Kerf)**
eintragen.

- **Prüfkamm:** Jeder Schlitz ist für einen anderen Kerf-Wert vorkompensiert (gezeichnet mit
  Materialstärke − Kerf), Standard 0,00 bis 0,30 mm in 0,05er-Schritten. Die Nummer des Schlitzes
  steht als Anzahl kleiner Löcher darunter. Eine Kante des Materials in die Schlitze stecken: der
  Schlitz, der stramm, aber ohne Gewalt hält, ist dein Kerf. Die Zuordnung Nummer → Kerf steht
  auch in der Rückmeldung des Plugins.
- **Messstreifen:** 50 × 15 mm, in 10 Stäbe zu 5 mm geteilt. Stäbe dicht zusammenschieben, die
  Gesamtlänge L messen: Kerf = (50 − L) / 10.

Der Kerftest wird nicht zusätzlich kompensiert; das Kerf-Feld ist dafür ausgeblendet.

## Felder

- **Breite / Tiefe / Höhe**: Innenmaße (wie boxes.py), oder mit *Maße sind Außenmaße* außen.
- **Materialstärke**, **Fingerbreite** (0 = doppelte Stärke).
- **Schnittbreite (Kerf)**: die Laserfuge. Nur das Laser-Layout wird um die halbe Fuge
  vergrößert (Außenkonturen größer, Löcher kleiner); das 3D-Modell bleibt maßhaltig.
- **Fächer in der Breite / Tiefe**: Fachmaße in mm, z. B. `40*3`, `30:50:30` oder `20*2:50`.
  Sind sie gesetzt, ergeben sie Breite bzw. Tiefe (Fächer + Teiler).
- **Teilerhöhe**: 0 = so hoch wie möglich (beim Schiebedeckel unterhalb der Schienen).
- **Erzeugen**: 3D-Modell + Laser-Layout, nur 3D oder nur Layout.
- **Plattenbreite**, **Abstand der Teile**: wie das Layout auf das Material verteilt wird.
- Schiebedeckel: **Spiel**, **Höhe untere Schiene**, **Griffloch im Deckel**.
- Scharnier: **Stiftdurchmesser** (gebohrt mit +0,2 mm), **Deckelhöhe** (0 = automatisch), **Spiel**.

Jeder Lauf ist ein Rückgängig-Schritt. Weitere Boxen landen automatisch rechts neben den
vorhandenen; ist der Name schon vergeben, wird nummeriert (Box, Box 2, …).

## Laser-Layout exportieren

Die Skizze heißt `<Name> Laser-Layout`. Exportieren über das Kontextmenü der Skizze oder per
Befehl `sketch.export_svg` / `sketch.export_dxf` mit `{"sketch": "Box Laser-Layout", "path": "…"}`.
Die Konturen sind rot (Schneiden) und 1:1 in mm.

## Rechte

Das Plugin braucht die Befehlsgruppe **file**, weil `sketch.insert_svg` dort einsortiert ist. Es
nutzt sie nur, um die erzeugten Konturen als SVG-Text in Skizzen einzufügen; es liest oder
schreibt keine Dateien. Die Live-Vorschau im Dialog bekommt diese Gruppe von SolidCraft nicht;
dort zeichnet das Plugin die Konturen direkt als Linienzüge (Bögen angenähert, bei sehr vielen Teilen
ohne Löcher und Layout). **Erzeugen** baut immer exakt. Im Entwurf merkt es sich (Plugin-Daten) nur den rechten Rand seiner
Layouts, damit die nächste Box daneben landet.

## Bauen

Voraussetzungen: Rust (das Wasm-Ziel installiert `rustup` aus `laser-box-src/rust-toolchain.toml`),
`cargo install wasm-tools`, Python 3 und `solidcraft-cli` (liegt SolidCraft bei).

```sh
./build.sh                                          # baut dist/laser-box.zip
solidcraft-cli plugin check laser-box
solidcraft-cli plugin test laser-box --require-cases
(cd laser-box-src && cargo test --release)          # Kerf-Versatz
```

`cargo run --bin plan -- box '{"typ":"offen","faecher_x":"40*3"}'` (in `laser-box-src`) schreibt
ein `solidcraft-cli run`-Skript (`script.json`) und das Layout (`layout.svg`), ganz ohne SolidCraft-GUI.

Die CI baut und testet jeden Push. Ein Release entsteht so: Version in `gen_manifest.py` und
`laser-box-src/Cargo.toml` erhöhen, `CHANGELOG.md` ergänzen, dann `git tag v<version> && git push --tags`.

## Aufbau

| Pfad | Inhalt |
|---|---|
| `laser-box/` | das Paket: `plugin.json` (aus `gen_manifest.py`), Icon, Vorschaubilder, Testfälle |
| `laser-box-src/src/geom.rs` | Konturen aus Linien und Bögen, Kerf-Versatz, SVG |
| `laser-box-src/src/panel.rs` | Platten mit Zinkenkanten, Ecken, Löchern, Lage im Raum |
| `laser-box-src/src/boxes.rs` | die Boxtypen, Fächer und der Kerftest |
| `laser-box-src/src/plan.rs` | Formularwerte → SolidCraft-Befehle (Skizze, SVG-Import, Extrusion) |
| `laser-box-src/src/lib.rs` | die Wasm-Komponente (WIT `craft:plugin@0.2.0`) |

## Lizenz

MIT oder Apache-2.0, nach Wahl.

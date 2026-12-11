# Laser-Box – boxes.py-Plugin für SolidCraft

**Deutsch** · [English](README.md)

![Die vier Boxtypen](docs/vorschau.png)

Fingerzinken-Boxen für den Lasercutter, nach dem Vorbild von [boxes.py](https://boxes.hackerspace-bamberg.de),
direkt in SolidCraft: als maßhaltiges 3D-Modell (jede Platte ein eigener Körper, zusammengesteckt)
und als flaches Laser-Layout in einer Skizze, mit Kerf-Ausgleich.

## Installieren

Es gibt vier Pakete aus demselben Code: die Boxen und den Datei-Export, je auf Deutsch und Englisch.

| Paket | Was | Sprache | Datei im Release |
|---|---|---|---|
| `laser-box` | Boxen, Kerftest, Laser-Platten im Entwurf | Deutsch | `laser-box.zip` |
| `laser-box-export` | Datei › Exportieren › Laser-Platten | Deutsch | `laser-box-export.zip` |
| `laser-box-en` | dasselbe auf Englisch | Englisch | `laser-box-en.zip` |
| `laser-box-export-en` | dasselbe auf Englisch | Englisch | `laser-box-export-en.zip` |

SolidCraft erlaubt je Plugin nur eine Art von Einträgen (Befehle *oder* Exporter), deshalb ist der
Export ein eigenes Paket. Plugins bekommen weder Übersetzungen noch die Sprache der Oberfläche,
deshalb wählst du die Sprache über das Paket: `laser-box` + `laser-box-export` oder die beiden
`-en`-Pakete.

In SolidCraft (ab 0.61) **Einstellungen › Plugins** öffnen und von GitHub installieren:
`gbomacfly/solidcraft-laser-box`. Oder die Zips aus den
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

Der Laser verdampft beim Schneiden eine schmale Fuge, die Schnittbreite (Kerf). Ohne Ausgleich
werden Zinken dadurch zu schmal und Schlitze zu breit, die Box wackelt. Der Kerftest ermittelt
den Wert, den du danach bei den Boxen unter **Schnittbreite (Kerf)** einträgst.

**Was entsteht:** ein Prüfkamm mit mehreren Schlitzen oben und ein Messstreifen aus 10 Stäben.

**Die Löcher unter den Schlitzen** sind nur die Nummer des Schlitzes, zum Abzählen. Sie haben
sonst keine Funktion:

| Löcher unter dem Schlitz | Schlitz | gezeichnet für Kerf (Standard) | gezeichnete Breite bei 3 mm Material |
|---|---|---|---|
| 1 | 1 (ganz links) | 0,00 mm | 3,00 mm |
| 2 | 2 | 0,05 mm | 2,95 mm |
| 3 | 3 | 0,10 mm | 2,90 mm |
| 4 | 4 | 0,15 mm | 2,85 mm |
| 5 | 5 | 0,20 mm | 2,80 mm |
| 6 | 6 | 0,25 mm | 2,75 mm |
| 7 | 7 (ganz rechts) | 0,30 mm | 2,70 mm |

Allgemein: **n Löcher = Kerf von + (n − 1) × Schritt.** Jeder Schlitz ist um seinen Kerf-Wert
schmaler gezeichnet als das Material dick ist. Schneidet der Laser genau diese Fugenbreite weg,
ist der Schlitz danach exakt so breit wie das Material.

**Schritt für Schritt:**

1. Das Material mit dem Messschieber messen und genau diese Stärke im Dialog eintragen.
2. Das Laser-Layout exportieren und mit deinen normalen Schneide-Einstellungen schneiden. Einen
   Kerf-Ausgleich in der Laser-Software dabei ausschalten, sonst wird doppelt ausgeglichen.
3. Ein Reststück desselben Materials mit sauber geschnittener Kante nacheinander in die Schlitze
   stecken, von links (1 Loch, am lockersten) nach rechts (am strammsten).
4. Bewerten:
   - **zu locker:** das Stück fällt heraus oder wackelt;
   - **passend:** es lässt sich mit leichtem Daumendruck einschieben, sitzt fest und wackelt nicht;
   - **zu stramm:** geht nur mit Gewalt oder gar nicht hinein.
5. Löcher unter dem passenden Schlitz zählen und den Kerf-Wert aus der Tabelle nehmen. Liegt die
   beste Passung zwischen zwei Schlitzen, den Mittelwert der beiden nehmen.
6. **Gegenprobe mit dem Messstreifen:** die 10 Stäbe (je 5 mm gezeichnet) herauslösen, flach und
   ohne Lücke mit den Schnittkanten dicht aneinanderlegen und die Gesamtlänge L messen.
   Kerf = (50 − L) / 10. Beispiel: L = 48,2 mm ergibt 0,18 mm.
7. Der Messstreifen zeigt die reine Fugenbreite, der Kamm die Passung im echten Material. Weichen
   beide ab, für Boxen den Wert vom Kamm nehmen: Er berücksichtigt auch Materialtoleranz und
   verkohlte Kanten.
8. Den Wert bei den Boxen unter **Schnittbreite (Kerf)** eintragen. Er gilt für dieses Material,
   diese Stärke und diese Laser-Einstellungen; bei anderem Holz oder anderer Leistung neu testen.

Passt keiner der Schlitze (alle zu locker oder alle zu stramm), den Bereich mit **Kerf von**,
**Kerf bis** und **Schritt** verschieben und neu schneiden. Für eine feinere Abstufung den
Schritt verkleinern, zum Beispiel 0,02 mm. Die Rückmeldung des Plugins nennt dieselbe Anleitung
mit den Werten des erzeugten Kamms.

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

## Laser-Platten und Export

Die Teile aller Laser-Layouts im Entwurf werden platzsparend auf Platten deiner Materialgröße
verteilt. Das geht an zwei Stellen mit denselben Einstellungen:

**Datei › Exportieren** (Paket `laser-box-export`) schreibt die Dateien, mit drei Einträgen:

- **Laser-Platten (.dxf)** und **Laser-Platten (.svg)**: alle Platten nebeneinander in einer
  Datei. Nach den Optionen kommt der normale Speichern-Dialog, Name und Ordner sind frei.
- **Laser-Platten, mehrere Dateien (.zip)**: eine Datei je Platte, wahlweise DXF, SVG oder beides,
  mit wählbarem Dateinamen (`Laser` ergibt `Laser-Platte-1.dxf` …). Danach wählst du einen
  **Ordner** oder mit **.zip…** eine ZIP-Datei. SolidCraft schreibt mehrere Dateien nur in Ordner
  ohne Verknüpfungen oder Sonderdateien; „Downloads“ hat oft welche, dann einen neuen Unterordner
  oder die ZIP-Datei nehmen.

Gemeinsame Optionen:

- **Ebenen / Farben**: alles auf einer Ebene (rot), oder Außenkonturen `OUTLINE` (rot) und
  Innenkonturen `CUT` (blau), um innen zuerst zu schneiden.
- **Plattenrahmen mitschreiben**: auf eigener Ebene `FRAME` (grau), zum Ausrichten.
- **Plattenbreite × Plattenhöhe**, **Randabstand**, **Abstand der Teile**, **Teile um 90° drehen
  erlaubt** (aus bei Holz mit Maserrichtung) und welche **Laser-Layouts** (leer = alle).

DXF ist R12 mit Linien, Bögen und Kreisen (liest praktisch jede Laser-Software), SVG in mm. Die
Konturen sind schon kerf-kompensiert: in der Laser-Software keinen Ausgleich mehr einstellen.

**Laser-Platten** im Model-Tab (Paket `laser-box`) legt dieselbe Aufteilung als Skizzen
`Laser Platte 1, 2, …` unter den Layouts an, mit dem Plattenrahmen als Hilfslinie: zum
Anschauen und Prüfen im Entwurf. Ein neuer Lauf mit demselben Namen ersetzt die alten Platten.

Die Verteilung arbeitet mit den umschließenden Rechtecken der Teile (MaxRects, mehrere
Sortierungen, die beste gewinnt). Was sich im Layout berührt, bleibt zusammen, etwa die Stäbe
des Kerf-Messstreifens. Ein Teil, das nicht auf die Platte passt, wird mit Größe gemeldet.

Einzelne Layouts lassen sich weiterhin direkt exportieren: Kontextmenü der Skizze oder
`sketch.export_dxf` mit `{"sketch": "Box Laser-Layout", "path": "…"}`.

## Rechte

`laser-box` braucht die Befehlsgruppe **file**, weil `sketch.insert_svg` und `sketch.insert_dxf`
dort einsortiert sind. Es nutzt sie nur, um erzeugte Konturen als Text in Skizzen einzufügen; es
liest und schreibt keine Dateien. `laser-box-export` braucht gar keine Rechte: Es liest den
Entwurf nur (`document.inspect`, `sketch.inspect`), und SolidCraft schreibt die Dateien dorthin,
wo du sie im Dialog hinlegst.

Die Live-Vorschau der Box-Dialoge bekommt die Gruppe **file** von SolidCraft nicht;
dort zeichnet das Plugin die Konturen direkt als Linienzüge (Bögen angenähert, bei sehr vielen Teilen
ohne Löcher und Layout). **Erzeugen** baut immer exakt. Im Entwurf merkt es sich (Plugin-Daten) nur den rechten Rand seiner
Layouts, damit die nächste Box daneben landet.

## Bauen

Voraussetzungen: Rust (das Wasm-Ziel installiert `rustup` aus `laser-box-src/rust-toolchain.toml`),
`cargo install wasm-tools`, Python 3 und `solidcraft-cli` (liegt SolidCraft bei).

```sh
./build.sh                                          # baut alle vier Pakete nach dist/
for p in laser-box laser-box-en laser-box-export laser-box-export-en; do
  solidcraft-cli plugin check $p && solidcraft-cli plugin test $p --require-cases
done
(cd laser-box-src && cargo test --release)          # Kerf-Versatz, Nesting, DXF/SVG/ZIP
```

Zwei Cargo-Features wählen die Variante: `en` die Sprache (alle Texte stehen als
`t!("deutsch", "english")` nebeneinander) und `exporter` das Export-Plugin (WIT-Welt
`exporter-plugin` statt `command-plugin`). `gen_manifest.py all` schreibt alle vier `plugin.json`.

`cargo run --bin plan -- dxf '{"plattenbreite":300,"format":"beide"}' a.json b.json` verteilt
Layouts (Antworten von `sketch.inspect` als `.json`, oder `.dxf`) auf Platten und schreibt die
Exportdateien nach `sheets/`.

`cargo run --bin plan -- box '{"typ":"offen","faecher_x":"40*3"}'` (in `laser-box-src`, englisch mit `--features en`) schreibt
ein `solidcraft-cli run`-Skript (`script.json`) und das Layout (`layout.svg`), ganz ohne SolidCraft-GUI.

Die CI baut und testet jeden Push. Ein Release entsteht so: Version in `gen_manifest.py` und
`laser-box-src/Cargo.toml` erhöhen, `CHANGELOG.md` ergänzen, dann `git tag v<version> && git push --tags`.

## Aufbau

| Pfad | Inhalt |
|---|---|
| `laser-box/` | das deutsche Paket: `plugin.json` (aus `gen_manifest.py`), Icon, Vorschaubilder, Testfälle |
| `laser-box-en/` | das englische Paket: `plugin.json` und Testfälle; Icon und Bilder kopiert `build.sh` |
| `laser-box-export/`, `laser-box-export-en/` | die Export-Pakete: `plugin.json` und Testfälle |
| `laser-box-src/src/i18n.rs` | Sprachumschaltung (`t!`), Zahlenformat und englische Antwort-Schlüssel |
| `laser-box-src/src/geom.rs` | Konturen aus Linien und Bögen, Kerf-Versatz, SVG |
| `laser-box-src/src/panel.rs` | Platten mit Zinkenkanten, Ecken, Löchern, Lage im Raum |
| `laser-box-src/src/boxes.rs` | die Boxtypen, Fächer und der Kerftest |
| `laser-box-src/src/nest.rs` | Laser-Platten: Skizzen lesen, Kanten verketten, Teile gruppieren, auf Platten verteilen (MaxRects), DXF/SVG/ZIP schreiben |
| `laser-box-src/src/plan.rs` | Formularwerte → SolidCraft-Befehle (Skizze, SVG-Import, Extrusion) |
| `laser-box-src/src/lib.rs` | die Wasm-Komponenten (WIT `craft:plugin@0.2.0`): Befehle und Exporter |

## Lizenz

MIT oder Apache-2.0, nach Wahl.

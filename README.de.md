# Laser-Box – boxes.py-Plugin für SolidCraft

**Deutsch** · [English](README.md)

![Die vier Boxtypen](docs/vorschau.png)

Fingerzinken-Boxen für den Lasercutter, nach dem Vorbild von [boxes.py](https://boxes.hackerspace-bamberg.de),
direkt in SolidCraft: als maßhaltiges 3D-Modell (jede Platte ein eigener Körper, zusammengesteckt)
und als flaches Laser-Layout in einer Skizze, mit Kerf-Ausgleich.

## Installieren

Das Plugin gibt es in zwei Sprachen, als zwei Pakete aus demselben Code:

| Paket | Sprache | Datei im Release |
|---|---|---|
| `laser-box` | Deutsch | `laser-box.zip` |
| `laser-box-en` | Englisch | `laser-box-en.zip` |

SolidCraft bietet Plugins keine Übersetzungen und verrät ihnen auch nicht die Sprache der
Oberfläche, deshalb wählst du die Sprache über das Paket. Installiere nur eins von beiden.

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

## Laser-DXF für eine Plattengröße

Der Knopf **Laser-DXF** im Model-Tab verteilt die Teile aller Laser-Layouts im Entwurf
platzsparend auf Platten deiner Materialgröße und schreibt je Platte eine DXF:

- **Plattenbreite × Plattenhöhe**, **Randabstand** (frei an allen vier Kanten) und **Abstand der
  Teile**.
- **Teile um 90° drehen erlaubt**: Ausschalten bei Holz mit Maserrichtung.
- **Laser-Layouts**: leer = alle Skizzen `… Laser-Layout` im Entwurf, oder bestimmte Namen mit
  Komma getrennt. Mehrere Boxen landen gemeinsam auf denselben Platten.
- **Name**: `Laser` ergibt die Skizzen `Laser Platte 1, 2, …` und die Dateien
  `Laser-Platte-1.dxf, …`. Ein neuer Export mit demselben Namen ersetzt die alten Platten.
- **DXF-Ebenen**: alles auf Ebene 0, oder Außenkonturen auf `OUTLINE` und Innenkonturen auf `CUT`
  (praktisch, um innen zuerst zu schneiden).

Die Verteilung arbeitet mit den umschließenden Rechtecken der Teile (MaxRects, mehrere
Sortierungen, die beste gewinnt). Was sich im Layout berührt, bleibt zusammen, etwa die Stäbe
des Kerf-Messstreifens. Ein Teil, das nicht auf die Platte passt, wird mit Größe gemeldet. Die
Rückmeldung nennt je Platte Datei, Teilezahl und Belegung in Prozent.

Im Entwurf entsteht je Platte eine Skizze unter den Layouts, mit dem Plattenrahmen als
Hilfslinie; in der DXF fehlt der Rahmen. Die Dateien sind in mm und schon kerf-kompensiert,
in der Laser-Software also keinen Ausgleich mehr einstellen.

**Export-Ordner:** SolidCraft lässt Plugins nur in Ordner schreiben, die du beim Installieren
freigibst. Das Installationsfenster fragt nach dem Ordner `export`; ändern lässt er sich unter
**Einstellungen › Plugins**.

Einzelne Layouts lassen sich weiterhin direkt exportieren: Kontextmenü der Skizze oder
`sketch.export_dxf` mit `{"sketch": "Box Laser-Layout", "path": "…"}`.

## Rechte

Das Plugin braucht die Befehlsgruppe **file**, weil `sketch.insert_svg`, `sketch.insert_dxf` und
`sketch.export_dxf` dort einsortiert sind. Dateien schreibt es nur über **Laser-DXF**, und nur in
den freigegebenen Export-Ordner; es liest keine Dateien. Die Live-Vorschau im Dialog bekommt diese Gruppe von SolidCraft nicht;
dort zeichnet das Plugin die Konturen direkt als Linienzüge (Bögen angenähert, bei sehr vielen Teilen
ohne Löcher und Layout). **Erzeugen** baut immer exakt. Im Entwurf merkt es sich (Plugin-Daten) nur den rechten Rand seiner
Layouts, damit die nächste Box daneben landet.

## Bauen

Voraussetzungen: Rust (das Wasm-Ziel installiert `rustup` aus `laser-box-src/rust-toolchain.toml`),
`cargo install wasm-tools`, Python 3 und `solidcraft-cli` (liegt SolidCraft bei).

```sh
./build.sh                                          # baut dist/laser-box.zip und dist/laser-box-en.zip
solidcraft-cli plugin check laser-box && solidcraft-cli plugin test laser-box --require-cases
solidcraft-cli plugin check laser-box-en && solidcraft-cli plugin test laser-box-en --require-cases
(cd laser-box-src && cargo test --release)          # Kerf-Versatz
```

Die Sprache steckt im Cargo-Feature `en`: Alle Texte stehen in `laser-box-src` als
`t!("deutsch", "english")` nebeneinander, `gen_manifest.py all` schreibt beide `plugin.json`.

`cargo run --bin plan -- dxf '{"plattenbreite":300,"plattenhoehe":200}' a.dxf b.dxf` verteilt
exportierte Layouts auf Platten und schreibt das passende Skript nach `script.json`.

`cargo run --bin plan -- box '{"typ":"offen","faecher_x":"40*3"}'` (in `laser-box-src`, englisch mit `--features en`) schreibt
ein `solidcraft-cli run`-Skript (`script.json`) und das Layout (`layout.svg`), ganz ohne SolidCraft-GUI.

Die CI baut und testet jeden Push. Ein Release entsteht so: Version in `gen_manifest.py` und
`laser-box-src/Cargo.toml` erhöhen, `CHANGELOG.md` ergänzen, dann `git tag v<version> && git push --tags`.

## Aufbau

| Pfad | Inhalt |
|---|---|
| `laser-box/` | das deutsche Paket: `plugin.json` (aus `gen_manifest.py`), Icon, Vorschaubilder, Testfälle |
| `laser-box-en/` | das englische Paket: `plugin.json` und Testfälle; Icon und Bilder kopiert `build.sh` |
| `laser-box-src/src/i18n.rs` | Sprachumschaltung (`t!`), Zahlenformat und englische Antwort-Schlüssel |
| `laser-box-src/src/geom.rs` | Konturen aus Linien und Bögen, Kerf-Versatz, SVG |
| `laser-box-src/src/panel.rs` | Platten mit Zinkenkanten, Ecken, Löchern, Lage im Raum |
| `laser-box-src/src/boxes.rs` | die Boxtypen, Fächer und der Kerftest |
| `laser-box-src/src/nest.rs` | Laser-DXF: DXF lesen, Teile gruppieren, auf Platten verteilen (MaxRects), DXF schreiben |
| `laser-box-src/src/plan.rs` | Formularwerte → SolidCraft-Befehle (Skizze, SVG-Import, Extrusion) |
| `laser-box-src/src/lib.rs` | die Wasm-Komponente (WIT `craft:plugin@0.2.0`) |

## Lizenz

MIT oder Apache-2.0, nach Wahl.

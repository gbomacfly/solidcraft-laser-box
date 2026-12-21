# Changelog / Änderungen

## 0.9.1

- Ein Plugin-Zip je Release, weil SolidCraft nur aus einem Release mit genau einer Zip installiert:
  `v<version>` (Boxen, Deutsch), `v<version>-export`, `v<version>-en`, `v<version>-export-en`.
  One plugin zip per release, because SolidCraft installs only from a release with exactly one zip:
  `v<version>` (boxes, German), `v<version>-export`, `v<version>-en`, `v<version>-export-en`.

## 0.9.0
- New **flex box with flex lid**, built like the FlexBox generators of boxes.py: two side parts carry the profile, a flex strip runs around them, finger-jointed to the sides; the part without fingers is the lid, which opens at the flex arc and clicks shut with a latch. Five designs: rounded top with front panel (FlexBox2), rounded top with flap front (FlexBox4), all corners round (FlexBox), capsule of two arcs (FlexBox5) and two doors (DoubleFlexDoorBox).
- The 0.8.0 box with a horizontal flex wall is now **box with rounded corners (flex)**, entry `rundbox` (RoundedBox, AngledBox).
- Living hinges: every other slit column now runs open through both edges, as in boxes.py, so the edge strips bend too; next to tabs and notches they stay closed.
- Neu: **Flexbox mit Flex-Deckel**, gebaut wie die FlexBox-Generatoren von boxes.py: Zwei Seitenteile tragen das Profil, ein Flex-Streifen läuft darum und ist mit Fingerzinken an den Seiten befestigt; der Teil ohne Zinken ist der Deckel, der am Flex-Bogen aufklappt und mit einem Riegel einrastet. Fünf Bauformen: oben rund mit Frontplatte (FlexBox2), oben rund mit Klappfront (FlexBox4), alle Ecken rund (FlexBox), Kapsel aus zwei Bögen (FlexBox5) und Doppeltür (DoubleFlexDoorBox).
- Die Box mit waagrechter Flex-Wand aus 0.8.0 heißt jetzt **Box mit runden Ecken (Flex)**, Eintrag `rundbox` (RoundedBox, AngledBox).
- Lebendscharniere: Jede zweite Schlitzspalte läuft jetzt wie bei boxes.py offen durch beide Ränder, damit sich auch die Randstreifen biegen; neben Laschen und Aussparungen bleibt sie geschlossen.

## 0.8.0
- Flex boxes with living hinges: **flex box** (round or chamfered corners), **round tin**, **polygon box** (3–12 corners), **heart box**, **coffin box**. The wall is a bent strip with a slit pattern in the bends, split into pieces that fit on A3; tabs sit flush in notches of the bottom and lid. Lid loose (with insert), fixed or none. In the 3D model the wall pieces are bent bodies.
- **Shutter box**: the lid is a flexible shutter running in a groove of the double side walls over the rounded front edge.
- Sloped floors: **small parts tray with ramps** and **bin shelf with sloped fronts**.
- Export: short open strokes (kerf test numbers) go on MARK, longer open lines (living hinge slits) are cut.
- Sketch coordinates are written with 6 decimals instead of 4 (avoids tolerance gaps in the 3D joins). Bounding boxes of arcs are now exact.
- Hinged box: the reply points to Assemble › Drive Joints instead of dragging.
- Flex-Boxen mit Lebendscharnier: **Flex-Box** (runde oder abgeschrägte Ecken), **runde Dose**, **Vieleck-Box** (3–12 Ecken), **Herz-Box**, **Sarg-Box**. Die Wand ist ein gebogener Streifen mit Schlitzmuster in den Biegungen, geteilt in Stücke, die auf A3 passen; Laschen sitzen bündig in Aussparungen von Boden und Deckel. Deckel aufgelegt (mit Einlage), fest oder ohne. Im 3D-Modell sind die Wandstücke gebogene Körper.
- **Rollladenbox**: Der Deckel ist ein biegsamer Rollladen, der in einer Nut der doppelten Seitenwände über die runde Vorderkante läuft.
- Schräge Böden: **Kleinteile-Schale mit Rampen** und **Fächerregal mit schrägen Fronten**.
- Export: kurze offene Striche (Kerftest-Zahlen) kommen auf MARK, längere offene Linien (Schlitze des Lebendscharniers) werden geschnitten.
- Skizzen-Koordinaten mit 6 statt 4 Nachkommastellen (vermeidet Toleranzlücken beim Zusammenfügen im 3D). Umschließende Rechtecke von Bögen sind jetzt exakt.
- Scharnierbox: Die Rückmeldung verweist auf Zusammenbau › Gelenke antreiben statt aufs Ziehen.

## 0.7.3
- Fixed *Sizes are outer sizes*: the whole part now fits exactly into width × depth × height for every type. Before, the hinged and slip-over lids, the base plate and the sloped box came out larger (the lid cheeks, hinge lugs and the overhang were not counted, and the corner heights of the sloped box were not converted).
- Cutouts on `top` now also work on the sliding and hinged lid; sizes may use a decimal comma.
- Gridfinity: magnet holes without a base plate are reported instead of silently left out; the note only mentions magnets when there are some.
- Enclosure: dividers that would not fit below the screws are reported. Clearer message for a pin diameter that is too large.
- Export: the option for separate layers names the MARK layer (green) too. Plugin and hinge descriptions updated.
- Behoben *Maße sind Außenmaße*: Das ganze Teil passt jetzt bei jedem Typ genau in Breite × Tiefe × Höhe. Vorher wurden Scharnier- und Stülpdeckel, die Sockelplatte und die schräge Box größer (Deckelwangen, Lageraugen und Überstand zählten nicht mit, die Eckhöhen der schrägen Box wurden nicht umgerechnet).
- Ausschnitte in `deckel` gehen jetzt auch beim Schiebe- und Scharnierdeckel; Maße dürfen ein Dezimalkomma haben.
- Gridfinity: Magnetlöcher ohne Bodenplatte werden gemeldet statt still weggelassen; der Hinweis nennt Magnete nur, wenn es welche gibt.
- Gehäuse: Teiler, die unter den Schrauben keinen Platz haben, werden gemeldet. Klarere Meldung bei zu dickem Stift.
- Export: Die Option für getrennte Ebenen nennt auch die Ebene MARK (grün). Beschreibungen von Plugin und Scharnierbox aktualisiert.

## 0.7.2
- One toolbar button: only **Laser-Box** stays in the Model tab. Laying out the laser sheets is now the last tile of its window; the three export entries appear only under File › Export (SolidCraft opens the save dialog only from there).
- Ein Knopf in der Leiste: Im Model-Tab bleibt nur **Laser-Box**. Laser-Platten anlegen ist jetzt die letzte Kachel in dessen Fenster; die drei Export-Einträge stehen nur noch unter Datei › Exportieren (SolidCraft öffnet den Speichern-Dialog nur von dort).

## 0.7.1
- Hinged lid: body and lid are now components (**Box Body**, grounded, and **Box Lid**) joined by the revolute joint **Box Hinge** on the pin axis. After building, the plugin measures the real stop with `joint.find_limits` and sets the joint's limits from 0° to there (169.5° for the default box). Drag the lid open, drive it with `joint.drive` or use it in a motion study.
- Scharnierdeckel: Korpus und Deckel sind jetzt Komponenten (**Box Korpus**, geerdet, und **Box Deckel**), verbunden durch das Drehgelenk **Box Scharnier** auf der Stiftachse. Nach dem Bauen misst das Plugin mit `joint.find_limits` den echten Anschlag und setzt die Gelenkgrenze von 0° bis dorthin (bei der Standardbox 169,5°). Den Deckel aufziehen, mit `joint.drive` öffnen oder in einer Bewegungsstudie nutzen.

## 0.7.0
- Eleven new designs after boxes.py: **slip-over lid** (TwoPiece), **base plate** (BasedBox), **crate with handles** (Crate), **tray with removable dividers** (DividerTray), **drawer insert** (TrayInsert), **corner / bookend** (HalfBox), **sloped top** with four corner heights (UnevenHeightBox), **electronics enclosure** with screwed lid and nuts in T-slots (ElectronicsBox), **rack enclosure 10″ / 19″** with cage-nut front panel (Rack10/19Box), **Raspberry Pi rack** (SBCMicroRack) and **Gridfinity base plate**. Each has its own command, form, test cases and preview tile.
- **Cutouts** for every type with walls: `<wall> <kind> <size> [@ x,y]`, several separated by `;` – round holes, rectangles, fan openings 25–140 mm with screw holes and NEMA 17/23 motor mounts, positioned from the wall centre as seen from outside. German and English words work in both packages; cutouts off the wall, through a divider slot or on a missing wall are reported.
- **Sheet size presets**: DIN A5–A1 and 300 × 200, 400 × 300, 600 × 400, 600 × 300 mm, in the box forms, the Laser sheets button and the export dialog. **Free** shows the width and height fields.
- **Kerf test**: below each slot its kerf value is now drawn as numbers (e.g. `0.15`), exactly as you enter it in the dialog, instead of counting holes. The numbers are thin marking lines to engrave; with separate layers they are exported on their own layer `MARK` (green). Instructions, README and reply updated.
- Elf neue Bauarten nach boxes.py: **Stülpdeckel** (TwoPiece), **Sockelplatte** (BasedBox), **Kiste mit Griffen** (Crate), **Schale mit Trennwänden zum Umstecken** (DividerTray), **Schubladen-Einsatz** (TrayInsert), **Winkel / Buchstütze** (HalfBox), **schräge Oberkante** mit vier Eckhöhen (UnevenHeightBox), **Elektronikgehäuse** mit verschraubtem Deckel und Muttern in T-Schlitzen (ElectronicsBox), **Rack-Gehäuse 10″ / 19″** mit Frontplatte für Käfigmuttern (Rack10/19Box), **Raspberry-Pi-Rack** (SBCMicroRack) und **Gridfinity-Grundplatte**. Jede hat einen eigenen Befehl, ein Formular, Testfälle und ein Vorschaubild.
- **Ausschnitte** für alle Typen mit Wänden: `<wand> <art> <größe> [@ x,y]`, mehrere durch `;` getrennt – runde Löcher, Rechtecke, Lüfteröffnungen 25–140 mm mit Schraublöchern und NEMA-17/23-Motorflansche, positioniert ab Wandmitte von außen gesehen. Deutsche und englische Wörter gehen in beiden Paketen; Ausschnitte außerhalb der Wand, durch einen Teiler-Schlitz oder an einer fehlenden Wand werden gemeldet.
- **Plattenformat-Vorlagen**: DIN A5–A1 sowie 300 × 200, 400 × 300, 600 × 400, 600 × 300 mm, in den Box-Formularen, beim Knopf Laser-Platten und im Export-Dialog. **Frei** blendet Breite und Höhe ein.
- **Kerftest**: Unter jedem Schlitz steht jetzt sein Kerf-Wert als Zahl (z. B. `0.15`), genau wie man ihn im Dialog einträgt, statt Löcher zum Abzählen. Die Zahlen sind dünne Markierungslinien zum Gravieren; mit getrennten Ebenen landen sie auf der eigenen Ebene `MARK` (grün). Anleitung, README und Rückmeldung angepasst.

## 0.6.1
- File › Export now also offers **Laser sheets (.dxf)** and **(.svg)**: all sheets in one file, saved through the normal save dialog with any name and folder. Several files go to an empty folder or a ZIP file, since SolidCraft refuses folders with links or special files (such as Downloads).
- Forms show each section heading once instead of above every field.
- Datei › Exportieren bietet jetzt auch **Laser-Platten (.dxf)** und **(.svg)**: alle Platten in einer Datei, über den normalen Speichern-Dialog mit freiem Namen und Ordner. Mehrere Dateien gehen in einen leeren Ordner oder eine ZIP-Datei, da SolidCraft Ordner mit Verknüpfungen oder Sonderdateien (etwa Downloads) ablehnt.
- Formulare zeigen jede Abschnittsüberschrift nur noch einmal statt über jedem Feld.

## 0.6.0
- Export dialog: the new package **laser-box-export** (and `-en`) adds **File › Export › Laser sheets**. Its dialog sets the file format (DXF R12, SVG in mm, or both), the file name, one file per sheet or all sheets in one file, layers/colours and an optional sheet frame, then asks for the folder or a ZIP file. It needs no permissions.
- The ribbon button is now **Laser sheets**: it lays the sheets out as sketches in the design and writes no files, so it no longer needs an export folder.
- Layouts are read with `sketch.inspect`; edges are chained into contours before grouping, so holes stay with their part.
- Export-Dialog: Das neue Paket **laser-box-export** (und `-en`) bringt **Datei › Exportieren › Laser-Platten**. Der Dialog legt Dateiformat (DXF R12, SVG in mm oder beides), Dateinamen, eine Datei je Platte oder alle in einer, Ebenen/Farben und einen optionalen Plattenrahmen fest und fragt danach nach dem Ordner oder einer ZIP-Datei. Es braucht keine Rechte.
- Der Knopf im Ribbon heißt jetzt **Laser-Platten**: Er legt die Platten als Skizzen im Entwurf an und schreibt keine Dateien, braucht also keinen Export-Ordner mehr.
- Layouts werden mit `sketch.inspect` gelesen; Kanten werden vor dem Gruppieren zu Konturen verkettet, damit Löcher bei ihrem Teil bleiben.

## 0.5.0
- Laser DXF for a sheet size: a new **Laser-DXF** button lays the parts of all laser layouts out on as few sheets of a given width × height as possible (MaxRects with margin, gap and optional 90° turns), adds one sketch per sheet with the sheet frame as construction geometry and writes one DXF per sheet into an export folder approved at install. Old sheets of the same name are replaced.
- Laser-DXF für eine Plattengröße: Der neue Knopf **Laser-DXF** verteilt die Teile aller Laser-Layouts auf möglichst wenige Platten der angegebenen Breite × Höhe (MaxRects mit Rand, Abstand und wahlweise 90°-Drehung), legt je Platte eine Skizze mit dem Plattenrahmen als Hilfslinie an und schreibt je Platte eine DXF in einen beim Installieren freigegebenen Export-Ordner. Alte Platten mit demselben Namen werden ersetzt.

## 0.4.0
- English / Englisch: a second package `laser-box-en` with English dialogs, part names, reply keys and instructions, built from the same code (Cargo feature `en`). SolidCraft does not expose its UI language to plugins, so the language is chosen by installing one of the two packages. README in English (`README.md`) and German (`README.de.md`).
- Deutsch: zweites Paket `laser-box-en` mit englischen Dialogen, Teilenamen, Antwort-Schlüsseln und Anleitung, aus demselben Code (Cargo-Feature `en`). SolidCraft gibt Plugins die Sprache der Oberfläche nicht preis, deshalb wird die Sprache über das installierte Paket gewählt. README auf Englisch (`README.md`) und Deutsch (`README.de.md`).

## 0.3.2
- Kerftest: ausführliche Anleitung im Dialog, in der Rückmeldung (mit den Werten des erzeugten Kamms) und in der README; die Löcher unter den Schlitzen sind als Nummerierung erklärt, mit Tabelle Löcher → Kerf. Die Kerf-Felder verlinken auf die Anleitung.

## 0.3.1
- Typ-Auswahl ohne Scrollen: Die Bilder sind jetzt Kachel-Bilder (`x-solidcraft-swatch`) statt großer Vorschaubilder, alle fünf Typen passen ins Auswahlfenster.

## 0.3.0
- Zweistufiger Dialog: **Laser-Box** öffnet zuerst nur die Typ-Auswahl mit Vorschaubildern, **Weiter** öffnet das Formular dieses Typs mit genau seinen Feldern, in fester Reihenfolge und mit aufklappbaren Abschnitten.
- Jeder Typ ist ein eigener Befehl (`laser-box.geschlossen`, `.offen`, `.schiebedeckel`, `.scharnier`, `.kerftest`) für Skripte und MCP; `laser-box.box` mit `typ` und weiteren Werten baut weiterhin direkt.

## 0.2.2
- Live-Vorschau im Dialog funktioniert: Die Vorschau läuft in SolidCraft ohne Befehlsgruppen, daher zeichnet das Plugin dort die Konturen direkt (`sketch.line`, `sketch.circle.center`) statt per SVG-Import. Bei sehr vielen Teilen lässt die Vorschau Löcher und das Layout weg; „Erzeugen“ baut immer alles exakt.

## 0.2.1
- `updates.github` gesetzt: SolidCraft bietet neue Releases dieses Repos als Update an.

## 0.2.0
- Nur noch ein Menüpunkt **Laser-Box**: Dialog mit Typ-Auswahl (mit Vorschaubildern), es erscheinen nur die passenden Felder.
- Neuer Typ **Kerftest**: Prüfkamm mit vorkompensierten Schlitzen und Messstreifen aus 10 Stäben.

## 0.1.0
- Geschlossene Box, offene Box / Schublade, Schiebedeckel, Scharnierdeckel; Fächer; 3D-Modell und Laser-Layout mit Kerf-Ausgleich.

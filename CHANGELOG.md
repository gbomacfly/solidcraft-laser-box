# Changelog / Änderungen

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

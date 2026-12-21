# Laser-Box – boxes.py-Plugin für SolidCraft

**Deutsch** · [English](README.md)

![Die vier Grundtypen](docs/vorschau.png)

Fingerzinken-Boxen für den Lasercutter, nach dem Vorbild von [boxes.py](https://boxes.hackerspace-bamberg.de),
direkt in SolidCraft: als maßhaltiges 3D-Modell (jede Platte ein eigener Körper, zusammengesteckt)
und als flaches Laser-Layout in einer Skizze, mit Kerf-Ausgleich. 24 Bauarten plus Kerftest, darunter
Flexboxen mit Flex-Deckel wie bei boxes.py, runde Boxen mit Lebendscharnier und eine Rollladenbox.

![Weitere Bauarten](docs/neue-typen.png)

![Flexboxen: Frontplatte, Klappe, rundum, Kapsel, Doppeltür](docs/flexbox-formen.png)

![Runde Flex-Boxen und schräge Böden](docs/flex-typen.png)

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

| Paket | Eingabe |
|---|---|
| Boxen, Deutsch | `gbomacfly/solidcraft-laser-box` |
| Export, Deutsch | `gbomacfly/solidcraft-laser-box@v0.9.1-export` |
| Boxen, Englisch | `gbomacfly/solidcraft-laser-box@v0.9.1-en` |
| Export, Englisch | `gbomacfly/solidcraft-laser-box@v0.9.1-export-en` |

SolidCraft installiert nur aus einem Release mit genau einer Plugin-Zip. Deshalb hat jede Version vier
Releases: `v0.9.1` mit den deutschen Boxen ist das neueste Release, SolidCraft bietet es als Update an;
die anderen drei (nicht als neuestes markiert) enden auf `-export`, `-en` oder `-export-en`. Diese drei
Pakete melden keine Updates von selbst: für eine neue Version mit dem neuen Tag erneut installieren.
Oder die Zips aus den [Releases](https://github.com/gbomacfly/solidcraft-laser-box/releases) laden und
mit **Install plugin…** wählen.

## Bedienung

Im Model-Tab gibt es genau einen Knopf, **Laser-Box**. Er öffnet ein Fenster mit **Was bauen?**
und Vorschaubildern (bei 26 Kacheln scrollen): die 25 Typen und als letzte Kachel
**Laser-Platten anlegen**. **Weiter** öffnet das Formular des gewählten Eintrags mit genau seinen
Feldern (Abschnitte lassen sich zuklappen). **Erzeugen** baut ihn, die Vorschau zeigt ihn schon beim
Eintippen. Die Dateien für den Laser schreibt **Datei › Exportieren › Laser-Platten**: SolidCraft
öffnet den Speichern-Dialog nur von dort aus, deshalb steht der Export nicht in der Leiste.

Im Plugins-Menü stehen die Typen zusätzlich einzeln, für den direkten Weg. (Ab einer SolidCraft-Version
mit `host_ui` lassen sie sich dort ausblenden; 0.61 kennt das noch nicht.)

Für Skripte und MCP ist jeder Typ ein eigener Befehl, `laser-box.<typ>` mit dem Schlüssel aus der
Tabelle, z. B. `laser-box.geschlossen` oder `laser-box.gridfinity`.

| Typ | Schlüssel | Was entsteht |
|---|---|---|
| **Geschlossene Box** | `geschlossen` | Boden, Deckel und vier Wände, alle Kanten gezinkt (ClosedBox) |
| **Offene Box / Schublade** | `offen` | ohne Deckel, optional Griffloch in der Vorderwand (OpenBox / TypeTray) |
| **Box mit Schiebedeckel** | `schiebedeckel` | Deckel gleitet zwischen eingeleimten Schienen, Vorderwand niedriger, Griffloch im Deckel |
| **Box mit Scharnierdeckel** | `scharnier` | Stülpdeckel mit Wangen außen, Stift hinter der Rückwand; Korpus und Deckel als Komponenten mit Drehgelenk (siehe unten) |
| **Box mit Stülpdeckel** | `stuelp` | offene Box plus Deckel, der außen über die Wände greift (TwoPiece) |
| **Box auf Sockelplatte** | `sockel` | Wände stecken mit Zapfen in einer überstehenden Grundplatte mit runden Ecken (BasedBox) |
| **Kiste mit Griffen** | `kiste` | offene Kiste mit Grifflöchern in den Seitenwänden (Crate) |
| **Schale mit Trennwänden** | `trennschale` | Trennwände stecken lose in Kerben der Seitenwände und lassen sich umsetzen (DividerTray) |
| **Fach-Einsatz für Schubladen** | `einsatz` | nur Teiler über Kreuz, ohne Boden und Wände; Breite/Tiefe = Innenmaß der Schublade (TrayInsert) |
| **Winkel / Buchstütze** | `winkel` | Boden und Rückwand, wahlweise mit Seitenwänden (HalfBox) |
| **Box mit schräger Oberkante** | `schraeg` | vier eigene Eckhöhen, die Wände laufen schräg (UnevenHeightBox) |
| **Elektronikgehäuse** | `gehaeuse` | Deckel verschraubt, Muttern in T-Schlitzen der Wände, optional Befestigungslöcher im Boden (ElectronicsBox) |
| **Rack-Gehäuse 10″ / 19″** | `rack` | Frontplatte mit Langlöchern für Käfigmuttern, Gehäuse dahinter passt zwischen die Schienen (Rack10/19Box) |
| **Rack für Raspberry Pi & Co.** | `pirack` | U-Rahmen mit Etagen, Bohrbild für Pi 3/4/5 oder Pi Zero (SBCMicroRack) |
| **Gridfinity-Grundplatte** | `gridfinity` | Rasterplatte 42 mm mit Öffnungen, Bodenplatte und optional Magnetlöcher (GridfinityBase) |
| **Flexbox mit Flex-Deckel** | `flexbox` | Seitenteile mit Profil, darum ein verzinkter Flex-Streifen, dessen freier Teil der Deckel ist; fünf Bauformen (FlexBox, FlexBox2, FlexBox4, FlexBox5, DoubleFlexDoorBox) |
| **Box mit runden Ecken (Flex)** | `rundbox` | senkrechte Ecken als Lebendscharnier, rund oder abgeschrägt (RoundedBox, AngledBox) |
| **Runde Dose** | `dose` | ganze Wand als Lebendscharnier |
| **Vieleck-Box** | `vieleck` | 3 bis 12 Ecken, verrundet (RegularBox) |
| **Herz-Box** | `herz` | Herzform; die Wand biegt sich auch in die Kerbe (HeartBox) |
| **Sarg-Box** | `sarg` | sechseckige Sargform (Coffin) |
| **Rollladenbox** | `rollladen` | Deckel ist ein biegsamer Rollladen in einer Nut der doppelten Seitenwände (ShutterBox) |
| **Kleinteile-Schale mit Rampen** | `rampenschale` | offene Fächerschale mit schräger Rampe je Fach (SmallPartsTray) |
| **Fächerregal mit schrägen Fronten** | `faecherregal` | aufrechtes Regal aus Fächern, jede Front nach vorn geneigt (BinTray) |
| **Kerftest** | `kerftest` | Prüfkamm mit vorkompensierten Schlitzen und Messstreifen aus 10 Stäben |

### Scharnier als Gelenk

Beim Scharnierdeckel (3D-Modell) legt das Plugin zwei Komponenten an, **Box Korpus** (geerdet) und
**Box Deckel**, und verbindet sie mit dem Drehgelenk **Box Scharnier** genau auf der Stiftachse. Der
Deckel lässt sich damit im Entwurf am Gelenk aufziehen, per `joint.drive` öffnen oder in einer
Bewegungsstudie animieren. Die Grenze des Gelenks reicht von 0° (zu) bis zum echten Anschlag, an dem
der Deckel hinten den Korpus berührt; das Plugin misst ihn nach dem Bauen mit `joint.find_limits` und
nennt ihn in der Rückmeldung (`gelenk.oeffnung_grad`, bei der Standardbox 169,5°). Ein positiver Winkel
hebt den Deckel vorne an. Öffnen lässt er sich über **Zusammenbau › Gelenke antreiben** (Drive Joints).

### Flexbox mit Flex-Deckel

Wie die FlexBox-Generatoren von boxes.py: Zwei flache **Seitenteile** tragen das Profil der Box, ein
**Flex-Streifen** läuft darum herum und ist mit Fingerzinken an den Seitenteilen befestigt. Der Teil des
Streifens ohne Zinken ist der **Deckel**: Er klappt über den Flex-Bogen auf und rastet mit einem
**Riegel** ein (Nase am Seitenteil, Aussparung im Streifen; **Riegellänge** 0 = 8 × Materialstärke).

| Bauform | boxes.py | Aufbau |
|---|---|---|
| Oben rund, Deckel bis zur Frontplatte | FlexBox2 | Boden und Frontplatte gezinkt, der Deckel läuft über beide oberen Bögen und endet mit dem Riegel auf der Frontplatte |
| Oben rund, ganze Front klappt auf | FlexBox4 | wie oben ohne Frontplatte: die Klappe reicht bis vor den Boden, Riegel unten |
| Alle Ecken rund | FlexBox | ohne Bodenplatte, der Streifen läuft ganz herum |
| Kapsel | FlexBox5 | Profil aus zwei Kreisen (**Durchmesser hinten / vorn**) mit Tangenten, Höhe ergibt sich daraus |
| Zwei Türen | DoubleFlexDoorBox | liegend: Boden und Deckel tragen den Grundriss, vorn öffnen zwei Türen zur Mitte |

Breite ist der Abstand der Seitenteile (bei der Doppeltür die Breite des Grundrisses), **Eckenradius**
der Biegeradius (mindestens 2 × Materialstärke). Den Streifen vorsichtig vorbiegen, in die Seitenteile
stecken und an den Zinken leimen; der Deckel bleibt frei.

### Runde Flex-Boxen (Lebendscharnier)

Bei `rundbox`, `dose`, `vieleck`, `herz` und `sarg` ist die Wand ein Streifen, der sich um den Umriss
biegt. Wo er sich biegt, hat er ein Schlitzmuster (Lebendscharnier): Spalten im **Abstand der
Schlitzreihen** (Standard 1,5 mm), unterbrochen von **Stegen** (3 mm), jede zweite Spalte um eine halbe
Teilung versetzt; diese Spalten laufen offen durch beide Ränder (wie bei boxes.py), damit auch die
Randstreifen biegsam sind. An Laschen und Aussparungen bleiben sie geschlossen. Die Schlitze werden
**geschnitten**, nicht graviert. Engster Biegeradius: 2 ×
Materialstärke.

- **Wandstücke**: Die Wand ist in Stücke geteilt, die stumpf aneinanderstoßen (Standard: mindestens 2,
  je höchstens etwa 38 cm, damit sie auf A3 passen). Die erste Fuge liegt mitten auf der längsten Geraden.
- **Laschen** an Unter- und Oberkante greifen in Aussparungen am Rand von Boden und Deckel und sitzen
  dort bündig; ihre Breite ist die **Fingerbreite** (0 = doppelte Materialstärke).
- **Deckel**: *aufgelegt* (Deckelplatte plus kleinere Einlage darunter, die innen in die Wand greift;
  **Spiel** ist die Luft dazu), *fest* (mit Laschen wie der Boden) oder *ohne*.
- Im 3D-Modell ist jedes Wandstück ein gebogener Körper samt Laschen; die Laserform ist der flache
  Streifen. Die Länge wird auf der Mittellinie gemessen, wo sich das Holz beim Biegen nicht dehnt.

Das Holz vorsichtig vorbiegen; bei engen Radien hilft leichtes Anfeuchten.

### Rollladenbox

Die Seiten sind doppelt: außen eine volle Platte, innen ein **Rand** (Ring) und ein **Kern**. Zwischen
beiden bleibt eine Nut (Materialstärke + Spiel), in der der **Rollladen** läuft, ein Streifen mit
Lebendscharnier über die ganze Länge. Geschlossen liegt er auf der festen **Front** (Fronthöhe, Standard
ein Drittel) und läuft über die gerundete Vorderkante (**Eckenradius**, Standard 40 mm) bis nach hinten;
geöffnet verschwindet er innen an der Rückseite nach unten. Kern und Rand auf die Außenwände leimen, den
Rollladen von hinten unten einfädeln, eine kleine Griffleiste vorn aufleimen.

### Schräge Böden

- **Kleinteile-Schale** (`rampenschale`): offene Schale mit Fächern; in jedem Fach liegt vorn, hinten
  oder an beiden Seiten eine Rampe (**Winkel** 15–75°, **Rampenhöhe** 0 = halbe Höhe), über die sich
  Schrauben oder Spielsteine herausschieben lassen.
- **Fächerregal** (`faecherregal`): aufrecht stehende Fächerschale; **Reihen** gibt die Fachhöhen von
  unten nach oben an (z. B. `60*3`), **Fächer in der Breite** die Spalten. Jede Zelle bekommt eine nach
  vorn geneigte Front (**Winkel** 0–45°, Standard 20°).

Beide Platten werden eingeleimt; sie liegen ohne Zapfen zwischen den Teilern.

Boxen mit Boden und Wänden können **Fächer** bekommen: Teiler mit Zapfen in Boden und Wänden, über
Kreuz halb eingeschlitzt. Alle Typen mit Wänden können **Ausschnitte** bekommen (siehe unten).

## Ausschnitte

Im Abschnitt **Ausschnitte** stehen Löcher für Lüfter, Motoren, Buchsen, Schalter oder Kabel,
mehrere durch `;` getrennt:

```
<wand> <art> <größe> [@ x,y]
```

| Teil | Werte |
|---|---|
| Wand | `vorne`, `hinten`, `links`, `rechts`, `deckel` (oder `oben`), `boden` (oder `unten`) |
| `rund <Ø>` | rundes Loch, z. B. `rund 12` für eine Buchse |
| `rechteck <B>x<H>` | Rechteck, z. B. `rechteck 20x10` für einen Wippschalter |
| `luefter <größe>` | Lüfteröffnung mit vier Schraublöchern: 25, 30, 40, 50, 60, 70, 80, 92, 120, 140 |
| `nema <17\|23>` | Schrittmotor: Mittelloch für den Bund plus vier Schraublöcher |
| `@ x,y` | Versatz der Mitte von der Wandmitte in mm, **von außen gesehen** (x nach rechts, y nach oben); ohne = mittig |

Beispiel: `hinten luefter 80; vorne rund 12 @ -30,0; vorne rechteck 20x10 @ 25,0`

Die englischen Wörter (`back fan 80; front round 12 @ -30,0`) gehen in beiden Paketen. Ein
Ausschnitt, der über die Wand hinausragt (1 mm Rand), einen Teiler-Schlitz trifft oder an einer
Wand liegt, die der Typ nicht hat, wird mit Grund gemeldet. `deckel` ist beim Schiebe-, Scharnier- und
Stülpdeckel die Deckelplatte. Maße dürfen ein Dezimalkomma haben (`rund 12,5`). Bei der schrägen Box darf er nicht
über der Schräge liegen; beim Rack-Gehäuse ist `vorne` die Frontplatte.

## Kerftest

![Kerftest-Layout](docs/kerftest-layout.png)

Der Laser verdampft beim Schneiden eine schmale Fuge, die Schnittbreite (Kerf). Ohne Ausgleich
werden Zinken dadurch zu schmal und Schlitze zu breit, die Box wackelt. Der Kerftest ermittelt
den Wert, den du danach bei den Boxen unter **Schnittbreite (Kerf)** einträgst.

**Was entsteht:** ein Prüfkamm mit mehreren Schlitzen oben und ein Messstreifen aus 10 Stäben.

**Unter jedem Schlitz steht sein Kerf-Wert** in mm, genau so geschrieben, wie du ihn im Feld
**Schnittbreite (Kerf)** einträgst (mit Punkt, z. B. `0.15`). Die Zahlen sind dünne
Markierungslinien in Sieben-Segment-Form: mit wenig Leistung gravieren oder ritzen. Beim Export mit
**getrennten Ebenen** liegen sie auf der eigenen Ebene `MARK` (grün), damit du ihr in der
Laser-Software eine Gravur-Einstellung geben kannst. In der Vorschau oben sind sie grün.

| Wert unter dem Schlitz | Schlitz | gezeichnete Breite bei 3 mm Material |
|---|---|---|
| 0.00 | 1 (ganz links) | 3,00 mm |
| 0.05 | 2 | 2,95 mm |
| 0.10 | 3 | 2,90 mm |
| 0.15 | 4 | 2,85 mm |
| 0.20 | 5 | 2,80 mm |
| 0.25 | 6 | 2,75 mm |
| 0.30 | 7 (ganz rechts) | 2,70 mm |

Jeder Schlitz ist um seinen Kerf-Wert schmaler gezeichnet als das Material dick ist. Schneidet der
Laser genau diese Fugenbreite weg, ist der Schlitz danach exakt so breit wie das Material.

**Schritt für Schritt:**

1. Das Material mit dem Messschieber messen und genau diese Stärke im Dialog eintragen.
2. Das Laser-Layout exportieren und mit deinen normalen Schneide-Einstellungen schneiden. Einen
   Kerf-Ausgleich in der Laser-Software dabei ausschalten, sonst wird doppelt ausgeglichen. Die
   Zahlen nur gravieren oder ritzen (Ebene `MARK`), nicht durchschneiden.
3. Ein Reststück desselben Materials mit sauber geschnittener Kante nacheinander in die Schlitze
   stecken, von links (am lockersten) nach rechts (am strammsten).
4. Bewerten:
   - **zu locker:** das Stück fällt heraus oder wackelt;
   - **passend:** es lässt sich mit leichtem Daumendruck einschieben, sitzt fest und wackelt nicht;
   - **zu stramm:** geht nur mit Gewalt oder gar nicht hinein.
5. Den Wert unter dem passenden Schlitz ablesen. Liegt die beste Passung zwischen zwei Schlitzen,
   den Mittelwert der beiden nehmen.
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
Schritt verkleinern, zum Beispiel 0,02 mm; die Werte stehen dann mit drei Nachkommastellen da,
wenn nötig. Die Rückmeldung des Plugins nennt dieselbe Anleitung mit den Werten des erzeugten
Kamms. Die Zahlen stehen nur im Laser-Layout, nicht im 3D-Modell.

## Felder

- **Breite / Tiefe / Höhe**: Innenmaße (wie boxes.py). Mit *Maße sind Außenmaße* passt das ganze Teil
  genau in diese Maße, samt Deckel, Lagerauge des Scharniers und überstehender Grundplatte; bei der
  schrägen Box werden die Eckhöhen entsprechend umgerechnet.
  Rack, Pi-Rack und Gridfinity haben feste bzw. eigene Maße und blenden sie aus. Dose und Vieleck nehmen
  einen **Durchmesser**, das Herz nur die Breite, das Fächerregal die **Reihen** statt der Höhe.
- **Materialstärke**, **Fingerbreite** (0 = doppelte Stärke).
- **Schnittbreite (Kerf)**: die Laserfuge. Nur das Laser-Layout wird um die halbe Fuge
  vergrößert (Außenkonturen größer, Löcher kleiner); das 3D-Modell bleibt maßhaltig.
- **Fächer in der Breite / Tiefe**: Fachmaße in mm, z. B. `40*3`, `30:50:30` oder `20*2:50`.
  Sind sie gesetzt, ergeben sie Breite bzw. Tiefe (Fächer + Teiler).
- **Teilerhöhe**: 0 = so hoch wie möglich (beim Schiebedeckel unterhalb der Schienen).
- **Erzeugen**: 3D-Modell + Laser-Layout, nur 3D oder nur Layout.
- **Plattenformat**: Vorlage für das Material, auf das das Layout verteilt wird: DIN A5 bis A1
  (quer) oder 300 × 200, 400 × 300, 600 × 400, 600 × 300 mm. **Frei** blendet
  **Plattenbreite** (und beim Export **Plattenhöhe**) zum Eintippen ein.
- **Abstand der Teile**: Mindestabstand im Layout.
- Schiebedeckel: **Spiel**, **Höhe untere Schiene**, **Griffloch im Deckel**.
- Scharnier: **Stiftdurchmesser** (gebohrt mit +0,2 mm), **Deckelhöhe** (0 = automatisch), **Spiel**.
- Stülpdeckel: **Deckelhöhe** (0 = automatisch, etwa ein Drittel der Box), **Spiel**.
- Sockelplatte: **Überstand der Grundplatte**.
- Kiste: **Griffe in den Seitenwänden**.
- Winkel: **Seitenwände** (aus = nur Boden und Rückwand).
- Schräge Box: **Eckhöhen** als Innenhöhen `vorne links, vorne rechts, hinten rechts, hinten links`,
  z. B. `60, 60, 30, 30`.
- Gehäuse: **Schraube** (M2.5 bis M5), **Schraubenlänge** (unter dem Kopf), **Befestigungslöcher im Boden**.
- Rack: **Rack** 10″ oder 19″, **Höheneinheiten (HE)**, **Tiefe**.
- Pi-Rack: **Board** (Pi 3/4/5 oder Pi Zero), **Etagen**, **Etagenabstand**.
- Gridfinity: **Felder in der Breite / Tiefe** (je 42 mm), **Öffnung je Feld**, **Bodenplatte darunter**,
  **Magnetlöcher (6 × 2 mm)** (nur mit Bodenplatte, dort sitzen sie).
- Flexbox: **Bauform**, **Eckenradius**, **Riegellänge**, bei der Kapsel **Durchmesser hinten / vorn**;
  **Abstand der Schlitzreihen**, **Stegbreite**.
- Runde Flex-Boxen: **Deckel**, **Eckenradius** (beim Herz die Spitze), bei der runden Box **Ecken** rund oder
  abgeschrägt, beim Vieleck die Zahl der **Ecken**; **Abstand der Schlitzreihen**, **Stegbreite**,
  **Wandstücke** (0 = automatisch).
- Rollladenbox: **Eckenradius** der Vorderkante, **Fronthöhe**, **Spiel** in der Nut, Schlitzmuster.
- Kleinteile-Schale: **Rampen** (vorn, hinten, beide), **Winkel**, **Rampenhöhe**.
- Fächerregal: **Reihen**, **Fächer in der Breite**, **Winkel** und **Höhe** der Fronten.

Ein Lauf darf höchstens 250 SolidCraft-Befehle absetzen (etwa 60 Teile); bei sehr vielen Fächern meldet
das Plugin das und schlägt vor, 3D-Modell und Laser-Layout getrennt zu erzeugen.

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

- **Ebenen / Farben**: alles auf einer Ebene (rot), oder Außenkonturen `OUTLINE` (rot),
  Innenkonturen `CUT` (blau) und Markierungen wie die Kerftest-Zahlen `MARK` (grün), um innen
  zuerst zu schneiden und Markierungen nur zu gravieren.
- **Plattenrahmen mitschreiben**: auf eigener Ebene `FRAME` (grau), zum Ausrichten.
- **Plattenformat** (DIN A5 bis A1 oder gängige Lasergrößen, sonst **Frei** mit **Plattenbreite ×
  Plattenhöhe**), **Randabstand**, **Abstand der Teile**, **Teile um 90° drehen erlaubt** (aus bei
  Holz mit Maserrichtung) und welche **Laser-Layouts** (leer = alle).

DXF ist R12 mit Linien, Bögen und Kreisen (liest praktisch jede Laser-Software), SVG in mm. Die
Konturen sind schon kerf-kompensiert: in der Laser-Software keinen Ausgleich mehr einstellen.

**Laser-Platten anlegen** (Kachel im Laser-Box-Fenster, Paket `laser-box`) legt dieselbe Aufteilung als Skizzen
`Laser Platte 1, 2, …` unter den Layouts an, mit dem Plattenrahmen als Hilfslinie: zum
Anschauen und Prüfen im Entwurf. Ein neuer Lauf mit demselben Namen ersetzt die alten Platten.

Die Verteilung arbeitet mit den umschließenden Rechtecken der Teile (MaxRects, mehrere
Sortierungen, die beste gewinnt). Was sich im Layout berührt, bleibt zusammen, etwa die Stäbe
des Kerf-Messstreifens; offene Linien innerhalb eines Teils bleiben bei ihm. Kurze Striche (unter 6 mm,
etwa die Kerftest-Zahlen) gelten als Markierung (`MARK`), längere wie die Schlitze des Lebendscharniers
werden geschnitten. Ein
Teil, das nicht auf die Platte passt, wird mit Größe gemeldet.

Einzelne Layouts lassen sich weiterhin direkt exportieren: Kontextmenü der Skizze oder
`sketch.export_dxf` mit `{"sketch": "Box Laser-Layout", "path": "…"}`.

## Rechte

`laser-box` braucht die Befehlsgruppe **file**, weil `sketch.insert_svg` und `sketch.insert_dxf`
dort einsortiert sind. Es nutzt sie nur, um erzeugte Konturen als Text in Skizzen einzufügen; es
liest und schreibt keine Dateien. Für den Scharnierdeckel nutzt es außerdem `component.create`,
`component.move_bodies` und `joint.*`; die gehören zu keiner Befehlsgruppe. `laser-box-export` braucht gar keine Rechte: Es liest den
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
(cd laser-box-src && cargo test --release)          # Kerf-Versatz, Nesting, Ausschnitte, Außenmaße, DXF/SVG/ZIP
```

Die Testfälle (`<paket>/tests/*.json`) decken jeden Typ, Ausschnitte samt Fehlermeldungen und die
Plattenformate ab: 64 im deutschen, 32 im englischen Paket, 7 und 4 in den Export-Paketen.

Zwei Cargo-Features wählen die Variante: `en` die Sprache (alle Texte stehen als
`t!("deutsch", "english")` nebeneinander) und `exporter` das Export-Plugin (WIT-Welt
`exporter-plugin` statt `command-plugin`). `gen_manifest.py all` schreibt alle vier `plugin.json`.

`cargo run --bin plan -- dxf '{"plattenformat":"a3","format":"beide"}' a.json b.json` verteilt
Layouts (Antworten von `sketch.inspect` als `.json`, oder `.dxf`) auf Platten und schreibt die
Exportdateien nach `sheets/`.

`cargo run --bin plan -- box '{"typ":"gehaeuse","ausschnitte":"hinten luefter 40"}'` (in `laser-box-src`,
englisch mit `--features en`) schreibt ein `solidcraft-cli run`-Skript (`script.json`) und das Layout
(`layout.svg`), ganz ohne SolidCraft-GUI.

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
| `laser-box-src/src/panel.rs` | Platten mit Zinkenkanten, Ecken, Löchern, Lage im Raum und Wandrolle |
| `laser-box-src/src/boxes.rs` | Grundtypen, Wände, Fächer, Kerftest und die Verteilung auf alle Typen |
| `laser-box-src/src/extra.rs` | die weiteren Bauarten: Stülpdeckel, Sockel, Kiste, Trennschale, Einsatz, Winkel, Schräg, Gehäuse, Rack, Pi-Rack, Gridfinity |
| `laser-box-src/src/cutouts.rs` | Ausschnitte: Syntax, Lüfter-/NEMA-Bohrbilder, Prüfung auf Rand und Kollision |
| `laser-box-src/src/flexlid.rs` | Flexbox mit Flex-Deckel: Profile der fünf Bauformen, Seitenteile mit Zinken und Riegelnase, Streifen mit Aussparungen |
| `laser-box-src/src/flex.rs` | runde Flex-Boxen: Umrisse aus Geraden und Bögen, Wandband, Streifen mit Laschen und Lebendscharnier, Rollladenbox |
| `laser-box-src/src/trays.rs` | Kleinteile-Schale mit Rampen und Fächerregal mit schrägen Fronten |
| `laser-box-src/src/nest.rs` | Laser-Platten: Skizzen lesen, Kanten verketten, Teile gruppieren, auf Platten verteilen (MaxRects), DXF/SVG/ZIP schreiben |
| `laser-box-src/src/plan.rs` | Formularwerte → SolidCraft-Befehle (Skizze, SVG-Import, Extrusion), Plattenformate |
| `laser-box-src/src/lib.rs` | die Wasm-Komponenten (WIT `craft:plugin@0.2.0`): Befehle und Exporter |

## Lizenz

MIT oder Apache-2.0, nach Wahl.

# Laser-Box – a boxes.py-style plugin for SolidCraft

[Deutsch](README.de.md) · **English**

![The four basic types](docs/preview.png)

Finger-jointed boxes for the laser cutter, modelled on [boxes.py](https://boxes.hackerspace-bamberg.de),
right inside [SolidCraft](https://solidcraft.io): as a true-to-size 3D model (every panel its own body,
assembled) and as a flat laser layout in a sketch, with kerf compensation. 24 designs plus a kerf test,
including flex boxes with a flex lid as in boxes.py, rounded boxes with living hinges and a shutter box.

![More designs](docs/new-types.png)

![Flex boxes: front panel, flap, all round, capsule, double door](docs/flexbox-forms.png)

![Rounded flex boxes and sloped floors](docs/flex-types.png)

## Install

There are four packages built from the same code: the boxes and the file export, each in German and
English.

| Package | What | Language | File in the release |
|---|---|---|---|
| `laser-box-en` | boxes, kerf test, laser sheets in the design | English | `laser-box-en.zip` |
| `laser-box-export-en` | File › Export › Laser sheets | English | `laser-box-export-en.zip` |
| `laser-box` | the same in German | German | `laser-box.zip` |
| `laser-box-export` | the same in German | German | `laser-box-export.zip` |

SolidCraft allows one kind of entry per plugin (commands *or* exporters), so the export is a package
of its own. Plugins get neither translations nor the UI language, so you pick the language by the
package: `laser-box-en` + `laser-box-export-en`, or the two German ones.

In SolidCraft (0.61 or later) open **Settings › Plugins** and install from GitHub:

| Package | Enter |
|---|---|
| Boxes, English | `gbomacfly/solidcraft-laser-box@v0.9.1-en` |
| Export, English | `gbomacfly/solidcraft-laser-box@v0.9.1-export-en` |
| Boxes, German | `gbomacfly/solidcraft-laser-box` |
| Export, German | `gbomacfly/solidcraft-laser-box@v0.9.1-export` |

SolidCraft installs only from a release with exactly one plugin zip, so each version has four
releases: `v0.9.1` with the German boxes is the latest release, which SolidCraft offers as an update;
the other three (not marked as latest) end in `-export`, `-en` or `-export-en`. These three packages do
not find updates by themselves: install again with the new tag for a new version. Or download the zips
from the [releases](https://github.com/gbomacfly/solidcraft-laser-box/releases) and pick them with
**Install plugin…**.

## Usage

The Model tab gets exactly one button, **Laser-Box**. It opens a window, **What to build?**, with
preview tiles (26 tiles, so scroll): the 25 types and, as the last tile, **Lay out
laser sheets**. **Next** opens the form of the chosen item with exactly its fields (sections can be
collapsed). **Create** builds it; the preview shows it while you type. The files for the laser are
written by **File › Export › Laser sheets**: SolidCraft opens the save dialog only from there, so the
export is not in the toolbar.

The Plugins menu also lists the types one by one, as a shortcut. (A SolidCraft version with `host_ui`
can hide them there; 0.61 does not support that yet.)

For scripts and MCP every type is its own command, `laser-box-en.<key>` with the key from the table,
e.g. `laser-box-en.geschlossen` or `laser-box-en.gridfinity`. The ids and parameter names are the same
in both packages, so scripts work with either; only texts, part names and reply keys differ.

| Type | Key | What you get |
|---|---|---|
| **Closed box** | `geschlossen` | bottom, top and four walls, every edge finger-jointed (ClosedBox) |
| **Open box / drawer** | `offen` | no top, optional grip hole in the front wall (OpenBox / TypeTray) |
| **Box with sliding lid** | `schiebedeckel` | lid slides between glued-in rails, lower front wall, grip hole in the lid |
| **Box with hinged lid** | `scharnier` | lid with cheeks outside the walls, pin behind the back wall; body and lid as components with a revolute joint (see below) |
| **Box with slip-over lid** | `stuelp` | open box plus a lid that reaches down over the walls (TwoPiece) |
| **Box on a base plate** | `sockel` | walls sit with tabs in a larger base plate with rounded corners (BasedBox) |
| **Crate with handles** | `kiste` | open crate with handle holes in the side walls (Crate) |
| **Tray with removable dividers** | `trennschale` | dividers sit loosely in notches of the side walls and can be moved (DividerTray) |
| **Drawer insert** | `einsatz` | only crossed dividers, no bottom or walls; width/depth = inside of the drawer (TrayInsert) |
| **Corner / bookend** | `winkel` | bottom and back wall, with or without side walls (HalfBox) |
| **Box with sloped top** | `schraeg` | four corner heights of their own, the walls slope (UnevenHeightBox) |
| **Electronics enclosure** | `gehaeuse` | screwed-on lid, nuts in T-slots of the walls, optional mounting holes in the bottom (ElectronicsBox) |
| **Rack enclosure 10″ / 19″** | `rack` | front panel with slots for cage nuts, the case behind it fits between the rails (Rack10/19Box) |
| **Rack for Raspberry Pi & co.** | `pirack` | U-frame with shelves, hole pattern for Pi 3/4/5 or Pi Zero (SBCMicroRack) |
| **Gridfinity base plate** | `gridfinity` | 42 mm grid plate with openings, base plate and optional magnet holes (GridfinityBase) |
| **Flex box with flex lid** | `flexbox` | side parts with the profile, around them a finger-jointed flex strip whose free part is the lid; five designs (FlexBox, FlexBox2, FlexBox4, FlexBox5, DoubleFlexDoorBox) |
| **Box with rounded corners (flex)** | `rundbox` | vertical corners as living hinges, round or chamfered (RoundedBox, AngledBox) |
| **Round tin** | `dose` | the whole wall is a living hinge |
| **Polygon box** | `vieleck` | 3 to 12 corners, rounded (RegularBox) |
| **Heart box** | `herz` | heart shape; the wall also bends into the notch (HeartBox) |
| **Coffin box** | `sarg` | hexagonal coffin shape (Coffin) |
| **Shutter box** | `rollladen` | the lid is a flexible shutter in a groove of the double side walls (ShutterBox) |
| **Small parts tray with ramps** | `rampenschale` | open tray with compartments and a sloped ramp in each (SmallPartsTray) |
| **Bin shelf with sloped fronts** | `faecherregal` | upright shelf of bins, each front tilted forward (BinTray) |
| **Kerf test** | `kerftest` | test comb with pre-compensated slots and a measuring strip of 10 bars |

### The hinge as a joint

For the hinged lid (3D model) the plugin makes two components, **Box Body** (grounded) and **Box Lid**,
and joins them with the revolute joint **Box Hinge** right on the pin axis. In the design you can then
drag the lid open at the joint, open it with `joint.drive` or animate it in a motion study. The joint's
limits run from 0° (closed) to the real stop where the back of the lid touches the body; the plugin
measures it after building with `joint.find_limits` and reports it (`joint.opening_deg`, 169.5° for the
default box). A positive angle lifts the front of the lid. Open it with **Assemble › Drive Joints**.

### Flex box with flex lid

Like the FlexBox generators of boxes.py: two flat **side parts** carry the profile of the box, a **flex
strip** runs around them and is fixed to the side parts with finger joints. The part of the strip without
fingers is the **lid**: it opens by bending at the flex arc and clicks shut with a **latch** (a nose on the
side part, a notch in the strip; **latch length** 0 = 8 × the thickness).

| Design | boxes.py | Build |
|---|---|---|
| Rounded top, lid down to the front panel | FlexBox2 | bottom and front panel finger-jointed; the lid runs over both top arcs and ends with the latch on the front panel |
| Rounded top, the whole front opens | FlexBox4 | as above without a front panel: the flap reaches down past the bottom, latch at the bottom |
| All corners round | FlexBox | no bottom plate, the strip runs all the way round |
| Capsule | FlexBox5 | profile of two circles (**back / front diameter**) with tangents; the height follows from them |
| Two doors | DoubleFlexDoorBox | lying down: bottom and top carry the outline, two doors open towards the middle at the front |

Width is the distance between the side parts (for the double door the width of the outline), **corner
radius** the bend radius (at least 2 × the thickness). Pre-bend the strip gently, slot it into the side
parts and glue it at the fingers; the lid stays free.

### Rounded flex boxes (living hinge)

For `rundbox`, `dose`, `vieleck`, `herz` and `sarg` the wall is a strip that bends around the outline.
Where it bends it has a slit pattern (living hinge): columns at the **slit row spacing** (default
1.5 mm), interrupted by **bridges** (3 mm), every other column shifted by half a pitch; those columns run open through both edges (as in boxes.py) so
the edge strips can bend too. At tabs and notches they stay closed. The slits are **cut**, not engraved. Tightest bend radius: 2 × the material thickness.

- **Wall pieces**: the wall is split into pieces that butt against each other (default: at least 2, each
  at most about 38 cm so they fit on A3). The first seam sits in the middle of the longest straight.
- **Tabs** along the bottom and top edges sit flush in notches at the edge of the bottom and lid; their
  width is the **finger width** (0 = twice the thickness).
- **Lid**: *loose* (lid plate plus a smaller insert below that fits inside the wall; **clearance** is the
  play), *fixed* (with tabs like the bottom) or *none*.
- In the 3D model each wall piece is a bent body including its tabs; the laser shape is the flat strip.
  Lengths are measured on the centre line, where the wood does not stretch when bent.

Pre-bend the wood gently; slightly dampening it helps with tight radii.

### Shutter box

The sides are double: a full plate outside, and inside a **rim** (ring) and a **core**. Between them a
groove (thickness + clearance) stays open, in which the **shutter** runs, a strip with a living hinge
along its whole length. Closed, it rests on the fixed **front** (front height, default a third) and runs
over the rounded front edge (**corner radius**, default 40 mm) to the back; opened, it disappears
downwards inside the back. Glue the core and rim onto the outer walls, thread the shutter in from the
back bottom and glue a small grip strip onto its front.

### Sloped floors

- **Small parts tray** (`rampenschale`): open tray with compartments; each compartment gets a ramp at the
  front, back or both (**angle** 15–75°, **ramp height** 0 = half the height) to slide out screws or game
  pieces.
- **Bin shelf** (`faecherregal`): an upright bin tray; **rows** gives the bin heights from bottom to top
  (e.g. `60*3`), **compartments across the width** the columns. Each cell gets a forward-tilted front
  (**angle** 0–45°, default 20°).

Both are glued in; they sit between the dividers without tabs.

Boxes with a bottom and walls can get **compartments**: dividers with tabs into the bottom and walls,
half-slotted where they cross. Every type with walls can get **cutouts** (see below).

## Cutouts

The **Cutouts** section takes holes for fans, motors, sockets, switches or cables, several separated
by `;`:

```
<wall> <kind> <size> [@ x,y]
```

| Part | Values |
|---|---|
| Wall | `front`, `back`, `left`, `right`, `top` (or `lid`), `bottom` |
| `round <Ø>` | round hole, e.g. `round 12` for a socket |
| `rect <W>x<H>` | rectangle, e.g. `rect 20x10` for a rocker switch |
| `fan <size>` | fan opening with four screw holes: 25, 30, 40, 50, 60, 70, 80, 92, 120, 140 |
| `nema <17\|23>` | stepper motor: centre hole for the boss plus four screw holes |
| `@ x,y` | offset of the centre from the middle of the wall in mm, **seen from outside** (x to the right, y up); without it, centred |

Example: `back fan 80; front round 12 @ -30,0; front rect 20x10 @ 25,0`

The German words (`hinten luefter 80; vorne rund 12 @ -30,0`) work in both packages. A cutout that
reaches past the wall (1 mm margin), hits a divider slot or sits on a wall the type does not have is
reported with the reason. `top` is the lid plate for the sliding, hinged and slip-over lids. Sizes may use a
decimal comma (`round 12,5`). On the sloped box it must not lie above the slope; on the rack enclosure
`front` is the front panel.

## Kerf test

![Kerf test layout](docs/kerftest-layout.png)

The laser vaporises a narrow gap while cutting, the kerf. Without compensation, fingers end up too
narrow and slots too wide, and the box wobbles. The kerf test finds the value you then enter for your
boxes as **Kerf (cut width)**.

**What you get:** a test comb with several slots along the top and a measuring strip of 10 bars.

**Below every slot is its kerf value** in mm, written exactly as you enter it in the **Kerf (cut
width)** field (e.g. `0.15`). The numbers are thin seven-segment marking lines: engrave or score them
at low power. When exporting with **separate layers** they go on their own layer `MARK` (green), so
you can give it an engraving setting in your laser software. They are green in the picture above.

| Value below the slot | Slot | drawn width for 3 mm material |
|---|---|---|
| 0.00 | 1 (far left) | 3.00 mm |
| 0.05 | 2 | 2.95 mm |
| 0.10 | 3 | 2.90 mm |
| 0.15 | 4 | 2.85 mm |
| 0.20 | 5 | 2.80 mm |
| 0.25 | 6 | 2.75 mm |
| 0.30 | 7 (far right) | 2.70 mm |

Each slot is drawn narrower than the material thickness by its kerf value. If the laser removes exactly
that much, the slot ends up exactly as wide as the material.

**Step by step:**

1. Measure the material with calipers and enter exactly that thickness in the dialog.
2. Export the laser layout and cut it with your usual settings. Turn off any kerf compensation in the
   laser software, or it is applied twice. Only engrave or score the numbers (layer `MARK`), do not
   cut through them.
3. Push an offcut of the same material, with a cleanly cut edge, into the slots one after another,
   from left (loosest) to right (tightest).
4. Judge the fit:
   - **too loose:** the piece falls out or wobbles;
   - **right:** it slides in with light thumb pressure, holds firmly and does not wobble;
   - **too tight:** it only goes in by force or not at all.
5. Read the value below the slot that fits. If the best fit lies between two slots, take the average
   of the two.
6. **Cross-check with the measuring strip:** take out the 10 bars (each drawn 5 mm wide), lay them flat
   with their cut edges pressed together without gaps, and measure the total length L.
   Kerf = (50 − L) / 10. Example: L = 48.2 mm gives 0.18 mm.
7. The strip shows the pure kerf, the comb shows the fit in the real material. If they differ, use the
   comb's value for boxes: it also accounts for material tolerance and charred edges.
8. Enter the value for your boxes as **Kerf (cut width)**. It holds for this material, this thickness
   and these laser settings; test again for other wood or other power.

If no slot fits (all too loose or all too tight), shift the range with **Kerf from**, **Kerf to** and
**Step** and cut again. For finer steps, lower the step, for example to 0.02 mm; the values then get
three decimals where needed. The plugin's reply gives the same instructions with the values of the
comb it created. The numbers are only in the laser layout, not in the 3D model.

## Fields

- **Width / Depth / Height**: inner sizes (as in boxes.py). With *Sizes are outer sizes* the whole part
  fits exactly into these sizes, including the lid, the hinge lugs and an overhanging base plate; for the
  sloped box the corner heights are converted to match.
  Rack, Pi rack and Gridfinity have fixed or their own sizes and hide these. The tin and polygon take a
  **diameter**, the heart only the width, the bin shelf **rows** instead of the height.
- **Material thickness**, **Finger width** (0 = twice the thickness).
- **Kerf (cut width)**: the laser gap. Only the laser layout grows by half the kerf (outer contours
  larger, holes smaller); the 3D model stays true to size.
- **Compartments across the width / depth**: compartment sizes in mm, e.g. `40*3`, `30:50:30` or
  `20*2:50`. When set, they define the width or depth (compartments + dividers).
- **Divider height**: 0 = as high as possible (below the rails for the sliding lid).
- **Create**: 3D model + laser layout, 3D model only, or laser layout only.
- **Sheet size**: preset for the material the layout is spread over: DIN A5 to A1 (landscape) or
  300 × 200, 400 × 300, 600 × 400, 600 × 300 mm. **Free** shows **Sheet width** (and for the export
  **Sheet height**) to type in.
- **Gap between parts**: minimum gap in the layout.
- Sliding lid: **Clearance**, **Lower rail height**, **Grip hole** in the lid.
- Hinged lid: **Pin diameter** (drilled +0.2 mm), **Lid height** (0 = automatic), **Clearance**.
- Slip-over lid: **Lid height** (0 = automatic, about a third of the box), **Clearance**.
- Tray with dividers: **Clearance** of the dividers in their notches.
- Base plate: **Base plate overhang**.
- Crate: **Handles in the side walls**.
- Corner: **Side walls** (off = only bottom and back wall).
- Sloped box: **Corner heights** as inner heights `front left, front right, back right, back left`,
  e.g. `60, 60, 30, 30`.
- Enclosure: **Screw** (M2.5 to M5), **Screw length** (under the head), **Mounting holes in the bottom**.
- Rack: **Rack** 10″ or 19″, **Rack units (U)**, **Depth**.
- Pi rack: **Board** (Pi 3/4/5 or Pi Zero), **Levels**, **Level spacing**.
- Gridfinity: **Cells across / deep** (42 mm each), **Opening per cell**, **Base plate underneath**,
  **Magnet holes (6 × 2 mm)** (only with the base plate, where they sit).
- Flex box: **design**, **corner radius**, **latch length**, for the capsule **back / front diameter**;
  **slit row spacing**, **bridge width**.
- Rounded flex boxes: **lid**, **corner radius** (for the heart: the tip), for the rounded box round or chamfered
  **corners**, for the polygon the number of **corners**; **slit row spacing**, **bridge width**,
  **wall pieces** (0 = automatic).
- Shutter box: **corner radius** of the front edge, **front height**, **clearance** in the groove, slit pattern.
- Small parts tray: **ramps** (front, back, both), **angle**, **ramp height**.
- Bin shelf: **rows**, **compartments across the width**, **angle** and **height** of the fronts.

One run may send at most 250 SolidCraft commands (about 60 parts); with very many compartments the plugin
says so and suggests creating the 3D model and the laser layout separately.

Each run is one undo step. Further boxes are placed to the right of the existing ones automatically;
if the name is taken, it gets a number (Box, Box 2, …).

## Laser sheets and export

The parts of all laser layouts in the design are laid out on as few sheets of your material size as
possible. Two places do this, with the same settings:

**File › Export** (package `laser-box-export-en`) writes the files, with three entries:

- **Laser sheets (.dxf)** and **Laser sheets (.svg)**: all sheets side by side in one file. After
  the options comes the normal save dialog, with any name and folder.
- **Laser sheets, several files (.zip)**: one file per sheet, as DXF, SVG or both, with a file name
  of your choice (`Laser` gives `Laser-sheet-1.dxf` …). Then you choose a **folder**, or with
  **.zip…** a ZIP file. SolidCraft writes several files only into folders without links or special
  files; "Downloads" often has some, so use a new subfolder or the ZIP file.

Shared options:

- **Layers / colours**: everything on one layer (red), or outer contours `OUTLINE` (red), inner
  contours `CUT` (blue) and markings such as the kerf test numbers `MARK` (green), to cut the inside
  first and only engrave the markings.
- **Include the sheet frame**: on its own layer `FRAME` (grey), for alignment.
- **Sheet size** (DIN A5 to A1 or common laser sizes, otherwise **Free** with **sheet width ×
  sheet height**), **edge margin**, **gap between parts**, **allow turning parts by 90°** (off for
  wood with a grain direction) and which **laser layouts** (empty = all).

DXF is R12 with lines, arcs and circles (practically every laser program reads it), SVG is in mm.
The contours are already kerf-compensated: set no compensation in the laser software.

**Lay out laser sheets** (a tile in the Laser-Box window, package `laser-box-en`) adds the same layout as sketches
`Laser sheet 1, 2, …` below the layouts, with the sheet frame as construction geometry: to look at
and check in the design. Running it again with the same name replaces the old sheets.

The layout works with the parts' bounding rectangles (MaxRects, several sort orders, the best one
wins). Whatever touches in the layout stays together, such as the bars of the kerf measuring strip;
open lines inside a part stay with it. Short strokes (under 6 mm, such as the kerf test numbers) count
as markings (`MARK`); longer ones such as the living hinge slits are cut. A part too large for the sheet is reported with its
size.

Single layouts can still be exported directly: the sketch's context menu, or `sketch.export_dxf`
with `{"sketch": "Box Laser layout", "path": "…"}`.

## Permissions

`laser-box` needs the **file** command group, because `sketch.insert_svg` and `sketch.insert_dxf`
are filed there. It only uses it to insert generated contours as text into sketches; it reads and
writes no files. For the hinged lid it also uses `component.create`, `component.move_bodies` and
`joint.*`, which belong to no command group. `laser-box-export` needs no permissions at all: it only reads the design
(`document.inspect`, `sketch.inspect`), and SolidCraft writes the files where you put them in the
dialog.

The live preview of the box dialogs does not get the **file** group from SolidCraft; there the plugin draws the contours
directly as lines (arcs approximated, and with very many parts without holes and layout). **Create**
always builds exactly. In the design it stores (plugin data) only the right edge of its layouts, so the
next box lands beside them.

## Building

Requirements: Rust (`rustup` installs the Wasm target from `laser-box-src/rust-toolchain.toml`),
`cargo install wasm-tools`, Python 3 and `solidcraft-cli` (ships with SolidCraft).

```sh
./build.sh                                          # builds all four packages into dist/
for p in laser-box laser-box-en laser-box-export laser-box-export-en; do
  solidcraft-cli plugin check $p && solidcraft-cli plugin test $p --require-cases
done
(cd laser-box-src && cargo test --release)          # kerf offset, nesting, cutouts, outer sizes, DXF/SVG/ZIP
```

The test cases (`<package>/tests/*.json`) cover every type, cutouts including their error messages,
and the sheet formats: 64 in the German package, 32 in the English one, 7 and 4 in the export packages.

Two Cargo features pick the variant: `en` the language (every text sits side by side as
`t!("deutsch", "english")`) and `exporter` the export plugin (WIT world `exporter-plugin` instead of
`command-plugin`). `gen_manifest.py all` writes all four `plugin.json` files.

`cargo run --bin plan -- dxf '{"plattenformat":"a3","format":"beide"}' a.json b.json` lays layouts
(`sketch.inspect` replies as `.json`, or `.dxf`) out on sheets and writes the export files to `sheets/`.

`cargo run --bin plan --features en -- box '{"typ":"gehaeuse","ausschnitte":"back fan 40"}'` (in
`laser-box-src`) writes a `solidcraft-cli run` script (`script.json`) and the layout (`layout.svg`),
without the SolidCraft GUI.

CI builds and tests every push. To release: raise the version in `gen_manifest.py` and
`laser-box-src/Cargo.toml`, add to `CHANGELOG.md`, then `git tag v<version> && git push --tags`.
The release carries all four zips.

## Layout of the repository

| Path | Contents |
|---|---|
| `laser-box/` | the German package: `plugin.json` (from `gen_manifest.py`), icon, preview pictures, test cases |
| `laser-box-en/` | the English package: `plugin.json` and test cases; `build.sh` copies icon and pictures |
| `laser-box-export/`, `laser-box-export-en/` | the export packages: `plugin.json` and test cases |
| `laser-box-src/src/i18n.rs` | language switch (`t!`), number format and English reply keys |
| `laser-box-src/src/geom.rs` | contours of lines and arcs, kerf offset, SVG |
| `laser-box-src/src/panel.rs` | panels with finger-joint edges, corners, holes, position in space and wall role |
| `laser-box-src/src/boxes.rs` | basic types, walls, compartments, the kerf test and dispatch to all types |
| `laser-box-src/src/extra.rs` | the further designs: slip-over lid, base plate, crate, divider tray, insert, corner, sloped, enclosure, rack, Pi rack, Gridfinity |
| `laser-box-src/src/cutouts.rs` | cutouts: syntax, fan/NEMA hole patterns, checks for margin and collisions |
| `laser-box-src/src/flexlid.rs` | flex box with flex lid: profiles of the five designs, side parts with fingers and latch nose, strip with notches |
| `laser-box-src/src/flex.rs` | rounded flex boxes: outlines of lines and arcs, wall band, strips with tabs and living hinge, shutter box |
| `laser-box-src/src/trays.rs` | small parts tray with ramps and bin shelf with sloped fronts |
| `laser-box-src/src/nest.rs` | Laser sheets: read sketches, chain edges, group parts, lay them out (MaxRects), write DXF/SVG/ZIP |
| `laser-box-src/src/plan.rs` | form values → SolidCraft commands (sketch, SVG import, extrusion), sheet formats |
| `laser-box-src/src/lib.rs` | the Wasm components (WIT `craft:plugin@0.2.0`): commands and exporter |

## License

MIT or Apache-2.0, at your option.

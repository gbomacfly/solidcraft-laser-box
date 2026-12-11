# Laser-Box – a boxes.py-style plugin for SolidCraft

[Deutsch](README.de.md) · **English**

![The four box types](docs/preview.png)

Finger-jointed boxes for the laser cutter, modelled on [boxes.py](https://boxes.hackerspace-bamberg.de),
right inside [SolidCraft](https://solidcraft.io): as a true-to-size 3D model (every panel its own body,
assembled) and as a flat laser layout in a sketch, with kerf compensation.

## Install

The plugin comes in two languages, as two packages built from the same code:

| Package | Language | File in the release |
|---|---|---|
| `laser-box` | German | `laser-box.zip` |
| `laser-box-en` | English | `laser-box-en.zip` |

SolidCraft offers no translations for plugins and does not tell them the UI language, so you pick the
language by picking the package. Install only one of the two.

In SolidCraft (0.61 or newer) open **Settings › Plugins** and install `laser-box-en.zip` from the
[releases](https://github.com/gbomacfly/solidcraft-laser-box/releases) with **Install plugin…**.
SolidCraft then offers new releases as updates on its own.

## Usage

The Model tab gets a **Laser-Box** button. It first opens a small window, **What to build?**, with
preview tiles; **Next** opens the form of the chosen type with exactly its fields (sections can be
collapsed). **Create** builds it; the preview shows it while you type.

The Plugins menu also lists the types one by one, as a shortcut. (A SolidCraft version with `host_ui`
can hide them there; 0.61 does not support that yet.)

For scripts and MCP every type is its own command: `laser-box-en.geschlossen` (closed),
`laser-box-en.offen` (open), `laser-box-en.schiebedeckel` (sliding lid), `laser-box-en.scharnier`
(hinged lid), `laser-box-en.kerftest` (kerf test). The ids and parameter names are the same in both
packages, so scripts work with either; only texts, part names and reply keys differ.

| Type | What you get |
|---|---|
| **Closed box** | bottom, top and four walls, every edge finger-jointed (ClosedBox) |
| **Open box / drawer** | no top, optional grip hole in the front wall (OpenBox / TypeTray) |
| **Box with sliding lid** | lid slides between glued-in rails, lower front wall, grip hole in the lid |
| **Box with hinged lid** | lid with cheeks outside the walls, pin behind the back wall, opens past 100° |
| **Kerf test** | test comb with pre-compensated slots and a measuring strip of 10 bars |

Every type can get **compartments**: dividers with tabs into the bottom and walls, half-slotted where
they cross.

## Kerf test

![Kerf test layout](docs/kerftest-layout.png)

The laser vaporises a narrow gap while cutting, the kerf. Without compensation, fingers end up too
narrow and slots too wide, and the box wobbles. The kerf test finds the value you then enter for your
boxes as **Kerf (cut width)**.

**What you get:** a test comb with several slots along the top and a measuring strip of 10 bars.

**The holes below the slots** only number the slots, so you can count them. They have no other purpose:

| Holes below the slot | Slot | drawn for kerf (default) | drawn width for 3 mm material |
|---|---|---|---|
| 1 | 1 (far left) | 0.00 mm | 3.00 mm |
| 2 | 2 | 0.05 mm | 2.95 mm |
| 3 | 3 | 0.10 mm | 2.90 mm |
| 4 | 4 | 0.15 mm | 2.85 mm |
| 5 | 5 | 0.20 mm | 2.80 mm |
| 6 | 6 | 0.25 mm | 2.75 mm |
| 7 | 7 (far right) | 0.30 mm | 2.70 mm |

In general: **n holes = kerf from + (n − 1) × step.** Each slot is drawn narrower than the material
thickness by its kerf value. If the laser removes exactly that much, the slot ends up exactly as wide
as the material.

**Step by step:**

1. Measure the material with calipers and enter exactly that thickness in the dialog.
2. Export the laser layout and cut it with your usual settings. Turn off any kerf compensation in the
   laser software, or it is applied twice.
3. Push an offcut of the same material, with a cleanly cut edge, into the slots one after another,
   from left (1 hole, loosest) to right (tightest).
4. Judge the fit:
   - **too loose:** the piece falls out or wobbles;
   - **right:** it slides in with light thumb pressure, holds firmly and does not wobble;
   - **too tight:** it only goes in by force or not at all.
5. Count the holes below the slot that fits and read the kerf value from the table. If the best fit
   lies between two slots, take the average of the two.
6. **Cross-check with the measuring strip:** take out the 10 bars (each drawn 5 mm wide), lay them flat
   with their cut edges pressed together without gaps, and measure the total length L.
   Kerf = (50 − L) / 10. Example: L = 48.2 mm gives 0.18 mm.
7. The strip shows the pure kerf, the comb shows the fit in the real material. If they differ, use the
   comb's value for boxes: it also accounts for material tolerance and charred edges.
8. Enter the value for your boxes as **Kerf (cut width)**. It holds for this material, this thickness
   and these laser settings; test again for other wood or other power.

If no slot fits (all too loose or all too tight), shift the range with **Kerf from**, **Kerf to** and
**Step** and cut again. For finer steps, lower the step, for example to 0.02 mm. The plugin's reply
gives the same instructions with the values of the comb it created.

## Fields

- **Width / Depth / Height**: inner sizes (as in boxes.py), or outer sizes with *Sizes are outer sizes*.
- **Material thickness**, **Finger width** (0 = twice the thickness).
- **Kerf (cut width)**: the laser gap. Only the laser layout grows by half the kerf (outer contours
  larger, holes smaller); the 3D model stays true to size.
- **Compartments across the width / depth**: compartment sizes in mm, e.g. `40*3`, `30:50:30` or
  `20*2:50`. When set, they define the width or depth (compartments + dividers).
- **Divider height**: 0 = as high as possible (below the rails for the sliding lid).
- **Create**: 3D model + laser layout, 3D model only, or laser layout only.
- **Sheet width**, **Gap between parts**: how the layout is spread over the material.
- Sliding lid: **Clearance**, **Lower rail height**, **Grip hole** in the lid.
- Hinged lid: **Pin diameter** (drilled +0.2 mm), **Lid height** (0 = automatic), **Clearance**.

Each run is one undo step. Further boxes are placed to the right of the existing ones automatically;
if the name is taken, it gets a number (Box, Box 2, …).

## Laser DXF for a sheet size

The **Laser-DXF** button in the Model tab lays the parts of every laser layout in the design out on
as few sheets of your material size as possible and writes one DXF per sheet:

- **Sheet width × sheet height**, **edge margin** (free along all four edges) and **gap between
  parts**.
- **Allow turning parts by 90°**: turn it off for wood with a grain direction.
- **Laser layouts**: empty = every `… Laser layout` sketch in the design, or given names separated
  by commas. Several boxes share the same sheets.
- **Name**: `Laser` gives the sketches `Laser sheet 1, 2, …` and the files `Laser-sheet-1.dxf, …`.
  Exporting again with the same name replaces the old sheets.
- **DXF layers**: everything on layer 0, or outer contours on `OUTLINE` and inner contours on `CUT`
  (handy for cutting the inside first).

The layout works with the parts' bounding rectangles (MaxRects, several sort orders, the best one
wins). Whatever touches in the layout stays together, such as the bars of the kerf measuring strip.
A part too large for the sheet is reported with its size. The reply lists each sheet's file, number
of parts and fill in percent.

The design gets one sketch per sheet below the layouts, with the sheet frame as construction
geometry; the DXF leaves the frame out. The files are in mm and already kerf-compensated, so set no
compensation in the laser software.

**Export folder:** SolidCraft lets plugins write only into folders you approve when installing.
The install window asks for the folder `export`; change it in **Settings › Plugins**.

Single layouts can still be exported directly: the sketch's context menu, or `sketch.export_dxf`
with `{"sketch": "Box Laser layout", "path": "…"}`.

## Permissions

The plugin needs the **file** command group, because `sketch.insert_svg`, `sketch.insert_dxf` and
`sketch.export_dxf` are filed there. It writes files only through **Laser-DXF**, and only into the
approved export folder; it reads no files. The live
preview in the dialog does not get this group from SolidCraft; there the plugin draws the contours
directly as lines (arcs approximated, and with very many parts without holes and layout). **Create**
always builds exactly. In the design it stores (plugin data) only the right edge of its layouts, so the
next box lands beside them.

## Building

Requirements: Rust (`rustup` installs the Wasm target from `laser-box-src/rust-toolchain.toml`),
`cargo install wasm-tools`, Python 3 and `solidcraft-cli` (ships with SolidCraft).

```sh
./build.sh                                          # builds dist/laser-box.zip and dist/laser-box-en.zip
solidcraft-cli plugin check laser-box && solidcraft-cli plugin test laser-box --require-cases
solidcraft-cli plugin check laser-box-en && solidcraft-cli plugin test laser-box-en --require-cases
(cd laser-box-src && cargo test --release)          # kerf offset
```

The language is the Cargo feature `en`: every text in `laser-box-src` sits side by side as
`t!("deutsch", "english")`, and `gen_manifest.py all` writes both `plugin.json` files.

`cargo run --bin plan -- dxf '{"plattenbreite":300,"plattenhoehe":200}' a.dxf b.dxf` lays exported
layouts out on sheets and writes the matching script to `script.json`.

`cargo run --bin plan --features en -- box '{"typ":"offen","faecher_x":"40*3"}'` (in `laser-box-src`)
writes a `solidcraft-cli run` script (`script.json`) and the layout (`layout.svg`), without the SolidCraft GUI.

CI builds and tests every push. To release: raise the version in `gen_manifest.py` and
`laser-box-src/Cargo.toml`, add to `CHANGELOG.md`, then `git tag v<version> && git push --tags`.
The release carries both zips.

## Layout of the repository

| Path | Contents |
|---|---|
| `laser-box/` | the German package: `plugin.json` (from `gen_manifest.py`), icon, preview pictures, test cases |
| `laser-box-en/` | the English package: `plugin.json` and test cases; `build.sh` copies icon and pictures |
| `laser-box-src/src/i18n.rs` | language switch (`t!`), number format and English reply keys |
| `laser-box-src/src/geom.rs` | contours of lines and arcs, kerf offset, SVG |
| `laser-box-src/src/panel.rs` | panels with finger-joint edges, corners, holes, position in space |
| `laser-box-src/src/boxes.rs` | the box types, compartments and the kerf test |
| `laser-box-src/src/nest.rs` | Laser DXF: read DXF, group parts, lay them out on sheets (MaxRects), write DXF |
| `laser-box-src/src/plan.rs` | form values → SolidCraft commands (sketch, SVG import, extrusion) |
| `laser-box-src/src/lib.rs` | the Wasm component (WIT `craft:plugin@0.2.0`) |

## License

MIT or Apache-2.0, at your option.

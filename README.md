# Skådis Enabler

![Skådis Enabler in SolidCraft](images/hero.png)

A SolidCraft plugin for designing pegboards, cutting slots, and adding mounting pegs compatible with Skådis pegboard accessories and accessories holders.

---

## Features

### 1. Skådis Board (`skadis-panel`)
Generates customizable boards with standard rounded-capsule mounting slots.
- **Planes**: Select standard reference planes (`XY`, `XZ`, `YZ`) or pick any planar face in the viewport.
- **Lattice Size**: Configurable rows and columns.
- **Dimensions**: Parametric thickness (default 5.0 mm), corner radius, and edge padding.
- **Rotation**: Rotate the board by any angle (`0°`, `90°`, `180°`, `270°`).

### 2. Skådis Peg (`skadis-pegs`)
Attaches standard Skådis mounting hooks/pegs directly onto any flat surface of your models.
- **Dimensions**: Base dimensions are 15.0 mm length by 5.0 mm width.
- **Clearance / Shrink**: User-adjustable tolerance field (default `0.4 mm`) subtracted from peg dimensions for optimal FDM 3D printing fit.
- **Multi-peg Array**: Specify columns and rows with standard 40 mm spacing.
- **Angle Alignment**: Rotate pegs in any direction (`0°` up, `90°` right, `180°` down, `270°` left).
- **Operation**: Supports joining directly to the target body or creating a new body.

### 3. Skådis Slots (`skadis-slots`)
Cuts standard slots directly into existing solid bodies.
- **Grid Layout**: Configurable rows and columns.
- **Offset & Angle**: Built-in edge offsets (default 17.5 mm horizontal, 12.5 mm vertical) and rotation angle.

---

## Installation

1. Download the latest `skadis-enabler-*.zip` from the [Releases](https://github.com/benoitjadinon/skadis-enabler/releases) page.
2. In SolidCraft, open the menu: **Plugins › Install plugin…**
3. Select the downloaded `.zip` file.
4. The tools will appear in your **Plugins** menu and ribbon toolbar under **Skådis Board**, **Skådis Peg**, and **Skådis Slots**.

---

## Building from Source

Requirements:
- Rust toolchain with `wasm32-unknown-unknown` target
- `wasm-tools`

Run the build script:
```bash
./build.sh
```
This compiles the WebAssembly component and packages `plugin.wasm`.

---

## License

MIT

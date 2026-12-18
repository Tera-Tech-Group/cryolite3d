<p align="center">
  <img src="assets/icons/app/linux/exports/hicolor/256x256/apps/studio.norite.cryolite3d.png" width="96" height="96" alt="Cryolite3D" />
</p>

<h1 align="center">Cryolite3D</h1>

<p align="center">
  <strong>Parametric 3D CAD, part of the Norite Suite.</strong>
</p>

<p align="center">
  <a href="https://norite.studio">Norite</a> ·
  <a href="https://norite.studio/cryolite3d">Cryolite3D</a> ·
  <a href="https://norite.studio/docs/cryolite3d">Documentation</a>
</p>

<p align="center">
  <a href="#licence"><img src="https://img.shields.io/badge/licence-MIT%20OR%20Apache--2.0-287AA9" alt="Licence: MIT OR Apache-2.0" /></a>
</p>

Cryolite3D is Norite's parametric 3D CAD application. It is based on SolidCraft
(MIT OR Apache-2.0) and does not read or replace a SolidCraft installation.

## Download

- **Windows:** `cryolite3d-<version>-windows-x64.msi` and `cryolite3d-<version>-windows-x64-portable.zip` from this repository's releases.
- **macOS and Linux:** packages built from this repository, when published.
- **Documentation:** [norite.studio/docs/cryolite3d](https://norite.studio/docs/cryolite3d).
- **Web:** [try it in your browser](https://norite.studio/cryolite3d/app), no install.

Every other package (ARM64, Snap, Flatpak, .deb, .rpm, portable) is on the [downloads page](docs/downloads.md).

## Features

- **Part modelling:** constrained sketches, extrude, revolve, sweep, loft, fillet, shell, holes, threads and patterns on an editable timeline, driven by parameters.
- **Surfaces:** lofts, boundaries, patches, blends, trim, stitch and thicken, plus freeform Forms.
- **Sheet metal:** flanges, hems, tabs, unfold and refold, flat patterns to DXF.
- **Plastic parts:** bosses, lips and snap fits.
- **Weldments:** frame members from a profile library, gussets, end caps, copes and welds.
- **Assemblies:** joints, gears and cams, motion studies, interference checks, exploded views and a bill of materials.
- **Drawings:** views, sections, dimensions, balloons and title blocks, out to PDF, SVG, PNG or DXF.
- **Files:** STEP, IGES, 3MF, STL, OBJ, glTF and OpenUSD in and out; FreeCAD and Rhino files in; URDF out for robotics.
- **3D printing:** Send to Slicer in one click.
- **Rendering:** product images with materials, studio lights and HDR environments.
- **AI agents:** a built-in MCP server and an Agent chat panel for the agent or model you choose.
- **Plugins:** add commands, importers and themes, sandboxed in WebAssembly.
- **Scripting:** every action is a command you can script from the CLI or Python.

## For developers

- **Build:** install Rust and run `cargo run --release -p solidcraft`. More in [docs/building.md](docs/building.md).
- **Docs:** the user and developer guide is at [docs.solidcraft.io](https://norite.studio/docs/cryolite3d/); every command is listed in [docs/features.md](docs/features.md).
- **Agents and MCP:** [docs/mcp.md](docs/mcp.md). Plugins: [docs/plugin-runtime.md](docs/plugin-runtime.md).
- **Contributing:** see [CONTRIBUTING.md](CONTRIBUTING.md); open work is in [GitHub issues](https://github.com/Tera-Tech-Group/cryolite3d/issues).

## Sponsors

[![CI powered by Blacksmith](docs/sponsors/blacksmith-ci-powered.png)](https://www.blacksmith.sh)

Cryolite3D's CI runs on [Blacksmith](https://www.blacksmith.sh), which sponsors its CI minutes.

## Disclaimer

Provided as is, without warranty, liability or indemnity: read [DISCLAIMER.md](DISCLAIMER.md).

## Licence

MIT OR Apache-2.0, at your option ([LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE)).
The Cryolite3D name, logo and icon artwork are licensed separately under [LICENSE-BRAND](LICENSE-BRAND);
[ATTRIBUTION.md](ATTRIBUTION.md) lists the licence of every asset file.

Cryolite3D is independent and not affiliated with, sponsored by or endorsed by any other CAD vendor.
Other product names are trademarks of their respective owners, named only to describe compatibility
(see [NOTICE](NOTICE)).

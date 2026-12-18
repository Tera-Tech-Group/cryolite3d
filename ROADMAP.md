# Cryolite3D roadmap

## What Cryolite3D is

Cryolite3D is open-source parametric 3D CAD written in Rust. You can sketch a part, constrain it,
build features and change a parameter to rebuild the timeline. The desktop app, browser app,
command-line tool and MCP server share the same modelling commands. [Try the browser app](https://norite.studio/cryolite3d/app).

## Works today

- Model parts with constrained sketches, extrude, revolve, loft, sweep, holes, threads, patterns
  and blends. Drive dimensions with parameters and configurations. [Modelling guide](docs/book/src/guide/features.md) · [Parameters](docs/book/src/guide/parameters.md)
- Build surfaces with patch, trim, stitch and thicken. Model sheet-metal flanges and hems,
  unfold a part and export a flat pattern to DXF. [Command reference](docs/features.md) · [Sheet metal](docs/book/src/guide/sheet-metal.md)
- Place components in assemblies, connect them with joints, and create motion studies and
  exploded views. [Assemblies](docs/book/src/guide/assemblies.md)
- Create drawing sheets with projected and section views, dimensions, balloons and title
  blocks. Export sheets as PDF, SVG, PNG or DXF. Render product images with materials, studio
  lighting and environment maps. [Command reference](docs/features.md) · [Render workspace](docs/render-workspace.md)
- Exchange solids and assemblies through STEP, read FreeCAD and Rhino designs, and exchange
  meshes through 3MF, STL and OBJ. Desktop **Send to Slicer** passes selected bodies to a
  slicer. The guide lists read and write support for each format and the handoff options.
  [Import and export](docs/book/src/guide/files.md)

## In progress now

The milestones show the open issues and completed work for each area. Follow the issues for
the tools you use, or a release's notes to see which changes shipped together.

| Area | Live milestones |
|---|---|
| Part design | [Sketching](https://github.com/Tera-Tech-Group/cryolite3d/milestone/14), [Solid modeling](https://github.com/Tera-Tech-Group/cryolite3d/milestone/2), [Surfacing](https://github.com/Tera-Tech-Group/cryolite3d/milestone/16), [Sheet metal](https://github.com/Tera-Tech-Group/cryolite3d/milestone/15) |
| Assemblies and documentation | [Assemblies & joints](https://github.com/Tera-Tech-Group/cryolite3d/milestone/3), [Drawings](https://github.com/Tera-Tech-Group/cryolite3d/milestone/8) |
| Data and presentation | [Import & export](https://github.com/Tera-Tech-Group/cryolite3d/milestone/5), [Scan to CAD](https://github.com/Tera-Tech-Group/cryolite3d/milestone/20), [Rendering & materials](https://github.com/Tera-Tech-Group/cryolite3d/milestone/17) |
| App and automation | [Interface, web app & plugins](https://github.com/Tera-Tech-Group/cryolite3d/milestone/4), [AI agents & MCP](https://github.com/Tera-Tech-Group/cryolite3d/milestone/18) |

## Next

The plan is to add CamCraft as a workspace inside Cryolite3D for CNC machining.
The [Craft bridge proposal](docs/rfcs/0001-craft-bridge.md) describes an earlier plan
for two separate applications.

Other proposed work and its discussion can be found in the [full milestone list](https://github.com/Tera-Tech-Group/cryolite3d/milestones)
and the [issue tracker](https://github.com/Tera-Tech-Group/cryolite3d/issues).

## How releases work

- The [latest stable release](https://github.com/Tera-Tech-Group/cryolite3d/releases/latest)
  has downloads and release notes. The [release history](https://github.com/Tera-Tech-Group/cryolite3d/releases)
  also lists pre-releases.
- Cryolite3D offers an update when a newer stable release is available. You choose whether
  to install it. The available options depend on your platform and package.
  [Updates and privacy](docs/book/src/guide/updates.md)
- Current builds upgrade older design formats on open. A design saved in a newer format opens
  with a warning. A feature this build cannot read stays on the timeline with an error.
  Saving preserves the newer format number and the data this build cannot read.
  [Design file compatibility](docs/book/src/guide/files.md)

## Licence

Cryolite3D is available under the [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE) licence,
at your option. Versions already released stay available under those licences permanently.

## How to follow along

- [Developer roadmap, known limitations and historical plans](docs/roadmap-detail.md)
- [Contributing](CONTRIBUTING.md)
- [Community Discord](https://norite.studio/docs/cryolite3d)

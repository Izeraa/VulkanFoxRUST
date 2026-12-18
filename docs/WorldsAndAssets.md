# 3D and 3DMAX: worlds and assets

State: **partial**. Build options 5 (3D) and 6 (3DMAX) have no
FoxHat/SpiderWeb generator yet, but they already create the empty
post-build folders, including worlds/ and assets/. What already exists is the viewer side:
the Hamster can load glTF/GLB and draw it in a `body3d`/`viewport`
element, and the 3D layers (1–150, 3DMAX 1–200) are in place.

2D programs generate .txt (the FrontEnd the Hamster reads).
3D programs work with glib and Rust in layers — glib because it
is easier for objects and properties, Rust for the rest.
Blender and FBX may come later as model sources. Today the Hamster
only loads glTF/GLB; an `.fbx` or `.blend` asks for a warning
("no importer yet"). Build option 14 downloads the UFBX and Blender
projects into `Creator/UFBX/UFBX` and `Creator/Blender/blender`. Anderson does not intend to model 3D:
the goal is to put characters walking and animating, perhaps with
downloaded animations, organized by Filebox.

Filebox is a system for organizing subjects/objects: each
character is a subject with identity, properties and
animations, organized by layers and time.

## Planned folders

The 3D and 3DMAX outputs gain two folders, created by the
build (Build.rs), not stored in the repository:

- worlds/ — inside it, phases; inside phases, scenarios.
  The game organized as a place: world -> phase -> scenario.
- assets/ — resources for people to use: meshes, bitmaps,
  ready models, downloaded animations. The raw material that
  Filebox organizes into subjects and the syntax puts in motion.

## What exists for 3D models today

- Sample models in `Libraries/data/models/`: cubo.gltf,
  cubo_texturizado.gltf, coluna_animada.gltf, morph.gltf,
  barbaro_animado.fbx, xadrez.png.
- The 2D build copies that folder to
  `Output/2D/Libraries/data/models/`, so `asset_file` paths are
  written as `Libraries/data/models/<file>`, relative to the
  executable (absolute paths also work).
- `WolfStormGLTF` (Creator/GLTF) imports glTF 2.0 and GLB: meshes,
  textures, animations and morph/deformation. It is built as `rlib`
  for the Hamster and as `cdylib` with a C ABI (`vfox_gltf_*`).
- Headless check without a window:
  `cargo run --manifest-path Hamster/Cargo.toml --bin preview-cena --
  Libraries/data/models/cubo.gltf Output/preview-cena.png`.
- Not done yet: FBX/.blend import, a place for downloaded
  animations, and the generation of worlds/ and assets/.

When 3D build modes are implemented, `assets/` is expected to replace
the current `Libraries/data/models` copy for 3D outputs.

See also: `regras/Build3DAnd3DMaxFolders.md` for the full planned 3D/3DMAX post-build folder tree, including where SpiderWeb artifacts live under `worlds/`.


## World files, Filebox references and future Assets library (2026-12-18)

The intended separation is:

- worlds/ describes the authored world: world -> phase -> scenario. A scenario's FoxHat source / SpiderWeb output (.rs, later .bin) records scene composition such as coordinates, placement, relationships, timing and references to resources.
- Filebox/ stores and organizes the reusable subjects/objects and their properties. Models, animation resources and generated visual representations belong with the relevant subject (or are referenced there).
- assets/ is a separate library of example and reusable 3D resources—sample objects, meshes, models, textures/bitmaps and animations—to support a future 3D world creator/organizer for games and anime/video production. It is raw material, not a world file and not a substitute for Filebox.

SpiderWeb should be able to resolve and load SVG animation resources referenced by a world/phase from Filebox. The world file should normally keep a resource reference plus scene data (for example, a subject reference and its position), not duplicate the SVG or large model bytes.

## Future layered 3D-to-2D production path

A future viewer/editor pipeline associated with OwnProgram and the EagleHeart direction may render selected 3D views and animation frames as PNG images, then organize those raster frames inside SVG compositions with named groups/layers. PNGs do not become vectors: SVG acts as a container/composition format.

An animation can have its own SVG file, and that SVG may group multiple frames and independent layers. This supports changing a mouth/viseme layer for dialogue while reusing the body animation, and separating effects such as masks, shadows or stylized lighting where the required render data exists.

Camera and light sources (such as a Sun) are functional scene/render-control objects, not visible assets by default. They can be organized and referenced through Filebox. The camera controls view/projection; light objects control rendering. Correct post-render relighting may require auxiliary passes (normals, depth, masks) or rerendering; a flat PNG by itself cannot reproduce arbitrary 3D lighting.

These are future design directions. The current implemented 3D viewer/importer status remains as described above; do not treat the world creator, SpiderWeb SVG loading, layered animation generation or lip-sync as implemented.

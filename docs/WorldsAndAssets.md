# 3D and 3DMAX: worlds and assets

2D programs generate .txt (the FrontEnd the Hamster reads).
3D programs work with glib and Rust in layers — glib because it
is easier for objects and properties, Rust for the rest.
Blender and FBX may come later as model sources. Anderson does
not intend to model 3D: the goal is to put characters walking
and animating, perhaps with downloaded animations, organized
by Filebox.

Filebox is a system for organizing subjects/objects: each
character is a subject with identity, properties and
animations, organized by layers and time.

The 3D and 3DMAX outputs gain two folders, created by the
build (build.rs), not stored in the repository:

- worlds/ — inside it, phases; inside phases, scenarios.
  The game organized as a place: world -> phase -> scenario.
- assets/ — resources for people to use: meshes, bitmaps,
  ready models, downloaded animations. The raw material that
  Filebox organizes into subjects and the syntax puts in motion.

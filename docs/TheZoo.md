# The VulkanFox Zoo

Every name tells the story of the piece. The names are a map:
who understands the fable understands the architecture.

Legend: **[OK]** has working code, **[PARTIAL]**, **[PLAN]**.

## Engine and interface

- Hamster [OK] — the engine/runtime (Hamster/). The hamster generates
  a squirrel: two rodents working together.
- Squirrel UI [OK] — the interface the Hamster presents. `squirrel` is
  also the name of the executable in the output. The build tool is
  called "Squirrel UI Build System".
- Turtle (TurtleBackend) [OK] — slow and steady. Creates and lists
  screens, organizes folders, does the heavy work without
  hurry and without breaking: no exit, failure becomes code
  and warning. It always arrives. Rust, loaded as a dynamic library.
- Hare (HareBackend) [OK] — the fast one. Handles dynamic things,
  Filebox classes and objects and their properties, in the role of
  GLib but faster, without GObject weight. It runs ahead so the UI
  never stops. The turtle keeps the structure; the hare gives the
  speed. Rust, loaded as a dynamic library.

## The WolfStorm family (2D, what people see)

- WolfStorm [PARTIAL] — the visual DSL, HTML-like, generalist purpose
  focused on creating programs and what people see.
- DogRock [PARTIAL] — translator of WolfStorm in Rust: turns the
  WolfStorm tree into FrontEnd_Vulkan.txt and FrontEnd_Wayland.txt.
- DogHat [PARTIAL] — the JS translator of WolfStorm. It receives the
  struct-block syntax and generates the two frontend files.
- AnubisStage [OK] — the WolfStorm backend. The jackal weighs the
  heart and decides the answer: table id + event -> action. The stage
  shows, Anubis decides. Elements that declare an action pass through
  it: the build generates AnubisStage.rs and the output gets
  AnubisStage.bin.
- BatGalaxy [history] — the previous WolfStorm backend, replaced by
  AnubisStage (kept in Creator/BatGalaxy).

Per LeopardSkate's README, the WolfStorm family has three elements:
WolfStorm, DogRock, AnubisStage.

## The FoxHat family (3D and logic)

- FoxHat [PLAN] — not only 3D: the backend language too. Logic,
  subjects, behavior behind the screen and the scene.
- LynxLogic [PLAN] — translator of FoxHat: walks the tree and calls
  SpiderWeb for each element.
- SpiderWeb [PLAN] — generator of the Rust backend of each phase
  (SpiderWeb.rs and .bin). Organizes 3D scenarios like a spider web:
  each subject tied to the others by threads. Not exactly a backend.
- LeopardSkate [PLAN] — the FoxHat backend: fast, elegant, doing
  tricks. Funny name, Anderson's style. Empty for now.

**Open point:** older notes called SpiderWeb "the FoxHat backend".
The current decision in LeopardSkate's README is that LeopardSkate is
the backend and SpiderWeb is the scenario builder. Confirm and keep
one wording.

## Data and organization

- EagleHeart [PARTIAL] — hunt with speed and determination what you
  want. Mother of the data pieces (EagleHeart.h). Older engine notes
  also call it a secret module (ffmpeg); the folder Creator/EeagleHeart
  keeps a 3D API sketch and the 3D-to-layered-SVG idea (not
  implemented). The folder name has a double "e".
- DataRabbit [OK, preserved] — born from EagleHeart. Anderson's own
  simple .txt database; dynamic variables and dynamic arrays in C,
  and a Rust version (DataRabbits.rs).
- DBHeart [PARTIAL] — born with DataRabbit, from EagleHeart.
  JS-style syntax without losing C compatibility; dynamic objects,
  JSON, bridge to MySQL/MariaDB.
- Filebox [PARTIAL] — system for organizing subjects/objects.
  Category = class, Subject = object.
- rusqlite [PLAN] — the decided database (DatabaseRusqlite.md).

## Tools

- GLSL (WolfStormGLSL) [OK] — turns GLSL into SPIR-V with naga.
- GLTF (WolfStormGLTF) [PARTIAL] — glTF/GLB importer for the Hamster.
- UFBX, Blender [PLAN] — FBX and Blender model sources.
- Grifo — the agent harness; the griffin guards the treasure.
  (Another project; GrifoAgente uses SQLite for memory.)

# Camera, Gameplay and Gravity Profiles

**Status:** [PLAN] — architectural specification, not an implementation claim  
**Scope:** VulkanFox and future Hamster engine modules  
**Related systems:** FoxHat, Hamster, EagleHeart, RuntimeEagleHeart and FileBox

## 1. Purpose

This document defines a catalog of reusable profiles for how a game presents and simulates its world.

A recognizable game style often combines several independent decisions: how the camera observes the world, how the world is organized, how the player interacts, how gravity affects objects, and how visual assets are composed.

The catalog is intentionally broader than camera presets. Its profiles are independent and combinable. They provide useful starting points; they must never restrict what a creator or player can build.

The initial development order is selective: VulkanFox will mature a few profiles first instead of attempting every game architecture at once.

## 2. Separate profile families

A genre label such as RPG, platformer or fighting game is not itself a camera model. The same genre can use different cameras, and the same camera can serve different genres.

| Profile family | Responsibility | Example properties |
|---|---|---|
| CameraProfile | How the world is viewed | projection, angle, target, follow, rotation, framing |
| WorldProfile | How the world is organized | arena, rooms, maps, streaming regions, layers |
| GameplayProfile | Common interaction pattern | exploration, platforming, fighting, driving |
| GravityProfile | How gravity is calculated | direction, magnitude, field, affected bodies |
| PresentationProfile | How visual content is composed | 2D, 2.5D, 3D, layers, impostors, effects |

A named preset can combine several profiles. For example, a Pokémon Let's Go-inspired preset can combine an oblique camera, connected world areas, RPG interactions, a gravity model and hybrid 2D/3D presentation.

A preset is a convenient composition, not a locked game mode.

## 3. Development priority

The preferred initial order is:

1. **Oblique / isometric-like adventure — Pokémon Let's Go reference**
2. **RPG**
3. **Top-down**
4. **Platformer**
5. **Open-world third person — GTA reference, last**

This is a development strategy, not a limitation on users. Creators may choose other combinations or define custom profiles as the required capabilities become available.

The first profile is intentionally a challenging starting point. It exercises camera framing, world depth, character placement, occlusion, animation, hybrid presentation and the relationship between 3D objects and 2D layers. Capabilities developed there may be reused by simpler profiles.

Open world is last because it brings a wider set of expensive systems: large-world organization, streaming, visibility management, dynamic camera behavior, vehicles, physics and many active objects.

## 4. Camera profile catalog

A camera profile describes observation and projection. It must not dictate the game's genre or all of its mechanics.

### 4.1 Projection

- **Perspective:** distant objects appear smaller. Useful for spatial depth and conventional 3D scenes.
- **Orthographic:** apparent object size does not change with distance. Useful for many 2D, isometric-like and stylized views.
- **Custom projection:** an extension point for specialized projection models.

Projection and camera angle are separate properties. An oblique camera can use orthographic projection; a top-down camera can use perspective or orthographic projection.

### 4.2 View direction and framing

| Camera profile | Description | Typical use |
|---|---|---|
| SideView | Looks across the play area from the side | Platformers, fighting games |
| TopDownView | Looks down toward the ground plane | Classic RPGs, action adventures |
| ObliqueView | Elevated and tilted; shows ground and object sides | Pokémon Let's Go-like presentation |
| IsometricView | Uses isometric or isometric-like projection | Tactical games, simulation, RPG |
| ThirdPersonView | Follows a character from behind or over a shoulder | Action games, open worlds |
| FirstPersonView | Camera represents the character's viewpoint | First-person games |
| FixedCinematicView | Camera is placed and framed for a scene or area | Cinematic action, cutscenes |
| FreeCameraView | Camera can move and rotate under defined controls | Editors and exploration |
| RailCameraView | Camera follows a predefined path | Cutscenes and guided sequences |
| SplitScreenView | Multiple viewports show separate targets | Local multiplayer |
| IsolatedArenaView | Camera frames a bounded combat space | Fighting games |

These are semantic starting points. They may be implemented through shared camera parameters rather than separate camera engines.

### 4.3 Camera behavior properties

A camera profile may define projection, position, orientation, target, follow target, follow smoothing, horizontal and vertical rotation limits, zoom range, field of view, orthographic scale, framing margins, dead zones, camera collision, obstruction handling, transition behavior, and whether the camera is fixed, constrained, rail-based or free.

A camera should not silently change gameplay rules. A fixed side camera does not automatically mean that the player can only move horizontally; that restriction belongs to movement and gameplay configuration.

## 5. Gameplay and world profile catalog

### 5.1 Oblique / isometric-like adventure — first priority

**Reference:** Pokémon Let's Go-style presentation.

This is a starting composition for an explorable world viewed from an elevated, inclined camera. It is not a claim that the reference game uses mathematically exact isometric projection.

Typical characteristics:

- elevated oblique camera;
- visible ground plane and sides of objects;
- navigable areas with collision and occlusion;
- characters and environmental objects with clear depth ordering;
- transitions between connected areas;
- interactive objects, dialogue and exploration;
- 3D source assets that may have prepared 2D representations.

The profile should support both fully 3D rendering and hybrid scenes. The camera view and object state determine whether a cached 2D representation is valid.

Capabilities to mature include camera framing and follow behavior, world-plane movement and depth, collision and interaction, occlusion, animation and independent visual layers, area transitions, and EagleHeart representation selection and invalidation.

### 5.2 RPG

RPG is a gameplay/world profile, not a single camera. It may use top-down, oblique, isometric-like, side-view, third-person or fixed cinematic cameras.

Typical systems include controllable characters and party members, dialogue and interaction, inventory and equipment, quests and progression, maps and area transitions, turn-based/real-time/hybrid combat, NPC behavior, and saveable world and character state.

The RPG profile should be assembled from reusable systems. It must not force a specific battle system, camera or art style.

### 5.3 Top-down

**References:** classic Pokémon games and top-down action adventures.

Typical characteristics:

- camera looks toward the ground plane;
- movement commonly uses two ground-plane axes;
- maps may use tiles, grid cells, free placement or a mixture;
- objects need clear collision and visual-ordering rules;
- buildings, trees and walls may extend above the ground plane;
- indoor and outdoor areas can share the same movement model.

The profile should support orthographic and perspective cameras, sprites, 2D layers, 3D models and mixed scenes.

### 5.4 Platformer

**Reference:** Super Mario World-style side-scrolling platforming.

Typical characteristics:

- side-view camera;
- movement along a primary horizontal axis;
- jumping and falling along a vertical axis;
- platforms, slopes, moving platforms and hazards;
- camera tracking, scrolling limits and level boundaries;
- foreground and background layers;
- collision shapes independent of visual sprites.

A platformer profile exposes movement and gravity settings rather than hard-coding one universal jump or gravity value.

### 5.5 Fighting

**Reference:** Street Fighter-style arena fighting.

Typical characteristics:

- bounded or controlled arena;
- camera frames the fighters and keeps them readable;
- side-facing or side-oblique view;
- controlled movement across the arena plane;
- character facing direction;
- hitboxes and hurtboxes distinct from visual models;
- attack, recovery, stun, blocking and reaction states;
- animation timing and event windows;
- camera framing responds to fighter positions without losing the arena.

A fighting profile may use 2D characters, 3D characters or hybrids. It does not require a specific combat system or input layout.

### 5.6 Cinematic action

**Reference:** God of War on PlayStation 2.

This profile represents action and exploration presented through controlled, often area-specific cinematic cameras.

Typical characteristics:

- cameras placed by area, trigger or sequence;
- transitions between predefined viewpoints;
- exploration spaces connected through doors, corridors or larger areas;
- combat arenas and scripted encounters;
- camera framing that prioritizes readability and dramatic composition;
- triggers for events, cutscenes and encounter transitions.

It is not simply a fixed-camera mode. A scene may use several cameras and switch between them according to game state.

### 5.7 Open-world third person

**Reference:** GTA-style open-world presentation. This is the final priority in the initial development sequence.

Typical characteristics:

- large connected world or multiple streaming regions;
- third-person camera with controlled rotation and zoom;
- player movement, vehicles and other controllable entities;
- world streaming and resource budgets;
- visibility culling and level of detail;
- traffic, NPCs, interactions and world simulation;
- physics and collision over a large area;
- dynamic audio, weather, lighting and time systems where needed.

Open world does not mean rendering every object at full detail all the time. The engine should load, simulate and render only what is needed according to distance, visibility, importance and gameplay relevance.

This profile is broad and must not become a requirement to implement a complete GTA-scale game before other VulkanFox work can proceed.

## 6. Gravity profile catalog

Gravity is independent from camera projection and game genre. A side-view game can use ordinary downward gravity, while a top-down game may use gravity for falling objects even if the player moves on a flat plane.

A GravityProfile describes the acceleration field applied to eligible physics bodies. Different worlds, areas, volumes or entities may use different profiles.

### 6.1 Directional / constant gravity

A constant acceleration vector applies throughout a defined region. Examples include downward gravity in a platformer, fixed world-down gravity in a conventional 3D world, and low or high gravity in a special stage.

Properties may include direction, magnitude, affected groups and whether the field is global or local.

### 6.2 Radial gravity

Gravity points toward or away from a center. Examples include small planets, spherical worlds, artificial gravity around a core and special puzzle objects.

The center and magnitude may be fixed or dynamic. Objects may need orientation logic so their local up direction follows the gravity field.

### 6.3 Zero gravity

No gravitational acceleration is applied within the configured region. Examples include space sections, floating laboratories and special movement rooms.

Zero gravity does not mean zero physics. Momentum, collisions, forces and movement controls can still operate.

### 6.4 Variable gravity

Gravity magnitude or direction changes according to a defined rule. Examples include low-gravity areas, gravity changing with altitude or depth, scripted changes and gameplay modifiers.

The rule should be explicit and bounded to avoid unstable or surprising physics behavior.

### 6.5 Local gravity volumes

A world may contain areas with their own gravity settings: a room with sideways gravity, a tunnel with radial gravity, a planet surface with local downward direction, or a temporary field around an object.

When volumes overlap, the engine needs a documented priority or blending rule. The result must be deterministic.

### 6.6 Custom gravity field

A project may supply a custom field function or sampled field data. This is an advanced extension point, not a requirement for the first implementation.

Custom fields must have execution limits and validation. Untrusted project content must not gain unrestricted access to the host through a gravity callback.

### 6.7 Gravity properties

A future gravity definition may contain field type, acceleration magnitude, direction or center, affected physics groups, region or volume, priority, blend behavior, activation condition, optional distance falloff, optional orientation alignment and enabled state.

The physics system must distinguish gravitational acceleration from other forces such as impulses, friction, drag, springs and scripted movement.

## 7. Movement, gravity and camera are separate

These systems cooperate but must not be fused into one preset.

A platformer may use a side camera, horizontal movement, vertical jumping and constant downward gravity. A top-down RPG may use a top camera and ground-plane movement while still applying gravity to dropped objects.

| Concern | Owns |
|---|---|
| Camera | What is visible and how it is framed |
| Movement | How an entity can move and be controlled |
| Gravity | Gravitational acceleration |
| Physics | Collision response, forces, velocity and constraints |
| Gameplay | Rules such as jumping, attacking, interacting and quests |
| World | Areas, boundaries, streaming and object organization |

A camera change must not silently rotate gravity. A gravity change must not automatically change the camera. Any coupling must be explicitly configured.

## 8. Presentation profiles and EagleHeart

EagleHeart can use camera and presentation information to decide whether a prepared 2D representation is valid for the current view.

A representation may be a live 3D object, a single 2D image, named 2D layers, an animation sequence, or a multi-view impostor or other prepared representation.

A prepared representation is valid only for the conditions it records. These may include camera projection, view direction, zoom range, object state, animation state, lighting assumptions and required occlusion data.

### 8.1 Oblique adventure example

A house may be authored as a 3D object and later represented by named layers: fixed structure, door, windows, curtains, smoke, lights and effects.

The runtime can compose the prepared layers while their camera and state assumptions remain valid. If the camera moves to a view that reveals unseen geometry, the engine must select another valid view or return to 3D.

### 8.2 Platformer example

A side-view scene may be suitable for prepared 2D representations when the camera is constrained to a known plane. Independent layers can animate without rebuilding the entire object.

### 8.3 Open-world example

An open-world camera rotates and moves frequently. A single baked view is therefore not universally valid. Multiple views, impostors, LODs, streaming and live 3D may be combined. EagleHeart must not force 2D when the result would be incorrect.

### 8.4 Responsibility boundaries

- **EagleHeart:** prepares, registers and manages representations.
- **RuntimeEagleHeart:** observes use, prioritizes work, schedules conversions and checks representation validity during runtime.
- **FileBox:** stores identity, metadata, source assets and generated representations.
- **Hamster:** consumes and composes ready representations as part of its rendering/runtime responsibilities.
- **FoxHat:** describes scene structures, properties and behavior through its DSL as those capabilities are specified and implemented.

Hamster must not become the decision-maker for EagleHeart's conversion policy. It receives valid resources and renders or composes them.

## 9. Hamster modules and post-build libraries

The profiles may eventually be exposed as Hamster modules and optionally packaged as reusable post-build libraries.

This is a planned direction, not a statement that these game modules already exist in Hamster.

A possible separation:

| Component | Responsibility |
|---|---|
| Camera runtime | Camera state, projection, transitions and targets |
| World runtime | Areas, bounds, visibility and streaming interfaces |
| Movement runtime | Reusable movement controllers |
| Gravity runtime | Gravity fields and volume evaluation |
| Physics runtime | Bodies, collision and force integration |
| Gameplay modules | Optional mechanics such as platforming or fighting |
| Presentation runtime | 2D/2.5D/3D composition and prepared representations |
| Profile definitions | Data composing modules into named starting configurations |

A profile should depend on capabilities, not a monolithic game-specific implementation. For example, an RPG profile should reuse camera, world, movement, interaction and save systems rather than duplicate them.

### 9.1 Post-build library concept

A build may package only the modules and resources required by a project. Reusable profile definitions can be included as metadata or compiled data where appropriate.

Possible benefits include avoiding unused modules, reusing tested systems, predictable runtime loading, allowing creators to extend or replace profiles, and separating editor-time tools from runtime components.

The exact binary format, linking strategy and dynamic-loading policy remain open decisions.

## 10. Composition and customization rules

1. Profiles are optional starting points, never mandatory restrictions.
2. A project can combine profiles from different families.
3. A project can override any exposed property.
4. A creator can define a custom profile.
5. A profile may depend on multiple runtime modules.
6. Missing optional capabilities should be reported clearly, not silently simulated.
7. The engine must distinguish a profile that is specified from one that is implemented and validated.
8. Player-editable content must remain editable in the appropriate source or FileBox representation.
9. Build-time optimization must not erase user-editable source data.
10. Runtime optimization must preserve a correct fallback when a prepared representation is invalid.

## 11. Suggested preset compositions

These are conceptual compositions, not finalized FoxHat syntax or API names.

| Preset | Camera | World | Gameplay | Gravity |
|---|---|---|---|---|
| ObliqueAdventure | Oblique, follow | Connected areas | RPG exploration | World-down |
| ClassicRPG | Top-down or oblique | Maps and rooms | RPG | World-down or project-defined |
| TopDownAction | Top-down | Tile or free map | Action/exploration | Usually limited for ground movement |
| SidePlatformer | Side view | Scrolling level | Platforming | Downward |
| ArenaFighter | Side/arena | Bounded arena | Fighting | Usually constrained to arena rules |
| CinematicAction | Fixed/rail/transitions | Areas and encounters | Action/exploration | World-down or project-defined |
| OpenWorldThirdPerson | Third person | Streamed world | Exploration/driving/action | World-down, with explicit local exceptions |

## 12. Development roadmap

### Phase 1 — Oblique adventure

- define camera projection, target and follow behavior;
- define world-plane movement and depth;
- define collision and occlusion conventions;
- define area transitions;
- test 3D objects and prepared 2D layers in the same scene;
- specify how EagleHeart validates camera-dependent representations.

### Phase 2 — RPG

- define reusable interaction and dialogue interfaces;
- define area and map references;
- separate turn-based and real-time combat extensions;
- define persistence boundaries for characters and world state.

### Phase 3 — Top-down

- reuse world and movement capabilities;
- define grid/tile support as an option, not a requirement;
- define visual ordering for tall objects and foreground elements.

### Phase 4 — Platformer

- define jump and fall controllers;
- expose gravity parameters;
- define platform, slope and hazard collision behavior;
- define side-camera scrolling and level boundaries.

### Phase 5 — Open world

- define world streaming and region lifecycle;
- define LOD and visibility systems;
- define vehicle and large-world physics requirements;
- define dynamic camera collision and obstruction;
- evaluate CPU, GPU and memory budgets;
- integrate prepared representations only where valid.

The order can change if implementation evidence justifies it, but the current preferred priority remains this sequence.

## 13. Performance and safety principles

- Do not assume 2D is always cheaper; generation, memory, upload and composition also have costs.
- Do not assume 3D is always required; use simpler representations when they are correct.
- Use budgets for background conversion and streaming work.
- Track cache dependencies and invalidate stale representations.
- Keep a 3D or other correct fallback when a baked view is not valid.
- Avoid loading or simulating every world object at maximum detail simultaneously.
- Validate profile data before runtime use.
- Bound custom callbacks and project-provided behavior.
- Do not let editable gameplay content execute arbitrary host operations.

## 14. Status vocabulary

Use these labels in future documentation and implementation tracking:

- **Proposed:** idea recorded; details may change.
- **Specified:** behavior and interfaces are described clearly enough to implement.
- **Implemented:** code exists.
- **Validated:** behavior has been tested against its documented requirements.

This document is an architectural specification and roadmap. The camera, gameplay and gravity catalogs described here are proposed capabilities. They must not be presented as implemented merely because they are documented.

## 15. Guiding principle

> The engine should offer useful starting points without deciding what creators are allowed to make.

VulkanFox should begin with a small number of well-developed profiles, combine simple reusable modules, and let creators build more complex experiences from them.

**Simple pieces. Composable systems. Complex worlds.**


## 16. Binary modules with linked SQLite configuration

A gameplay mode or reusable engine capability may eventually be compiled into a post-build binary module (`.bin`) and distributed together with a SQLite database linked to that module.

The central separation is:

- **Binary module (`.bin`):** contains executable behavior and the implementation of the capability. For example, a Platformer module implements jump handling, falling, air control and the movement rules it supports.
- **Linked SQLite database:** contains editable values and configuration for that module. For example, it stores jump strength, gravity settings, air resistance, fall multipliers and other exposed properties.
- **Module specification / manifest:** describes the module's identity, version, interfaces, dependencies and the configuration schema that its SQLite database must satisfy.

The binary defines what the module knows how to do. The database supplies the values with which that behavior operates. The database does not replace the module's implementation or introduce arbitrary new executable behavior.

### 16.1 Example: two different platformers using one module

Two games can use the same `Platformer.bin` while linking different SQLite configurations.

| Property | Game A — floaty jump | Game B — short, heavy jump |
|---|---:|---:|
| Jump strength | 12.0 | 7.0 |
| Gravity magnitude | 9.8 | 15.0 |
| Air resistance | 0.15 | 0.45 |
| Air control | 0.65 | 0.25 |
| Variable jump height | enabled | enabled |
| Fall multiplier | 1.5 | 2.0 |

These are illustrative values, not final physics defaults or prescribed units. Both games reuse the same compiled behavior; their different SQLite values produce different movement characteristics without requiring a separate implementation of the module.

A creator may tune the values in an editor and save them to the linked database. The project can therefore offer substantial gameplay customization while reusing compiled code.

### 16.2 Module specification and configuration contract

Each binary module should expose or reference a specification that identifies at least:

- stable module ID and human-readable name;
- module version and compatible runtime/API version;
- required and optional module dependencies;
- public interfaces or capabilities provided;
- configuration database identity and schema version;
- configurable properties, data types, units and default values;
- valid ranges, enumerations and validation rules;
- migration requirements when the configuration schema changes.

The specification is the contract between the module, its SQLite configuration and the runtime that loads it. The exact manifest format is still an open implementation decision.

### 16.3 Property ownership and validation

The module specification defines which properties exist and how they are interpreted. SQLite stores the selected values.

For example, the Platformer module may declare `jump_strength` as a numeric property, `air_resistance` as a non-negative numeric property and `variable_jump_height` as a boolean. The runtime validates loaded values against the module's declared types, units and limits before applying them.

Unknown properties must not silently alter behavior. Missing properties may use documented defaults only when the specification permits it. Invalid or incompatible configuration must produce a clear error or a documented fallback; it must not corrupt runtime state.

Physics properties must also have explicit units and semantics. In particular, air resistance / drag must not be confused with gravity, friction, damping or a general movement-speed multiplier.

### 16.4 Loading and build behavior

At build time, the project identifies the modules it actually uses and packages the required binaries, configuration databases and dependencies. A project does not need to ship every available gameplay module.

At runtime, Hamster can:

1. read the module specification;
2. verify module and runtime compatibility;
3. resolve and validate dependencies;
4. locate the linked SQLite configuration;
5. validate the database schema and property values;
6. initialize the module through its declared interface.

Hamster therefore does not need to understand the internal implementation of every gameplay mode. It needs a reliable module-loading contract and the ability to validate, initialize and connect modules through their declared interfaces.

### 16.5 Reuse, customization and distribution

This arrangement enables several useful distribution models:

- **Complete engine package:** includes a broad set of available modules.
- **Project-specific build:** includes only the modules and resources required by that game.
- **Reusable module package:** distributes a binary with its specification and compatible configuration schema.
- **Project-specific configuration:** multiple games use the same binary but keep independent SQLite databases and values.
- **Optional extensions:** a creator adds another compatible module without requiring every project to include it.

A project may also need more than one configuration instance for a module—for example, different movement settings for different characters or areas. The specification must make clear whether a property is module-wide, project-wide, per entity, per world region or per instance. The runtime must not assume that one global SQLite row is appropriate for every use.

### 16.6 SQLite and binary lifecycle

The binary and its configuration are linked by stable module identity and schema version, not merely by matching filenames. Renaming a file must not break the relationship.

When a module updates its configuration schema, it should provide a migration path or an explicit compatibility declaration. A newer binary must not silently interpret an older database using different meanings or units.

The original editable configuration should remain available to the creator. Build packaging and runtime optimization must not destroy the source database or make the project impossible to edit.

### 16.7 Security and trust boundaries

A SQLite database is configuration data, not a trusted executable. The runtime must validate values and schema before use. Custom behavior that requires executable code must pass through an explicit, restricted extension interface; database contents must never be treated as arbitrary host commands or unrestricted code.

Binary modules also require compatibility and provenance checks appropriate to the distribution model. A module must not gain unrestricted access to files, processes or other host resources simply because it can be loaded by the engine.

### 16.8 Status

This is a planned architecture for post-build module packaging and configuration. It does not claim that Hamster already loads gameplay `.bin` modules or that these linked SQLite schemas have been implemented.

The intended principle is:

> The binary provides the behavior; the linked SQLite provides its editable parameters; the specification defines the contract between them.

This keeps compiled behavior reusable while allowing each game creator to tune the experience without recompiling the module for every parameter change.
### 16.9 Creator-editable gameplay properties

Gameplay modules must expose their supported configuration properties to the VulkanFox game creator/editor. The creator should be able to inspect and change those values through an appropriate editor interface, then save the selected values in the module's linked SQLite configuration.

The responsibility chain is:

1. **Module author:** defines which properties the module supports, their meaning, data type, units, defaults, limits and validation rules.
2. **Game creator:** chooses values for the project and may adjust them through the editor.
3. **Editor:** presents the declared properties with suitable controls, validates edits and saves them to SQLite.
4. **Hamster runtime:** loads and validates the configuration, then executes the compiled module using those values.

The editor should not need a hard-coded custom interface for every gameplay module. It can build much of the property interface from the module specification. Specialized editor controls may be supplied when a property needs more than a basic numeric, boolean, text, enumeration or vector input.

This is a general rule for VulkanFox modules, not a feature exclusive to Platformer. Camera, movement, gravity, physics, fighting, RPG and future modules can all expose creator-editable properties through the same contract.

### 16.10 Configuration, runtime state and executable behavior

The architecture distinguishes three kinds of data:

- **Configuration:** values chosen by the creator, stored in SQLite and editable in the creator/editor. Examples include jump strength, gravity magnitude, camera zoom limits, movement speed and combat timing parameters.
- **Runtime state:** values that change while the game is running, such as current health, position, score, inventory state or the current quest stage. Transient state should normally be held in runtime memory. It may be written to SQLite or another save representation when persistence is required, such as checkpoints, save games or durable world changes.
- **Executable behavior:** the operations and rules implemented by the compiled module (`.bin`) and its declared interfaces.

SQLite must not be queried or rewritten for every frame merely because a value is configurable or because some game state can be saved. The runtime should load configuration at the appropriate lifecycle boundary and keep actively used values in memory. Persistence should follow an explicit save policy.

### 16.11 Hamster gameplay-mode directory

Gameplay-mode modules are organized in a directory separate from Hamster's general engine/runtime modules:

```text
Hamster/
├── runtime/
├── modules/
└── modosgame/
    ├── pokemon_lets_go/
    ├── rpg/
    ├── top_down/
    ├── platformer/
    ├── fighting/
    ├── cinematic_action/
    └── open_world/
```

The directory name `modosgame/` is intentional. It identifies the collection of gameplay-mode packages and keeps them visibly separate from the general-purpose engine modules.

These subdirectories represent planned organization points, not a claim that the modules already exist. Each mode may eventually contain or reference:

- its compiled gameplay module(s), such as `.bin` files;
- its module specification/manifest and dependency declarations;
- its linked SQLite configuration schema and project-specific configuration data;
- references to shared Hamster runtime modules and required capabilities;
- optional profile or preset definitions that compose the mode's systems.

The exact internal file layout remains open until the module packaging and loading contracts are implemented.

### 16.12 Modes compose shared engine capabilities

A gameplay mode is a composition of reusable capabilities, not a separate engine and not a reason to duplicate general-purpose systems.

For example, a Platformer mode can depend on shared movement, camera, gravity, physics, collision and presentation capabilities, while supplying platformer-specific rules such as jump behavior, variable jump height, air control and platform interactions. An RPG mode can reuse world, camera, movement, interaction, dialogue and persistence capabilities without implementing its own copies of those systems.

The same principle applies to every directory under `Hamster/modosgame/`:

- shared capabilities remain in their general-purpose Hamster locations;
- mode-specific rules and composition belong to the relevant gameplay-mode package;
- dependencies are declared rather than copied;
- a project includes only the modes and capabilities it actually needs;
- creators remain free to combine or replace capabilities when the interfaces allow it.

The initial development priority remains:

1. Pokémon Let's Go-inspired oblique adventure;
2. RPG;
3. Top-down;
4. Platformer;
5. Open-world third person (GTA-style), last.

Fighting and cinematic action remain part of the planned catalog, even though they are not in that initial priority sequence.

### 16.13 Guiding rule for gameplay modules

> The module author defines the available capabilities and properties. The game creator chooses the values. The editor makes those choices editable. Hamster validates the configuration and runs the behavior.

This rule preserves reusable compiled modules, creator control and a clear separation between engine infrastructure and gameplay modes.

### 16.14 Repository-wide SQLite documentation rule

The linked SQLite configuration described in this document must follow the repository-wide convention defined in [DatabaseDocumentationConvention.md](../DatabaseDocumentationConvention.md).

This convention applies to every SQLite database in VulkanFox, not only gameplay-mode databases. Each database must have three companion files sharing its base name:

- `nome+sql.txt`: schema and SQL structure;
- `nome+regras.txt`: data meaning, integrity and behavior rules;
- `nome+funções.txt`: operations and functions that use the database.

The database and its companion documents must be updated together whenever schema, rules or operations change. The convention is mandatory for engine, project, editor, module and persistence databases alike.


### 16.15 Lazy loading and a lightweight creator UI

Gameplay modes must not make the VulkanFox creator/editor unnecessarily heavy merely because many modes are available in the project or engine distribution.

The existence of a module does not mean that it must be loaded into memory. The editor UI, the mode catalog and the executable gameplay modules have separate responsibilities and lifecycles.

#### Lightweight catalog

The editor should be able to display available gameplay modes using lightweight metadata, such as a mode ID, display name, description, version, compatibility information and package location.

Displaying the list of available modes must not require loading every mode's executable `.bin`, initializing its runtime systems or opening every linked SQLite database. A small catalog or manifest is sufficient for discovery and presentation.

#### Load on demand

The intended loading sequence is:

1. Hamster/editor starts with its essential runtime and UI components.
2. The editor reads the lightweight catalog and displays available modes.
3. When a creator selects a mode or opens a project that uses it, the system resolves that mode's manifest and declared dependencies.
4. Only the required module binaries and resources are loaded and initialized.
5. The linked SQLite configuration is opened when needed for inspection, editing, validation or runtime initialization—not simply because the mode exists in the catalog.
6. The runtime validates the configuration and initializes the selected capabilities.
7. When a mode or capability is no longer needed, its resources may be released safely, provided that no active object, task or dependent module still uses them.

A project-specific build should package only the modes, shared capabilities and resources that the project actually requires.

#### UI and runtime separation

The editor UI should not directly own or permanently load the internal systems of every gameplay mode. It should communicate through declared module metadata, property schemas and editor/runtime interfaces.

For example, the UI can show that a Platformer mode is available without loading the Platformer behavior. When the creator opens that mode's properties, the editor can load the relevant property schema and configuration data to construct the appropriate controls. The executable behavior is loaded when the project or runtime needs it.

Where practical, generic editor controls should be generated from the module's declared property schema. Mode-specific custom UI should be optional and loaded only when that specialized interface is actually needed.

This separation keeps the UI focused on editing and orchestration instead of turning it into a container for all gameplay implementations.

#### Dependency-aware unloading and caching

Lazy loading must be paired with safe resource lifecycle management:

- Do not unload a module while active entities, callbacks, jobs or dependent modules still reference it.
- Track declared dependencies and active usage before releasing resources.
- Release resources when they are no longer needed, according to an explicit lifecycle policy.
- Caching may avoid repeated loading, but must have controlled memory budgets and invalidation rules.
- A failed or incompatible module load must produce a clear diagnostic and must not leave partially initialized state active.
- SQLite connections and other resources must be closed or returned to their owner according to their lifecycle rules.

The exact cache policy, asynchronous loading strategy and module-unload API remain implementation decisions.

#### Expected benefits

This architecture is intended to reduce unnecessary memory use, startup work and coupling between the editor UI and gameplay systems. A creator working on a small RPG should not need to initialize open-world, vehicle, fighting or platformer systems that the project does not use.

Lazy loading does not by itself guarantee a lightweight UI: the editor must also avoid embedding every mode's controls and implementation into one permanently loaded interface. Metadata discovery, editor presentation and executable module loading must remain separate.

#### Guiding principle

> The existence of a module does not mean it needs to be loaded. Discover lightly, load on demand, and release safely.

This is a planned architectural requirement, not a claim that Hamster or the editor already implements lazy loading or module unloading.

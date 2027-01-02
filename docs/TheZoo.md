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
- DogRock [PARTIAL] — translates visual elements into Vulkan/OpenGL
  instructions. Its Rust generator can produce `.rs` source that is
  compiled into a binary; existing 2D text outputs remain documented.
- TigerGold [current name] — translates JavaScript or C source into
  generated Rust (`.rs`), then compiles it into a binary. Its earlier
  names were AnubisStage and BatGalaxy; those names are historical.
- AnubisStage [history] — previous name of TigerGold.
- BatGalaxy [history] — older name in the same naming sequence.

Per LeopardSkate's README, the WolfStorm family has three elements:
WolfStorm, DogRock, AnubisStage.

## The FoxHat family (3D and logic)

- FoxHat [PLAN] — DSL for logic and 3D/backend descriptions.
- LynxLogic [PLAN] — translator of FoxHat: walks the tree and calls
  SpiderWeb for each element.
- TigerSilver [current definition] — translates Filebox 3D object
  instructions into Vulkan/OpenGL through generated Rust (`.rs`)
  compiled into a binary.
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
  C-style syntax without losing C compatibility; dynamic objects,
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

See also: `regras/FoxHatFamily.md` for the FoxHat family roles and pipeline.


## Direção futura: mundos, SVG e objetos de renderização (2026-12-18)

- **Filebox**: primeiro organiza, depois atribui propriedades e, como evolução, constrói classes. Pode catalogar recursos e objetos funcionais, incluindo câmeras e fontes de luz; não é o renderizador.
- **SpiderWeb**: monta mundos/fases/cenários. O arquivo .rs da fase descreve coordenadas, relações e referências aos objetos/recursos do Filebox. Deve poder buscar/carregar SVGs de animação referenciados pela cena, sem copiar os arquivos pesados para dentro do .rs.
- **Assets/**: biblioteca de exemplos e recursos 3D para um futuro criador/organizador de mundos destinado a jogos e animes/vídeos. Não confundir com o arquivo de composição do mundo nem com o Filebox.
- **Câmera e Sol**: objetos funcionais do programa/renderização. A câmera controla a vista; o Sol representa uma fonte de iluminação. Não são sprites visíveis por padrão, embora possam ser organizados e configurados pelo Filebox.
- **OwnProgram / EagleHeart**: direção futura para visualizar/renderizar animações 3D em quadros PNG organizados em SVGs com camadas nomeadas. A boca pode ser uma camada independente para sincronização labial, separada da animação corporal. A geração e a sincronização ainda não estão implementadas.

Esses itens registram a arquitetura pretendida, não mudam os estados [OK], [PARTIAL] e [PLAN] das implementações.

# Database: from DataRabbit to rusqlite

DataRabbit is Anderson's own very simple database, born from
necessity. The decision now: use rusqlite — real SQLite inside
Rust, the same database GrifoAgente already uses for memory.
Anderson discovered the module existed while building Grifo.

Why: tested by everyone, queries, indexes, transactions, one
light file, no server. Filebox subjects, Screen 1 settings,
worlds/phases/scenarios are data that needs a trustworthy home.

State: **decision only**. No Cargo.toml in this repository lists
rusqlite, and no Rust code in the Hamster or in Build.rs reads or
writes a database.

## What exists today

- `Libraries/Backend/DataRabbits.rs` — DataRabbit in Rust: a text
  grid database (rows and columns, typed cells with text, HTML and
  Markdown), immutable file format `[♜ value ♜]`, errors returned
  and logged, never a panic ("the UI never stops").
- `Libraries/Backend/DataRabbit.h` and `datarabbit_arraydynamic.h` —
  the original C version, with dynamic variables and dynamic arrays.
- `Libraries/Backend/DBHEART.h` — DBHeart: JS-style syntax without
  losing C compatibility; dynamic objects, JSON, bridge to
  MySQL/MariaDB. Born with DataRabbit, from EagleHeart.
- `Libraries/Backend/EagleHeart.h` — EagleHeart, the mother of the
  data pieces (large C/C++ library; UTF-8 helpers among others).
- `Libraries/data/rabbit.txt` — empty.
- `Libraries/data/juca.sqlite` — **not** a SQLite file: it is a
  3683-byte text placeholder, identical to Basic.h, Extras.h and the
  Module_*.h files in Libraries/Backend.
- `Libraries/Backend/Arquivo de texto.txt` — shell notes for creating
  empty placeholders (`data/rabbit.txt`, `data/rabbit.sqlite`, ...).

## What the build does with it

Nothing, in this repository. Build.rs does not copy DataRabbit
headers, does not compile anything with DataRabbit, does not create
`rabbit.sqlite` and writes no `storage=` key in `mode.conf`
(the 2D `mode.conf` has mode, activate, layers, layout, ui_tier and
units). Older notes described those steps for VulkanFoxC's
build; they do not describe this Build.rs.

HamsterPaths still names `Libraries/BackEnd/rabbit.txt` and
`rabbit.sqlite` as legacy slots inherited from the C engine.

## Migration plan [PLAN]

Keep the data, swap the engine.

1. Add `rusqlite` (feature `bundled` avoids a system dependency) to
   the crate that will own persistence.
2. Define the tables first: Filebox subjects and properties,
   Screen settings, worlds/phases/scenarios.
3. Have the build create the database file (instead of `touch`ing
   placeholders); rusqlite reads and writes it from Rust.
4. Keep DataRabbit files and `DataRabbits.rs` preserved as history.
5. Replace the placeholder `juca.sqlite` by a real database or
   remove it.

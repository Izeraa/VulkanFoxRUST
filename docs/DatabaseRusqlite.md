# Database: from DataRabbit to rusqlite

DataRabbit is Anderson's own very simple database, born from
necessity. The decision now: use rusqlite — real SQLite inside
Rust, the same database GrifoAgente already uses for memory.
Anderson discovered the module existed while building Grifo.

Why: tested by everyone, queries, indexes, transactions, one
light file, no server. Filebox subjects, Screen 1 settings,
worlds/phases/scenarios are data that needs a trustworthy home.

Where DataRabbit appears today (VulkanFoxC build.rs):
- backend headers copied as resources (DataRabbit.h,
  datarabbit_arraydynamic.h)
- TurtleBackend compiled with DataRabbit
- mode.conf declares storage=DataRabbit
- rabbit.sqlite / rabbit.txt copied or generated via sqlite3

Migration plan: keep the data, swap the engine. The build
keeps generating the database file; rusqlite reads and writes
it from Rust. DataRabbit files stay preserved as history.

# SQLite Database Documentation Convention

**Status:** [RULE] — repository-wide documentation convention  
**Scope:** Every SQLite database used, created or distributed by VulkanFox and its subsystems.

## 1. Mandatory companion files

Every SQLite database must have three companion text files, using the database name as the shared base name:

```text
nome.sqlite
nome+sql.txt
nome+regras.txt
nome+funções.txt
```

The plus sign is intentional and is part of each companion filename. The files should be kept beside their corresponding database whenever the project's directory layout permits it. If a database is stored in a generated or packaged location, its documentation must remain discoverable and be included or referenced by the package.

This convention applies to **all SQLite databases**, not only gameplay modules. It includes engine databases, project databases, task databases, per-module databases, editor databases, save/persistence databases and future subsystem databases.

## 2. Responsibility of each file

### `nome+sql.txt` — database structure

Documents the database's SQL structure and schema, including as applicable:

- tables and columns;
- data types, primary keys and foreign keys;
- indexes, unique constraints and checks;
- views and triggers;
- relationships between tables;
- schema version and migration notes;
- relevant SQL statements used to create or alter the schema.

The document must describe the actual schema. It is not a substitute for the SQLite database itself.

### `nome+regras.txt` — database rules

Documents the rules that give the stored data meaning and preserve its integrity, including as applicable:

- what the database represents and what it owns;
- validation and consistency rules;
- required and optional fields;
- allowed states and transitions;
- relationships and ownership constraints;
- transaction and concurrency expectations;
- retention, backup and recovery rules;
- migration and compatibility requirements;
- what must never be stored or changed through this database.

Rules should be explicit enough that a developer or AI agent does not need to guess how the database is meant to behave.

### `nome+funções.txt` — database operations and functions

Documents the functions and operations that read, write or otherwise work with the database, including as applicable:

- operation/function name and purpose;
- inputs, outputs and return behavior;
- tables or records affected;
- validation performed;
- transaction boundaries;
- errors and failure behavior;
- whether an operation is read-only or mutating;
- relevant callers or subsystem interfaces.

This file documents the operations around the database; it does not mean that executable functions must be stored inside SQLite.

## 3. Synchronization rule

The SQLite database and its three companion documents form one documented unit.

Whenever a change affects the schema, update `nome+sql.txt`. Whenever a change affects meaning, validation or integrity, update `nome+regras.txt`. Whenever a change adds, removes or changes an operation, update `nome+funções.txt`.

A change may require updating more than one companion file. Documentation must be reviewed in the same change as the database or code change that makes it necessary.

Do not leave documentation describing an older schema or behavior as if it were current. If a migration is pending, incompatible or incomplete, state that clearly.

## 4. Schema versions and migrations

Each database should have a clearly identifiable schema version, using the project's chosen versioning mechanism. The SQL documentation must record the current version and relevant migration history.

Migrations must preserve data where required, define how incompatible changes are handled and avoid silently interpreting old values with new meanings. The rules and functions documents should describe any behavior affected by a migration.

## 5. AI and contributor workflow

Before changing a SQLite database or code that depends on it, contributors and AI agents should inspect the database and its three companion documents.

After making a change, they must:

1. verify that the actual database schema matches `nome+sql.txt`;
2. update the rules document if data meaning or constraints changed;
3. update the functions document if operations or interfaces changed;
4. check references and migrations for consistency;
5. avoid claiming that a database behavior is implemented merely because it is documented.

If one of the companion files does not yet exist, create it as part of the database's documentation work. Do not invent undocumented behavior to fill gaps; mark unknown or not-yet-defined details explicitly.

## 6. Guiding principle

> Every SQLite database must explain its structure, its rules and the operations that use it.

The database stores the data. The three companion files preserve the knowledge needed to understand, maintain and evolve that data without losing the database's intended behavior.

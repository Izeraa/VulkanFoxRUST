# LeopardSkate

The specification library and backend of the FoxHat family.

FoxHat has three functions: logic language, 3D language, and Rust
compatibility for whoever wants to write Rust directly. Its three
script blocks are:

- `script { }` — readable FoxHat logic using full words instead of
  Rust abbreviations, translated to Rust by LynxLogic;
- `script3D { }` — 3D scene logic and subject behavior;
- `rustscript { }` — direct Rust, no translation.

LeopardSkate is the library that knows what those three logics mean:
the command catalog (`animation`, `movex`, `run`, ...), the subject
API all three blocks call the same way, types, units and events.
LynxLogic translates pointing at this library, SpiderWeb builds the
scenario, and HareBackend consumes the same specifications when it
works directly with FoxHat.

Fast, elegant, doing tricks under the DSL. Funny name, Anderson's
style.

State: documented and registered in Build (connection + ping);
the library implementation does not exist yet.

# Connections

Every connection file is Rust. Rust talks to the terminal.

A connection file (Conexao<Name>.rs) serves to connect to a
subproject: it is the telephone to the Build. Folders do not
talk directly to each other; WolfStorm calls the Build, the
Build calls DogRock, DogRock answers the Build, the Build
calls AnubisStage.

Why: without the telephones, connecting parts would need
absolute project paths, or fragile relative paths like
"../../Creator/DogRock/...". With telephones, no folder
knows another folder's path; only the Build knows the map.

JavaScript is only a transition format for syntax. The
connection is always Rust.

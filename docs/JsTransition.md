# JavaScript Is Only a Transition

JavaScript in VulkanFox is a transition format, and only that.

- JS is the beautiful transition: fast to write, easy to test
  anywhere, perfect to prove the syntax and the translation.
- The final form is Rust: DogRock, AnubisStage, LynxLogic,
  LeopardSkate, SpiderWeb and the connections are Rust.
  Rust talks to the terminal; classes and properties work
  natively; the backend underneath is Rust.
- JS helps people write correctly without declaring main,
  and helps us prove a piece before writing it in Rust.
- When a piece is proven in JS, it is written in Rust with
  the same names, same folders, same syntax. Then the JS
  leaves the scene, or stays only as a writing library.

Ladder: JS to design and prove, Rust to stay.

## Where the ladder stands

| Piece | JS (prototype) | Rust (final) |
|---|---|---|
| WolfStorm | library: WolfStorm/*.js | Build compiles WolfStorm/Examples/*.rs; library not in snapshot |
| WolfStorm translator | DogHat (doghat.js) | DogRock presets (Vulkan 2D partial) |
| WolfStorm backend | BatGalaxy (batgalaxy.js), AnubisStage | BatGalaxy generator in ConexãoBatGalaxy.rs |
| FoxHat | FoxHat/*.js (parse layer/Time) | not started |
| FoxHat translator / generator | — | LynxLogic / SpiderWeb (connections only) |
| FoxHat backend | LeopardSkate (stub) | LeopardSkate connection |
| Connections | Conexao*.js | Conexão*.rs (used by Build.rs) |

The JS files are CommonJS modules (`module.exports`) and run with
Node. The JS translators do not yet produce the exact format the
Hamster reads (see Status.md), so the proof stops at syntax and
tree, not at the screen.

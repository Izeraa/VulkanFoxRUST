# prebuild/

Aqui fica o **arquivo inicial do programa**, obrigatoriamente com extensão `.rs`, escrito desde o começo somente na sintaxe WolfStorm ou FoxHat. Não existe arquivo inicial `.js`, nem etapa de conversão de JavaScript para Rust.

O Build seleciona esse `.rs` inicial nas opções 2 (2D) e 17 (WolfStorm) e lê o arquivo como texto DSL; não o compila como programa Rust. A opção 1 é 2DMAX, ainda placeholder.

- Escreva o programa na sintaxe WolfStorm (veja docs/WolfStormSyntax.md).
- Um arquivo `.rs` inicial = um programa. O Build deve listar somente arquivos `.rs` e selecionar um deles.
- Exemplos atuais: `prebuild/menu.rs`, `prebuild/simple2d.rs` (foco simples 2D, opção 2 do Build) e `prebuild/keyboard.rs` (capacidade `requires-keyboard` via `core.inputatt`).
- `prebuild/menu_jogo.js` é legado de extensão; o formato atual de entrada é `.rs` com DSL.
- Não é necessário escrever `fn main()`, imports ou infraestrutura Rust.
- Esta pasta é criada pelo Build se não existir.

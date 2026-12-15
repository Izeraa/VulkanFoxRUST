# prebuild/

Aqui fica o **arquivo inicial do programa**, obrigatoriamente com extensão `.rs`, escrito desde o começo somente na sintaxe WolfStorm ou FoxHat. Não existe arquivo inicial `.js`, nem etapa de conversão de JavaScript para Rust.

O comportamento exigido do Build (`./Build`, opções 1 e 16) é selecionar esse `.rs` inicial e lê-lo como texto DSL; não o compila como programa Rust. O `Build.rs` ainda contém seletores `.js` antigos, que precisam ser migrados. Isso é código legado, não a regra do projeto.

- Escreva o programa na sintaxe WolfStorm (veja docs/WolfStormSyntax.md).
- Um arquivo `.rs` inicial = um programa. O Build deve listar somente arquivos `.rs` e selecionar um deles.
- Exemplos prontos para copiar ficam em `WolfStorm/Examples/`.
- Não é necessário escrever `fn main()`, imports ou infraestrutura Rust.
- Esta pasta é criada pelo Build se não existir.

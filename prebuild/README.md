# prebuild/

Aqui ficam os arquivos `.rs` escritos por quem usa a engine, usando somente a sintaxe WolfStorm ou FoxHat.

O Build (`./Build`, opções 1 e 16) lê essas fontes como texto; não as compila diretamente como programas Rust.

- Escreva o programa na sintaxe WolfStorm (veja docs/WolfStormSyntax.md).
- Um arquivo = um programa. O Build lista os arquivos `.rs` e você escolhe um.
- Exemplos prontos para copiar ficam em `WolfStorm/Examples/`.
- Não é necessário escrever `fn main()`, imports ou infraestrutura Rust.
- Esta pasta é criada pelo Build se não existir.

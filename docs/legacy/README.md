# Legacy documentation

Esta pasta guarda documentação antiga do VulkanFox. Ela é memória do
projeto, não verdade automática.

Muita coisa antiga é verdade. Outras coisas foram plano e nunca foram
implementadas. Outras são mentira, exagero ou ficaram ultrapassadas quando
o projeto mudou. Nada daqui deve ser promovido para a documentação atual
sem auditoria contra o código e contra as regras atuais.

Veja também `AUDIT.md`, com a primeira leitura dos arquivos antigos.

## Como auditar

Cada afirmação antiga cai em uma destas pilhas:

- **Confirmado**: bate com o código atual e com as regras de Izera.
- **Planejado / não implementado**: ideia válida, mas ainda não existe.
- **Falso / ultrapassado**: contradiz o projeto atual ou nunca foi verdade.

Só o confirmado entra em `docs/` atual. O planejado entra marcado como
plano. O falso fica aqui como história, sem mandar no projeto.

## Prebuild hoje é diferente

A estrutura antiga de `prebuild/` não deve ser copiada sem conferir.

Hoje:

- `prebuild/` guarda o arquivo inicial do programa.
- O arquivo inicial é `.rs`, mas contém somente WolfStorm ou FoxHat.
- Quem escreve não escreve flags necessárias, imports, estrutura Rust nem `fn main()`.
- O Build lista arquivos `.rs` em `prebuild/` e lê o escolhido como texto DSL.
- Exemplo atual: `prebuild/menu.rs`.
- `prebuild/menu_jogo.js` é legado: o conteúdo é WolfStorm, mas a extensão `.js` não é o formato atual de entrada.

Se a documentação antiga falar de entrada `.js`, conversão JS para Rust,
flags obrigatórias no arquivo do autor ou `main` do Rust no arquivo
inicial, isso é ultrapassado.

## Pós-build: detalhes que dá para aproveitar

Mesmo quando a estrutura antiga de `prebuild/` não serve mais, detalhes de
pós-build podem ser aproveitados se forem conferidos:

- Como o resultado final é montado em `Output/`.
- Quais arquivos o Hamster espera encontrar.
- Como frontends, shaders, backends, telas e configurações são copiados.
- Como AnubisStage entra por Screen.
- Como modos diferentes copiam coisas diferentes sem limitar o tradutor.

Regra atual: o tradutor gera sem ser limitado; o Build copia as coisas
certas conforme o modo. No 2D, o resultado usa os dois `.txt`. No futuro
2D MAX, o Rust gerado vira binário em vez dos `.txt`.

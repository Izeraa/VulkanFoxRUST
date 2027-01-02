# DogRock

O DogRock é o tradutor dos elementos visuais do WolfStorm. Sua responsabilidade gráfica é transformar descrições visuais em instruções de renderização, priorizando Vulkan. OpenGL pode ser considerado apenas como destino secundário de compatibilidade, não como alvo de igual prioridade. Ele pode gerar código Rust (`.rs`) intermediário, que depois é compilado para binário. As saídas `.txt` do fluxo 2D existente continuam documentadas abaixo.

## Prioridade gráfica

- Vulkan é o destino principal para novos recursos, geração, integração e testes gráficos.
- A arquitetura do DogRock deve ser concebida primeiro para Vulkan.
- OpenGL não deve atrasar, limitar ou determinar o desenho do caminho Vulkan.
- Um eventual destino OpenGL é opcional e secundário; não é obrigatório oferecer fallback para todo dispositivo sem Vulkan.
- Essa prioridade não significa que todas as saídas Vulkan estejam implementadas. O estado deve ser verificado no código e em `docs/Status.md`.

## Arquivo de quem escreve

Quem escreve o arquivo escreve só WolfStorm, usando a sintaxe WolfStorm que está na documentação: `docs/WolfStormSyntax.md`.

Nesse arquivo não entram:

- flags necessárias;
- `main` do Rust;
- imports do Rust;
- estrutura de programa Rust.

O arquivo é só a sintaxe WolfStorm. O restante é trabalho do sistema: o Build lê o arquivo, o WolfStorm interpreta a sintaxe e o DogRock traduz.

## O que o DogRock faz

O DogRock recebe a árvore neutra produzida pelo parser WolfStorm e traduz os elementos visuais para a camada gráfica. O destino gráfico principal é Vulkan; OpenGL pode existir como caminho secundário de compatibilidade.

No fluxo 2D já documentado, ele também produz `FrontEnd_Vulkan.txt` (o que desenhar) e `FrontEnd_Wayland.txt` (eventos e ações). Na geração Rust, produz um arquivo `.rs` com as instruções/código necessários ao destino gráfico selecionado; esse arquivo é compilado para gerar o binário correspondente. O Build coordena a geração e a compilação.

Quem escreve não precisa conhecer Vulkan, OpenGL ou o Rust gerado para escrever WolfStorm.

## Pastas Generators

O DogRock também gera Rust. Dentro de `Creator/DogRock/Generators/` ficam as pastas por tipo de saída:

- `Generators/TXT/`: os `.txt` do modo 2D;
- `Generators/RS/`: o Rust do modo 2D MAX, que depois vira binário;
- `Generators/Resources/`: recursos.

O tradutor gera nas pastas dele sem se limitar. Quem copia as coisas certas conforme o modo é o Build: no 2D, os `.txt` da pasta `TXT`; no 2D MAX, o Rust da pasta `RS`.

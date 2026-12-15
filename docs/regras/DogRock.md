# DogRock

O DogRock é o tradutor do WolfStorm.

## Arquivo de quem escreve

Quem escreve o arquivo escreve só WolfStorm, usando a sintaxe WolfStorm que está na documentação: `docs/WolfStormSyntax.md`.

Nesse arquivo não entram:

- flags necessárias;
- `main` do Rust;
- imports do Rust;
- estrutura de programa Rust.

O arquivo é só a sintaxe WolfStorm. O restante é trabalho do sistema: o Build lê o arquivo, o WolfStorm interpreta a sintaxe e o DogRock traduz.

## O que o DogRock faz

O DogRock recebe a árvore que o WolfStorm leu e traduz para os arquivos que a Hamster consome:

- `FrontEnd_Vulkan.txt`: o que desenhar;
- `FrontEnd_Wayland.txt`: o que fazer, incluindo eventos.

Quem escreve não precisa saber disso para escrever WolfStorm.

## Pastas Generators

O DogRock também gera Rust. Dentro de `Creator/DogRock/Generators/` ficam as pastas por tipo de saída:

- `Generators/TXT/`: os `.txt` do modo 2D;
- `Generators/RS/`: o Rust do modo 2D MAX, que depois vira binário;
- `Generators/Resources/`: recursos.

O tradutor gera nas pastas dele sem se limitar. Quem copia as coisas certas conforme o modo é o Build: no 2D, os `.txt` da pasta `TXT`; no 2D MAX, o Rust da pasta `RS`.

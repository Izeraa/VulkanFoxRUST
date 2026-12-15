# AnubisStage

O AnubisStage é o subprojeto de backend dos elementos WolfStorm. Ele é o antigo BatGalaxy.

## Elementos complexos

Para elementos complexos, o AnubisStage ajuda com os presets ou cria o backend do elemento.

Ou seja: elemento simples o DogRock traduz direto. Elemento complexo, que precisa de comportamento, estado ou resposta, recebe ajuda do AnubisStage: ou um preset pronto, ou um backend criado para ele.

## Como funciona hoje

O DogRock entrega ao AnubisStage a tabela de eventos dos elementos: `id`, evento e ação.

A partir dessa tabela, o AnubisStage gera o `AnubisStage.rs` de cada Screen, e o Build compila isso para `AnubisStage.bin`. A Hamster procura esse backend e pergunta a ele qual ação responde a cada elemento e evento.

## Divisão de trabalho

- WolfStorm: quem escreve só escreve WolfStorm, sem flags necessárias e sem `main` do Rust.
- DogRock: traduz os elementos, o frontend.
- AnubisStage: cuida dos presets e do backend dos elementos complexos.
- Build: copia e monta as coisas certas conforme o modo.

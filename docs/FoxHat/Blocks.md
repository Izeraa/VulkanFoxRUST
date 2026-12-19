# FoxHat — Blocks

## Responsabilidade

Blocks definem estruturas sintáticas delimitadas por chaves `{ }`. Um bloco estabelece um contexto para declarações, configurações ou instruções e determina quais conteúdos podem aparecer dentro dele.

Um bloco não deve ser confundido com uma função. Sua finalidade principal é organizar o escopo e a composição da linguagem.

## O que documentar em cada bloco

- **Nome:** identificador do bloco.
- **Finalidade:** por que o bloco existe.
- **Abertura e fechamento:** sintaxe exata, incluindo parâmetros.
- **Escopo:** o que passa a valer dentro do bloco.
- **Conteúdo permitido:** structs, comandos, atributos, sub-blocos ou expressões aceitos.
- **Aninhamento:** quais blocos podem conter outros blocos.
- **Contexto obrigatório:** onde o bloco pode ser utilizado.
- **Efeitos:** o que a declaração do bloco organiza ou altera.
- **Erros:** conteúdo inválido, fechamento ausente ou parâmetros incorretos.
- **Estado:** proposto, especificado, implementado ou validado.

## Exemplo conceitual

```text
layer(1) {
    // conteúdo associado à layer
}
```

Este exemplo apenas ilustra a forma de um bloco parametrizado. A semântica de `layer`, os tipos de conteúdo permitidos e as regras de aninhamento precisam ser especificados antes de serem considerados parte da gramática oficial do FoxHat.

## Regras

1. Chaves delimitam o escopo do bloco.
2. Cada bloco deve declarar explicitamente o que aceita em seu interior.
3. Regras de aninhamento devem ser documentadas e validadas pelo parser.
4. Parâmetros devem ter tipos, unidades e limites definidos.
5. Blocos estruturais não devem ser descritos como funções comuns sem que essa seja sua semântica real.

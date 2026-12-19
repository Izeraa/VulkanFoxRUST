# FoxHat — Structs

## Responsabilidade

Structs definem os tipos de elementos que FoxHat reconhece. Uma struct descreve a identidade de um elemento e organiza as capacidades, propriedades e operações que podem ser associadas a ele.

Structs não são, por si só, blocos de execução. Elas estabelecem a estrutura conceitual e tipada sobre a qual comandos e blocos podem trabalhar.

## O que documentar em cada struct

- **Nome:** identificador explícito e estável.
- **Finalidade:** que elemento representa.
- **Identidade:** como o elemento é declarado e referenciado.
- **Propriedades:** atributos disponíveis e seus tipos.
- **Capacidades:** operações e comportamentos associados.
- **Relações:** dependências ou relações com outras structs.
- **Contexto:** onde pode ser declarada ou utilizada.
- **Validação:** valores inválidos e restrições.
- **Estado:** proposto, especificado, implementado ou validado.

## Exemplo conceitual

O exemplo abaixo ilustra a ideia de uma declaração de elemento; não define ainda a gramática oficial nem afirma que o parser já a aceite.

```text
subject.cube {
    geometry.size(2, 2, 2)
}
```

A especificação deverá esclarecer se `subject` é uma struct, um namespace, uma declaração de instância ou outra construção da linguagem. Não presumir essa decisão a partir do exemplo.

## Regras

1. Uma struct deve ter responsabilidade clara.
2. Propriedades devem ter tipos e unidades documentados.
3. Comandos associados devem indicar a qual elemento ou capacidade pertencem.
4. Não duplicar capacidades em structs diferentes sem justificar a relação.
5. A documentação deve distinguir a estrutura conceitual da sintaxe já aceita pelo parser.

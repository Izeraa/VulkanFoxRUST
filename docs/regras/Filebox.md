# Filebox

O Filebox é o sistema de organização de objetos e classes do VulkanFox: uma árvore de pastas no disco com o banco de metadados em SQLite.

```text
Filebox/
  Category/
    Subject/
      Class.sqlite       (na Category)
      Properties.sqlite  (no Subject)
      Models/
      SRC/
      3D/
      Music/
```

- **Category** é a classe. Exemplo: `Personagens`.
- **Subject** é o objeto. Exemplo: `Hero`.
- Category e Subject têm propriedades próprias.
- Arquivos pesados ficam nas pastas do Subject e são referenciados por ele.
- O Filebox fica dentro do pacote `Output`.

## Banco de dados

O banco antigo trabalhava em `.txt`. Agora o Filebox usa **SQLite**, acessado em Rust com **rusqlite**:

- `Class.sqlite`: schema da classe, com tabela `class_properties` e metadados em `class_meta` (incluindo classe-pai).
- `Properties.sqlite`: valores do Subject, na tabela `properties`, incluindo campos extras.

Migração: se só existir `Class.txt` ou `Properties.txt` antigo, o Hare lê o txt uma vez. Ao salvar, grava `Properties.sqlite`. Banco novo não nasce mais em txt.

## Quem cuida

- **Turtle**: estrutura de arquivos e pastas, Screen e Filebox. Prepara a árvore e um `Properties.sqlite` vazio para cada Subject. Não lê nem edita propriedades.
- **Hare**: classes, objetos e propriedades. Lê `Class.sqlite` e `Properties.sqlite` com rusqlite, valida tipo e faixa, preserva campos extras e grava de volta em transação.

## Estado atual

O Build 2D ainda não cria nem copia o Filebox para `Output/2D`. A descrição e os backends conhecem o Filebox; publicar a árvore no pacote é passo seguinte.

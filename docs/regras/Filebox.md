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

## IDs: Turtle registra, Hare entrega (2026-12-18)

Tudo no WolfStorm tem id, e o Hare ou o Turtle precisa saber entregar
o ID dos elementos para os elementos. São dois trabalhos, cada um com
o dono que a fábula já deu:

- **Turtle registra.** Ao montar a estrutura (screens, pastas do
  Filebox, árvore), ele escreve a lista oficial dos ids declarados:
  `btn_jogar`, `titulo`, `alice`. Firme, sem pressa, sem errar.
- **Hare entrega.** Com o programa rodando, ele entrega o elemento
  pelo id quando a lógica pede — por exemplo
  `getElementByIdD("btn_jogar") { ... }` — e registra no mesmo
  registro o elemento que nasce dinâmico. Corrida é com a lebre.

Um registro só, dois trabalhos: a tartaruga escreve a lista certa, a
lebre corre com ela na mão. Ninguém faz o trabalho do outro.


## Papel ampliado: organizar, propriedades e classes (2026-12-18)

A intenção do Filebox tem três responsabilidades, nesta ordem:

1. **Organizar** os elementos e recursos em uma estrutura localizável.
2. **Atribuir propriedades** aos objetos/subjects e às categorias.
3. **Construir classes** reutilizáveis a partir de conjuntos de propriedades e regras.

A estrutura atual Category/Subject e os bancos SQLite são a base documentada; a terceira responsabilidade representa a direção de evolução do sistema, não uma afirmação de que um construtor visual/completo de classes já esteja pronto.

O Filebox pode organizar recursos de tipos diferentes: modelos 3D, animações, SVGs, imagens PNG, áudio e configurações. Também pode organizar objetos funcionais usados pelo programa, como câmeras e fontes de luz, por meio de seus registros, propriedades e referências. Isso não significa que o Filebox renderize esses objetos: ele os organiza e descreve.

## Relação com mundos e SpiderWeb

O arquivo de mundo/fase/cenário gerado ou descrito pelo SpiderWeb guarda a composição: coordenadas, posicionamento, relações e referências aos subjects/recursos. Os objetos e arquivos reutilizáveis permanecem organizados no Filebox. Assim, SpiderWeb pode solicitar/carregar um SVG de animação referenciado pela cena sem incorporar o conteúdo pesado no arquivo .rs.

assets/ é uma biblioteca separada de exemplos e recursos 3D para um futuro criador/organizador de mundos. Ela fornece matéria-prima; Filebox organiza subjects e recursos associados; SpiderWeb descreve onde e como os elementos são usados no mundo.

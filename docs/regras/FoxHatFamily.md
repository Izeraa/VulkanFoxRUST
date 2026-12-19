# Família FoxHat

A família FoxHat é a frente de **3D, cenário e lógica** do VulkanFox.

Se a família WolfStorm cuida da interface 2D, a família FoxHat cuida do que acontece atrás da tela: cena, subjects, comportamento, tempo e lógica de fase.

```text
Família WolfStorm (2D)
  WolfStorm -> DogRock -> AnubisStage -> Hamster

Família FoxHat (3D e lógica)
  FoxHat -> LynxLogic -> SpiderWeb -> artefatos da fase -> Hamster
                         LeopardSkate = biblioteca de especificações
                                        e backend da FoxHat
```

## Peças da família

### FoxHat

A DSL de 3D e lógica, irmã do WolfStorm.

O autor escreve só FoxHat, em arquivo `.rs` com texto de DSL, sem `main` e sem estrutura de programa Rust. A implementação em Rust lê, interpreta e traduz.

FoxHat descreve:

- layers da cena;
- tempo, com blocos `Time`;
- subjects, como personagens e objetos;
- comandos, como animação e movimento;
- comportamento e lógica atrás da tela;
- ligação com o Filebox, onde subjects e objetos são organizados.

Exemplo da forma simples:

```text
layer 5 {
  Time (00:00) {
      alice.animation("idle")
  }
  Time (00:05) {
      alice.animation("walk")
      alice.movex(0.5)m
  }
}
```

Estado: **parcial**. O parser Rust da forma `layer/Time` está implementado (`FoxHat/FoxHatParser.rs`, exemplo `prebuild/script3d_alice.rs`), decisão de 2026-12-18 de começar por ela; a forma rica de cena `foxhat! { scene ... }` continua como descrição futura completa, com o layer/Time como parte de timeline dentro dela. Ver `docs/FoxHatSyntax.md`.

### LynxLogic

O tradutor da FoxHat.

Papel: percorrer a árvore que o parser da FoxHat montar e chamar o SpiderWeb por elemento.

É o equivalente, na família FoxHat, ao papel de tradução que o DogRock faz na família WolfStorm, mas voltado para cenário e lógica, não para frontend 2D.

Estado: **plano**. Hoje existe o arquivo de conexão em `Creator/LynxLogic/` e presets vazios, registrado no Build (telefone e ping). O tradutor em si ainda não existe.

### SpiderWeb

O construtor/gerador de cenários e fases.

Papel: gerar o backend Rust de cada fase, `SpiderWeb.rs` e depois `.bin`, com os dados e a lógica do cenário para o orquestrador carregar.

A ideia do nome é a teia: o cenário é organizado como uma teia de aranha, com cada subject amarrado aos outros por fios. Personagens, lógica e cena ficam ligados dentro do programa.

SpiderWeb **não é exatamente o backend**. Ele monta o cenário e gera os artefatos da fase.

Estado: **plano**. Hoje existe o arquivo de conexão em `Creator/SpiderWeb/` e presets vazios, registrado no Build (telefone e ping). O gerador em si ainda não existe.

### LeopardSkate

A biblioteca de especificações e o backend da FoxHat (decisão de 2026-12-18).

FoxHat tem três blocos com responsabilidades diferentes: `script { }` para lógica comum legível, `script3D { }` para lógica no contexto da cena 3D e `rustscript { }` para Rust direto. `script` não significa JavaScript. A lógica comum é uma sintaxe pequena e própria, familiar a C, traduzida para Rust; não pretende implementar JavaScript inteiro nem suas APIs de navegador.

Os blocos `script` e `script3D` compartilham os controles de fluxo básicos (`if`, `for`, `while`, `do...while`). Esses comandos não pertencem exclusivamente ao contexto 3D: a diferença de `script3D` está nas operações e nos recursos de cena que pode acessar. As declarações de função usam `function` por extenso em vez de `fn`, por decisão de legibilidade. O estilo pode favorecer `if` independentes e retornos antecipados (guard clauses), mas `else` não é proibido.

O LeopardSkate é a biblioteca que ajuda a tradução e as três lógicas: ela sabe o que elas significam — catálogo de comandos, API do subject que os três blocos chamam do mesmo jeito, tipos, unidades e eventos. O LynxLogic traduz apontando para essa biblioteca, e o HareBackend, que trabalha direto com o FoxHat, consome as mesmas especificações.

Papel: ser a parte rápida e elegante que executa o backend da FoxHat, fazendo as manobras por baixo da DSL.

Estado: **plano documentado e dividido**. A pasta `Creator/LeopardSkate/` tem README, conexão registrada no Build (telefone e ping) e a biblioteca dividida por lógica: `LeopardSkateTypes.rs`, `LeopardSkateCommands.rs`, `LeopardSkateScript.rs`, `LeopardSkateScript3D.rs` e `LeopardSkateRustScript.rs`. O FoxHat também foi dividido como o WolfStorm: `Script3DAttributes3D.rs`, `Script3DElements3D.rs`, `Script3DLayers.rs`, `Script3DSpecialElements.rs` e `Script3DTree3D.rs`. Nomes de arquivo do autor começam pela lógica: `script3d_...`, `script_...`, `rustscript_...`. Comandos e nomes todos em inglês; só a documentação pode ficar em português. Tradução e execução ainda não existem.

## Pipeline planejado

```text
arquivo do autor (.rs com DSL FoxHat)
  -> parser FoxHat em Rust
    -> árvore da cena
      -> LynxLogic percorre a árvore
        -> SpiderWeb gera por elemento/fase
          -> SpiderWeb.rs e SpiderWeb.bin
            -> Hamster carrega e executa
```

O LeopardSkate entra como biblioteca de especificações e backend dessa família, em vez de deixar tudo nas costas do SpiderWeb: o LynxLogic traduz para as especificações dele, e o HareBackend lê as mesmas especificações.

## Pastas no pós-build 3D

O SpiderWeb é peça dos modos 3D. Antes do build ele mora em `Creator/SpiderWeb/`; no pós-build, `SpiderWeb.rs` e `SpiderWeb.bin` ficam junto da fase/cenário em `Output/3D/worlds/<world>/<phase>/<scenario>/`, e o mesmo vale para `Output/3DMAX/worlds/...`.

A árvore completa dos modos 3D e 3DMAX está em `docs/regras/Build3DAnd3DMaxFolders.md`.

## Relação com o Filebox

O Filebox organiza subjects e objetos em `Filebox/Category/Subject/`, com banco em SQLite via rusqlite.

Na FoxHat, o subject da cena aponta para esse mundo organizado: modelo, animação, propriedades e arquivos pesados ficam no Filebox, e a DSL referencia o subject.

## Decisões abertas

- A forma rica de cena `foxhat! { scene ... }` convive com o layer/Time como descrição futura completa; falta implementar.
- Divisão confirmada em 2026-12-18: **SpiderWeb monta cenário/fase** e **LeopardSkate é a biblioteca de especificações e backend**. Notas antigas chamavam o SpiderWeb de backend da FoxHat.
- LynxLogic, SpiderWeb e LeopardSkate registrados no Build em 2026-12-18 (telefone e ping); falta o trabalho real de cada um.
- Criar `worlds/` e `assets/` pelo Build, como previsto para fases/cenários e meshes/bitmaps.

## Onde olhar

- `docs/FoxHatSyntax.md`: sintaxe e pipeline planejado.
- `docs/TheZoo.md`: nomes e papéis da família.
- `docs/regras/Filebox.md`: subjects, objetos e banco SQLite.
- `FoxHat/`: DSL, exemplos e referências.
- `Creator/LynxLogic/`, `Creator/SpiderWeb/`, `Creator/LeopardSkate/`: conexões e presets das peças planejadas.

## Referências visuais e composição da fase (2026-12-18)

O arquivo de mundo/fase/cenário que o SpiderWeb gera deve descrever a composição do lugar: coordenadas, posicionamento, relações entre subjects e referências aos recursos necessários. Os objetos e seus arquivos reutilizáveis ficam organizados no Filebox. SpiderWeb poderá buscar/carregar os SVGs de animação indicados pelas referências; não precisa incorporar o conteúdo pesado desses arquivos no .rs.

A pasta assets/ é uma biblioteca separada de exemplos/recursos 3D que poderá alimentar um futuro criador/organizador de mundos para jogos e animes/vídeos.

Câmeras e fontes de luz são objetos funcionais de controle da cena/renderização, não sprites visíveis por padrão. Podem ser organizadas e configuradas via Filebox. A geração de SVGs com quadros PNG em layers, incluindo boca independente para lip-sync, é uma direção futura do pipeline OwnProgram/EagleHeart, não uma responsabilidade já implementada do SpiderWeb.

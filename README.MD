# VulkanFox Rust

![VulkanFox](VulkanFox.png)

O **VulkanFox Rust** é um projeto de desenvolvimento de uma arquitetura modular para criação e execução de interfaces, aplicações e ambientes 2D e 3D. Suas partes são organizadas em famílias, cada uma com responsabilidades próprias e comunicação com o motor de execução.

O projeto reúne linguagens e DSLs, tradutores, backends, ferramentas de importação e um motor escrito em Rust. A proposta é manter essas responsabilidades separadas para que os componentes possam evoluir sem transformar todo o sistema em uma única estrutura rígida.

> **Diretriz gráfica:** Vulkan é a API gráfica principal do VulkanFox. A arquitetura, os tradutores e o desenvolvimento devem priorizar Vulkan. OpenGL, quando considerado, é uma alternativa secundária de compatibilidade — não um backend de igual prioridade.

> **Estado do projeto:** algumas partes já possuem código funcional, outras estão parcialmente implementadas e outras permanecem planejadas. As descrições abaixo distinguem essas situações sempre que a informação disponível permite.

---

## Diretriz gráfica: Vulkan primeiro

O VulkanFox é um projeto **Vulkan-first**. Novos recursos gráficos, tradutores, shaders, integrações, testes e manutenção devem priorizar Vulkan. OpenGL não é um destino equivalente: seu eventual suporte é secundário e opcional, voltado a necessidades concretas de compatibilidade. A falta de suporte Vulkan em um dispositivo não obriga o projeto a oferecer OpenGL como substituto.

Essa diretriz define a prioridade arquitetural; não afirma que todos os caminhos Vulkan estejam concluídos nem promete compatibilidade com toda GPU ou driver. Consulte `docs/Status.md` para o estado verificado das implementações.

---

## Arquitetura por famílias

### 1. Família WolfStorm — interface 2D

**Responsabilidade:** descrever, traduzir e controlar os elementos visuais das interfaces 2D.

| Integrante | Responsabilidade |
|---|---|
| **WolfStorm** | Linguagem utilizada para descrever interfaces e seus elementos. |
| **DogRock** | Traduz elementos visuais priorizando Vulkan; OpenGL pode ser considerado como destino secundário de compatibilidade; gera código Rust (`.rs`) para compilação em binário, além das saídas 2D em texto já documentadas. |
| **TigerGold** | Traduz código de entrada JavaScript ou C para Rust (`.rs`), que é compilado para gerar um binário. Nome atual do componente anteriormente chamado AnubisStage. |
| **BatGalaxy** | Nome histórico antigo, anterior a AnubisStage e TigerGold. |

**Estado:** fluxo principal parcialmente implementado.

A família WolfStorm é responsável por construir aquilo que o usuário vê na tela: interfaces, janelas, menus, botões, painéis e aplicações 2D.

### 2. Família FoxSilver — construção 3D

**Responsabilidade:** descrever elementos tridimensionais, traduzir essas descrições e organizar ambientes 3D.

| Integrante | Responsabilidade |
|---|---|
| **FoxSilver** | DSL para descrever e construir elementos 3D. |
| **TigerSilver** | Traduz instruções de objetos 3D organizados pelo Filebox priorizando Vulkan; OpenGL é uma possibilidade secundária de compatibilidade, gera código Rust (`.rs`) e o compila para binário. |
| **SpiderWeb** | Organiza cenários, mundos e fases. |

A separação permite que a descrição de um elemento 3D, sua tradução e a montagem de um ambiente sejam responsabilidades distintas.

### 3. Família FoxHat — programação lógica

**Responsabilidade:** oferecer uma linguagem de programação para a lógica das aplicações.

| Integrante | Responsabilidade |
|---|---|
| **FoxHat** | Linguagem Script com backend de classe 1, projetado para alto desempenho e capacidade de programação de baixo nível. |

FoxHat não é concebida apenas como uma linguagem de scripts limitada a pequenas automações. A direção do projeto é tratá-la como uma linguagem de programação de primeira classe, com expressividade e controle na categoria de linguagens como C e Rust.

A linguagem lógica deve permanecer conceitualmente separada das DSLs responsáveis por descrever interfaces e elementos 3D.

### 4. Família de Dados — EagleHeart e descendentes

**Responsabilidade:** organizar dados, estruturas, propriedades e recursos utilizados pelo programa.

| Integrante ou tecnologia | Responsabilidade |
|---|---|
| **EagleHeart** | Origem da organização de dados e direção futura de gerenciamento e renderização de recursos. |
| **DataRabbit** | Banco de dados próprio, com variáveis e arrays dinâmicos. |
| **DBHeart** | Estruturas para objetos dinâmicos, JSON e integração com bancos externos. |
| **Filebox** | Organização de categorias, classes, subjects e objetos. |
| **rusqlite** | Biblioteca escolhida para a futura persistência com SQLite. |

**Estado:** parcial.

É importante distinguir as responsabilidades:

- **Turtle** organiza arquivos e pastas.
- **Hare** trabalha com classes, objetos e propriedades.
- **Filebox** organiza os elementos e as categorias do mundo do programa.
- **EagleHeart** representa uma direção mais ampla de gerenciamento de dados e recursos.

### 5. Família Hamster — motor e interface de execução

**Responsabilidade:** receber os resultados preparados pelas outras famílias e transformá-los em uma aplicação em execução.

**Estado:** implementada parcialmente, com núcleo funcional.

A Hamster possui módulos para:

- interpretar arquivos de frontend;
- calcular posições e tamanhos;
- organizar camadas;
- rasterizar e apresentar a interface;
- receber eventos de teclado e mouse;
- carregar backends;
- trabalhar com renderização 3D.

O executável da interface é chamado **squirrel**.

A Hamster não precisa conhecer internamente todas as regras das linguagens WolfStorm ou FoxHat. Ela recebe os resultados preparados pelos componentes responsáveis e cuida da execução.

### 6. Família de Backends — Turtle e Hare

**Estado:** código funcional.

Esses backends trabalham diretamente com a infraestrutura de arquivos, classes, objetos e dados.

#### TurtleBackend

Responsável pela estrutura física: pastas, arquivos e organização dos Subjects.

#### HareBackend

Responsável pela parte dinâmica: classes, objetos e suas propriedades.

A divisão segue uma ideia simples: Turtle mantém a estrutura organizada, enquanto Hare trabalha com os elementos e suas propriedades.

### 7. Família de ferramentas e importadores

**Responsabilidade:** permitir que o VulkanFox trabalhe com formatos, recursos e ferramentas externas.

| Integrante ou tecnologia | Responsabilidade | Estado |
|---|---|---|
| **GLSL / naga** | Converter shaders GLSL para SPIR-V usando naga. | Integração prevista no projeto. |
| **GLTF** | Importar modelos glTF e GLB. | Ferramenta prevista. |
| **UFBX** | Possibilitar a importação de arquivos FBX. | Futuro. |
| **Blender** | Integração com projetos Blender. | Planejado. |
| **RustBlenderMcp** | Conexão com ferramenta externa de integração com Blender. | Planejado. |

---

## Como as partes se relacionam

A arquitetura separa a descrição do conteúdo, a tradução, a lógica e a execução.

- WolfStorm descreve interfaces 2D; DogRock traduz os elementos visuais priorizando Vulkan.
- TigerGold recebe código JavaScript ou C e o traduz para Rust, que é compilado em binário.
- Filebox organiza objetos 3D e suas instruções; TigerSilver traduz essas instruções priorizando Vulkan por meio de Rust compilado em binário. FoxSilver continua sendo a DSL de descrição 3D, e SpiderWeb organiza cenários, mundos e fases.
- FoxHat fornece a lógica programável das aplicações.
- A família de Dados organiza as estruturas e propriedades utilizadas pelos componentes.
- Hamster recebe e executa os resultados por meio de seus módulos e backends.
- As ferramentas e os importadores ampliam os formatos e recursos que podem entrar no projeto.

Essa divisão é uma organização arquitetural: não significa que todos os fluxos de integração estejam concluídos.

## Estrutura do projeto

O repositório organiza o desenvolvimento em diretórios e componentes, entre eles:

| Diretório ou arquivo | Área |
|---|---|
| `Build` | Componentes relacionados à construção do projeto. |
| `Creator` | Área de criação. |
| `FoxHat` | Linguagem e componentes FoxHat. |
| `FoxSilver` | Linguagem e componentes 3D. |
| `Hamster` | Motor e execução. |
| `Libraries` | Bibliotecas do projeto. |
| `WolfStorm` | Interface e componentes 2D. |
| `docs` | Documentação. |
| `prebuild` | Etapas anteriores à construção. |
| `Build.rs` | Script de construção do Cargo. |

A estrutura pode evoluir conforme as famílias ganhem novos módulos. Os nomes e responsabilidades documentados aqui descrevem a organização conceitual do projeto, não garantem que cada componente esteja concluído.

## Estado geral

- **[parcial]** Família WolfStorm — fluxo principal de interface 2D.
- **[em desenvolvimento]** Família FoxSilver — descrição e construção 3D.
- **[projeto em evolução]** Família FoxHat — linguagem de programação lógica.
- **[parcial]** Família de Dados — organização e persistência.
- **[parcial]** Família Hamster — motor e interface de execução.
- **[funcional]** TurtleBackend e HareBackend — infraestrutura de arquivos e dados.
- **[planejado / em integração]** Ferramentas e importadores externos.

Os estados devem ser atualizados conforme cada implementação for verificada no código. Uma descrição arquitetural ou uma ferramenta prevista não deve ser interpretada como funcionalidade concluída.

## Documentação

A documentação técnica complementar fica no diretório [docs](docs/). Consulte os documentos específicos de cada família para detalhes de implementação, decisões arquiteturais e próximos passos.

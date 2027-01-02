# Elementos WolfStorm

Este documento registra o que eu entendo que os elementos WolfStorm são, a partir do código, dos documentos do projeto e das explicações do Izera.

## O que um elemento é

Um elemento WolfStorm é uma **peça declarada da interface**.

Ele não é, por si só, uma janela pronta, um widget vivo ou um pedaço de código Rust do autor. Ele é o nome de uma intenção visual e de comportamento: “isto é um botão”, “isto é uma barra lateral”, “isto é uma tabela”, “isto é uma navegação de celular”, “isto é um painel de editor”.

Quem escreve declara a peça em WolfStorm:

```text
Main menu() {
    core.layoutatt { .x = "35vw", .y = "25vh", .width = "30vw", .height = "50vh" }

    Button btn_jogar() {
        core.htmlatt { .text = "Jogar" }
        core.scriptatt { .onclick = "screen:2" }
        core.layoutatt { .x = "40vw", .y = "30vh", .width = "20vw", .height = "8vh" }
    }
}
```

Nesse exemplo, `Main` e `Button` são elementos. `menu` e `btn_jogar` são os nomes/ids deles. Os blocos `core.*att` dizem como eles devem aparecer e agir. O `Button` dentro do `Main` vira filho dele na árvore.

O autor escreve só WolfStorm: sem flags necessárias, sem imports e sem `main` do Rust. A implementação em Rust é do sistema, não de quem usa a DSL.

## Elemento não é propriedade de responsividade

Essa separação é importante:

- **Elemento** é a peça: `Button`, `Sidebar`, `Table`, `BottomNavigation`, `Timeline`, `Card`.
- **Propriedade de responsividade** diz como uma peça se adapta entre celular e desktop: `LeftAdaptation`, `PanelAdaptation`, `BalloonAdaptation`, `DropdownDownAdaptation`, `StackAdaptation`.

Um mesmo elemento pode receber propriedades diferentes conforme o programa. A responsividade não cria uma peça nova; ela muda o comportamento da peça que já existe.

## De onde os elementos vêm

Do jeito que eu entendo, o WolfStorm junta três mundos no mesmo vocabulário:

1. **Elementos de HTML**: estrutura e conteúdo de página/app, como `Head`, `Body`, `Foot`, `Heading`, `Paragraph`, `Link`, `Image`, `Table`, `Form`.
2. **Elementos de programa de PC**: coisas de aplicativo desktop e editor, como `MenuBar`, `Toolbar`, `StatusBar`, `DockPanel`, `TreeView`, `PropertyInspector`, `Timeline`, `NodeEditor`, `Console`, `Ribbon`, `Taskbar`.
3. **Elementos de programa de celular**: coisas de app móvel, como `AppBar`, `BottomNavigation`, `NavigationDrawer`, `BottomSheet`, `ActionSheet`, `FloatingActionButton`, `Card`, `Carousel`, `Chip`, `SegmentedControl`, `Avatar`, `Badge`.

A ideia não é copiar um mundo só. É ter peças suficientes para montar interface de página, programa de PC e programa de celular na mesma linguagem, e depois adaptar entre desktop e celular pelas propriedades de responsividade.

## Peças simples, blocos e peças complexas

Nem todo elemento tem o mesmo peso.

### Elementos simples

São folhas da árvore: normalmente não têm filhos. Exemplos: `Text`, `Label`, `Icon`, `Button`, `Input`, `Checkbox`, `Slider`, `Image`, `Progress`, `Avatar`, `Badge`.

Eles costumam ser traduzidos direto pelo DogRock: tipo, id, texto, posição, tamanho, cor, evento.

### Elementos de bloco

São recipientes: têm filhos e organizam a hierarquia. Exemplos: `Window`, `Head`, `Body`, `Foot`, `Sidebar`, `DivBox`, `Form`, `Tabs`, `List`, `Table`, `Menu`, `Workspace`, `DockArea`, `Row`, `Column`, `GridLayout`, `Card`.

No WolfStorm, bloco aceita qualquer elemento dentro. Quem programa decide o que vai aonde. Não há uma validação dura de hierarquia dizendo que tal filho é proibido em tal pai.

### Elementos complexos

São peças que precisam de comportamento, estado, preset mais rico ou backend. Exemplos prováveis: `DataGrid`, `Calendar`, `MapView`, `CameraView`, `QRScanner`, `CommandPalette`, `Timeline`, `NodeEditor`, `PropertyInspector`, `Carousel`, `BottomSheet`, `NavigationDrawer`.

Para esses, o DogRock traduz a parte visual do elemento para o destino gráfico Vulkan/OpenGL. A responsabilidade atual do TigerGold é traduzir código JavaScript ou C para Rust e gerar um binário; não se deve atribuir automaticamente a ele o antigo papel de backend de eventos/presets descrito em documentos históricos.

## O `core`

Todo elemento tem um `core`: a parte comum da peça.

No arquivo do autor, ele aparece como grupos:

- `core.id`: identidade do elemento, quando o autor quer trocar o id padrão.
- `core.htmlatt`: texto, tipo, fonte/asset e dados parecidos com HTML.
- `core.styleatt`: cor, fonte, alinhamento e aparência.
- `core.layoutatt`: posição e tamanho, normalmente em `vw` e `vh`.
- `core.scriptatt`: eventos e ações declaradas, como `onclick`.
- `core.dockatt`: comportamento de dock/painel.

Na implementação tipada, o `Core` guarda `id`, atributos HTML, estilo e script, e alguns elementos têm atributos próprios além do `core`, como mobile, gesto, seleção, dock, timeline, viewport, tema ou sensor.

## Nome, tipo e id

Um elemento tem três coisas que não devem ser confundidas:

- **Tipo**: o que a peça é, como `Button`.
- **Nome escrito**: o nome dado no arquivo, como `btn_jogar`.
- **Id final**: normalmente o nome escrito, ou `core.id` se o autor declarar outro.

Como é uma DSL, pode haver elementos repetidos em função. Por exemplo, podem existir peças parecidas vindas de HTML, PC e celular. A regra é que os nomes dos tipos não podem ser realmente iguais, senão a tradução fica confusa: o tradutor precisa saber exatamente qual peça foi declarada.

## O caminho de um elemento

Do jeito que o caminho está montado hoje:

1. O autor escreve o elemento no arquivo `.rs` de `prebuild/`, só com sintaxe WolfStorm.
2. O Build lê esse arquivo como texto DSL; ele não compila o arquivo do autor como programa Rust.
3. O parser WolfStorm lê tipo, nome, `core`, grupos, campos e filhos.
4. O DogRock traduz a parte visual para o destino gráfico; no fluxo 2D existente, também produz `FrontEnd_Vulkan.txt` e `FrontEnd_Wayland.txt`.
5. Quando a geração Rust/gráfica é selecionada, o DogRock pode produzir `.rs` para compilação em binário. A tradução JavaScript/C para Rust é responsabilidade separada do TigerGold.
6. A Hamster lê os artefatos do frontend, calcula layout, desenha e trata input.

No modo 2D, o elemento vira descrição leve em txt. No 2D MAX, a ideia é montar Rust e traduzir para binário, talvez já com o backend dos elementos, o que pode deixar os elementos mais inteligentes. O tradutor não deve ser limitado por causa disso: ele continua gerando txt e Rust nas pastas certas, e o Build copia conforme o modo.

## Estado atual que eu observo

O catálogo tipado em `WolfStorm/WolfStormElements2D.rs` tem 157 variantes de elemento, além dos elementos especiais `BodyAPI`, `Fullscreen` e `FullscreenAPI`.

Mas catálogo não é a mesma coisa que comportamento pronto:

- O parser atual aceita a forma `Tipo nome() { ... }` e preserva filhos, grupos e campos.
- O DogRock atual traduz de forma genérica por tipo/id/atributos conhecidos.
- Hoje só `Button` tem preset padrão claro no DogRock ativo.
- Muitos elementos novos de celular, PC, HTML e uso comum já existem como vocabulário, mas ainda precisam de preset, tradução específica e, quando forem complexos, ajuda do AnubisStage.
- As propriedades de responsividade estão documentadas, mas ainda precisam ser ligadas à tradução para mudarem o comportamento real dos elementos.

Ou seja: os elementos já são o vocabulário da interface. O trabalho seguinte é dar a cada família o preset e o comportamento que o nome promete, sem misturar elemento com propriedade de responsividade.

## Famílias atuais do catálogo

### Janela e estrutura

`Window`, `Head`, `Foot`, `Body`, `Main`, `Sidebar`, `DivBox`, `GroupBox`, `Form`, `ScrollArea`, `Splitter`, `SplitView`, `Tabs`, `TabPage`, `Accordion`, `AccordionItem`, `Dropdown`, `Hamburger`, `Dialog`, `Popup`.

### Texto e conteúdo simples

`Text`, `Message`, `Label`, `Link`, `Icon`, `Separator`, `Spacer`, `Tooltip`, `Toast`.

### Botões e formulários

`Button`, `Input`, `SearchBox`, `TextArea`, `Editor`, `Checkbox`, `RadioButton`, `Toggle`, `Slider`, `Spinner`, `Select`, `SelectOption`, `Progress`, `LoadingIndicator`, `Knob`, `ColorPicker`, `DatePicker`, `FileInput`, `ScrollBar`.

### Multimídia e gráficos

`Image`, `Video`, `Audio`, `Waveform`, `AudioMeter`, `Chart`, `Histogram`.

### Listas, árvores e tabelas

`List`, `ListItem`, `TreeView`, `TreeItem`, `Table`, `TableCaption`, `TableColumnGroup`, `TableColumn`, `TableHead`, `TableBody`, `TableFoot`, `TableRow`, `TableHeaderCell`, `TableCell`.

### Menus, barras, docking e workspace

`MenuBar`, `Menu`, `MenuItem`, `MenuItemSeparator`, `ContextMenu`, `Toolbar`, `StatusBar`, `StatusBarSlot`, `Workspace`, `DockArea`, `DockPanel`, `SpecialDock`.

### Canvas, viewport, timeline e painéis de editor

`Canvas`, `Viewport`, `Ruler`, `Guide`, `Navigator`, `Timeline`, `TimelineTrack`, `TimelineClip`, `TimelineKeyframe`, `PropertyInspector`, `PropertyGrid`, `PropertyRow`, `LayerList`, `LayerItem`, `HistoryList`, `AssetBrowser`, `Console`, `NodeEditor`, `ColorSwatches`, `GradientEditor`, `CurveEditor`, `DropZone`.

### Celular

`AppBar`, `BottomNavigation`, `BottomNavigationItem`, `NavigationDrawer`, `BottomSheet`, `ActionSheet`, `FloatingActionButton`, `Card`, `Carousel`, `PageIndicator`, `Chip`, `SegmentedControl`, `Avatar`, `Badge`.

### Layout, HTML, PC, celular e uso comum

`Row`, `Column`, `GridLayout`, `Heading`, `Paragraph`, `Breadcrumb`, `Pagination`, `DataGrid`, `Ribbon`, `CommandPalette`, `Taskbar`, `SwipeableItem`, `PullToRefresh`, `PinInput`, `MapView`, `CameraView`, `QRScanner`, `Calendar`, `TimePicker`, `PasswordInput`, `Stepper`, `Rating`, `Skeleton`, `EmptyState`.

### Elementos direcionais diferentes

`HamburgerLeft`, `HamburgerRight`, `HamburgerUp`, `HamburgerDown`, `DropdownLeft`, `DropdownRight`, `DropdownUp`, `DropdownDown`, `SidebarLeft`, `SidebarRight`.

São elementos diferentes, não só o mesmo elemento com uma direção escondida: o nome já diz o lado/direção para o tradutor usar o preset certo.

### Especiais

`BodyAPI`, `Fullscreen`, `FullscreenAPI`, `Mouse`, `Keyboard`, `Joystick`.

`Mouse`, `Keyboard` e `Joystick` são elementos especiais de entrada e recebem a propriedade `BalloonAdaptation`: o balão flutua por cima da tela, perto da âncora no desktop e podendo crescer como painel no celular.

## Resumo

Para mim, elemento WolfStorm é a peça nomeada da interface: uma declaração simples para quem escreve, com tipo, nome, `core`, atributos e filhos quando é bloco. O sistema transforma essa declaração em desenho, evento, preset ou backend conforme o modo.

A força da ideia está em juntar HTML, PC e celular no mesmo vocabulário, sem obrigar o autor a escrever Rust, e deixar a adaptação entre desktop e celular para as propriedades de responsividade.

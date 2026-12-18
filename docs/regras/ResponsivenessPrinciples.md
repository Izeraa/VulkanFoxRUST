# Princípios de responsividade

A engine VulkanFox adapta nativamente elementos entre celular e desktop por meio de propriedades de adaptação.

A engine trabalha com elementos de HTML, elementos de programas de PC e elementos de programas de celular. No futuro, aplicativos do GitHub também poderão ser adaptados a partir dessas propriedades.

Cada propriedade é bem definida e separada das outras. O tradutor usa presets, então reconhecer uma propriedade já informa qual preset aplicar. Isso evita inferência desnecessária durante a tradução e ajuda na velocidade.

Os nomes das propriedades e dos comandos ficam em inglês. A grafia correta é `Left`, não `Leaft`.

## Propriedades confirmadas

### Laterais que deslizam

- `LeftAdaptation`: o menu é puxado da borda esquerda e desliza por cima da tela, sem roubar espaço do conteúdo o tempo todo. No desktop, o mesmo elemento fica aberto como sidebar.
- `RightAdaptation`: o menu é puxado da borda direita e desliza por cima da tela, sem roubar espaço do conteúdo o tempo todo. No desktop, o mesmo elemento fica aberto como sidebar.

### Mini sidebars

- `LeftSideAdaptation`: fica como um mini sidebar esquerdo, bem mini mesmo, com um botão para voltar ao tamanho comum.
- `RightSideAdaptation`: fica como um mini sidebar direito, bem mini mesmo, com um botão para voltar ao tamanho comum.

### Hamburger

- `UpAdaptation`: vira hamburger que abre para baixo.
- `DownAdaptation`: vira hamburger que abre para cima.

### Regiões e papéis da tela

- `PanelAdaptation`: menu básico, no estilo de um menu simples de Windows XP ou Xubuntu. Exemplo enviado por Izera: menu vertical de sistema, com itens em lista, ícones à esquerda em alguns itens, seta à direita indicando submenu, atalho à direita quando existe, linhas separadoras entre grupos e item desativado em cinza.

  ![Exemplo de menu Windows para PanelAdaptation](images/panel-adaptation-windows-menu.svg)
- `MainAdaptation`: o body, o meio de qualquer aplicativo.
- `FootAdaptation`: o painel de baixo, como o footer do HTML.

### Elemento flutuante

- `BalloonAdaptation`: elemento flutuante tipo balão, por cima da tela. No desktop, aparece perto do elemento que o chamou, como ajuda ou mini painel. No celular, abre por toque e pode crescer até virar um painel maior, sem espremer o conteúdo de trás. Os elementos especiais `Mouse`, `Keyboard` e `Joystick` recebem essa propriedade Balloon.

### Dropdowns

Os quatro dropdowns são propriedades separadas e bem definidas, uma para cada direção, porque o tradutor usa presets e isso ajuda na velocidade.

- `DropdownDownAdaptation`: dropdown que abre para baixo.
- `DropdownUpAdaptation`: dropdown que abre para cima.
- `DropdownLeftAdaptation`: dropdown que abre para a esquerda.
- `DropdownRightAdaptation`: dropdown que abre para a direita.

### Comportamento de adaptação

Estas propriedades não são elementos novos. São jeitos de um elemento que já existe se adaptar entre celular e desktop, servindo para elementos de HTML, de programas de PC e de programas de celular.

- `StackAdaptation`: elementos lado a lado no desktop empilham um em cima do outro no celular.
- `OverflowAdaptation`: quando não cabe tudo, o excesso vai para um menu escondido, em vez de espremer os elementos.
- `CollapseAdaptation`: o elemento pode recolher e expandir, mostrando só o título quando recolhido.
- `PriorityAdaptation`: quando a tela aperta, os elementos menos importantes somem primeiro, na ordem definida.
- `HoverAdaptation`: o que no PC aparece ao passar o mouse, no celular aparece com toque.
- `SafeAreaAdaptation`: o elemento respeita notch, barra de status e bordas do celular.
- `KeyboardAdaptation`: o elemento sobe ou encolhe quando o teclado virtual do celular abre, para não ficar escondido atrás dele.
- `OrientationAdaptation`: o elemento muda de comportamento entre celular em pé e deitado.

## Propriedades colocadas nos elementos

Nem todo elemento precisa de propriedade de adaptação. Elementos simples, como `Button`, `Text`, `Label`, `Icon`, `Checkbox` e `Image`, não recebem propriedade por padrão.

Os elementos que precisam recebem um preset do tradutor. Exemplos:

- `Head` e `AppBar`: `UpAdaptation` + `SafeAreaAdaptation`.
- `Body`, `Main`, `Workspace` e `BodyAPI`: `MainAdaptation`.
- `Foot`, `BottomNavigation`, `StatusBar` e `Taskbar`: `FootAdaptation`.
- `Sidebar`, `NavigationDrawer` e `HamburgerLeft`: `LeftAdaptation`; `HamburgerRight`: `RightAdaptation`.
- `SidebarLeft` e `LayerList`: `LeftSideAdaptation`; `SidebarRight` e `PropertyInspector`: `RightSideAdaptation`.
- `Dropdown` e `Select`: `DropdownDownAdaptation`; os dropdowns direcionais recebem a propriedade da sua direção.
- `Dialog`, `Popup`, `Tooltip`, `Toast`, `CommandPalette`, `Mouse`, `Keyboard` e `Joystick`: `BalloonAdaptation`.
- `Menu`, `ContextMenu`, `MenuBar`, `DockPanel` e `Ribbon`: `PanelAdaptation`.
- Containers como `DivBox`, `Row`, `Column`, `GridLayout`, `Card` e `Form`: `StackAdaptation`.
- Listas, tabelas, abas, barras e grades: `OverflowAdaptation`, com `PriorityAdaptation` onde sumir por importância faz sentido.
- `GroupBox`, `Accordion`, `TreeView` e painéis recolhíveis: `CollapseAdaptation`.
- Campos de entrada: `KeyboardAdaptation`.
- `Canvas`, `Viewport`, `MapView`, `CameraView` e `QRScanner`: `SafeAreaAdaptation` + `OrientationAdaptation`.

Quem escreve pode trocar o preset no arquivo WolfStorm:

```text
Sidebar menu() {
    core.adaptatt { .adaptation = "LeftSideAdaptation", .priority = "10" }
}
```

O DogRock emite isso no frontend como `adaptation=...` e `adaptation_priority=...`.

## Hamster usando a adaptação

O Hamster lê `adaptation=...` e `adaptation_priority=...` do frontend. No modo mobile, `LeftAdaptation`/`RightAdaptation` viram painel lateral que abre e fecha, `LeftSideAdaptation`/`RightSideAdaptation` viram mini sidebar, `StackAdaptation` empilha filhos, `OverflowAdaptation` tira o excesso do fluxo, `BalloonAdaptation` flutua em camada de overlay e pode crescer, `SafeAreaAdaptation` respeita uma margem segura, `KeyboardAdaptation` sobe o elemento focado e `CollapseAdaptation` respeita o estado recolhido. Toque em elemento `Balloon`, `Hover` ou dropdown adaptado abre e fecha.

## Modo celular em retrato

Quando a altura é maior que a largura, o Hamster entra em modo celular. O elemento que tem propriedade de adaptação se adapta nesse lugar: texto encolhe para caber na largura real, filhos da mini sidebar ficam dentro dela e o conteúdo principal começa depois da mini sidebar em vez de ficar embaixo dela.

Ver também: `PhoneComputerMode.md`, com os botões 📱/💻 e a regra altura maior que largura.

## Requisito de entrada por teclado

`requires-keyboard` é uma capacidade de entrada, não uma propriedade visual de adaptação. Ela declara que o elemento precisa aceitar entrada por teclado; o runtime consulta as capacidades reais do ambiente e pode solicitar um teclado virtual quando não houver teclado físico e a plataforma oferecer esse recurso.

Ela não classifica o ambiente como Android, Linux, celular ou PC. Um celular pode ter teclado físico conectado, e um desktop pode não ter teclado disponível. A engine deve verificar capacidades reais, não presumir pelo nome do dispositivo.

A propriedade é distinta de `KeyboardAdaptation`:

- `requires-keyboard`: declara a necessidade de entrada por teclado.
- `KeyboardAdaptation`: adapta o layout quando o teclado virtual está visível.

A sintaxe é `core.inputatt { .requires_keyboard = true }`: atributo tipado `InputAttributes` em `WolfStormAttributes2D.rs`, traduzido pelo DogRock para `requires_keyboard=true` no frontend e lido pelo Hamster, que pede entrada de teclado quando o elemento recebe foco. Abrir o teclado virtual de verdade ainda depende da integração com a plataforma. Ver [InputCapabilities.md](../planned/InputCapabilities.md) para o contrato completo e a lista de implementação.

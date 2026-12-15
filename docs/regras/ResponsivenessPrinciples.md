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

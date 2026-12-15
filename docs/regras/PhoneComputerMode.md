# Modo celular 📱 e modo computador 💻

Este documento registra o ajuste de responsividade do Hamster.

## Regra principal

Um elemento que tem propriedade de adaptação sabe se adaptar quando está em um lugar de celular.

Lugar de celular, no automático, é quando:

```text
altura > largura
```

Ou seja: janela em retrato ativa o modo celular, mesmo antes do breakpoint de largura.

A propriedade continua sendo quem manda no comportamento do elemento. O modo celular só diz em qual lugar ele está. Elemento não vira propriedade, e propriedade não vira elemento.

## Botões da janela

Na barra da janela `xdg_toplevel` ficam dois botões:

- **📱** ativa o modo celular/responsividade.
- **💻** ativa o modo computador normal.

O botão do modo ativo fica destacado.

Sem apertar nenhum botão, vale o automático: altura maior que largura entra em modo celular.

Apertando **📱**, o modo celular fica forçado, mesmo numa janela larga de computador.

Apertando **💻**, o modo computador fica forçado, mesmo numa janela em retrato.

## O que o modo celular ajusta

Quando o modo celular está ativo, elemento com propriedade de adaptação, e seus filhos, se ajustam à largura real:

- texto encolhe para caber na largura disponível, em vez de obedecer só ao tamanho em `vh`;
- filhos de `LeftSideAdaptation` e `RightSideAdaptation` ficam dentro da mini sidebar;
- conteúdo principal começa depois da mini sidebar, em vez de ficar embaixo dela;
- `LeftAdaptation` e `RightAdaptation` funcionam como painel lateral que abre e fecha;
- `StackAdaptation` empilha o que no computador ficava lado a lado;
- `BalloonAdaptation` flutua por cima e pode crescer como painel;
- `SafeAreaAdaptation` respeita margem segura;
- `KeyboardAdaptation` sobe o elemento focado quando o teclado virtual aparece.

## Exemplo conferido

O arquivo `prebuild/simple2d.rs` foi conferido em dois tamanhos:

- computador: 1280×800;
- celular: 390×844.

No celular, a `SidebarLeft` virou mini sidebar, o título e o texto couberam na tela, os botões `Home` e `Close` ficaram dentro da mini sidebar e o conteúdo principal não ficou embaixo dela.

## Onde está no código

- `Hamster/src/HamsterWindow.rs`: botões 📱 e 💻 na barra da janela `xdg_toplevel` e troca do modo ao clicar.
- `Hamster/src/HamsterLayout.rs`: detecção de retrato, modo forçado e ajuste de texto/filhos adaptados.
- `Hamster/src/HamsterRaster.rs`: desenho dos ícones 📱 e 💻 no render simples.

## Testes

Testes que protegem este ajuste:

- `portrait_phone_adapts_text_and_mini_sidebar_children`
- `phone_and_computer_buttons_force_layout_mode`

Na conferência deste ajuste, 146 testes do Hamster passaram.

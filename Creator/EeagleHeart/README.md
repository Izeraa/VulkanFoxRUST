# EagleHeart 🦅

Caçar com velocidade e determinação o que eu quero.

O EagleHeart é uma biblioteca antiga do Izera, mãe de várias peças —
dela nasceram o DataRabbit e o DBHeart. Este subprojeto ganhou o nome
dela porque a ideia também vem daquela época: **transformar 3D em
SVG/PNG em camadas**. Alguém fez o Izera desistir dela uma vez; em
2026-12-18 ele decidiu implementar.

## A ideia

A engine nasceu para duas coisas: fazer jogos e gravar vídeos
(o 3DMAX é o lado de edição de vídeo).

Um modelo 3D não precisa ser renderizado em 3D o tempo todo.
Dependendo da visualização, ele pode ser transformado em **SVG ou
PNG em camadas**, cada layer com seu nome e sua organização. Uma
animação 3D vira sequência de imagens leves.

Como está em camadas separadas, dá para trocar só uma camada sem
renderizar o personagem inteiro de novo: o **sorriso** numa layer,
a **iluminação** em outra.

O argumento central: para quem assiste, um jogo é basicamente 2D,
porque a tela é 2D. Renderizar 3D de verdade a cada quadro é pagar
caro por uma profundidade que o jogador nunca vê — só vê o resultado
achatado. É um truque antigo dos jogos pré-renderizados, com a
diferença do desenho do VulkanFox: layers nomeadas e organizadas,
declaradas no FoxHat, servindo jogo e vídeo da mesma cena.

## Filebox nasceu um pouco com essa ideia

O Filebox também nasceu com essa ideia, desde a época do coração de
águia. Cada sujeito tem a sua pasta no Filebox, e essa pasta pode
guardar os **SVG das animações e dos elementos** daquele sujeito,
ao lado dos modelos e das propriedades.

Assim, enquanto o jogo roda, ele pode ir transformando elementos
que são 3D em camadas SVG — e o jogo vai ficando **progressivamente
mais leve**: o que já foi transformado não precisa ser renderizado
em 3D de novo, compõe-se a camada pronta.

Claro que isso é escolha de quem joga: nas configurações (Screen 1)
a engine pode ter a opção de **não fazer isso** e renderizar tudo
em 3D sempre. Complexidade opcional e progressiva, como o resto do
VulkanFox: simples para quem quer leveza, completo para quem quer
o 3D inteiro.

## Como conversa com a família

- **FoxHat** declara a cena em layer/Time, com eventos do personagem
  (`alice.on("collide") { ... }`).
- **LynxLogic** traduz, conferindo no catálogo do **LeopardSkate**.
- **SpiderWeb** monta a fase: saída `.rs` que vira `.bin`, com
  eventos compilados.
- **EagleHeart** assa o 3D em camadas SVG/PNG nomeadas por layer,
  guardadas na pasta do sujeito no **Filebox**, para o jogo compor
  leve — e para o 3DMAX editar vídeo com as mesmas camadas.
- **Turtle** registra os ids e a estrutura; **Hare** entrega o
  elemento pelo id com o programa rodando.

## Estado

Ideia registrada e decidida em 2026-12-18. A pasta ainda guarda o
nome antigo com E dobrado (`EeagleHeart`) e um telefone provisório;
a implementação — gerar as camadas, guardar no Filebox e compor no
Hamster — é o próximo degrau, quando o Izera mandar.


## Camadas independentes, fala e controle de renderização (2026-12-18)

A separação em layers pode ir além de iluminação e expressões. Em uma animação com diálogo, a boca pode ser uma layer independente: o corpo continua usando seus quadros de movimento enquanto a layer da boca troca conforme a fala/visemas. Isso permite reutilizar a mesma animação corporal com falas diferentes, sem renderizar novamente o personagem inteiro, desde que os quadros e máscaras necessários tenham sido gerados.

O pipeline também considera objetos funcionais de renderização:

- **Camera**: objeto de controle que define ponto de vista, enquadramento e projeção; não aparece como sprite na imagem final.
- **Sun**: objeto de controle que representa uma fonte de iluminação; não aparece como sprite na imagem final.
- Esses objetos pertencem ao programa/cena e podem ser organizados e configurados por meio do Filebox.

Um SVG pode reunir vários quadros/grupos/layers, e também pode existir um SVG separado para cada animação (por exemplo, idle.svg, walk.svg, jump.svg). SVG não possui páginas nativas como PDF; a organização de quadros pode usar grupos, símbolos e viewBox. As imagens do personagem continuam sendo PNG rasterizados dentro da composição SVG, não vetores convertidos.

A alteração de iluminação após a renderização tem limites: uma layer estilizada pode ser independente, mas relighting 3D correto pode exigir passes auxiliares (máscaras, normais, profundidade) ou uma nova renderização. A câmera e as luzes são entradas do processo de renderização, não simples layers de imagem.

Essas ideias são futuras; não significam que lip-sync, câmera/sol integrados ou geração de animações em camadas já estejam implementados.

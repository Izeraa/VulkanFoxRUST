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

Ideia registrada e decidida em 2026-12-18. A pasta foi corrigida para `Creator/EagleHeart/` em 2026-12-18; ainda guarda
um telefone provisório;
a implementação — gerar as camadas, guardar no Filebox e compor no
Hamster — é o próximo degrau, quando o Izera mandar.

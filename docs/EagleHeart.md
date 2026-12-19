# EagleHeart 🦅

Caçar com velocidade e determinação o que eu quero.

O EagleHeart é uma biblioteca antiga do Izera, mãe de várias peças —
dela nasceram o DataRabbit e o DBHeart. Em 2026-12-18, o nome dela
voltou para um subprojeto que alguém fez o Izera desistir uma vez e
que ele decidiu implementar: **transformar 3D em SVG/PNG em camadas
nomeadas por layer**, para o jogo ficar progressivamente mais leve.

## A ideia

A engine nasceu para duas coisas: fazer jogos e gravar vídeos
(o 3DMAX é o lado de edição de vídeo).

Um modelo 3D não precisa ser renderizado em 3D o tempo todo.
Dependendo da visualização, ele pode ser transformado em **SVG ou
PNG em camadas**, cada layer com seu nome e sua organização. Uma
animação 3D vira sequência de imagens leves. Como está em camadas
separadas, dá para trocar só uma camada sem renderizar o personagem
inteiro de novo: o **sorriso** numa layer, a **iluminação** em outra.

O argumento central: para quem assiste, um jogo é basicamente 2D,
porque a tela é 2D. Renderizar 3D de verdade a cada quadro é pagar
caro por uma profundidade que o jogador nunca vê — só vê o resultado
achatado. É um truque antigo dos jogos pré-renderizados, com a
diferença do desenho do VulkanFox: layers nomeadas e organizadas,
declaradas no FoxHat, servindo jogo e vídeo da mesma cena.

## Filebox nasceu um pouco com essa ideia

O Filebox também nasceu com essa ideia, desde a época do coração de
águia. Cada sujeito tem a sua pasta no Filebox, e essa pasta pode
guardar os **SVG das animações e dos elementos** daquele sujeito, ao
lado dos modelos e das propriedades.

Enquanto o jogo roda, ele vai transformando elementos que são 3D em
camadas SVG/PNG — e o jogo fica **progressivamente mais leve**: o que
já foi transformado não precisa ser renderizado em 3D de novo,
compõe-se a camada pronta.

Isso é escolha de quem joga: nas configurações (Screen 1) a engine
pode ter a opção de **não fazer isso** e renderizar tudo em 3D
sempre. Complexidade opcional e progressiva: simples para quem quer
leveza, completo para quem quer o 3D inteiro.

## As peças

- **`Creator/EagleHeart/`** — a casa do subprojeto: README, telefone
  `ConexaoEagleHeart.rs` e o módulo de configurações.
- **`Creator/EagleHeart/EagleHeartSettings.rs`** — o backend de
  decisão: se transforma, quando (antes de jogar, progressivo
  durante o jogo, na primeira vez que a peça aparece, nunca), em que
  formato (SVG, PNG ou automático), a partir de qual fonte
  (OwnProgram, API do Blender, MCP do Blender ou o próprio jogo),
  em que ritmo (peças por quadro, orçamento de milissegundos) e onde
  guarda (pasta `Layers/` do sujeito no Filebox, reaproveitando
  camada já registrada). **Não é do Hamster**: o Hamster só compõe
  as camadas prontas; quem decide e registra é o EagleHeart.
- **`OwnProgram/`** — o visualizador 3D separado que cria os presets
  a partir de um ângulo e registra as animações em SVG em camadas.
  A animação não nasce nele: pode vir do Blender e passar pelo
  programa para registrar os SVG. No futuro entra no editor
  (3DMAX); por enquanto é uma peça separada que funciona.
- **`Creator/RustBlenderMcp/`** — o MCP do Blender do projeto, uma
  das fontes possíveis da transformação, junto com a API do Blender.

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



## RuntimeEagleHeart

O processamento adaptativo durante a execução fica separado em um módulo
próprio: **`RuntimeEagleHeart.rs`**. EagleHeart continua sendo o nome da
família e da capacidade de transformação 3D → 2D; RuntimeEagleHeart identifica
a peça responsável por observar e administrar esse trabalho enquanto o jogo
está rodando.

O RuntimeEagleHeart acompanha o uso dos elementos da cena e pode priorizar a
preparação de representações 2D para elementos que aparecem ou são reutilizados
com frequência. A intenção é que o jogo comece usando os recursos 3D normais e,
progressivamente, passe a reaproveitar representações 2D válidas quando isso
reduzir o custo de renderização.

Fluxo conceitual:

1. O elemento é carregado e renderizado em 3D normalmente.
2. O RuntimeEagleHeart observa sua frequência de uso/aparição e identifica
   candidatos à conversão.
3. A conversão é agendada respeitando um orçamento de processamento, para não
   causar picos de trabalho durante o jogo.
4. EagleHeart prepara as imagens e layers 2D, incluindo máscaras e informações
   de oclusão quando disponíveis.
5. A representação resultante é registrada no Filebox e pode ser reutilizada.
6. O runtime escolhe a representação 2D somente enquanto ela for compatível
   com a câmera, o estado do elemento e a composição da cena; caso contrário,
   mantém ou retoma a renderização 3D.

### Critérios e responsabilidades

- **Frequência de uso:** ajuda a decidir quais elementos merecem ser preparados
  primeiro; não significa que todo elemento frequente será convertido
  automaticamente.
- **Orçamento:** limita quanto trabalho de geração pode ocorrer por quadro ou
  por intervalo de tempo.
- **Cache:** evita refazer uma conversão quando já existe uma representação
  válida para o mesmo elemento, animação e perspectiva.
- **Validade:** alterações no objeto, animação, materiais ou câmera podem
  invalidar uma representação e exigir outra captura.
- **Fallback:** elementos dinâmicos, vistas incompatíveis ou partes que exigem
  profundidade real continuam em 3D até existir uma representação 2D adequada.
- **Configuração do usuário:** respeita a opção global de desativar a conversão
  e manter a renderização 3D, conforme as configurações do EagleHeart.

O RuntimeEagleHeart administra observação, priorização, agendamento e
reutilização. Ele não substitui o Hamster: o Hamster continua responsável por
compor/renderizar as layers prontas. Também não deve duplicar as decisões
globais de configuração já pertencentes ao módulo de settings; deve consumir
essas configurações.

A frequência é um sinal de prioridade, não uma garantia de que 2D será sempre
mais barato ou visualmente correto. A escolha também depende da estabilidade
da câmera, do custo de geração, do tamanho do elemento, da memória disponível
e da fidelidade visual necessária.

Esta é uma responsabilidade arquitetural planejada. A existência do nome
`RuntimeEagleHeart.rs` nesta documentação não afirma que o módulo já esteja
criado ou integrado ao runtime.

## Cenários 3D convertidos em elementos 2D

Uma aplicação especialmente poderosa do EagleHeart é otimizar cenários inteiros,
não apenas personagens. Um elemento de cenário — por exemplo, uma casa — pode
ser um sujeito/objeto próprio no Filebox, com identidade, propriedades, recursos
visuais e animações.

Quando a câmera está fixa ou sua perspectiva é conhecida e não muda de forma
incompatível com a representação gerada, o EagleHeart pode preparar uma versão
2D da casa a partir da cena 3D. Durante a execução, o runtime pode compor essa
representação 2D em vez de processar continuamente a geometria 3D daquele
elemento.

A casa não precisa virar uma imagem única e imóvel. A representação pode manter
camadas e animações independentes, por exemplo:

- porta abrindo e fechando;
- janelas acendendo e apagando;
- fumaça saindo da chaminé;
- cortinas balançando;
- luzes e efeitos visuais separados.

Assim, o cenário pode ser composto por elementos 2D preparados pelo EagleHeart,
enquanto outros elementos continuam sendo renderizados em 3D. Isso permite um
cenário híbrido: cada objeto pode usar a representação adequada à sua situação.

### Câmera, validade e retorno ao 3D

A representação 2D depende da vista para a qual foi preparada. Se a câmera
permanecer presa àquela perspectiva, ou se a mudança estiver coberta por vistas
pré-geradas compatíveis, a versão 2D pode ser reutilizada. Se a câmera girar,
mudar de posição, exigir paralaxe ou revelar partes que não aparecem na imagem
preparada, o runtime precisa escolher outra vista válida ou voltar a renderizar
o elemento em 3D.

Mudanças no modelo, materiais, animações ou configuração de renderização também
podem invalidar a representação armazenada e exigir uma nova geração. A
estratégia de cache deve registrar a dependência da representação em relação ao
objeto, à animação e à câmera.

O Filebox guarda e identifica o elemento e seus recursos; o EagleHeart gera e
registra as representações; o cenário/SpiderWeb referencia o elemento e sua
composição; e o runtime escolhe entre a representação 2D disponível e o 3D
conforme a validade da vista e as necessidades da cena.

**Princípio:** não renderizar em 3D aquilo que pode ser representado corretamente
em 2D para a câmera atual — sem perder a identidade, as camadas ou as animações
do elemento.

Esta é uma direção arquitetural futura. Não significa que a conversão automática
de cenários, a seleção dinâmica 2D/3D ou o cache dependente da câmera já estejam
implementados.


### Composição 2D com layers, máscaras e oclusão

A representação 2D gerada pelo EagleHeart não precisa ser uma imagem única e
chapada. Ela pode continuar dividida em layers independentes, com transparência,
máscaras e regras de composição. Isso permite preservar a organização visual do
objeto mesmo depois de ele deixar de ser renderizado como geometria 3D.

Exemplo de uma casa:

- **Estrutura:** paredes, telhado e partes fixas.
- **Porta:** layer própria, com animação de abertura e fechamento.
- **Janelas:** conteúdo separado do vidro, permitindo alternar iluminação.
- **Sombras e luzes:** layers ou efeitos independentes quando os passes
  necessários tiverem sido gerados.
- **Fumaça e partículas:** elementos animados que podem ser compostos em
  posições próprias.
- **Vegetação:** layers que podem ficar à frente ou atrás de partes da casa.

Máscaras determinam em quais regiões uma layer pode aparecer. Por exemplo, uma
máscara pode limitar o brilho ao formato do vidro de uma janela, ou recortar um
efeito para que ele não ultrapasse uma área definida. Máscaras podem usar
transparência e níveis de intensidade, não apenas recortes binários.

A oclusão é uma informação relacionada, mas diferente: define quais elementos
aparecem na frente ou atrás de outros. A ordem das layers pode resolver casos
simples; situações mais complexas podem exigir máscaras de oclusão ou mapas de
profundidade gerados durante a captura 3D. Máscara controla onde desenhar;
oclusão ajuda a decidir quem encobre quem.

Essa composição permite que um cenário 2D mantenha uma sensação de profundidade
e que partes diferentes continuem animáveis sem reconstruir o objeto inteiro.
Ela também permite combinar elementos 2D preparados pelo EagleHeart com objetos
que continuam em 3D.

Há limites importantes: layers 2D não recuperam automaticamente a geometria
escondida nem produzem paralaxe ou iluminação 3D arbitrária. Para mudanças de
câmera ou efeitos que dependam de profundidade, podem ser necessárias outras
vistas, passes auxiliares (como profundidade e máscaras) ou o retorno à
representação 3D.

Esta composição por layers, máscaras e oclusão é uma direção arquitetural futura;
não deve ser tratada como recurso já integrado ao runtime.

## Estado

- [x] Ideia registrada e decidida (2026-12-18)
- [x] README e telefone em `Creator/EagleHeart/`
- [x] Módulo de configurações com a decisão do backend e testes
- [x] OwnProgram: OBJ, ângulo do preset, SVG em camadas, `--frames`
- [ ] Prova compilando no notebook do Izera
- [ ] Gerar camadas a partir da cena traduzida (FoxHat/LynxLogic)
- [ ] Guardar e reaproveitar camadas no Filebox de verdade
- [ ] Hamster compor as camadas prontas durante o jogo
- [ ] Opção nas configurações (Screen 1) ligada ao módulo
- [ ] Fontes Blender API/MCP ligadas
- [ ] Apagar a pasta antiga `Creator/EeagleHeart/`

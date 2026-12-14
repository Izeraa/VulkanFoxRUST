// LibWolffStorm — a biblioteca única do WolfStorm em JS.
//
// Junta, em um arquivo só, o que está espalhado em:
//   WolfStormElements2D.js, WolfStormLayers.js, WolfStormSpecialElements.js,
//   WolfStormAttributes2D.js, WolfStormTree2D.js, WolfStormTranslate2D.js e wolfstorm.js.
// Esses arquivos continuam existindo, cada um no seu lugar (o padrão de nomes igual ao
// Rust e ao C). Esta lib NÃO os substitui: ela existe para ajudar quem escreve.
//
// Para que serve: a pessoa escreve o programa na sintaxe de structs com blocos
// (veja docs/WolfStormSyntax.md), no arquivo .js dentro de prebuild/. Esta lib dá a
// ela, em um só lugar, os nomes dos elementos, os grupos de atributos, as camadas e
// a montagem da árvore, para conferir e testar o que escreveu antes do Build.
// O Build (Rust) lê o texto do arquivo de prebuild/; ele não executa esta lib.
//
// Uso:
//   const W = require('../WolfStorm/LibWolffStorm.js');
//   const raiz = W.elemento('Main', 'menu');
//   W.child(raiz, W.elemento('Button', 'btn_jogar', el => {
//     W.htmlatt(el,   { text: 'Jogar' });
//     W.layoutatt(el, { x: '40vw', y: '30vh', width: '20vw', height: '8vh' });
//     W.scriptatt(el, { onclick: 'screen:2' });
//   }));
//   console.log(W.translate(raiz).events);   // [{ id: 'btn_jogar', action: 'screen:2' }]

'use strict';

// ---------------------------------------------------------------- Elements2D
// Elementos 2D conhecidos, em minúsculas (WolfStormElements2D.js).
const ELEMENTS = ['div','span','head','foot','header','footer','main','section','article',
  'aside','nav','h1','h2','h3','p','ul','li','form','input','select','button','label','a',
  'img','canvas','dockarea','dockpanel'];

// Os mesmos, como se escrevem na sintaxe: Button, Main, Head... (wolfstorm.js).
const ELEMENTOS = ['Div','Span','Head','Foot','Header','Footer','Main','Section','Article',
  'Aside','Nav','H1','H2','H3','P','Ul','Li','Form','Input','Select','Button','Label','A',
  'Img','Canvas','DockArea','DockPanel'];

// ---------------------------------------------------------------- Layers
// As faixas das camadas (WolfStormLayers.js); as mesmas da Hamster.
const LAYERS = { GAMES_3D: [1, 150], UI_2D: [151, 200], MINIAPP_1D: [201, 201], LIGHTAPPS_9L: [202, 210] };

// ---------------------------------------------------------------- SpecialElements
// Elementos especiais (WolfStormSpecialElements.js). Vazio por enquanto.
const SPECIAL_ELEMENTS = [];

// ---------------------------------------------------------------- Attributes2D
// Todo elemento tem `core` (id + grupos). Cada grupo guarda campos .campo = valor.
function att(el, grupo, campos) {
  el.core[grupo] = Object.assign({}, el.core[grupo], campos);
}
const htmlatt   = (el, campos) => att(el, 'htmlatt', campos);    // .text, .type, .src
const styleatt  = (el, campos) => att(el, 'styleatt', campos);   // .fontcolor, .fontsize, .background...
const layoutatt = (el, campos) => att(el, 'layoutatt', campos);  // .x, .y, .width, .height
const scriptatt = (el, campos) => att(el, 'scriptatt', campos);  // .onclick = "screen:2"
const dockatt   = (el, campos) => att(el, 'dockatt', campos);    // .region, .orientation...

// ---------------------------------------------------------------- Element (wolfstorm.js)
// Cria um elemento conferindo o nome. `corpo` é opcional e recebe o elemento.
function elemento(tag, nome, corpo) {
  if (!ELEMENTOS.includes(tag)) throw new Error('elemento desconhecido: ' + tag);
  const el = { tag: tag.toLowerCase(), id: nome, core: {}, children: [] };
  if (corpo) corpo(el);
  return el;
}

// ---------------------------------------------------------------- Tree2D
// A árvore (WolfTree): elemento dentro de elemento vira filho.
function child(parent, el) { parent.children.push(el); return el; }
function walk(el, fn, depth) {
  fn(el, depth || 0);
  for (const c of el.children) walk(c, fn, (depth || 0) + 1);
}

// ---------------------------------------------------------------- Translate2D
// Percorre a árvore e devolve os elementos e as ações declaradas (onclick),
// que são as que o AnubisStage responde.
function translate(root) {
  const elements = [], events = [];
  (function go(el) {
    elements.push(el);
    const onclick = el.core.scriptatt && el.core.scriptatt.onclick;
    if (onclick) events.push({ id: el.id, action: onclick });
    el.children.forEach(go);
  })(root);
  return { elements, events };
}

module.exports = {
  // Elements2D / SpecialElements / Layers
  ELEMENTS, ELEMENTOS, SPECIAL_ELEMENTS, LAYERS,
  // Attributes2D
  htmlatt, styleatt, layoutatt, scriptatt, dockatt,
  // wolfstorm.js
  elemento,
  // Tree2D
  child, walk,
  // Translate2D
  translate,
};

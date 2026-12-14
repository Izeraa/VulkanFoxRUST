// Libfoxhat — a biblioteca única do FoxHat em JS.
//
// Junta, em um arquivo só, o que está espalhado em:
//   FoxHatTypes.js, FoxHatAttributes3D.js, FoxHatTree.js, FoxHatLexer.js e FoxHatParser.js
// (o FoxHat.js já os reúne com require; esta lib não usa require nenhum).
// Esses arquivos continuam existindo, cada um no seu lugar (o padrão de nomes igual ao
// Rust). Esta lib NÃO os substitui: ela existe para ajudar quem escreve.
//
// Para que serve: o FoxHat é a linguagem 3D e de backend, irmã do WolfStorm. A pessoa
// escreve layers, Time e subject.comando (veja docs/FoxHatSyntax.md). Esta lib dá a ela,
// em um só lugar, a lista de comandos, os grupos de atributos, a montagem da cena e o
// leitor do texto, para conferir e testar o que escreveu.
// O Build ainda não gera saída pelo FoxHat; hoje só reconhece o arquivo e avisa.
//
// Uso:
//   const F = require('../FoxHat/Libfoxhat.js');
//   const cena = F.parse(`layer 5 {
//     Time (00:05) {
//         alice.movex(0.5)m
//     }
//   }`);
//   // [{ layer: 5, times: [{ time: '00:05', commands: [{ subject: 'alice', command: 'movex',
//   //                                                    args: '0.5', unit: 'm' }] }] }]

'use strict';

// ---------------------------------------------------------------- Types
// Comandos que os subjects entendem (FoxHatTypes.js).
const COMMANDS = ['animation', 'movex', 'movey', 'movez', 'run', 'jump', 'idle'];

// ---------------------------------------------------------------- Attributes3D
// Todo elemento tem `core` (grupos de campos). Os grupos do 3D (FoxHatAttributes3D.js).
function att(el, group, fields) { el.core[group] = Object.assign({}, el.core[group], fields); }
const transformatt = (el, f) => att(el, 'transformatt', f);   // posição, rotação, escala
const animationatt = (el, f) => att(el, 'animationatt', f);   // animação do subject

// ---------------------------------------------------------------- Tree
// layer -> Time -> comandos, em blocos como o WolfStorm (FoxHatTree.js).
function layer(number, body) {
  const l = { layer: number, times: [] };
  body(l);
  return l;
}
function time(clock, body) {
  const t = { time: clock, commands: [] };
  body(t);
  return t;
}
// subject('alice').movex('0.5') -> { subject: 'alice', command: 'movex', args: [...] }
function subject(name) {
  return new Proxy({}, { get: (_, command) => (...args) => ({ subject: name, command, args }) });
}

// ---------------------------------------------------------------- Lexer
// Lê a sintaxe de blocos em tokens (FoxHatLexer.js).
function tokenize(source) {
  return source.match(/[A-Za-z_]\w*|\d+:\d+|\d+\.\d+|"[^"]*"|[{}().=;]/g) || [];
}

// ---------------------------------------------------------------- Parser
// layer / Time / subject.comando(...) em uma árvore de cena (FoxHatParser.js).
// Limites (por regex): o `}` que fecha cada layer fica no começo da linha, e um bloco
// Time não pode ter `}` dentro.
function parse(source) {
  const layers = [];
  const layerRe = /layer\s+(\d+)\s*\{([\s\S]*?)\n\}/g;
  let m;
  while ((m = layerRe.exec(source)) !== null) {
    const times = [];
    const timeRe = /Time\s*\((\d+:\d+)\)\s*\{([^}]*)\}/g;
    let t;
    while ((t = timeRe.exec(m[2])) !== null) {
      const commands = [];
      const cmdRe = /(\w+)\.(\w+)\(([^)]*)\)(\w)?/g;
      let c;
      while ((c = cmdRe.exec(t[2])) !== null)
        commands.push({ subject: c[1], command: c[2], args: c[3], unit: c[4] || null });
      times.push({ time: t[1], commands });
    }
    layers.push({ layer: Number(m[1]), times });
  }
  return layers;
}

module.exports = {
  // Types
  COMMANDS,
  // Attributes3D
  transformatt, animationatt,
  // Tree
  layer, time, subject,
  // Lexer
  tokenize,
  // Parser
  parse,
};

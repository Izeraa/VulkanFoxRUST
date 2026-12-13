// WolfStorm em JS: a biblioteca que ajuda a escrever direito.
// A pessoa escreve structs com blocos; a biblioteca confere e
// monta a arvore. Sem main, sem cerimonia — se compilar, otimo,
// mas a ideia e escrever certo com ajuda, nao um txt solto.
const ELEMENTOS = ['Div','Span','Head','Foot','Header','Footer','Main',
  'Section','Article','Aside','Nav','H1','H2','H3','P','Ul','Li','Form',
  'Input','Select','Button','Label','A','Img','Canvas','DockArea','DockPanel'];

function elemento(tag, nome, corpo) {
  if (!ELEMENTOS.includes(tag))
    throw new Error('elemento desconhecido: ' + tag);
  const el = { tag: tag.toLowerCase(), id: nome, core: {}, children: [] };
  if (corpo) corpo(el);
  return el;
}
function att(el, grupo, campos) {
  el.core[grupo] = Object.assign({}, el.core[grupo], campos);
}
const htmlatt = (el, c) => att(el, 'htmlatt', c);
const styleatt = (el, c) => att(el, 'styleatt', c);
const scriptatt = (el, c) => att(el, 'scriptatt', c);
const dockatt = (el, c) => att(el, 'dockatt', c);

module.exports = { ELEMENTOS, elemento, htmlatt, styleatt, scriptatt, dockatt };

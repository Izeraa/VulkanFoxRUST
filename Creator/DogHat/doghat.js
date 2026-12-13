// DogHat: receives our struct-block syntax (JS) and generates
// FrontEnd_Vulkan.txt + FrontEnd_Wayland.txt. Backend is Rust.
function parse(source) {
  const elements = [];
  const re = /(\w+)\s+(\w+)\s*\(\)\s*\{/g;
  let m;
  while ((m = re.exec(source)) !== null) {
    let depth = 1, i = re.lastIndex;
    while (i < source.length && depth > 0) {
      if (source[i] === '{') depth++;
      if (source[i] === '}') depth--;
      i++;
    }
    let body = source.slice(re.lastIndex, i - 1);
    // remove nested element blocks: their groups belong to them
    body = body.replace(/\w+\s+\w+\s*\(\)\s*\{[\s\S]*?\n\s*\}/g, '');
    const el = { tag: m[1].toLowerCase(), id: m[2], core: {} };
    const groupRe = /core\.(\w+)\s*\{([^}]*)\}/g;
    let g;
    while ((g = groupRe.exec(body)) !== null) {
      el.core[g[1]] = {};
      const fieldRe = /\.(\w+)\s*=\s*"([^"]*)"/g;
      let f;
      while ((f = fieldRe.exec(g[2])) !== null) el.core[g[1]][f[1]] = f[2];
    }
    elements.push(el);
  }
  return elements;
}
function generateVulkan(elements) {
  return elements.map((el, i) => {
    const text = (el.core.htmlatt || {}).text || '';
    const onclick = (el.core.scriptatt || {}).onclick || '';
    return `[ELEMENT_${i}]\nid=${el.id}\ntag=${el.tag}\nlabel=${text}\nonclick=${onclick}\non_pointer_button=${onclick}\nengine_action=${onclick}\n`;
  }).join('\n');
}
function generateWayland(elements) {
  return elements
    .filter(el => (el.core.scriptatt || {}).onclick)
    .map(el => `${el.id}=${el.core.scriptatt.onclick}`)
    .join('\n') + '\n';
}
module.exports = { parse, generateVulkan, generateWayland };

// WolfStormTranslate2D — same name as Rust/C
function translate(root) { const elements=[], events=[]; (function go(el){ elements.push(el); const o=el.core.scriptatt&&el.core.scriptatt.onclick; if(o) events.push({id:el.id, action:o}); el.children.forEach(go); })(root); return { elements, events }; }
module.exports = { translate };

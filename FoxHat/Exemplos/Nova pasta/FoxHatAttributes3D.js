// FoxHatAttributes3D — same name as Rust.
function att(el, group, fields) { el.core[group] = Object.assign({}, el.core[group], fields); }
const transformatt = (el, f) => att(el, 'transformatt', f);
const animationatt = (el, f) => att(el, 'animationatt', f);
module.exports = { transformatt, animationatt };

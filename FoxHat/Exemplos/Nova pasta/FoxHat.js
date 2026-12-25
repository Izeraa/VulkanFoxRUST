// FoxHat — backend and 3D language, sibling of WolfStorm.
// Struct blocks, same syntax as WolfStorm: simple to write,
// classic to compile, compatible with C and Rust.
module.exports = Object.assign({},
  require('./FoxHatTypes.js'),
  require('./FoxHatAttributes3D.js'),
  require('./FoxHatTree.js'),
  require('./FoxHatLexer.js'),
  require('./FoxHatParser.js')
);

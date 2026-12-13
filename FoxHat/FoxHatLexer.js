// FoxHatLexer — reads the struct-block syntax into tokens.
function tokenize(source) {
  return source.match(/[A-Za-z_]\w*|\d+:\d+|\d+\.\d+|"[^"]*"|[{}().=;]/g) || [];
}
module.exports = { tokenize };

// FoxHatTree — layer -> Time -> commands. Struct blocks, like WolfStorm.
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
function subject(name) {
  return new Proxy({}, { get: (_, command) => (...args) => ({ subject: name, command, args }) });
}
module.exports = { layer, time, subject };

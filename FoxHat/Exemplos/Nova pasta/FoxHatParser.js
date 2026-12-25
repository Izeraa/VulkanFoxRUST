// FoxHatParser — layer/Time/subject.command into a scene tree.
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
module.exports = { parse };

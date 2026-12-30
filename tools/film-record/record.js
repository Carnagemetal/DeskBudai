// Records the drawings of the chat box films that are kept as recordings (desktop/src/film/rec), so that they play exactly as
// they were approved. The drawings are JavaScript: `source/` here for N1 to N10, and the shared files of the earlier films.
//   node record.js <the chat box films' source folder> [N1 N1B ..]
// Writes desktop/src/film/rec/<id>.bin (brotli). See desktop/src/film/rec.rs for what's in one.
const {chromium} = require('playwright'), fs = require('fs'), path = require('path'), zlib = require('zlib');
const [shared, ...only] = process.argv.slice(2), here = path.join(__dirname, 'source'), out = path.join(__dirname, '../../desktop/src/film/rec');
const FPS = 30, TEAMS = [0, 2, 3, 4, 5, 6];
const LIBS = ['r3', 'font', 'lib', 'lib2', 'post', 'lib3', 'lib4', 'gear', 'chat3', 'a1', 'ta', 'tb', 'na', 'nb', 'tc', 'td', 'nc', 'nd', 'deny'];
const OURS = ['annlib', 'nn', 'n2', 'n3', 'n4'];

// in the page: everything one film draws and does, for this many sharing the box
const grab = (id, FPS) => {
  const o = SC.find((s) => s.n === id), frames = Math.round(o.len * FPS) + 1;
  // each picture as the runs that differ from the one before it: [start, length, colours..]
  const was = {};
  const pix = (name, L) => {
    const d = new Uint32Array(L.getImageData(0, 0, L.canvas.width, L.canvas.height).data.buffer), last = was[name] || new Uint32Array(d.length), runs = [];
    for (let i = 0; i < d.length; i++) if (d[i] >>> 24 === 0) d[i] = 0;
    const same = (i) => d[i] === last[i];
    for (let i = 0; i < d.length;) {
      if (same(i)) { i++; continue; }
      let j = i + 1;
      while (j < d.length && (!same(j) || (j + 1 < d.length && !same(j + 1)))) j++;
      const run = [i, j - i];
      for (let k = i; k < j; k++) run.push(d[k]);
      runs.push(run);
      i = j;
    }
    was[name] = d;
    return runs;
  };
  const actor = (a) => [a.X ?? HOME.X, a.Y ?? HOME.Y, a.S ?? .5, a.e.x, a.e.y, a.e.open, a.e.lid || 0, a.e.joy || 0, a.e.size ?? 1, a.e.w ?? 1, a.e.h ?? 1, a.e.roll || 0, a.e.strain || 0, a.e.none ? 1 : 0];
  const streams = {b: [], m: [], f: [], h0: []}, acts = [];
  const hat = (name, a) => { const L = layer('rec' + name, 160, 160); if (a.under) throw new Error('under'); if (a.over) a.over(L); (streams[name] ||= []).push(pix(name, L)); };
  for (let i = 0; i < frames; i++) {
    const t = Math.min(o.len, i / FPS), B = layer('cb', SW, SH), F = layer('cf', SW, SH), M = layer('cm', SW, SH);
    o.paint(t, B, F, M);
    streams.b.push(pix('b', B)); streams.m.push(pix('m', M)); streams.f.push(pix('f', F));
    const lead = o.actor(t), row = [actor(lead)];
    hat('h0', lead);
    if (NM) others(o, t).forEach((a, k) => { row.push(actor(a)); hat('h' + (k + 1), a); });
    acts.push(row);
  }
  return {name: o.name, len: o.len, snd: o.snd || [], frames, streams, acts};
};

(async () => {
  const b = await chromium.launch(), pages = {};
  for (const team of TEAMS) {
    const p = pages[team] = await b.newPage();
    p.on('pageerror', (e) => { console.error(String(e.stack || e)); process.exitCode = 1; });
    const code = `const TEAM=${team};\n` + [...LIBS.map((f) => `${shared}/${f}.js`), ...OURS.map((f) => `${here}/${f}.js`), `${shared}/tail3.js`].map((f) => fs.readFileSync(f, 'utf8')).join('\n')
      .replace(/^const feather=\(t,a/m, 'const featherP=(t,a');
    await p.setContent('<meta charset=utf-8><canvas id=c width=1920 height=1080></canvas>');
    await p.addScriptTag({content: code});
  }
  const ids = only.length ? only : await pages[0].evaluate(() => SC.map((s) => s.n).filter((n) => n[0] === 'N'));
  fs.mkdirSync(out, {recursive: true});
  let total = 0;
  for (const id of ids) {
    const got = await Promise.all(TEAMS.map((team) => pages[team].evaluate(`(${grab})(${JSON.stringify(id)}, ${FPS})`)));
    const file = pack(got);
    fs.writeFileSync(`${out}/${id}.bin`, file);
    total += file.length;
    console.log(id, got[0].name, (file.length / 1024 | 0) + ' KB', got[0].snd.length + ' sounds');
  }
  console.log('all', (total / 1024 | 0) + ' KB');
  await b.close();
})();

// One file of the six goes (0, 2 .. 6 sharing), with every picture that's the same kept once.
function pack(got) {
  const colours = new Map([[0, 0]]), list = [0];
  const colour = (c) => { let n = colours.get(c); if (n === undefined) { n = list.length; colours.set(c, n); list.push(c); } return n; };
  const streams = [], known = new Map();
  const stream = (frames) => {
    const key = require('crypto').createHash('sha1').update(JSON.stringify(frames)).digest('hex');
    if (known.has(key)) return known.get(key);
    const data = Buffer.concat(frames.map((runs) => {
      const b = Buffer.alloc(runs.reduce((s, r) => s + 4 + 2 * r[1], 2));
      let at = b.writeUInt16LE(runs.length, 0);
      for (const [i, n, ...cs] of runs) {
        at = b.writeUInt16LE(i, at); at = b.writeUInt16LE(n, at);
        for (const c of cs) at = b.writeUInt16LE(colour(c), at);
      }
      return b;
    }));
    streams.push(data);
    known.set(key, streams.length - 1);
    return streams.length - 1;
  };
  const goes = got.map((g, k) => {
    const team = TEAMS[k], n = Math.max(1, team), names = ['b', 'm', 'f', ...Array.from({length: n}, (_, i) => 'h' + i)];
    return {team, streams: names.map((s) => stream(g.streams[s])), acts: g.acts};
  });
  const bytes = [];
  const u16 = (v) => { const b = Buffer.alloc(2); b.writeUInt16LE(v); bytes.push(b); };
  const u32 = (v) => { const b = Buffer.alloc(4); b.writeUInt32LE(v); bytes.push(b); };
  const f32 = (v) => { const b = Buffer.alloc(4); b.writeFloatLE(v); bytes.push(b); };
  if (list.length > 65535) throw new Error('too many colours');
  u16(FPS); u16(got[0].frames); f32(got[0].len);
  u16(list.length); list.forEach(u32);
  u16(streams.length); streams.forEach((s) => { u32(s.length); bytes.push(s); });
  u16(goes.length);
  for (const g of goes) {
    u16(g.team); u16(g.streams.length); g.streams.forEach(u16);
    u16(g.acts[0].length);
    for (const row of g.acts) for (const a of row) a.forEach(f32);
  }
  const snd = got[0].snd;
  u16(snd.length);
  for (const [ms, from, to, len, loud, what] of snd) { [ms, from, to, len, loud].forEach(f32); u16(['sq', 'sin', 'no'].indexOf(what)); }
  const all = Buffer.concat(bytes), how = zlib.constants;
  return zlib.brotliCompressSync(all, {params: {[how.BROTLI_PARAM_QUALITY]: 11, [how.BROTLI_PARAM_LGWIN]: 24, [how.BROTLI_PARAM_SIZE_HINT]: all.length}});
}

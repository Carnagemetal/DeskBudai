// What the approved films' own drawings look like, for the themed scenes' tests to compare theirs with (`same_as_film` in
// desktop/src/grp/update/theme/mod.rs). For each scene: the squares behind the eyes and in front of them as raw RGBA, the eyes,
// how full the bar is, and the sounds.
//   node dump.js <the films' source folder> <out folder> [file ..]
// NB=6 for six Companions (from group-animations/any-number/source, whose drawings know NB): only the group ones, as -group6.
const {chromium} = require('playwright'), fs = require('fs');
const [src, out, ...only] = process.argv.slice(2);
const SCENES = {west: [16, 17], samurai: [18, 19], mech: [20, 21], armour: [26, 27], titan: [28, 29], film: [30, 31], sunset: [32, 33], town: [34, 35],
  quest: [36, 37], soldiers: [38, 39], crystals: [40, 41], blocks: [44, 45], wander: [46, 47], coast: [48, 49]};
const NB = +process.env.NB || 0;
const SETS = ['set-w1', 'set-w2', 'set-w3', 'set-v5', 'set-v4', 'set-v2', 'set-v1', 'set-g1', 'set-g2', 'set-g3', 'set-g4', 'set-g5'];
(async () => {
  const b = await chromium.launch(), p = await b.newPage();
  p.on('pageerror', (e) => { console.error(String(e.stack || e)); process.exitCode = 1; });
  const code = (NB ? `const NB=${NB};\n` : '') + ['r3', 'font', 'lib', 'lib2', 'exdata', 'lib3', 'lib4', ...(NB ? ['lib5'] : []), ...SETS.slice(0, 1), 'gear', ...SETS.slice(1), 'tail'].map((f) => fs.readFileSync(`${src}/${f}.js`, 'utf8')).join('\n')
    .replace('const stage3=o=>{', 'window.FILMS={};const stage3=o=>{window.FILMS[o.n]=o;');
  await p.setContent('<canvas id=c width=1920 height=1080></canvas>');
  await p.addScriptTag({content: code + `;window.dump=(n,t)=>{const o=FILMS[n],W=o.cells.length*80,B=layer('b',W,80),F=layer('f',W,80);g.setTransform(1,0,0,1,0,0);const E=o.eyes(t);
    const P=E.map((e,i)=>[o.cells[i][0]*80+40+(e.x||0)/ZZ,CY/ZZ+(e.y||0)/ZZ]),on=Math.min(clamp((t-.15)/.5),1-clamp((t-o.end)/.5));if(on>0)o.paint(t,B,F,E,P);
    const raw=(L)=>{const d=L.getImageData(0,0,W,80).data;let s='';for(let i=0;i<d.length;i+=8192)s+=String.fromCharCode(...d.subarray(i,i+8192));return btoa(s)};
    const small=document.createElement('canvas');small.width=o.cells.length*250;small.height=250;const keep=g;g=small.getContext('2d');
    const one={...o,S:250,X:0,Y:0};SC[SC.findIndex(s=>s.n==n)].fn(t);g=keep;return{b:raw(B),f:raw(F),eyes:E,k:o.p(t)}};`});
  for (const [name, ns] of Object.entries(SCENES).filter(([k]) => !only.length || only.includes(k))) for (const [i, n] of ns.entries()) {
    if (NB && !i) continue;
    const which = i ? 'group' + (NB || '') : 'solo', many = NB ? 14 : 28, info = await p.evaluate((n) => ({len: FILMS[n].len, end: FILMS[n].end, out: FILMS[n].out, bar: FILMS[n].bar, line: FILMS[n].line, name: FILMS[n].name, snd: FILMS[n].snd(), keys: FILMS[n].keys}), n);
    // (in 64ths of a second: the same number exactly in f32 and f64)
    const times = [...new Set([...Array(many).keys()].map((j) => Math.round((0.7 + j * (info.len - 1.2) / (many - 1)) * 64) / 64).concat(info.keys.map((k) => Math.round(k * 64) / 64)))].sort((a, b) => a - b), list = [];
    for (const t of times) {
      const d = await p.evaluate(([n, t]) => dump(n, t), [n, t]);
      for (const k of ['b', 'f']) fs.writeFileSync(`${out}/${name}-${which}-${t}-${k}.rgba`, Buffer.from(d[k], 'base64'));
      list.push({t, k: d.k, eyes: d.eyes});
    }
    fs.writeFileSync(`${out}/${name}-${which}.json`, JSON.stringify(list));
    fs.writeFileSync(`${out}/${name}-${which}-sound.json`, JSON.stringify(info.snd));
    fs.writeFileSync(`${out}/${name}-${which}-info.json`, JSON.stringify({...info, snd: undefined}, null, 1));
    console.log(name, which, info.name, info.len, times.length);
  }
  await b.close();
})();

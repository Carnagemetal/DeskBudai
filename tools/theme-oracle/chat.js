// What the chat box films' own drawings look like, for the tests in desktop/src/film/tests.rs to compare theirs with. For each
// scene and number of Companions (1, 2, 4, 6): whole pictures, the pixel art layers, where everyone's eyes are, and the sounds.
//   node chat.js <the films' source folder> <out folder> [scene ..]
// A new scene file goes in SETS. Its scenes are found by their name (T1, A1 ..).
const {chromium} = require('playwright'), fs = require('fs');
const [src, out, ...only] = process.argv.slice(2), SETS = ['a1', 'ta', 'tb', 'na', 'nb', 'tc', 'td', 'nc', 'nd', 'deny'];
const font = (w, n) => `@font-face{font-family:Inter;font-weight:${w};src:url(data:font/otf;base64,${fs.readFileSync('/usr/share/fonts/opentype/inter/Inter-' + n + '.otf').toString('base64')})}`;
// (how wide and how tall, then the colours, not yet as faint as they are)
const save = (name, [w, h, d]) => { const size = Buffer.alloc(8); size.writeUInt32LE(w); size.writeUInt32LE(h, 4); fs.writeFileSync(`${out}/${name}.pic`, Buffer.concat([size, Buffer.from(d, 'base64')])); };
(async () => {
  fs.mkdirSync(out, {recursive: true});
  const b = await chromium.launch();
  await Promise.all([0, 2, 4, 6].map(async (team) => {
    const p = await b.newPage();
    p.on('pageerror', (e) => { console.error(String(e.stack || e)); process.exitCode = 1; });
    const code = `const TEAM=${team};\n` + ['r3', 'font', 'lib', 'lib2', 'post', 'lib3', 'lib4', 'gear', 'chat3', ...SETS, 'tail3'].map((f) => fs.readFileSync(`${src}/${f}.js`, 'utf8')).join('\n')
      .replace(/^const feather=\(t,a/m, 'const featherP=(t,a').replace('const chat3=o=>SC.push({', 'window.FILMS={};const chat3=o=>SC.push({').replace("box:t=>{const B=layer('cb'", "box:t=>{window.NOWF=o;const B=layer('cb'");
    await p.setContent(`<meta charset=utf-8><style>${font(400, 'Regular')}${font(600, 'SemiBold')}${font(700, 'Bold')}</style><canvas id=c width=1920 height=1080></canvas>`);
    await p.addScriptTag({content: code + `;
      const shotOf=(w,h,f)=>{const c=document.createElement('canvas');c.width=w;c.height=h;const m=g;g=c.getContext('2d',{willReadFrequently:true});f();const d=g.getImageData(0,0,w,h).data;g=m;let s='';for(let i=0;i<d.length;i+=8192)s+=String.fromCharCode(...d.subarray(i,i+8192));return[w,h,btoa(s)]};
      window.pics=()=>[...CHAT.map((m,i)=>shotOf(CW-12,m.h+8,()=>{g.translate(-12,-m.y);msg(m)})),shotOf(CW,CH+GH,()=>{chatPlain()})];
      const chatPlain=()=>{const o={n:'T0',actor:t=>({e:{...rest(),none:1}}),team:()=>[],words:()=>{}};chat3(o);const s=SC.pop();s.box(0)};
      window.snap=(n,t)=>{const s=SC.find(s=>s.n==n);if(!s.plain){s.plain=1}
        const url=shotOf(CW,CH+GH,()=>s.box(t)),o=NOWF,pick=a=>({x:a.X??HOME.X,y:a.Y??HOME.Y,s:a.S??.5,e:a.e,col:a.col||'w',over:!!a.over,under:!!a.under});
        return{url,lead:pick(o.actor(t)),extras:(o.mates?o.mates(t):[]).map(pick),mates:GH?others(o,t).map(pick):[]}};`});
    await p.evaluate("Promise.all([400,600,700].map(w=>document.fonts.load(w+' 12px Inter')))");
    if (process.exitCode) return;
    const pics = await p.evaluate('pics()');
    pics.forEach((u, i) => save(i < 4 ? `msg-${i}` : `plain-${team}`, u));
    const list = await p.evaluate(() => SC.map((s) => ({n: s.n, name: s.name, len: s.len, keys: s.keys, line: s.line, when: s.when, snd: typeof s.snd == 'function' ? s.snd() : s.snd || []})));
    for (const s of list.filter((s) => !only.length || only.includes(s.n))) {
      // (64ths of a second)
      const many = team ? 13 : 25, at = [...new Set([...Array(many).keys()].map((j) => Math.round(j * s.len / (many - 1) * 64) / 64).concat(s.keys.map((k) => Math.round(k * 64) / 64)))].filter((t) => t <= s.len).sort((a, b) => a - b), all = [];
      for (const t of at) {
        const d = await p.evaluate(([n, t]) => snap(n, t), [s.n, t]);
        save(`${s.n}-${team}-${t}`, d.url);
        all.push({t, ...d, url: undefined});
      }
      fs.writeFileSync(`${out}/${s.n}-${team}.json`, JSON.stringify({...s, at: all}));
    }
  }));
  await b.close();
})();

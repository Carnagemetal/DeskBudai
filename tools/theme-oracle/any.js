// The same for the later themes, which are one drawing for any number (theme/tale.rs): 1 to 6 windows, and the chat box with 1 and 3.
//   node any.js <the films' source folder> <out folder> m2-hive [A1 ..]
const {chromium} = require('playwright'), fs = require('fs');
const [src, out, file, ...only] = process.argv.slice(2);
(async () => {
  const b = await chromium.launch(), p = await b.newPage();
  p.on('pageerror', (e) => { console.error(String(e.stack || e)); process.exitCode = 1; });
  const code = ['r3', 'font', 'lib', 'lib2', 'lib3', 'lib4', 'gear', 'anyfilm', file].map((f) => fs.readFileSync(`${src}/${f}.js`, 'utf8')).join('\n');
  await p.setContent('<canvas id=c width=1920 height=1080></canvas>');
  await p.addScriptTag({content: code + `;window.dump=(j,n,chat,t)=>{const o=ANIM[j],{c,x,f}=worldT(o,n,chat,t);
    const raw=(L)=>{const d=L.getImageData(0,0,c.W,c.H).data;let s='';for(let i=0;i<d.length;i+=8192)s+=String.fromCharCode(...d.subarray(i,i+8192));return btoa(s)};
    if(c.on<=0){x.clearRect(0,0,c.W,c.H);f.clearRect(0,0,c.W,c.H)}return{b:raw(x),f:raw(f),eyes:c.E,on:Math.max(0,c.on),w:c.W,h:c.H}}`});
  const info = await p.evaluate('ANIM.map((o)=>({n:o.n,name:o.name,rule:o.rule,len:o.len,end:o.end,snd:typeof o.snd=="function"?o.snd():o.snd||[]}))');
  for (const [j, s] of info.entries()) {
    if (only.length && !only.includes(s.n)) continue;
    fs.writeFileSync(`${out}/${s.n}-info.json`, JSON.stringify(s));
    // (in 64ths of a second: the same number exactly in f32 and f64)
    const N = 13, times = [...Array(N).keys()].map((i) => Math.round((0.8 + i * (s.end + 0.2 - 0.8) / (N - 1)) * 64) / 64);
    for (const [which, n, chat] of [[1, 1, 0], [2, 2, 0], [3, 3, 0], [4, 4, 0], [5, 5, 0], [6, 6, 0], ['c1', 1, 1], ['c3', 3, 1]]) {
      const list = [];
      for (const t of times) {
        const d = await p.evaluate(([j, n, c, t]) => dump(j, n, c, t), [j, n, chat, t]);
        for (const k of ['b', 'f']) fs.writeFileSync(`${out}/${s.n}-${which}-${t}-${k}.rgba`, Buffer.from(d[k], 'base64'));
        list.push({t, on: d.on, eyes: d.eyes, w: d.w, h: d.h});
      }
      fs.writeFileSync(`${out}/${s.n}-${which}.json`, JSON.stringify(list));
    }
    console.log(s.n, s.name, s.len, s.end);
  }
  await b.close();
})();

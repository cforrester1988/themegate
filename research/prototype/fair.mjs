import {Liquid} from 'liquidjs'; import fs from 'fs'; const all=JSON.parse(fs.readFileSync('rows.json'));
const rows=all.filter(x=>!/\bdate\b|now|today|tablerow|self\b|9999|00000000|0368/i.test(x.template+x.name+x.file)); 
let ok=0,rb=0,exc=0,sil=0;for(const x of rows){let g;try{g=new Liquid({jsTruthy:false,templates:Object.fromEntries(Object.entries(x.fs).map(([k,v])=>[k.replace(/\.liquid$/,''),v]))}).parseAndRenderSync(x.template,x.env)}catch(e){g='EXC'}if(g===x.expected)ok++;else g==='EXC'?exc++:sil++;if(x.ruby===x.expected)rb++}
console.log('without dates, tablerow, self, bignums:',{n:rows.length,liquidjs:ok,pct:(100*ok/rows.length).toFixed(1),silentlyWrong:sil,threw:exc,ruby:rb,rbpct:(100*rb/rows.length).toFixed(1)});

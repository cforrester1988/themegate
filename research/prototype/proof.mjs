import fs from 'fs'; import {boot} from './rb.mjs'; const r=process.cwd()+'/..'; const t0=performance.now();
const {vm}=await boot({'/liquid':r+'/liquid','/docs':r+'/theme-liquid-docs','/hz':r+'/horizon','/w':process.cwd()}); vm.eval("load '/w/kit.rb'"); const f=vm.eval("method(:rend)");
const s=x=>vm.eval(JSON.stringify(x).replace(/#/g,'\\#')); console.log('ready',performance.now()-t0|0,'ms');
const render=(n,d,root='/hz')=>JSON.parse(f.call('call',s(root),s(n),s(JSON.stringify(d))).toString());
const names=fs.readdirSync(r+'/horizon/snippets').map(x=>x.replace('.liquid','')); let clean=0; const errs={}; const t=performance.now();
for(const n of names){let o;try{o=render(n,{})}catch(e){errs['EXC '+e.message.split('\n')[0].replace(/^.*?: /,"").replace(/\(line \d+\)/,"").slice(0,60)]=(errs['EXC '+e.message.split('\n')[0].replace(/^.*?: /,"").replace(/\(line \d+\)/,"").slice(0,60)]||0)+1;continue} if(!o.errors.length)clean++; for(const e of o.errors) errs[e.replace(/^.*?: /,"").replace(/\(line \d+\)/,"").slice(0,60)]=(errs[e.replace(/^.*?: /,"").replace(/\(line \d+\)/,"").slice(0,60)]||0)+1}
console.log('horizon snippets',names.length,'render clean with no data',clean,'in',performance.now()-t|0,'ms'); console.log(Object.entries(errs).sort((a,b)=>b[1]-a[1]).slice(0,14));

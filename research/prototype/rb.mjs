import fs from 'fs/promises'; import {WASI} from 'node:wasi'; import {RubyVM} from '@ruby/wasm-wasi';
export async function boot(preopens={},v='3.3'){
 const t0=performance.now(); const bin=await fs.readFile(new URL(`./node_modules/@ruby/${v}-wasm-wasi/dist/ruby+stdlib.wasm`,import.meta.url));
 const mod=await WebAssembly.compile(bin); const t1=performance.now();
 const wasi=new WASI({version:'preview1',returnOnExit:true,preopens,env:{LANG:'C.UTF-8'}});
 const {vm}=await RubyVM.instantiateModule({module:mod,wasip1:wasi}); const t2=performance.now();
 return {vm,ms:{compile:t1-t0,boot:t2-t1}};
}

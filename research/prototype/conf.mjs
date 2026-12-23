import {boot} from './rb.mjs'; import {Liquid} from 'liquidjs'; import fs from 'fs';
const r=process.cwd()+'/..'; const {vm,ms}=await boot({'/liquid':r+'/liquid','/spec':r+'/liquid-spec'}); console.log(ms);
const out=vm.eval(`
$:.unshift '/liquid/lib'; require 'strscan'; require 'yaml'; require 'json'; require 'date'; require 'timeout'
class StringScanner; def peek_byte = string.getbyte(pos); def scan_byte; b=string.getbyte(pos); self.pos+=1 if b; b; end; end
require 'liquid'
class FS; def initialize(h)=@h=h; def read_template_file(n)=@h[n.to_s]||@h[n.to_s+'.liquid']||raise(Liquid::FileSystemError,"No such template '#{n}'"); end
frozen=Time.utc(2024,1,1,0,1,58); Time.define_singleton_method(:now){|**k| frozen}
rows=[]; skip=Hash.new(0)
%w[basics liquid_ruby partials].each{|suite| Dir["/spec/specs/#{suite}/*.yml"].sort.each{|f| next if f.end_with?('suite.yml')
 y=YAML.safe_load(File.read(f),permitted_classes:[Symbol,Date,Time,Range,Regexp],aliases:true); meta=y.is_a?(Hash)?(y['_metadata']||{}):{}; list=y.is_a?(Hash)?(y['specs']||[]):y
 list.each{|s| feats=(meta['features']||[])+(s['features']||[]); 
  if feats.any?{|x| x.to_s=~/shopify|adversarial|ruby|drop|lax|binary|factory|resource/}; skip[:feature]+=1; next; end
  mode=[s['error_mode']||meta.dig('required_options','error_mode')].flatten.compact.map{|m|m.to_s.delete(':')}; if mode.any? && !mode.include?('strict2') ; skip[:mode]+=1; next; end
  env=s['environment']||{}; js=(JSON.generate(env) rescue nil); if js.nil? || js.include?('instantiate:') || js=~/"\\d{4}-\\d\\d-\\d\\d/; skip[:env]+=1; next; end
  unless s['expected'].is_a?(String); skip[:err]+=1; next; end
  fs=s['filesystem']||{}; next(skip[:fs]+=1) unless fs.is_a?(Hash)&&fs.values.all?(String)
  env=JSON.parse(js)
  got=begin; t=Liquid::Template.parse(s['template'],error_mode: :strict2,line_numbers:true); c=Liquid::Context.build(static_environments:env,registers:Liquid::Registers.new({file_system:FS.new(fs)})); t.render(c); rescue SystemStackError, StandardError=>e; 'EXC '+e.message; end
  rows<<{suite:suite,file:File.basename(f),name:s['name'],template:s['template'],env:env,fs:fs,expected:s['expected'],ruby:got}}}}
JSON.generate({rows:rows,skip:skip})`).toString();
const {rows,skip}=JSON.parse(out); fs.writeFileSync('rows.json',JSON.stringify(rows)); console.log('specs',rows.length,'skipped',skip);
const rb=rows.filter(x=>x.ruby===x.expected).length;
const run=(opts,tweak)=>{let ok=0;const f=[];for(const x of rows){let g;try{const e=new Liquid({templates:Object.fromEntries(Object.entries(x.fs).map(([k,v])=>[k.replace(/\.liquid$/,''),v])),...opts});tweak?.(e);g=e.parseAndRenderSync(x.template,x.env)}catch(e){g='EXC '+e.message.split('\n')[0]} if(g===x.expected)ok++;else f.push({...x,js:g})}return{ok,f}};
const a=run({}); const b=run({dynamicPartials:true,jsTruthy:false,ownPropertyOnly:true,timezoneOffset:0});
console.log({ruby_wasm:rb,liquidjs_default:a.ok,total:rows.length});
fs.writeFileSync('jsfail.json',JSON.stringify(a.f)); fs.writeFileSync('rbfail.json',JSON.stringify(rows.filter(x=>x.ruby!==x.expected)));
const c={};for(const x of a.f){const k=x.suite+'/'+x.file;c[k]=(c[k]||0)+1}console.log(Object.entries(c).sort((x,y)=>y[1]-x[1]).slice(0,14));
console.log('silent wrong output (no exception)',a.f.filter(x=>!x.js.startsWith('EXC')).length);
for(const x of rows.filter(x=>x.ruby!==x.expected).slice(0,8))console.log('RB',x.file,x.name,JSON.stringify(x.expected).slice(0,70),JSON.stringify(x.ruby).slice(0,110));

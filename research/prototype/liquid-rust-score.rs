use std::collections::BTreeMap; use serde::Deserialize; use liquid::partials::{EagerCompiler,InMemorySource};
#[derive(Deserialize)] struct R{suite:String,file:String,name:String,template:String,env:liquid::Object,fs:BTreeMap<String,String>,expected:String}
fn main(){ let rows:Vec<serde_json::Value>=serde_json::from_slice(&std::fs::read("../../w/rows.json").unwrap()).unwrap();
 let skip=["date","now","today","tablerow","self","9999","00000000","0368"]; let(mut n,mut ok,mut exc,mut silent,mut bad)=(0,0,0,0,0); let mut e:BTreeMap<String,i32>=BTreeMap::new();
 std::panic::set_hook(Box::new(|_|{}));
 for v in rows{ let r:R=match serde_json::from_value(v){Ok(r)=>r,Err(_)=>{bad+=1;continue}}; let hay=format!("{}{}{}",r.template,r.name,r.file).to_lowercase(); if skip.iter().any(|s|hay.contains(s)){continue} n+=1;
  let _=&r.suite; let g=std::panic::catch_unwind(||{ let mut s=InMemorySource::new(); for(k,t)in &r.fs{s.add(k.trim_end_matches(".liquid"),t);} 
   liquid::ParserBuilder::with_stdlib().partials(EagerCompiler::new(s)).build().and_then(|p|p.parse(&r.template)).and_then(|t|t.render(&r.env)).map_err(|e|e.to_string().lines().filter(|l|!l.trim().is_empty()).next().unwrap_or("").chars().take(60).collect::<String>())});
  match g{Ok(Ok(o)) if o==r.expected=>ok+=1,Ok(Ok(_))=>silent+=1,Ok(Err(m))=>{exc+=1;*e.entry(m).or_default()+=1},Err(_)=>{exc+=1;*e.entry("panic".into()).or_default()+=1}}}
 println!("n {n} ok {ok} pct {:.1} silent {silent} error {exc} unreadable {bad}",100.0*ok as f64/n as f64); let mut v:Vec<_>=e.into_iter().collect(); v.sort_by_key(|x|-x.1); for x in v.iter().take(8){println!("{:?}",x)} }

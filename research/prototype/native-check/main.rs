use theme_check::{*,ast::*,visitor::walk}; use serde_json::{json,Value as J,Map}; use std::{collections::{HashMap,HashSet},path::Path,time::Instant};
struct U<'a>{alias:HashMap<&'a str,u8>,own:Option<HashSet<String>>,blk:Option<HashSet<String>>,kind:u8}
fn ids(v:&J)->HashSet<String>{v.as_array().into_iter().flatten().filter_map(|s|s["id"].as_str().map(String::from)).collect()}
impl<'a> LiquidCheck<'a> for U<'a>{
 fn kinds(&self)->&'static [NodeKind]{&[NodeKind::VariableLookup]}
 fn enter(&mut self,n:NodeRef<'a>,_:&[NodeRef<'a>],cx:&mut Context<'a>)->CheckResult{ let NodeRef::VariableLookup(v)=n else{return Ok(())}; let Some(name)=&v.name else{return Ok(())};
  let key=|i:usize|match v.lookups.get(i){Some(Node::String(s))=>Some((s.value.to_string(),s.span)),_=>None};
  let (which,at)=match (&**name,key(0)){ (n,_) if self.alias.contains_key(n)=>(self.alias[n],0), ("settings",_)=>(1,0), ("section",Some((k,_))) if k=="settings"&&self.kind==1=>(2,1), ("block",Some((k,_))) if k=="settings"&&self.kind>0=>(3,1), _=>return Ok(())};
  let Some((k,sp))=key(at) else{return Ok(())}; let glob=cx.settings["global"].as_object().unwrap();
  let known=match which{0=>return Ok(()),1=>glob.contains_key(&k),2=>self.own.as_ref().is_none_or(|o|o.contains(&k)),_=>if self.kind==1{&self.blk}else{&self.own}.as_ref().is_none_or(|o|o.contains(&k))};
  if !known{cx.report(format!("No setting `{k}` is defined."),sp)} Ok(())}}
static UNDEFINED:Check=Check{code:"UndefinedSetting",name:"Undefined setting",aliases:&[],severity:Severity::Error,recommended:true,deprecated:false,schema:&[("global","{}"),("passed","{}")],create:Create::Liquid(|cx|{
  let p=cx.path(); let dir=p.parent()?.file_name()?.to_str()?.to_string(); let stem=p.file_stem()?.to_str()?.to_string(); let mut u=U{alias:HashMap::new(),own:None,blk:None,kind:match &*dir{"sections"=>1,"blocks"=>2,_=>0}};
  if dir=="snippets"&&cx.settings["passed"].get(&stem).is_some(){u.alias.insert("settings",0);}
  let s=cx.source(); if let Some(a)=s.find("{% schema %}"){if let Some(b)=s[a..].find("{% endschema %}"){if let Ok(v)=serde_json::from_str::<J>(&s[a+12..a+b]){u.own=Some(ids(&v["settings"])); let bs=v["blocks"].as_array().cloned().unwrap_or_default(); if !bs.is_empty()&&bs.iter().all(|b|b.get("name").is_some()||b["type"]=="@app"){u.blk=Some(bs.iter().flat_map(|b|ids(&b["settings"])).collect())}}}}
  // `assign block_settings = block.settings`
  let bytes=s; for l in bytes.lines(){let l=l.trim().trim_start_matches("{%-").trim_start_matches("{%").trim(); if let Some(r)=l.strip_prefix("assign "){if let Some((n,v))=r.split_once('='){let v=v.trim().trim_end_matches("-%}").trim_end_matches("%}").trim(); let w=match v{"block.settings" if u.kind>0=>3,"section.settings" if u.kind==1=>2,_=>continue}; u.alias.insert(n.trim(),w);}}}
  Some(Box::new(u))})};
fn model(root:&str)->Map<String,J>{ let mut g=Map::new(); if let Ok(s)=std::fs::read_to_string(format!("{root}/config/settings_schema.json")){let t=s.trim_start();let t=if t.starts_with("/*"){&t[t.find("*/").unwrap()+2..]}else{t};for x in serde_json::from_str::<J>(t).unwrap_or(J::Null).as_array().into_iter().flatten(){for i in ids(&x["settings"]){g.insert(i,J::Bool(true));}}}
 let mut p=Map::new(); for d in ["sections","blocks","snippets","layout","templates"]{for e in std::fs::read_dir(format!("{root}/{d}")).into_iter().flatten().flatten(){if let Ok(s)=std::fs::read_to_string(e.path()){ for (i,_) in s.match_indices("render '"){let r=&s[i+8..]; let Some(q)=r.find('\'') else{continue}; let end=[r.find("%}"),r.find("\n\n")].into_iter().flatten().min().unwrap_or(r.len()); if r[..end].contains("settings:"){p.insert(r[..q].to_string(),J::Bool(true));}}}}}
 let mut m=Map::new(); m.insert("UndefinedSetting".into(),json!({"enabled":true,"global":g,"passed":p})); m}
fn main(){let root=std::env::args().nth(1).unwrap(); let t=Instant::now(); let a=check(Path::new(&root),None).unwrap(); let t1=t.elapsed(); let d=||Docs::from_json("[]","[]","[]","{}").unwrap();
 let r=Checker::new().checks([&UNDEFINED]).settings(model(&root)).docs(d()).schemas(vec![]).run(&Disk,Path::new(&root)).unwrap(); println!("theirs {} in {t1:?}, ours {}, both {:?}",a.offenses.len(),r.offenses.len(),t.elapsed());
 let fs:MemoryFs=[("/t/snippets/a.liquid","{% # theme-check-disable UndefinedSetting %}{{ settings.x }}{% # theme-check-enable UndefinedSetting %}{{ settings.y }}")].into_iter().collect(); let r=Checker::new().checks([&UNDEFINED]).docs(d()).schemas(vec![]).run(&fs,"/t").unwrap(); println!("with one line silenced: {:?}",r.offenses.iter().map(|o|&o.message).collect::<Vec<_>>()); let _=walk;}

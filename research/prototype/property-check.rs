// Probe: how many property reads can be checked against Shopify's own object list, with simple name tracking?
use liquid_ast::{NodeRef,Node,VariableLookup,Markup}; use serde_json::Value as J; use std::collections::{HashMap,BTreeMap}; use theme_check::visitor::walk;
#[derive(Clone,PartialEq,Debug)] enum T{Obj(String),Arr(Box<T>),Set(String),Prim,Any}
struct D{objs:HashMap<String,HashMap<String,T>>,globals:HashMap<String,T>,settings:HashMap<String,T>}
fn rt(v:&J)->T{let a=match v["return_type"].as_array(){Some(a) if a.len()==1=>&a[0],_=>return T::Any};let n=|s:&str|match s{"string"|"number"|"boolean"=>T::Prim,"untyped"|""=>T::Any,o=>T::Obj(o.into())};match a["type"].as_str().unwrap_or(""){"array"=>T::Arr(Box::new(n(a["array_value"].as_str().unwrap_or("")))),t=>n(t)}}
fn st(t:&str)->T{let o=|s:&str|T::Obj(s.into());match t{"image_picker"=>o("image"),"product"=>o("product"),"collection"=>o("collection"),"page"=>o("page"),"blog"=>o("blog"),"article"=>o("article"),"link_list"=>o("linklist"),"color"=>o("color"),"font_picker"=>o("font"),"video"=>o("video"),"video_url"=>o("video_url"),"product_list"=>T::Arr(Box::new(o("product"))),"collection_list"=>T::Arr(Box::new(o("collection"))),"checkbox"|"range"|"number"|"text"|"textarea"|"richtext"|"inline_richtext"|"select"|"radio"|"html"|"liquid"|"text_alignment"|"url"=>T::Prim,_=>T::Any}}
fn sets(j:&J)->HashMap<String,T>{j.as_array().map(|a|a.iter().filter_map(|s|Some((s["id"].as_str()?.to_string(),st(s["type"].as_str()?)))).collect()).unwrap_or_default()}
#[derive(Default)] struct S{reads:usize,checked:usize,bad:Vec<String>,set_reads:usize,set_checked:usize}
struct Env<'d>{d:&'d D,vars:HashMap<String,T>,own:Option<HashMap<String,T>>,blk:Option<HashMap<String,T>>,section:bool}
impl<'d> Env<'d>{
 fn root(&self,n:&str)->T{self.vars.get(n).or(self.d.globals.get(n)).cloned().unwrap_or(T::Any)}
 fn look(&self,v:&VariableLookup,rep:&mut Option<(&mut S,&str,&str)>)->T{ let Some(n)=&v.name else{return T::Any}; let n:&str=n; let mut t=if n=="settings"&&!self.vars.contains_key(n){T::Set("global".into())}else{self.root(n)};
  for (i,l) in v.lookups.iter().enumerate(){ let key=match l{Node::String(s)=>Some(s.value.to_string()),_=>None};
   if let (T::Obj(o),Some(k))=(&t,&key){ if k=="settings"&&o=="block"&&self.section{t=T::Set("block".into());continue} if k=="settings"&&((o=="section"&&self.section)||(o=="block"&&!self.section)){t=T::Set("own".into());if let Some((s,_,_))=rep{s.reads+=1;s.checked+=1}continue}}
   let Some(k)=key else{ t=match t{T::Arr(x)=>*x,_=>T::Any};continue};
   if let Some((s,_,_))=rep{s.reads+=1}
   let pos=l.span().start; let mut chk=|name:String,known:bool,is_set:bool|if let Some((s,f,src))=rep{s.checked+=1;if is_set{s.set_reads+=1;s.set_checked+=1}if !known{s.bad.push(format!("{f}:{} {name} has no `{k}`",src[..pos].matches('\n').count()+1))}};
   t=match &t{
    T::Set(w)=>{let m=if w=="global"{Some(&self.d.settings)}else if w=="block"{self.blk.as_ref()}else{self.own.as_ref()};match m{Some(m)=>{let r=m.get(&k).cloned();chk(format!("{w} settings"),r.is_some(),true);r.unwrap_or(T::Any)},None=>T::Any}}
    T::Obj(o) if o=="media"=>T::Any, T::Obj(o)=>match self.d.objs.get(o){Some(p) if !p.is_empty()=>{let r=p.get(&k).cloned();chk(o.clone(),r.is_some(),false);r.unwrap_or(T::Any)},_=>T::Any},
    T::Arr(x) if k=="first"||k=="last"=>{chk("array".into(),true,false);(**x).clone()} T::Arr(_)=>{chk("array".into(),k=="size",false);T::Prim} T::Prim=>{chk("value".into(),k=="size"||k=="first"||k=="last",false);T::Prim}
    T::Any=>T::Any}; let _=i;} t}
 fn ty(&self,n:&Node)->T{match n{Node::VariableLookup(v)=>self.look(v,&mut None),Node::LiquidVariable(v) if v.filters.is_empty()=>self.ty(&v.expression),Node::String(_)|Node::Number(_)=>T::Prim,Node::BooleanExpression(b)=>self.ty(&b.condition),_=>T::Any}}
}
fn main(){ let root=std::env::args().nth(1).unwrap(); let docs=std::env::args().nth(2).unwrap(); let show=std::env::args().nth(3).is_some(); let t0=std::time::Instant::now();
 let j:J=serde_json::from_str(&std::fs::read_to_string(docs).unwrap()).unwrap(); let mut d=D{objs:HashMap::new(),globals:HashMap::new(),settings:HashMap::new()};
 for o in j.as_array().unwrap(){let n=o["name"].as_str().unwrap().to_string();d.objs.insert(n.clone(),o["properties"].as_array().map(|p|p.iter().map(|x|(x["name"].as_str().unwrap().to_string(),rt(x))).collect()).unwrap_or_default());
  let r=match o["return_type"].as_array(){Some(a) if !a.is_empty()=>rt(o),_=>T::Obj(n.clone())}; if o["access"]["global"]==true||["section","block","forloop","paginate","product","collection","cart","template","form","search","article","blog","page","customer","linklists"].contains(&n.as_str()){d.globals.insert(n,r);}}
 let strip=|s:String|{let s=s.trim_start();if s.starts_with("/*"){s[s.find("*/").unwrap()+2..].to_string()}else{s.to_string()}};
 if let Ok(s)=std::fs::read_to_string(format!("{root}/config/settings_schema.json")){let v:J=serde_json::from_str(&strip(s)).unwrap_or(J::Null);for g in v.as_array().into_iter().flatten(){d.settings.extend(sets(&g["settings"]))}}
 let mut s=S::default(); let mut files=0; let mut passed:std::collections::HashSet<String>=Default::default();
 for dir in ["sections","blocks","snippets","layout","templates"]{for e in std::fs::read_dir(format!("{root}/{dir}")).into_iter().flatten().flatten(){let Ok(src)=std::fs::read_to_string(e.path()) else{continue}; let Ok(doc)=liquid_parser::parse(&src) else{continue}; for n in walk(NodeRef::Document(&doc)){if let NodeRef::RenderMarkup(r)=n{if let Node::String(sn)=&*r.snippet{for a in &r.args{passed.insert(format!("{} {}",sn.value,a.name));}}}}}}
 for dir in ["sections","blocks","snippets","layout","templates"]{ let Ok(rd)=std::fs::read_dir(format!("{root}/{dir}")) else{continue}; let mut ps:Vec<_>=rd.filter_map(|e|e.ok()).map(|e|e.path()).filter(|p|p.extension().is_some_and(|x|x=="liquid")).collect(); ps.sort();
  for p in ps{ let src=std::fs::read_to_string(&p).unwrap(); let Ok(doc)=liquid_parser::parse(&src) else{eprintln!("unparsed {p:?}");continue}; files+=1; let f=p.strip_prefix(&root).unwrap().display().to_string();
   let mut e=Env{d:&d,vars:HashMap::new(),own:None,blk:None,section:dir=="sections"};
   if let Some(a)=src.find("{% schema %}"){if let Some(b)=src[a..].find("{% endschema %}"){if let Ok(v)=serde_json::from_str::<J>(&src[a+12..a+b]){e.own=Some(sets(&v["settings"])); if dir=="sections"{let bs=v["blocks"].as_array().cloned().unwrap_or_default(); if !bs.is_empty()&&bs.iter().all(|b|b.get("name").is_some()||b["type"]=="@app"){let mut u=HashMap::new();for b in &bs{u.extend(sets(&b["settings"]))} e.blk=Some(u)}}}}}
   if dir=="snippets"{let sn=p.file_stem().unwrap().to_string_lossy().to_string(); for g in ["section","block"]{e.vars.insert(g.into(),T::Any);} for g in ["settings","product","collection","article","page","blog","media","cart","form"]{if passed.contains(&format!("{sn} {g}")){e.vars.insert(g.into(),T::Any);}}}
   let root_ref=NodeRef::Document(&doc);
   for _ in 0..3{ let mut seen:HashMap<String,T>=HashMap::new(); let mut put=|k:&str,t:T|{seen.entry(k.to_string()).and_modify(|x|if *x!=t{*x=T::Any}).or_insert(t);};
    for n in walk(root_ref){match n{ NodeRef::AssignMarkup(a)=>{let t=if a.value.filters.is_empty(){e.ty(&a.value.expression)}else{T::Any};put(&a.name,t)}
      NodeRef::ForMarkup(m)=>{let t=match e.ty(&m.collection){T::Arr(x)=>*x,T::Obj(o) if o=="linklist"=>T::Obj("link".into()),_=>T::Any};put(&m.variable_name,t)}
      NodeRef::LiquidTag(t) if t.name=="capture"=>{if let Markup::Node(b)=&t.markup{if let Node::VariableLookup(v)=&**b{if let Some(n)=&v.name{put(n,T::Prim)}}}}
      NodeRef::LiquidDocParamNode(q)=>{let t=q.param_type.as_ref().map(|t|{let r=t.value.trim();let (b,a)=match r.strip_suffix("[]"){Some(b)=>(b,true),None=>(r,false)};let x=match b{"string"|"number"|"boolean"=>T::Prim,"object"=>T::Any,o=>T::Obj(o.into())};if a{T::Arr(Box::new(x))}else{x}}).unwrap_or(T::Any);put(&q.param_name.value,t)} _=>{}}}
    let mut nv=e.vars.clone(); if dir!="snippets"{nv.clear()} else {nv.retain(|k,t|*t==T::Any&&["section","block","settings","product","collection","article","page","blog","media","cart","form"].contains(&k.as_str()))} nv.extend(seen); if nv==e.vars{break} e.vars=nv;}
   for n in walk(root_ref){if let NodeRef::VariableLookup(v)=n{let mut r=Some((&mut s,f.as_str(),src.as_str()));e.look(v,&mut r);}}
  }}
 if show{for b in &s.bad{if b.contains("settings has no"){println!("  {b}")}}} println!("{files} files, {} named property reads, {} checkable ({:.0}%), of which settings {}; flagged {}; {:?}",s.reads,s.checked,100.0*s.checked as f64/s.reads as f64,s.set_checked,s.bad.len(),t0.elapsed());
 let mut m:BTreeMap<String,i32>=BTreeMap::new(); for b in &s.bad{*m.entry(b.split_once(' ').unwrap().1.to_string()).or_default()+=1} let mut v:Vec<_>=m.into_iter().collect(); v.sort_by_key(|x|-x.1); for x in v.iter().take(0){println!("  {} x{}  {}",x.0,x.1,s.bad.iter().find(|b|b.ends_with(&x.0)).unwrap().split(' ').next().unwrap())} }

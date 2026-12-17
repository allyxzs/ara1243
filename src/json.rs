
use std::collections::BTreeMap;
#[derive(Debug,Clone,PartialEq)]
pub enum Value{Null,Bool(bool),Num(f64),Str(String),Arr(Vec<Value>),Obj(BTreeMap<String,Value>)}
impl Value{
 pub fn get(&self,k:&str)->Option<&Value>{if let Value::Obj(m)=self{m.get(k)}else{None}}
 pub fn as_f64(&self)->f64{if let Value::Num(n)=self{*n}else{0.0}}
 pub fn as_str(&self)->&str{if let Value::Str(s)=self{s}else{""}}
 pub fn as_arr(&self)->Vec<Value>{if let Value::Arr(a)=self{a.clone()}else{vec![]}}
 pub fn to_json(&self)->String{match self{
  Value::Null=>"null".into(),Value::Bool(b)=>b.to_string(),
  Value::Num(n)=>{if n.fract()==0.0&&n.abs()<1e15{format!("{}",*n as i64)}else{format!("{:.2}",n)}},
  Value::Str(s)=>format!("\"{}\"",escape(s)),
  Value::Arr(a)=>format!("[{}]",a.iter().map(|v|v.to_json()).collect::<Vec<_>>().join(",")),
  Value::Obj(m)=>format!("{{{}}}",m.iter().map(|(k,v)|format!("\"{}\":{}",escape(k),v.to_json())).collect::<Vec<_>>().join(","))}}
}
pub fn escape(s:&str)->String{s.chars().flat_map(|c|match c{'"'=>vec!['\\','"'],'\\'=>vec!['\\','\\'],'\n'=>vec!['\\','n'],'\r'=>vec!['\\','r'],'\t'=>vec!['\\','t'],c=>vec![c]}).collect()}
pub fn obj(pairs:Vec<(&str,Value)>)->Value{Value::Obj(pairs.into_iter().map(|(k,v)|(k.to_string(),v)).collect())}
pub fn s(v:&str)->Value{Value::Str(v.to_string())}
pub fn n(v:f64)->Value{Value::Num((v*100.0).round()/100.0)}
pub struct Parser<'a>{b:&'a [u8],i:usize}
pub fn parse(text:&str)->Result<Value,String>{let mut p=Parser{b:text.as_bytes(),i:0};p.ws();let v=p.value()?;p.ws();if p.i!=p.b.len(){return Err("trailing characters".into())}Ok(v)}
impl<'a> Parser<'a>{
 fn ws(&mut self){while self.i<self.b.len()&&matches!(self.b[self.i],b' '|b'\n'|b'\r'|b'\t'){self.i+=1}}
 fn peek(&self)->u8{*self.b.get(self.i).unwrap_or(&0)}
 fn value(&mut self)->Result<Value,String>{self.ws();match self.peek(){
  b'{' =>{self.i+=1;let mut m=BTreeMap::new();self.ws();if self.peek()==b'}'{self.i+=1;return Ok(Value::Obj(m))}
    loop{self.ws();let k=if let Value::Str(s)=self.value()?{s}else{return Err("object key".into())};
      self.ws();if self.peek()!=b':'{return Err("expected :".into())}self.i+=1;let v=self.value()?;m.insert(k,v);
      self.ws();match self.peek(){b','=>{self.i+=1}b'}'=>{self.i+=1;break}_=>return Err("expected , or }".into())}}Ok(Value::Obj(m))}
  b'[' =>{self.i+=1;let mut a=vec![];self.ws();if self.peek()==b']'{self.i+=1;return Ok(Value::Arr(a))}
    loop{a.push(self.value()?);self.ws();match self.peek(){b','=>{self.i+=1}b']'=>{self.i+=1;break}_=>return Err("expected , or ]".into())}}Ok(Value::Arr(a))}
  b'"' =>Ok(Value::Str(self.string()?)),
  b't' =>{self.lit("true")?;Ok(Value::Bool(true))}
  b'f' =>{self.lit("false")?;Ok(Value::Bool(false))}
  b'n' =>{self.lit("null")?;Ok(Value::Null)}
  _=>self.number()}}
 fn lit(&mut self,w:&str)->Result<(),String>{if self.b[self.i..].starts_with(w.as_bytes()){self.i+=w.len();Ok(())}else{Err("bad literal".into())}}
 fn string(&mut self)->Result<String,String>{self.i+=1;let mut out=String::new();
  loop{if self.i>=self.b.len(){return Err("unterminated string".into())}let c=self.b[self.i];self.i+=1;
   match c{b'"'=>break,b'\\'=>{let e=self.peek();self.i+=1;match e{b'n'=>out.push('\n'),b't'=>out.push('\t'),b'r'=>out.push('\r'),
     b'u'=>{let hex=std::str::from_utf8(&self.b[self.i..self.i+4]).map_err(|_|"bad unicode")?;
       let code=u32::from_str_radix(hex,16).map_err(|_|"bad unicode")?;self.i+=4;
       out.push(char::from_u32(code).unwrap_or('\u{fffd}'));}
     _=>out.push(e as char)}}
    _=>{let start=self.i-1;let mut end=self.i;while end<self.b.len()&&(self.b[end]&0xC0)==0x80{end+=1}
      out.push_str(std::str::from_utf8(&self.b[start..end]).map_err(|_|"bad utf8")?);self.i=end;}}}
  Ok(out)}
 fn number(&mut self)->Result<Value,String>{let start=self.i;
  while self.i<self.b.len()&&matches!(self.b[self.i],b'0'..=b'9'|b'-'|b'+'|b'.'|b'e'|b'E'){self.i+=1}
  std::str::from_utf8(&self.b[start..self.i]).map_err(|_|"num")?.parse::<f64>().map(Value::Num).map_err(|_|"bad number".into())}
}

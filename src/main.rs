
use ara1243::grafico::grafico;
use ara1243::json::{obj,parse,s,Value};
use ara1243::nucleo::{automate,demo,format_demo};
use ara1243::web::PAGINA;
use std::io::{Read,Write};
use std::net::TcpListener;
fn main(){
 let args:Vec<String>=std::env::args().skip(1).collect();
 let cmd=args.first().map(|s|s.as_str()).unwrap_or("demo");
 let lang=args.iter().position(|a|a=="--lang").and_then(|i|args.get(i+1)).map(|s|s.as_str()).unwrap_or("en");
 match cmd{
  "--version"|"version"=>println!("ara1243 1.0.0"),
  "demo"=>println!("{}",format_demo(&demo(),lang)),
  "automate"=>{let file=args.get(1).unwrap_or_else(||{eprintln!("usage: ara1243 automate <quotes.json>");std::process::exit(2)});
    let text=std::fs::read_to_string(file).unwrap_or_else(|e|{eprintln!("error: {}",e);std::process::exit(1)});
    match parse(&text).and_then(|v|automate(&v)){Ok(d)=>println!("{}",d.to_json()),Err(e)=>{eprintln!("error: {}",e);std::process::exit(1)}}}
  "grafico"=>{let svg=grafico(&demo());if let Some(f)=args.get(1){std::fs::write(f,svg).unwrap()}else{print!("{}",svg)}}
  "serve"=>serve(),
  _=>{eprintln!("usage: ara1243 [demo|automate <file>|grafico [file]|serve|--version] [--lang en|pt|es]");std::process::exit(2)}
 }
}
fn serve(){
 let listener=TcpListener::bind("127.0.0.1:12430").expect("bind 127.0.0.1:12430");
 println!("ARA 1243 at http://127.0.0.1:12430");
 for stream in listener.incoming(){if let Ok(mut st)=stream{handle(&mut st);}}
}
fn handle(st:&mut std::net::TcpStream){
 let mut buf=vec![0u8;65536];let mut total=0usize;
 loop{match st.read(&mut buf[total..]){Ok(0)|Err(_)=>break,Ok(n)=>{total+=n;
   let text=String::from_utf8_lossy(&buf[..total]).to_string();
   if let Some(pos)=text.find("\r\n\r\n"){
     let clen=text[..pos].lines().find_map(|l|l.to_lowercase().strip_prefix("content-length:").map(|v|v.trim().parse::<usize>().unwrap_or(0))).unwrap_or(0);
     if total>=pos+4+clen{break;}
   }}}}
 let text=String::from_utf8_lossy(&buf[..total]).to_string();
 let first=text.lines().next().unwrap_or("").to_string();
 let body=text.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
 let (code,ctype,payload)=if first.starts_with("GET / "){(200,"text/html; charset=utf-8",PAGINA.to_string())}
  else if first.starts_with("GET /api/health"){(200,"application/json",obj(vec![("ok",Value::Bool(true)),("agente",s("ara1243")),("porta",Value::Num(12430.0))]).to_json())}
  else if first.starts_with("GET /api/demo"){(200,"application/json",demo().to_json())}
  else if first.starts_with("POST /api/automate"){
    match parse(&body).and_then(|v|automate(&v)){Ok(d)=>(200,"application/json",d.to_json()),
      Err(e)=>(400,"application/json",obj(vec![("error",s(&e))]).to_json())}}
  else{(404,"application/json",obj(vec![("error",s("not found"))]).to_json())};
 let resp=format!("HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",code,ctype,payload.len(),payload);
 let _=st.write_all(resp.as_bytes());
}

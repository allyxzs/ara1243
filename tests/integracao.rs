
use ara1243::grafico::grafico;
use ara1243::json::{parse,Value};
use ara1243::nucleo::{automate,demo,format_demo};
use ara1243::web::{I18N_JSON,PAGINA};
#[test] fn demo_blocks_missing_quotes(){
 let d=demo();assert_eq!(d.get("requests").unwrap().as_f64(),5.0);
 assert_eq!(d.get("blocked").unwrap().as_f64(),2.0);
 assert_eq!(d.get("ready").unwrap().as_f64(),3.0);
 assert!(d.get("savedVsWorstQuote").unwrap().as_f64()>0.0);
 assert_eq!(demo().to_json(),d.to_json());}
#[test] fn best_value_and_approval_routing(){
 let v=parse(r#"{"rules":{"minQuotes":2,"maxLeadDays":14,"autoApproveBelow":100},"requests":[{"id":"R1","item":"X","qty":10,"quotes":[{"supplier":"A","unitPrice":50,"leadDays":30},{"supplier":"B","unitPrice":40,"leadDays":5}]}]}"#).unwrap();
 let d=automate(&v).unwrap();let dec=&d.get("decisions").unwrap().as_arr()[0];
 assert_eq!(dec.get("supplier").unwrap().as_str(),"B");
 assert_eq!(dec.get("approval").unwrap().as_str(),"needs_approval");}
#[test] fn invalid_input_errors(){
 assert!(automate(&parse(r#"{"requests":[]}"#).unwrap()).is_err());
 assert!(automate(&parse(r#"{"requests":[{"id":"R","item":"X","qty":0,"quotes":[]}]}"#).unwrap()).is_err());}
#[test] fn demo_three_languages_and_chart(){
 for l in ["en","pt","es"]{assert!(format_demo(&demo(),l).contains("1243"));}
 assert!(format_demo(&demo(),"pt").contains("Assistente"));
 assert!(grafico(&demo()).starts_with("<svg"));}
#[test] fn i18n_keys_equal_and_page(){
 let v=parse(I18N_JSON).unwrap();
 let keys=|l:&str|{if let Value::Obj(m)=v.get(l).unwrap(){let mut k:Vec<_>=m.keys().cloned().collect();k.sort();k}else{vec![]}};
 assert_eq!(keys("pt"),keys("en"));assert_eq!(keys("es"),keys("en"));
 for s in ["data-lang=\"en\"","data-lang=\"pt\"","data-lang=\"es\"","localStorage","ara1243-lang"]{assert!(PAGINA.contains(s),"{}",s);}}
#[test] fn readmes_cross_link(){
 for f in ["README.md","README.pt-BR.md","README.es.md"]{
  let t=std::fs::read_to_string(format!("{}/{}",env!("CARGO_MANIFEST_DIR"),f)).unwrap();
  assert!(t.contains("README.pt-BR.md")&&t.contains("README.es.md")&&t.contains("assets/demo.gif"),"{}",f);}
 let en=std::fs::read_to_string(format!("{}/README.md",env!("CARGO_MANIFEST_DIR"))).unwrap();
 let pt=std::fs::read_to_string(format!("{}/README.pt-BR.md",env!("CARGO_MANIFEST_DIR"))).unwrap();
 let es=std::fs::read_to_string(format!("{}/README.es.md",env!("CARGO_MANIFEST_DIR"))).unwrap();
 assert!(en.contains("Not financial advice"));assert!(pt.contains("Não é aconselhamento financeiro"));assert!(es.contains("No es asesoramiento financiero"));}

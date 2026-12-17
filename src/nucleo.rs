
use crate::json::{n,obj,parse,s,Value};
pub const DEMO_JSON:&str=r#"{"rules": {"minQuotes": 2, "maxLeadDays": 14, "autoApproveBelow": 2000}, "requests": [{"id": "REQ-1", "item": "Laptop stands", "qty": 20, "quotes": [{"supplier": "Alpha", "unitPrice": 85, "leadDays": 7}, {"supplier": "Beta", "unitPrice": 79, "leadDays": 12}, {"supplier": "Gamma", "unitPrice": 92, "leadDays": 5}]}, {"id": "REQ-2", "item": "Office chairs", "qty": 10, "quotes": [{"supplier": "Beta", "unitPrice": 240, "leadDays": 20}]}, {"id": "REQ-3", "item": "Monitors 27in", "qty": 15, "quotes": [{"supplier": "Alpha", "unitPrice": 210, "leadDays": 9}, {"supplier": "Delta", "unitPrice": 205, "leadDays": 16}]}, {"id": "REQ-4", "item": "Cables USB-C", "qty": 100, "quotes": [{"supplier": "Gamma", "unitPrice": 6, "leadDays": 4}, {"supplier": "Alpha", "unitPrice": 7, "leadDays": 6}]}, {"id": "REQ-5", "item": "Standing desks", "qty": 6, "quotes": []}]}"#;
pub fn automate(input:&Value)->Result<Value,String>{
 let reqs=input.get("requests").map(|v|v.as_arr()).unwrap_or_default();
 if reqs.is_empty(){return Err("requests must be a non-empty array".into())}
 let rules=input.get("rules").cloned().unwrap_or(Value::Null);
 let min_quotes=rules.get("minQuotes").map(|v|v.as_f64()).unwrap_or(2.0) as usize;
 let max_lead=rules.get("maxLeadDays").map(|v|v.as_f64()).unwrap_or(14.0);
 let auto_below=rules.get("autoApproveBelow").map(|v|v.as_f64()).unwrap_or(2000.0);
 let mut decisions=vec![];let mut tasks=vec![];
 let (mut ready,mut blocked,mut auto,mut total,mut saved)=(0usize,0usize,0usize,0.0f64,0.0f64);
 for r in &reqs{
  let id=r.get("id").map(|v|v.as_str().to_string()).unwrap_or_default();
  let item=r.get("item").map(|v|v.as_str().to_string()).unwrap_or_default();
  if id.is_empty()||item.is_empty(){return Err("each request needs id and item".into())}
  let qty=r.get("qty").map(|v|v.as_f64()).unwrap_or(0.0);
  if qty<=0.0{return Err(format!("qty must be positive for {}",id))}
  let quotes=r.get("quotes").map(|v|v.as_arr()).unwrap_or_default();
  for q in &quotes{if q.get("unitPrice").map(|v|v.as_f64()).unwrap_or(-1.0)<0.0{return Err(format!("unitPrice must be >= 0 for {}",id))}}
  if (quotes.len() as usize)<min_quotes{
    blocked+=1;let missing=min_quotes-quotes.len();
    tasks.push(obj(vec![("request",s(&id)),("task",s("request_more_quotes")),("detail",s(&format!("{} more quote(s) for {}",missing,item)))]));
    decisions.push(obj(vec![("id",s(&id)),("item",s(&item)),("status",s("blocked_missing_quotes")),("quotes",n(quotes.len() as f64))]));
    continue;
  }
  // Score: total cost dominates, lead time breaks ties / penalizes slow quotes.
  let mut scored:Vec<(f64,Value)>=quotes.iter().map(|q|{
    let price=q.get("unitPrice").unwrap().as_f64();let lead=q.get("leadDays").map(|v|v.as_f64()).unwrap_or(0.0);
    (price*qty*(1.0+0.01*lead),q.clone())}).collect();
  scored.sort_by(|a,b|a.0.partial_cmp(&b.0).unwrap());
  let best=scored[0].1.clone();let worst_price=quotes.iter().map(|q|q.get("unitPrice").unwrap().as_f64()).fold(0.0,f64::max);
  let price=best.get("unitPrice").unwrap().as_f64();let lead=best.get("leadDays").map(|v|v.as_f64()).unwrap_or(0.0);
  let amount=price*qty;total+=amount;saved+=(worst_price-price)*qty;ready+=1;
  let mut flags=vec![];
  if lead>max_lead{flags.push(s("lead_above_limit"));tasks.push(obj(vec![("request",s(&id)),("task",s("expedite_or_renegotiate")),("detail",s(&format!("lead {}d > {}d",lead,max_lead)))]));}
  let approval=if amount<=auto_below{auto+=1;"auto_approved"}else{"needs_approval"};
  if approval=="needs_approval"{tasks.push(obj(vec![("request",s(&id)),("task",s("route_for_approval")),("detail",s(&format!("amount {:.2} above auto-approve limit {:.2}",amount,auto_below)))]));}
  tasks.push(obj(vec![("request",s(&id)),("task",s("send_purchase_order")),("detail",s(&format!("{} x {} from {}",qty,item,best.get("supplier").map(|v|v.as_str()).unwrap_or(""))))]));
  decisions.push(obj(vec![("id",s(&id)),("item",s(&item)),("status",s("ready")),("supplier",s(best.get("supplier").map(|v|v.as_str()).unwrap_or(""))),
    ("unitPrice",n(price)),("qty",n(qty)),("amount",n(amount)),("leadDays",n(lead)),("approval",s(approval)),("flags",Value::Arr(flags))]));
 }
 Ok(obj(vec![("agent",s("ara1243")),("referenceDate",s("2026-12-17")),("requests",n(reqs.len() as f64)),
  ("ready",n(ready as f64)),("blocked",n(blocked as f64)),("autoApproved",n(auto as f64)),
  ("totalAmount",n(total)),("savedVsWorstQuote",n(saved)),("decisions",Value::Arr(decisions)),("tasks",Value::Arr(tasks))]))
}
pub fn demo()->Value{automate(&parse(DEMO_JSON).unwrap()).unwrap()}
pub fn format_demo(d:&Value,lang:&str)->String{
 let (t,ready,blocked,tasks)=match lang{
  "pt"=>("ARA 1243 Assistente de Compras — demo (cotações fictícias)","prontas","bloqueadas","Tarefas geradas"),
  "es"=>("ARA 1243 Asistente de Compras — demo (cotizaciones ficticias)","listas","bloqueadas","Tareas generadas"),
  _=>("ARA 1243 Purchasing Assistant — demo (fictional quotes)","ready","blocked","Generated tasks")};
 let mut out=format!("{} (2026-12-17)\nRequests: {} · {} {} · {} {} · auto-approved {}\nTotal: {:.2} · saved vs worst quote: {:.2}\n",
  t,d.get("requests").unwrap().as_f64(),d.get("ready").unwrap().as_f64(),ready,d.get("blocked").unwrap().as_f64(),blocked,
  d.get("autoApproved").unwrap().as_f64(),d.get("totalAmount").unwrap().as_f64(),d.get("savedVsWorstQuote").unwrap().as_f64());
 for dec in d.get("decisions").unwrap().as_arr(){
  out+=&format!("  {} {} — {}",dec.get("id").unwrap().as_str(),dec.get("item").unwrap().as_str(),dec.get("status").unwrap().as_str());
  if let Some(sup)=dec.get("supplier"){out+=&format!(" · {} · {:.2}",sup.as_str(),dec.get("amount").unwrap().as_f64());}
  out+="\n";}
 out+=&format!("{}:\n",tasks);
 for task in d.get("tasks").unwrap().as_arr(){
  out+=&format!("  [{}] {} — {}\n",task.get("request").unwrap().as_str(),task.get("task").unwrap().as_str(),task.get("detail").unwrap().as_str());}
 out.trim_end().to_string()
}

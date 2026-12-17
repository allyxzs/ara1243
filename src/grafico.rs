
use crate::json::Value;
pub fn grafico(d:&Value)->String{
 let req=d.get("requests").unwrap().as_f64().max(1.0);
 let bars=[("Ready %",d.get("ready").unwrap().as_f64()/req*100.0),
  ("Blocked %",d.get("blocked").unwrap().as_f64()/req*100.0),
  ("Auto-approved %",d.get("autoApproved").unwrap().as_f64()/req*100.0),
  ("Tasks",d.get("tasks").unwrap().as_arr().len() as f64*10.0)];
 let mut rows=String::new();
 for (i,(label,v)) in bars.iter().enumerate(){let y=70+i*52;let w=(v.min(100.0)*5.2) as i64;
  let color=if i%2==0{"#e879f9"}else{"#fb7185"};
  rows+=&format!("<text x=\"40\" y=\"{}\" fill=\"#fbe7ff\" font-family=\"sans-serif\" font-size=\"15\">{}</text><rect x=\"40\" y=\"{}\" width=\"520\" height=\"16\" rx=\"8\" fill=\"#ffffff22\"/><rect x=\"40\" y=\"{}\" width=\"{}\" height=\"16\" rx=\"8\" fill=\"{}\"/><text x=\"575\" y=\"{}\" fill=\"#fbe7ff\" font-family=\"sans-serif\" font-size=\"15\">{:.0}</text>\n",y+16,label,y+24,y+24,w,color,y+38,v);}
 format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 640 360\"><rect width=\"640\" height=\"360\" rx=\"24\" fill=\"#1d0718\"/><text x=\"40\" y=\"42\" fill=\"#fdf0ff\" font-family=\"sans-serif\" font-size=\"22\" font-weight=\"bold\">ARA 1243 · Quote automation</text>\n{}</svg>\n",rows)
}

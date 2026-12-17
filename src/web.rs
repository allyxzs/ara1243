pub const I18N_JSON:&str=r#"{"en": {"title": "ARA 1243 · Purchasing Assistant", "subtitle": "Automates repetitive purchasing work — compares quotes, picks the best value, routes approvals and generates the task list, locally.", "heroTitle": "Quote pipeline", "heroText": "Request → quotes → best value → approval → purchase order. Blocked requests become tasks, not surprises.", "step1": "Request", "step2": "Quotes", "step3": "Best value", "step4": "Approval", "step5": "Purchase order", "inputTitle": "Automate requests", "inputHelp": "Paste purchase requests with supplier quotes as JSON. Nothing leaves this machine and nothing is sent anywhere.", "minQuotesLabel": "Minimum quotes", "maxLeadLabel": "Max lead time (days)", "jsonLabel": "Requests & quotes (JSON)", "runBtn": "Automate", "demoBtn": "Run demo", "sampleNote": "Sample data is fictional and deterministic (2026-12-17).", "resultTitle": "Decisions & tasks", "emptyResult": "Run the demo or automate your requests.", "error": "Could not automate", "decisions": "Decisions", "tasks": "Generated tasks", "ready": "Ready", "blocked": "Blocked", "privacy": "Local & private — no external network", "disclaimer": "Automation proposes; a person decides. Not financial advice: verify quotes, taxes, contract terms and supplier legitimacy before ordering."}, "pt": {"title": "ARA 1243 · Assistente de Compras", "subtitle": "Automatiza tarefas repetitivas de compras — compara cotações, escolhe o melhor valor, roteia aprovações e gera a lista de tarefas, localmente.", "heroTitle": "Esteira de cotações", "heroText": "Pedido → cotações → melhor valor → aprovação → ordem de compra. Pedido bloqueado vira tarefa, não surpresa.", "step1": "Pedido", "step2": "Cotações", "step3": "Melhor valor", "step4": "Aprovação", "step5": "Ordem de compra", "inputTitle": "Automatize pedidos", "inputHelp": "Cole pedidos de compra com cotações em JSON. Nada sai desta máquina e nada é enviado a lugar nenhum.", "minQuotesLabel": "Cotações mínimas", "maxLeadLabel": "Prazo máximo (dias)", "jsonLabel": "Pedidos e cotações (JSON)", "runBtn": "Automatizar", "demoBtn": "Rodar demo", "sampleNote": "Dados de exemplo fictícios e determinísticos (2026-12-17).", "resultTitle": "Decisões e tarefas", "emptyResult": "Rode a demo ou automatize seus pedidos.", "error": "Não foi possível automatizar", "decisions": "Decisões", "tasks": "Tarefas geradas", "ready": "Prontas", "blocked": "Bloqueadas", "privacy": "Local e privado — sem rede externa", "disclaimer": "A automação propõe; uma pessoa decide. Não é aconselhamento financeiro: verifique cotações, impostos, contratos e a legitimidade do fornecedor antes de pedir."}, "es": {"title": "ARA 1243 · Asistente de Compras", "subtitle": "Automatiza tareas repetitivas de compras — compara cotizaciones, elige el mejor valor, deriva aprobaciones y genera la lista de tareas, localmente.", "heroTitle": "Línea de cotizaciones", "heroText": "Pedido → cotizaciones → mejor valor → aprobación → orden de compra. Un pedido bloqueado se convierte en tarea, no en sorpresa.", "step1": "Pedido", "step2": "Cotizaciones", "step3": "Mejor valor", "step4": "Aprobación", "step5": "Orden de compra", "inputTitle": "Automatiza pedidos", "inputHelp": "Pega pedidos de compra con cotizaciones en JSON. Nada sale de esta máquina y nada se envía a ningún sitio.", "minQuotesLabel": "Cotizaciones mínimas", "maxLeadLabel": "Plazo máximo (días)", "jsonLabel": "Pedidos y cotizaciones (JSON)", "runBtn": "Automatizar", "demoBtn": "Ejecutar demo", "sampleNote": "Datos de ejemplo ficticios y deterministas (2026-12-17).", "resultTitle": "Decisiones y tareas", "emptyResult": "Ejecuta la demo o automatiza tus pedidos.", "error": "No se pudo automatizar", "decisions": "Decisiones", "tasks": "Tareas generadas", "ready": "Listas", "blocked": "Bloqueadas", "privacy": "Local y privado — sin red externa", "disclaimer": "La automatización propone; una persona decide. No es asesoramiento financiero: verifica cotizaciones, impuestos, contratos y la legitimidad del proveedor antes de pedir."}}"#;
pub const PAGINA:&str=r#"<!DOCTYPE html>
<html lang="en">
<head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 1243 · Purchasing Assistant</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,Segoe UI,Roboto,sans-serif;background:#1d0718;color:#fdf0ff;min-height:100vh}
body::before{content:"";position:fixed;inset:0;background:radial-gradient(700px 420px at 15% -5%,rgba(217,70,239,.32),transparent 60%),radial-gradient(650px 420px at 95% 10%,rgba(251,113,133,.22),transparent 60%);pointer-events:none}
.wrap{position:relative;max-width:1180px;margin:0 auto;padding:22px 18px 44px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.brand{display:flex;gap:14px;align-items:center;min-width:min(100%,420px)}
.logo{width:58px;height:58px;border-radius:18px;background:linear-gradient(135deg,#e879f9,#fb7185);display:grid;place-items:center;font-weight:900;color:#101018;font-size:20px;box-shadow:0 10px 30px rgba(217,70,239,.32)}
h1{font-size:clamp(24px,4vw,40px);margin:0;line-height:1.05}.sub{opacity:.82;margin:6px 0 0;max-width:720px}
.langs{display:flex;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);padding:5px;border-radius:999px;backdrop-filter:blur(12px)}
.langs button{border:0;border-radius:999px;padding:8px 14px;background:transparent;color:inherit;cursor:pointer;font-weight:800}
.langs button.on{background:linear-gradient(135deg,#e879f9,#fb7185);color:#101018}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,320px),1fr));gap:16px;margin-top:20px}
.card{background:rgba(232,121,249,.09);border:1px solid rgba(255,255,255,.14);border-radius:24px;padding:20px;backdrop-filter:blur(14px);box-shadow:0 18px 44px rgba(0,0,0,.28)}
.card h2{margin:0 0 10px;font-size:18px}.big{font-size:clamp(38px,6vw,64px);font-weight:900;line-height:1;color:#e879f9}
.pill{display:inline-block;padding:5px 11px;border-radius:999px;background:rgba(255,255,255,.1);border:1px solid rgba(255,255,255,.16);font-size:13px;margin:3px 4px 3px 0}
textarea{width:100%;min-height:230px;border-radius:16px;border:1px solid rgba(255,255,255,.18);background:rgba(0,0,0,.28);color:inherit;padding:12px;font-family:ui-monospace,Menlo,monospace;font-size:13px}
label{font-weight:700;display:block;margin:12px 0 6px}input[type=range]{width:100%;accent-color:#e879f9}
input[type=number],select{width:100%;padding:10px;border-radius:12px;border:1px solid rgba(255,255,255,.18);background:rgba(0,0,0,.28);color:inherit}
.btns{display:flex;flex-wrap:wrap;gap:10px;margin-top:16px}
.btn{border:0;border-radius:999px;padding:12px 20px;font-weight:900;cursor:pointer;background:linear-gradient(135deg,#e879f9,#fb7185);color:#101018}
.btn.ghost{background:rgba(255,255,255,.1);color:inherit;border:1px solid rgba(255,255,255,.2)}
.bar{height:14px;border-radius:999px;background:rgba(255,255,255,.1);overflow:hidden;margin:7px 0 14px}.bar i{display:block;height:100%;background:linear-gradient(90deg,#e879f9,#fb7185);border-radius:999px}
.row{display:flex;flex-wrap:wrap;justify-content:space-between;gap:8px}.muted{opacity:.78}.finding{border-left:4px solid #e879f9;padding:9px 12px;background:rgba(255,255,255,.06);border-radius:0 14px 14px 0;margin:9px 0}
table{width:100%;border-collapse:collapse;font-size:14px}td,th{padding:8px;border-bottom:1px solid rgba(255,255,255,.12);text-align:left;overflow-wrap:anywhere}
pre{white-space:pre-wrap;overflow-wrap:anywhere;background:rgba(0,0,0,.3);padding:14px;border-radius:16px;max-height:420px;overflow:auto}
footer{margin-top:20px;opacity:.8;font-size:14px}.steps{display:flex;flex-wrap:wrap;gap:8px;align-items:center}.step{padding:10px 13px;border-radius:16px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.15);font-weight:800}.arrow{color:#e879f9;font-weight:900}
@media(max-width:560px){.wrap{padding:16px 12px 34px}.card{padding:16px;border-radius:20px}}
</style></head>
<body><div class="wrap pipeline-magenta">
<header><div class="brand"><div class="logo">1243</div><div><h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p></div></div>
<nav class="langs" aria-label="Language / Idioma"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<section class="card" style="margin-top:20px"><h2 data-i18n="heroTitle"></h2><p class="muted" data-i18n="heroText"></p><div class="steps"><span class="step" data-i18n="step1"></span><span class="arrow">→</span><span class="step" data-i18n="step2"></span><span class="arrow">→</span><span class="step" data-i18n="step3"></span><span class="arrow">→</span><span class="step" data-i18n="step4"></span><span class="arrow">→</span><span class="step" data-i18n="step5"></span></div></section>
<div class="grid">
<section class="card"><h2 data-i18n="inputTitle"></h2><p class="muted" data-i18n="inputHelp"></p>
<label data-i18n="minQuotesLabel"></label><input type="number" id="minQuotes" value="2" min="1"><label data-i18n="maxLeadLabel"></label><input type="number" id="maxLead" value="14" min="1">
<label data-i18n="jsonLabel"></label><textarea id="input" spellcheck="false"></textarea>
<div class="btns"><button class="btn" id="run" data-i18n="runBtn"></button><button class="btn ghost" id="demo" data-i18n="demoBtn"></button></div>
<p class="muted" data-i18n="sampleNote"></p></section>
<section class="card"><h2 data-i18n="resultTitle"></h2><div id="result"><p class="muted" data-i18n="emptyResult"></p></div></section>
</div>
<footer><span data-i18n="disclaimer"></span><br><span class="pill">127.0.0.1:12430</span><span class="pill" data-i18n="privacy"></span></footer>
</div>
<script>
var I18N={
 "en": {
  "title": "ARA 1243 · Purchasing Assistant",
  "subtitle": "Automates repetitive purchasing work — compares quotes, picks the best value, routes approvals and generates the task list, locally.",
  "heroTitle": "Quote pipeline",
  "heroText": "Request → quotes → best value → approval → purchase order. Blocked requests become tasks, not surprises.",
  "step1": "Request",
  "step2": "Quotes",
  "step3": "Best value",
  "step4": "Approval",
  "step5": "Purchase order",
  "inputTitle": "Automate requests",
  "inputHelp": "Paste purchase requests with supplier quotes as JSON. Nothing leaves this machine and nothing is sent anywhere.",
  "minQuotesLabel": "Minimum quotes",
  "maxLeadLabel": "Max lead time (days)",
  "jsonLabel": "Requests & quotes (JSON)",
  "runBtn": "Automate",
  "demoBtn": "Run demo",
  "sampleNote": "Sample data is fictional and deterministic (2026-12-17).",
  "resultTitle": "Decisions & tasks",
  "emptyResult": "Run the demo or automate your requests.",
  "error": "Could not automate",
  "decisions": "Decisions",
  "tasks": "Generated tasks",
  "ready": "Ready",
  "blocked": "Blocked",
  "privacy": "Local & private — no external network",
  "disclaimer": "Automation proposes; a person decides. Not financial advice: verify quotes, taxes, contract terms and supplier legitimacy before ordering."
 },
 "pt": {
  "title": "ARA 1243 · Assistente de Compras",
  "subtitle": "Automatiza tarefas repetitivas de compras — compara cotações, escolhe o melhor valor, roteia aprovações e gera a lista de tarefas, localmente.",
  "heroTitle": "Esteira de cotações",
  "heroText": "Pedido → cotações → melhor valor → aprovação → ordem de compra. Pedido bloqueado vira tarefa, não surpresa.",
  "step1": "Pedido",
  "step2": "Cotações",
  "step3": "Melhor valor",
  "step4": "Aprovação",
  "step5": "Ordem de compra",
  "inputTitle": "Automatize pedidos",
  "inputHelp": "Cole pedidos de compra com cotações em JSON. Nada sai desta máquina e nada é enviado a lugar nenhum.",
  "minQuotesLabel": "Cotações mínimas",
  "maxLeadLabel": "Prazo máximo (dias)",
  "jsonLabel": "Pedidos e cotações (JSON)",
  "runBtn": "Automatizar",
  "demoBtn": "Rodar demo",
  "sampleNote": "Dados de exemplo fictícios e determinísticos (2026-12-17).",
  "resultTitle": "Decisões e tarefas",
  "emptyResult": "Rode a demo ou automatize seus pedidos.",
  "error": "Não foi possível automatizar",
  "decisions": "Decisões",
  "tasks": "Tarefas geradas",
  "ready": "Prontas",
  "blocked": "Bloqueadas",
  "privacy": "Local e privado — sem rede externa",
  "disclaimer": "A automação propõe; uma pessoa decide. Não é aconselhamento financeiro: verifique cotações, impostos, contratos e a legitimidade do fornecedor antes de pedir."
 },
 "es": {
  "title": "ARA 1243 · Asistente de Compras",
  "subtitle": "Automatiza tareas repetitivas de compras — compara cotizaciones, elige el mejor valor, deriva aprobaciones y genera la lista de tareas, localmente.",
  "heroTitle": "Línea de cotizaciones",
  "heroText": "Pedido → cotizaciones → mejor valor → aprobación → orden de compra. Un pedido bloqueado se convierte en tarea, no en sorpresa.",
  "step1": "Pedido",
  "step2": "Cotizaciones",
  "step3": "Mejor valor",
  "step4": "Aprobación",
  "step5": "Orden de compra",
  "inputTitle": "Automatiza pedidos",
  "inputHelp": "Pega pedidos de compra con cotizaciones en JSON. Nada sale de esta máquina y nada se envía a ningún sitio.",
  "minQuotesLabel": "Cotizaciones mínimas",
  "maxLeadLabel": "Plazo máximo (días)",
  "jsonLabel": "Pedidos y cotizaciones (JSON)",
  "runBtn": "Automatizar",
  "demoBtn": "Ejecutar demo",
  "sampleNote": "Datos de ejemplo ficticios y deterministas (2026-12-17).",
  "resultTitle": "Decisiones y tareas",
  "emptyResult": "Ejecuta la demo o automatiza tus pedidos.",
  "error": "No se pudo automatizar",
  "decisions": "Decisiones",
  "tasks": "Tareas generadas",
  "ready": "Listas",
  "blocked": "Bloqueadas",
  "privacy": "Local y privado — sin red externa",
  "disclaimer": "La automatización propone; una persona decide. No es asesoramiento financiero: verifica cotizaciones, impuestos, contratos y la legitimidad del proveedor antes de pedir."
 }
};
var SAMPLE={
 "rules": {
  "minQuotes": 2,
  "maxLeadDays": 14,
  "autoApproveBelow": 2000
 },
 "requests": [
  {
   "id": "REQ-1",
   "item": "Laptop stands",
   "qty": 20,
   "quotes": [
    {
     "supplier": "Alpha",
     "unitPrice": 85,
     "leadDays": 7
    },
    {
     "supplier": "Beta",
     "unitPrice": 79,
     "leadDays": 12
    },
    {
     "supplier": "Gamma",
     "unitPrice": 92,
     "leadDays": 5
    }
   ]
  },
  {
   "id": "REQ-2",
   "item": "Office chairs",
   "qty": 10,
   "quotes": [
    {
     "supplier": "Beta",
     "unitPrice": 240,
     "leadDays": 20
    }
   ]
  },
  {
   "id": "REQ-3",
   "item": "Monitors 27in",
   "qty": 15,
   "quotes": [
    {
     "supplier": "Alpha",
     "unitPrice": 210,
     "leadDays": 9
    },
    {
     "supplier": "Delta",
     "unitPrice": 205,
     "leadDays": 16
    }
   ]
  },
  {
   "id": "REQ-4",
   "item": "Cables USB-C",
   "qty": 100,
   "quotes": [
    {
     "supplier": "Gamma",
     "unitPrice": 6,
     "leadDays": 4
    },
    {
     "supplier": "Alpha",
     "unitPrice": 7,
     "leadDays": 6
    }
   ]
  },
  {
   "id": "REQ-5",
   "item": "Standing desks",
   "qty": 6,
   "quotes": []
  }
 ]
};
var lang=localStorage.getItem("ara1243-lang")||"en";
if(!I18N[lang])lang="en";
function t(k){return (I18N[lang]&&I18N[lang][k])||I18N.en[k]||k;}
function esc(s){return String(s).replace(/&/g,"&amp;").replace(/</g,"&lt;");}
function applyLang(next){lang=I18N[next]?next:"en";localStorage.setItem("ara1243-lang",lang);document.documentElement.lang=lang==="pt"?"pt-BR":lang;document.title=t("title");
 document.querySelectorAll("[data-i18n]").forEach(function(el){el.textContent=t(el.getAttribute("data-i18n"));});
 document.querySelectorAll("[data-lang]").forEach(function(b){b.classList.toggle("on",b.getAttribute("data-lang")===lang);});
 if(window.__last)render(window.__last);}
document.querySelectorAll("[data-lang]").forEach(function(b){b.addEventListener("click",function(){applyLang(b.getAttribute("data-lang"));});});
document.getElementById("input").value=JSON.stringify(SAMPLE,null,1);
function payload(){var p=JSON.parse(document.getElementById("input").value);p.rules=p.rules||{};p.rules.minQuotes=Number(document.getElementById("minQuotes").value);p.rules.maxLeadDays=Number(document.getElementById("maxLead").value); return p;}
function showError(e){document.getElementById("result").innerHTML='<div class="finding">'+esc(t("error"))+": "+esc(e.message||e)+"</div>";}
function runDemo(){fetch("/api/demo").then(function(r){return r.json();}).then(function(d){window.__last=d;render(d);}).catch(showError);}
function runMain(){var p;try{p=payload();}catch(e){showError(e);return;}
 fetch("/api/automate",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(p)}).then(function(r){return r.json();}).then(function(d){if(d.error)throw new Error(d.error);window.__last=d;render(d);}).catch(showError);}
document.getElementById("demo").addEventListener("click",runDemo);
document.getElementById("run").addEventListener("click",runMain);

function render(d){
 var h='<div class="big">'+d.ready+'/'+d.requests+'</div><p><span class="pill">'+esc(t("ready"))+': '+d.ready+'</span><span class="pill">'+esc(t("blocked"))+': '+d.blocked+'</span></p>';
 h+='<h3>'+esc(t("decisions"))+'</h3>'+d.decisions.map(function(x){return '<div class="finding"><b>'+esc(x.id)+' · '+esc(x.item)+'</b><br><span class="muted">'+esc(x.status)+(x.supplier?' · '+esc(x.supplier)+' · '+x.amount:'')+'</span></div>';}).join("");
 h+='<h3>'+esc(t("tasks"))+'</h3>'+d.tasks.map(function(x){return '<div class="finding">☐ <b>'+esc(x.request)+'</b> '+esc(x.task)+'<br><span class="muted">'+esc(x.detail)+'</span></div>';}).join("");
 document.getElementById("result").innerHTML=h;
}

applyLang(lang);runDemo();
</script></body></html>
"#;

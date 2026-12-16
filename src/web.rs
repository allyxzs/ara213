//! UI: preto com vermelho neon pontual, fila de casos à esquerda e
//! balança de severidade que inclina conforme o caso selecionado.

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 213 · Moderação Justa</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:Inter,system-ui,sans-serif;color:#f5f5f7;
background:radial-gradient(900px 500px at 85% -10%,#3d0a12 0,transparent 60%),#070708;min-height:100vh}
header{display:flex;align-items:center;gap:14px;padding:22px 30px 6px;flex-wrap:wrap}
h1{font-size:30px;margin:0;letter-spacing:-.5px}h1 span{color:#ff3355}
.sub{color:#9aa0ab;width:100%;margin:2px 0 0}
nav{display:flex;gap:8px;margin-left:auto}
nav button{background:#ffffff10;border:1px solid #ffffff22;color:#e8e8ec;border-radius:999px;
padding:8px 18px;font:inherit;cursor:pointer}nav button.ativo{background:#ff2244;border-color:#ff2244;
color:#fff;box-shadow:0 0 22px #ff224466}
main{display:grid;grid-template-columns:400px 1fr;gap:18px;padding:18px 30px 34px;max-width:1280px;margin:auto}
@media(max-width:880px){main{grid-template-columns:1fr}}
.cartao{background:linear-gradient(160deg,#ffffff12,#ffffff05);border:1px solid #ffffff1c;
border-radius:22px;padding:20px;backdrop-filter:blur(8px)}
.caso{border:1px solid #ffffff14;border-radius:16px;padding:13px 15px;margin:10px 0;cursor:pointer;
background:#0e0e10;transition:.15s}.caso:hover{border-color:#ff335588}
.caso.sel{border-color:#ff2244;box-shadow:0 0 18px #ff224433}
.caso b{font-size:15px}.pts{float:right;font-size:24px;font-weight:800}
.chip{display:inline-block;border-radius:999px;padding:2px 11px;font-size:12px;font-weight:700}
.arquivar{background:#5b647233;color:#c3c9d4}.advertencia{background:#ffb02026;color:#ffb020}
.suspensao{background:#ff5a3c26;color:#ff7a5c}.escalonar{background:#ff224433;color:#ff5566}
.meta{color:#9aa0ab;font-size:13px;margin-top:4px}
.grande{font-size:84px;font-weight:850;line-height:1;letter-spacing:-3px}
.grande small{font-size:20px;color:#9aa0ab;letter-spacing:0}
.balanca{display:flex;justify-content:center;padding:6px 0}
#braco{transition:transform .6s cubic-bezier(.3,1.4,.4,1);transform-origin:200px 62px}
.conta{color:#c9ced8;font-size:14px;line-height:1.7}
.aviso{border:1px solid #ff224455;background:#ff22440f;border-radius:14px;padding:12px 15px;
color:#ffb3bc;font-size:14px}
textarea{width:100%;min-height:110px;background:#0b0b0d;color:#e8e8ec;border:1px solid #ffffff22;
border-radius:14px;padding:12px;font:12px ui-monospace,monospace}
button.acao{background:#ff2244;color:#fff;border:0;border-radius:999px;padding:11px 24px;
font:inherit;font-weight:700;cursor:pointer;box-shadow:0 0 24px #ff224455}
</style></head><body>
<header><h1>ARA 213 · Moderação <span>Justa</span></h1>
<nav id="filtros"></nav>
<p class="sub" id="sub">regras, conflitos e segurança em comunidades — triagem explicável, decisão sempre humana · 127.0.0.1:2130</p></header>
<main>
<section class="cartao"><h2 style="margin:0">Fila de casos</h2>
<p class="meta">Ordenada por pontuação. Clique num caso para pesar na balança.</p>
<div id="fila"></div></section>
<section>
<div class="cartao">
<div style="display:flex;justify-content:space-between;align-items:start;gap:16px;flex-wrap:wrap">
<div><div class="meta" id="sel-meta">caso selecionado</div>
<div class="grande"><span id="sel-pts">–</span><small> / 100 pts</small></div>
<span class="chip escalonar" id="sel-faixa">–</span></div>
<div class="balanca"><svg width="400" height="190" viewBox="0 0 400 190" aria-label="Balança de severidade">
<line x1="200" y1="30" x2="200" y2="150" stroke="#8a8f99" stroke-width="6" stroke-linecap="round"/>
<polygon points="160,168 240,168 200,148" fill="#2a2a2e" stroke="#ff3355"/>
<circle cx="200" cy="62" r="10" fill="#ff2244"/>
<g id="braco"><line x1="55" y1="62" x2="345" y2="62" stroke="#e8e8ec" stroke-width="5" stroke-linecap="round"/>
<g stroke="#9aa0ab" stroke-width="2"><line x1="55" y1="62" x2="30" y2="112"/><line x1="55" y1="62" x2="80" y2="112"/>
<line x1="345" y1="62" x2="320" y2="112"/><line x1="345" y1="62" x2="370" y2="112"/></g>
<path d="M18 112 Q55 140 92 112 Z" fill="#232327" stroke="#ffb020" stroke-width="2"/>
<path d="M308 112 Q345 140 382 112 Z" fill="#232327" stroke="#ff2244" stroke-width="2"/>
<text x="55" y="104" fill="#ffb020" font-size="13" text-anchor="middle" font-weight="bold">contexto</text>
<text x="345" y="104" fill="#ff5566" font-size="13" text-anchor="middle" font-weight="bold">severidade</text></g>
</svg></div></div>
<p id="sel-desc" style="font-size:17px"></p>
<p class="conta" id="sel-conta"></p>
<p><b>Sugestão:</b> <span id="sel-sug"></span> · <span class="meta" id="sel-prazo"></span></p>
<div class="aviso">⚖️ Ressalva: a pontuação é uma sugestão explicável de triagem. Nenhuma sanção é automática — a decisão final é sempre de uma pessoa moderadora, com direito a contexto e recurso.</div>
</div>
<div class="cartao" style="margin-top:18px"><h2 style="margin-top:0">Triar seus casos</h2>
<p class="meta">Cole um JSON com <code>comunidade</code>, <code>regras</code> (severidade 1–5) e <code>casos</code>. Tudo local; segredos na descrição são mascarados.</p>
<textarea id="entrada" aria-label="JSON de regras e casos"></textarea>
<p><button class="acao" id="triar">Pesar na balança</button> <span class="meta" id="erro"></span></p></div>
</section></main>
<script>
let dados=null,filtro='todas',sel=null;
const esc=s=>String(s).replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]));
function selecionar(t){sel=t;
 document.querySelectorAll('.caso').forEach(e=>e.classList.toggle('sel',e.dataset.id===t.id));
 document.getElementById('sel-pts').textContent=t.pontuacao;
 const f=document.getElementById('sel-faixa');f.textContent=t.faixa;f.className='chip '+t.faixa;
 document.getElementById('sel-meta').textContent=t.id+' · '+t.autor+' · '+t.regra_titulo+' ('+t.regra+')';
 document.getElementById('sel-desc').textContent=t.descricao;
 document.getElementById('sel-conta').innerHTML='A conta, parcela a parcela:<br>'+t.parcelas.map(esc).join('<br>');
 document.getElementById('sel-sug').textContent=t.sugestao;
 document.getElementById('sel-prazo').textContent='prazo sugerido: '+t.prazo_horas+'h';
 const ang=Math.max(-16,Math.min(16,(t.pontuacao-50)/50*16));
 document.getElementById('braco').style.transform='rotate('+ang+'deg)';}
function desenhar(){
 const lista=dados.fila.filter(t=>filtro==='todas'||t.faixa===filtro);
 document.getElementById('fila').innerHTML=lista.map(t=>
  '<div class="caso" data-id="'+esc(t.id)+'"><span class="pts">'+t.pontuacao+'</span><b>'+esc(t.id)+' · '+esc(t.autor)+'</b>'+
  '<div class="meta">'+esc(t.regra_titulo)+'</div><span class="chip '+t.faixa+'">'+t.faixa+'</span>'+
  '<div class="meta">'+esc(t.descricao)+'</div></div>').join('')||'<p class="meta">Nenhum caso nesta faixa.</p>';
 document.querySelectorAll('.caso').forEach(e=>e.onclick=()=>selecionar(dados.fila.find(t=>t.id===e.dataset.id)));
 if(lista.length) selecionar(lista[0]);}
function mostrar(d){dados=d;
 document.getElementById('sub').textContent=d.comunidade+' · '+d.total_casos+' caso(s) · triagem explicável, decisão sempre humana · 127.0.0.1:2130';
 const faixas=['todas',...d.por_faixa.map(p=>p.faixa)];
 document.getElementById('filtros').innerHTML=faixas.map(f=>
  '<button data-f="'+f+'" class="'+(f===filtro?'ativo':'')+'">'+f+'</button>').join('');
 document.querySelectorAll('#filtros button').forEach(b=>b.onclick=()=>{filtro=b.dataset.f;mostrar(dados)});
 desenhar();}
fetch('/api/demo').then(r=>r.json()).then(mostrar);
document.getElementById('triar').onclick=async()=>{
 const r=await fetch('/api/triar',{method:'POST',body:document.getElementById('entrada').value});
 const d=await r.json();
 document.getElementById('erro').textContent=d.erro?('⚠️ '+d.erro):'';
 if(!d.erro){filtro='todas';mostrar(d);}};
</script></body></html>
"##;

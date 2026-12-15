//! UI-objeto do ARA 540: jornal impresso dobrado, com manchetes,
//! colunas, dobra central e a pilha de textos do leitor ao lado.
//! HTML/CSS/JS inline, sem CDN nem fonte externa.

pub const HTML: &str = r#"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 540 — Curador de Notícias · o jornal dobrado</title>
<style>
*{box-sizing:border-box}body{margin:0;background:#3d3830;
background-image:radial-gradient(800px 420px at 50% -60px,#5a5344,#3d3830 75%);
font-family:Georgia,"Times New Roman",serif;color:#1d1a14}
.banca{max-width:1100px;margin:0 auto;padding:26px 16px 60px}
.jornal{background:#f7f1de;border-radius:3px;padding:30px 38px 34px;position:relative;
box-shadow:0 24px 60px #000c;transform:rotate(-.3deg)}
.jornal::before{content:"";position:absolute;top:0;bottom:0;left:50%;width:56px;
transform:translateX(-50%);pointer-events:none;
background:linear-gradient(90deg,transparent,#00000014 42%,#00000026 50%,#ffffff55 58%,transparent)}
.cabecalho{text-align:center;border-bottom:4px double #1d1a14;padding-bottom:12px}
.edicao{display:flex;justify-content:space-between;font-size:12px;letter-spacing:1px;
text-transform:uppercase;color:#5a5344}
h1{font-size:52px;margin:6px 0 2px;letter-spacing:1px}
.slogan{font-style:italic;color:#5a5344;margin:0}
.aviso{border:1px solid #8c2f1b;color:#8c2f1b;padding:8px 12px;font-size:13.5px;
margin:16px 0;background:#8c2f1b0d;text-align:center}
.manchete{font-size:30px;line-height:1.15;margin:18px 0 6px}
.linha-fina{font-size:13px;text-transform:uppercase;letter-spacing:1px;color:#8c2f1b}
.colunas{columns:2;column-gap:36px;column-rule:1px solid #cbbfa0;margin-top:14px}
@media(max-width:760px){.colunas{columns:1}h1{font-size:36px}.manchete{font-size:24px}}
.materia{break-inside:avoid;margin-bottom:20px}
.materia h3{font-size:19px;margin:0 0 4px;line-height:1.2}
.materia .meta{font-size:12px;color:#5a5344;text-transform:uppercase;letter-spacing:.5px}
.materia p{margin:6px 0;font-size:15px;line-height:1.55;text-align:justify}
.materia p:first-of-type::first-letter{font-size:30px;font-weight:bold;float:left;
line-height:.9;padding-right:5px;color:#8c2f1b}
.pontos{display:inline-block;border:1.5px solid #1d1a14;border-radius:50%;width:44px;height:44px;
line-height:1.05;text-align:center;font-size:13px;font-weight:bold;padding-top:7px;float:right;margin-left:10px}
.motivos{font-size:12px;color:#5a5344;font-style:italic}
.descartadas{border-top:2px solid #1d1a14;margin-top:8px;padding-top:10px}
.descartadas h2{font-size:17px;margin:0 0 6px}
.descartadas li{font-size:13.5px;margin:3px 0;color:#4a4436}
.mesa{margin-top:24px;background:#2c2822;color:#f7f1de;border-radius:10px;padding:20px 22px}
.mesa h2{margin:0 0 6px;font-size:19px}
.mesa p{font-size:13.5px;color:#d8cfb8;line-height:1.5}
.mesa label{font-size:13px;display:block;margin:12px 0 4px}
.mesa input,.mesa textarea{width:100%;background:#f7f1de;color:#1d1a14;border:0;border-radius:6px;
padding:10px;font-family:"Courier New",monospace;font-size:12.5px}
.mesa textarea{min-height:190px}
button{background:#8c2f1b;color:#f7f1de;border:0;border-radius:6px;padding:11px 18px;
font-family:Georgia,serif;font-size:15px;cursor:pointer;margin-top:12px}
button.secundario{background:#5a5344}
#erro{color:#ffb59d;font-size:13.5px;min-height:18px}
.rodape{text-align:center;color:#d8cfb8;font-size:12.5px;margin-top:18px}
</style></head><body><div class="banca">
<article class="jornal">
<header class="cabecalho">
<div class="edicao"><span>ARA 540</span><span>edição local · só nesta máquina</span><span>127.0.0.1:5400</span></div>
<h1>O Briefing Sem Ruído</h1>
<p class="slogan">Curador de Notícias — o jornal que você mesmo abastece.</p>
</header>
<p class="aviso">Nada aqui é buscado na internet: o curador trabalha só com os
textos locais que você colar ou fornecer em arquivo. Sem dados ao vivo, sem IA —
pontuação transparente, mostrada em cada matéria.</p>
<div id="conteudo"></div>
</article>
<section class="mesa">
<h2>🗞️ Mesa do editor</h2>
<p>Cole seus textos no formato local (blocos separados por <code>---</code>, com
<code>titulo:</code>, <code>fonte:</code>, <code>data:</code>, <code>tema:</code> e
<code>texto:</code>) e diga o que interessa. O jornal se remonta na hora.</p>
<label for="interesses">Palavras de interesse (separadas por vírgula)</label>
<input id="interesses" value="rio, parque, café, biblioteca, água">
<label for="textos">Textos locais</label>
<textarea id="textos" aria-label="Textos locais para curadoria"></textarea>
<div id="erro"></div>
<button id="curar">Montar o briefing</button>
<button id="restaurar" class="secundario">Voltar à edição demo</button>
</section>
<p class="rodape">ARA 540 roda só em 127.0.0.1:5400 · nenhum texto sai desta máquina.</p>
</div>
<script>
const $=id=>document.getElementById(id);
function esc(s){return s.replace(/[&<>"]/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;"}[c]))}
function desenhar(b){
 const [primeira,...resto]=b.selecionados;
 let html="";
 if(primeira){
  html+=`<div class="linha-fina">Manchete do briefing · ${esc(primeira.tema)} · ${esc(primeira.fonte)}</div>
  <h2 class="manchete">${esc(primeira.titulo)}</h2>
  <p style="font-size:16px;line-height:1.6">${esc(primeira.resumo)}</p>
  <p class="motivos">${primeira.pontos.toFixed(1)} pts — ${primeira.motivos.map(esc).join(" · ")}</p>`;
 }
 html+=`<div class="colunas">`+resto.map(m=>`<section class="materia">
  <span class="pontos">${m.pontos.toFixed(1)}<br>pts</span>
  <div class="meta">${esc(m.tema)} · ${esc(m.fonte)} · ${esc(m.data)} · ${m.minutos_leitura} min</div>
  <h3>${esc(m.titulo)}</h3><p>${esc(m.resumo)}</p>
  <p class="motivos">${m.motivos.map(esc).join(" · ")}</p></section>`).join("")+`</div>`;
 html+=`<section class="descartadas"><h2>Fora do jornal (${b.descartados.length} de ${b.total_recebidos})</h2>
 <ul>${b.descartados.map(d=>`<li><s>${esc(d.titulo)}</s> — ${esc(d.motivo)}</li>`).join("")}</ul>
 <p style="font-size:13px">Leitura total do briefing: <b>${b.minutos_total} min</b>.</p></section>`;
 $("conteudo").innerHTML=html;
}
async function carregarDemo(){
 const r=await (await fetch("/api/demo")).json();
 $("textos").value=r.texto; $("interesses").value=r.interesses.join(", ");
 desenhar(r.briefing); $("erro").textContent="";
}
$("curar").onclick=async()=>{
 const resp=await fetch("/api/curar",{method:"POST",headers:{"Content-Type":"application/json"},
  body:JSON.stringify({texto:$("textos").value,
   interesses:$("interesses").value.split(",").map(s=>s.trim()).filter(Boolean)})});
 const r=await resp.json();
 if(!resp.ok){$("erro").textContent="⚠ "+(r.erro||"texto inválido");return}
 $("erro").textContent=""; desenhar(r);
};
$("restaurar").onclick=carregarDemo;
carregarDemo();
</script></body></html>
"#;

pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1395 — Internet Memory Curator</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:ui-monospace,Menlo,Consolas,monospace;background:radial-gradient(900px 500px at 80% -10%,#1d4ed866,transparent),#020617;color:#dbeafe}
.wrap{max-width:1120px;margin:auto;padding:22px 16px 40px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
h1{margin:0;font-size:clamp(26px,5vw,44px);letter-spacing:.5px}h1 span{color:#38bdf8;text-shadow:0 0 18px #38bdf8}
.sub{color:#93c5fd;max-width:640px;line-height:1.5}
.lang{display:flex;gap:6px}.lang button{background:#0f172acc;color:#93c5fd;border:1px solid #1e40af;border-radius:999px;padding:8px 16px;cursor:pointer;font:inherit}
.lang button.on{background:#2563eb;color:#fff;box-shadow:0 0 16px #2563eb88}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:12px;margin:20px 0}
.stat{background:#0f172ab3;border:1px solid #1e3a8a;border-radius:18px;padding:16px;backdrop-filter:blur(8px)}
.stat b{display:block;font-size:36px;color:#7dd3fc}.stat small{color:#93c5fd;text-transform:uppercase;letter-spacing:1px}
.hero{position:relative;border:2px solid #334155;border-radius:14px;background:#0b1226;box-shadow:0 0 0 4px #111827,0 24px 60px #000c,0 0 44px #2563eb44;overflow:hidden}
.hero:before{content:"";position:absolute;inset:0;pointer-events:none;background:repeating-linear-gradient(0deg,#38bdf814 0 1px,transparent 1px 4px);z-index:3}
.chrome{display:flex;flex-wrap:wrap;gap:10px;align-items:center;background:linear-gradient(#334155,#1e293b);padding:10px 14px;border-bottom:2px solid #0f172a}
.dot{width:13px;height:13px;border-radius:50%;background:#64748b;border:1px solid #0f172a}.dot:first-child{background:#38bdf8}
.addr{flex:1;min-width:180px;background:#e2e8f0;color:#0f172a;border-radius:4px;padding:5px 10px;font-size:13px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.screen{padding:20px}.screen h2{margin:0 0 4px;color:#7dd3fc}
.wall{display:grid;grid-template-columns:repeat(auto-fit,minmax(260px,1fr));gap:14px;margin-top:16px}
.frame{background:#0f172acc;border:1px solid #2563eb;border-radius:12px;overflow:hidden}
.frame .bar{background:linear-gradient(90deg,#1e40af,#2563eb);color:#fff;padding:7px 10px;font-size:12px;display:flex;justify-content:space-between;gap:8px;flex-wrap:wrap}
.frame .body{padding:14px}.frame h3{margin:0 0 6px;font-size:17px;color:#eff6ff}
.url{color:#38bdf8;font-size:12px;word-break:break-all}.desc{color:#bfdbfe;font-size:13px;line-height:1.5}
.pills{display:flex;flex-wrap:wrap;gap:6px;margin-top:10px}.pill{border:1px solid #1d4ed8;border-radius:999px;padding:3px 10px;font-size:11px;color:#93c5fd}
.pill.score{background:#2563eb;color:#fff;font-weight:700}.card{margin-top:10px;border-left:3px solid #38bdf8;padding-left:10px;color:#93c5fd;font-size:12px;line-height:1.5}
.panel{background:#0f172ab3;border:1px solid #1e3a8a;border-radius:18px;padding:18px;margin-top:18px}
textarea{width:100%;min-height:110px;background:#020617;color:#dbeafe;border:1px solid #1e40af;border-radius:12px;padding:12px;font:inherit;font-size:13px}
.btn{background:#2563eb;color:#fff;border:0;border-radius:999px;padding:11px 22px;cursor:pointer;font:inherit;box-shadow:0 0 18px #2563eb66;margin-top:10px}
ul{line-height:1.7;color:#bfdbfe}footer{color:#64748b;font-size:12px;margin-top:22px;line-height:1.6}
@media(max-width:560px){.screen{padding:14px}.stat b{font-size:28px}}
</style></head><body><div class="wrap">
<header><div><h1>ARA <span>1395</span> · <span data-i="title"></span></h1><p class="sub" data-i="subtitle"></p></div>
<nav class="lang" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<section class="stats">
<div class="stat"><b id="st-count">–</b><small data-i="items"></small></div>
<div class="stat"><b id="st-unique">–</b><small data-i="unique"></small></div>
<div class="stat"><b id="st-dup">–</b><small data-i="duplicates"></small></div>
<div class="stat"><b id="st-mean">–</b><small data-i="mean"></small></div>
</section>
<section class="hero"><div class="chrome"><span class="dot"></span><span class="dot"></span><span class="dot"></span>
<span class="addr">http://museum.example/exhibition-wall — <span data-i="neverFetch"></span></span></div>
<div class="screen"><h2 data-i="wall"></h2><p class="sub" data-i="wallSub"></p><div class="wall" id="wall"></div></div></section>
<section class="panel"><h2 data-i="collections"></h2><div id="meta"></div></section>
<section class="panel"><h2 data-i="yourData"></h2><p class="sub" data-i="yourDataSub"></p>
<textarea id="input" spellcheck="false"></textarea><br><button class="btn" id="run" data-i="curate"></button>
<p id="msg" role="status"></p></section>
<footer data-i="privacy"></footer></div>
<script>
const I18N={
en:{title:"Internet Memory Curator",subtitle:"Selects and contextualises web-memory collections from local metadata you provide. It never fetches a URL.",items:"items in collection",unique:"unique URLs",duplicates:"duplicate groups",mean:"mean score",neverFetch:"local metadata only",wall:"Exhibition wall",wallSub:"Greedy selection that diversifies theme and era, so the wall tells the whole story — not just the highest scores.",collections:"Themes, eras and duplicates",yourData:"Curate your own metadata",yourDataSub:"Paste JSON like {\"limit\":6,\"items\":[{\"title\":\"…\",\"url\":\"https://…\",\"year\":1998,\"theme\":\"portals\",\"quality\":8,\"description\":\"…\"}]}. Scoring: quality 45%, context 25%, age 15%, theme rarity 15%.",curate:"Curate collection",privacy:"Local and private: this page talks only to 127.0.0.1:13950. No external network, no CDN, no telemetry, no URL fetching. Demo data is fictional (.example), reference year 2026.",score:"score",quality:"quality",context:"context",rarity:"rarity",themes:"Themes",eras:"Eras",dupList:"Duplicates by normalised URL",none:"none",error:"Could not curate: ",done:"Wall updated."},
pt:{title:"Curador de Memória da Internet",subtitle:"Seleciona e contextualiza acervos de memória da internet a partir de metadados locais que você fornece. Nunca busca uma URL.",items:"itens no acervo",unique:"URLs únicas",duplicates:"grupos duplicados",mean:"pontuação média",neverFetch:"só metadados locais",wall:"Parede da exposição",wallSub:"Seleção gulosa que diversifica tema e era, para a parede contar a história inteira — não só as maiores notas.",collections:"Temas, eras e duplicatas",yourData:"Faça a curadoria dos seus metadados",yourDataSub:"Cole JSON como {\"limit\":6,\"items\":[{\"title\":\"…\",\"url\":\"https://…\",\"year\":1998,\"theme\":\"portals\",\"quality\":8,\"description\":\"…\"}]}. Pontuação: qualidade 45%, contexto 25%, idade 15%, raridade do tema 15%.",curate:"Fazer curadoria",privacy:"Local e privado: esta página fala só com 127.0.0.1:13950. Sem rede externa, sem CDN, sem telemetria, sem buscar URLs. Dados da demo são fictícios (.example), ano de referência 2026.",score:"nota",quality:"qualidade",context:"contexto",rarity:"raridade",themes:"Temas",eras:"Eras",dupList:"Duplicatas por URL normalizada",none:"nenhuma",error:"Não foi possível fazer a curadoria: ",done:"Parede atualizada."},
es:{title:"Curador de Memoria de Internet",subtitle:"Selecciona y contextualiza colecciones de memoria de internet desde metadatos locales que tú proporcionas. Nunca busca una URL.",items:"elementos en la colección",unique:"URLs únicas",duplicates:"grupos duplicados",mean:"puntuación media",neverFetch:"solo metadatos locales",wall:"Muro de la exposición",wallSub:"Selección voraz que diversifica tema y era, para que el muro cuente la historia completa, no solo las notas más altas.",collections:"Temas, eras y duplicados",yourData:"Cura tus propios metadatos",yourDataSub:"Pega JSON como {\"limit\":6,\"items\":[{\"title\":\"…\",\"url\":\"https://…\",\"year\":1998,\"theme\":\"portals\",\"quality\":8,\"description\":\"…\"}]}. Puntuación: calidad 45%, contexto 25%, edad 15%, rareza del tema 15%.",curate:"Curar colección",privacy:"Local y privado: esta página habla solo con 127.0.0.1:13950. Sin red externa, sin CDN, sin telemetría, sin buscar URLs. Los datos de la demo son ficticios (.example), año de referencia 2026.",score:"nota",quality:"calidad",context:"contexto",rarity:"rareza",themes:"Temas",eras:"Eras",dupList:"Duplicados por URL normalizada",none:"ninguno",error:"No se pudo curar: ",done:"Muro actualizado."}
};
let lang=localStorage.getItem("ara1395-lang")||"en"; if(!I18N[lang])lang="en";
let data=null;
const $=s=>document.querySelector(s);
function esc(s){return String(s).replace(/[&<>"']/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;"}[c]))}
function applyLang(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;localStorage.setItem("ara1395-lang",lang);
document.querySelectorAll("[data-i]").forEach(e=>e.textContent=I18N[lang][e.dataset.i]);
document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));render();}
function render(){if(!data)return;const t=I18N[lang];
$("#st-count").textContent=data.count;$("#st-unique").textContent=data.unique;
$("#st-dup").textContent=data.duplicates.length;$("#st-mean").textContent=data.mean_score.toFixed(2);
$("#wall").innerHTML=data.selected.map(x=>`<article class="frame"><div class="bar"><span>${x.year} · ${esc(x.era)}</span><span>▭ ▢ ✕</span></div><div class="body"><h3>${esc(x.title)}</h3><div class="url">${esc(x.url)}</div><p class="desc">${esc(x.description||"—")}</p><div class="pills"><span class="pill score">${t.score} ${x.score.toFixed(2)}</span><span class="pill">${esc(x.theme)}</span><span class="pill">${t.quality} ${x.quality}</span><span class="pill">${t.context} ${x.context}</span><span class="pill">${t.rarity} ${x.rarity.toFixed(1)}</span></div><p class="card">${esc(x.card)}</p></div></article>`).join("");
const list=(arr)=>arr.length?arr.map(a=>`${esc(a.name)} (${a.count})`).join(" · "):t.none;
$("#meta").innerHTML=`<ul><li><b>${t.themes}:</b> ${list(data.themes)}</li><li><b>${t.eras}:</b> ${list(data.eras)}</li><li><b>${t.dupList}:</b> ${data.duplicates.length?data.duplicates.map(d=>esc(d.url)+" ×"+d.count).join(" · "):t.none}</li></ul>`;}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;applyLang();});
$("#run").onclick=async()=>{try{const r=await fetch("/api/curate",{method:"POST",headers:{"Content-Type":"application/json"},body:$("#input").value});
const j=await r.json();if(!r.ok)throw new Error(j.error||r.status);data=j;render();$("#msg").textContent=I18N[lang].done;}
catch(e){$("#msg").textContent=I18N[lang].error+e.message;}};
fetch("/api/demo").then(r=>r.json()).then(j=>{data=j;applyLang();});
applyLang();
</script></body></html>"##;

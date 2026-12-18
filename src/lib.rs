//! Core of ARA 1667 Zoology Classification Lab — standard library only, no external crates.

pub const PORT: u16 = 16670;
pub const VERSION: &str = "1.0.0";
pub const KEYS: [&str; 3] = ["traits_matched", "traits_total", "rank_depth_of_7"];
pub const DEMO: [f64; 3] = [17.0, 20.0, 6.0];
pub const METRIC_LABELS: [&str; 3] = ["Trait match (%)", "Classification confidence", "Traits still unmatched"];
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Zoology Classification Lab</title>
<style>
:root{--accent:#38bdf8;color-scheme:dark}
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,"Segoe UI",sans-serif;color:#f1f5f9;
background:radial-gradient(900px 500px at 85% -10%,color-mix(in srgb,var(--accent) 32%,transparent),transparent),linear-gradient(150deg,#070b14,#0d1322 55%,#111827);min-height:100vh}
main{max-width:1120px;margin:0 auto;padding:26px 18px 44px}
header{display:flex;flex-wrap:wrap;gap:16px;align-items:flex-start;justify-content:space-between}
h1{font-size:clamp(1.7rem,4.5vw,3rem);margin:.1em 0;line-height:1.05;overflow-wrap:anywhere}
.sub{color:#cbd5e1;max-width:62ch}.slogan{color:var(--accent);font-weight:800}
.langs{display:flex;gap:6px;flex-wrap:wrap}.langs button,.actions button{border:1px solid #334155;background:#ffffff14;color:#f1f5f9;
border-radius:999px;padding:9px 16px;font-weight:750;cursor:pointer;backdrop-filter:blur(8px)}
.langs button[aria-pressed="true"],.actions button.primary{background:var(--accent);color:#0b1020;border-color:transparent}
.layout{display:grid;grid-template-columns:1fr;gap:18px}.hero{min-height:190px}
.card{position:relative;background:#ffffff10;border:1px solid #ffffff22;border-radius:24px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 24px 60px #0007;margin-top:18px}
.hero{position:relative;min-height:260px}
label{display:block;margin:14px 0;color:#cbd5e1;font-weight:650}label span{display:block;margin-bottom:6px}
input{width:100%;padding:13px 14px;border-radius:14px;border:1px solid #334155;background:#0b1120;color:#fff;font-size:1.05rem}
.actions{display:flex;gap:10px;flex-wrap:wrap;margin-top:18px}
.metrics{display:grid;grid-template-columns:repeat(auto-fit,minmax(190px,1fr));gap:12px;margin-top:16px}
.metric{background:#0b1120aa;border:1px solid #ffffff1c;border-radius:18px;padding:16px;min-width:0}
.metric span{color:#94a3b8;display:block;overflow-wrap:anywhere}.metric strong{font-size:1.65rem;display:block;margin-top:6px;color:var(--accent)}
.score{font-size:clamp(3rem,9vw,5.2rem);font-weight:900;line-height:1;color:var(--accent)}
.bar{height:14px;border-radius:999px;background:#1e293b;overflow:hidden;margin:14px 0}.bar i{display:block;height:100%;width:0;background:linear-gradient(90deg,var(--accent),#fff);transition:width .45s}
.small{color:#94a3b8}.warn{border-left:4px solid var(--accent);padding-left:12px;color:#e2e8f0}
@media(max-width:760px){.layout{grid-template-columns:1fr}.hero-card{order:0}main{padding:18px 12px 34px}}
.stairs{display:flex;flex-direction:column;justify-content:center;gap:5px}.stairs span{background:linear-gradient(90deg,#0c2a3d,var(--accent));color:#e0f2fe;border-radius:8px;padding:7px 12px;font-weight:750}.stairs span:nth-child(2){margin-left:6%}.stairs span:nth-child(3){margin-left:12%}.stairs span:nth-child(4){margin-left:18%}.stairs span:nth-child(5){margin-left:24%}.stairs span:nth-child(6){margin-left:30%}.stairs span:nth-child(7){margin-left:36%}
</style></head><body><main>
<header><div><div class="slogan" data-i18n="slogan"></div><h1 data-i18n="title"></h1>
<p class="sub" data-i18n="subtitle"></p></div>
<nav class="langs" aria-label="Language">
<button data-lang="en" aria-pressed="true">EN</button><button data-lang="pt" aria-pressed="false">PT</button><button data-lang="es" aria-pressed="false">ES</button>
</nav></header>
<div class="layout">
<section class="card hero-card"><div class="hero stairs" aria-hidden="true"><span>Kingdom</span><span>Phylum</span><span>Class</span><span>Order</span><span>Family</span><span>Genus</span><span>Species</span></div><p class="small">ARA 1667 · 127.0.0.1:16670</p></section>
<section class="card"><h2 data-i18n="inputs"></h2><label><span data-i18n="in0"></span><input id="in0" type="number" step="any" value="17"></label>
<label><span data-i18n="in1"></span><input id="in1" type="number" step="any" value="20"></label>
<label><span data-i18n="in2"></span><input id="in2" type="number" step="any" value="6"></label>
<div class="actions"><button class="primary" id="run" data-i18n="run"></button>
<button id="demoBtn" data-i18n="demo"></button></div></section>
</div>
<section class="card"><h2 data-i18n="result"></h2>
<div class="score" id="score">-</div><div class="small"><span data-i18n="score"></span> · <span data-i18n="verdict"></span>: <strong id="verdict">-</strong></div>
<div class="bar"><i id="barFill"></i></div>
<div class="metrics"><div class="metric"><span data-i18n="m0"></span><strong id="m0">-</strong></div>
<div class="metric"><span data-i18n="m1"></span><strong id="m1">-</strong></div>
<div class="metric"><span data-i18n="m2"></span><strong id="m2">-</strong></div></div>
<p class="warn" data-i18n="disclaimer"></p><p class="small" data-i18n="privacy"></p></section>
</main>
<script>
const I18N={"en": {"run": "Analyze", "demo": "Load demo", "result": "Result", "score": "Score", "low": "Needs attention", "mid": "Reasonable", "high": "Strong", "privacy": "Local and private: runs only on 127.0.0.1, no cloud, no telemetry, zero dependencies.", "inputs": "Your inputs", "verdict": "Reading", "title": "Zoology Classification Lab", "subtitle": "Animal classification and taxonomy laboratory", "slogan": "Climb the ranks, count the traits.", "in0": "Diagnostic traits matched", "in1": "Diagnostic traits checked", "in2": "Taxonomic rank depth (of 7)", "m0": "Trait match (%)", "m1": "Classification confidence", "m2": "Traits still unmatched", "disclaimer": "Educational taxonomy arithmetic; real classification follows peer-reviewed systematics, not a trait count alone."}, "pt": {"run": "Analisar", "demo": "Carregar demo", "result": "Resultado", "score": "Pontuação", "low": "Precisa de atenção", "mid": "Razoável", "high": "Forte", "privacy": "Local e privado: roda só em 127.0.0.1, sem nuvem, sem telemetria, zero dependências.", "inputs": "Suas entradas", "verdict": "Leitura", "title": "Laboratório de Classificação Zoológica", "subtitle": "Laboratório de classificação animal e taxonomia", "slogan": "Suba os táxons, conte os traços.", "in0": "Traços diagnósticos coincidentes", "in1": "Traços diagnósticos verificados", "in2": "Profundidade do táxon (de 7)", "m0": "Coincidência de traços (%)", "m1": "Confiança da classificação", "m2": "Traços ainda sem coincidência", "disclaimer": "Aritmética taxonômica educativa; classificação real segue sistemática revisada por pares, não só contagem de traços."}, "es": {"run": "Analizar", "demo": "Cargar demo", "result": "Resultado", "score": "Puntuación", "low": "Necesita atención", "mid": "Razonable", "high": "Fuerte", "privacy": "Local y privado: funciona solo en 127.0.0.1, sin nube, sin telemetría, cero dependencias.", "inputs": "Tus entradas", "verdict": "Lectura", "title": "Laboratorio de Clasificación Zoológica", "subtitle": "Laboratorio de clasificación animal y taxonomía", "slogan": "Sube los taxones, cuenta los rasgos.", "in0": "Rasgos diagnósticos coincidentes", "in1": "Rasgos diagnósticos verificados", "in2": "Profundidad del taxón (de 7)", "m0": "Coincidencia de rasgos (%)", "m1": "Confianza de la clasificación", "m2": "Rasgos aún sin coincidencia", "disclaimer": "Aritmética taxonómica educativa; la clasificación real sigue sistemática revisada por pares, no solo conteo de rasgos."}};
const KEYS=["traits_matched", "traits_total", "rank_depth_of_7"], DEMO=[17, 20, 6];
let lang=localStorage.getItem("ara1667-lang")||"en";
if(!I18N[lang])lang="en";
let last={"metrics": [85.0, 72.8571, 3], "score": 72.8571};
function verdictKey(s){return s>=70?"high":(s>=40?"mid":"low")}
function render(r){last=r;document.getElementById("score").textContent=r.score.toFixed(1);
document.getElementById("barFill").style.width=Math.max(0,Math.min(100,r.score))+"%";
r.metrics.forEach((v,i)=>{document.getElementById("m"+i).textContent=v.toFixed(2)});
document.getElementById("verdict").textContent=I18N[lang][verdictKey(r.score)];}
function apply(l){lang=l;document.documentElement.lang=(l==="pt"?"pt-BR":l);
localStorage.setItem("ara1667-lang",l);
document.querySelectorAll("[data-i18n]").forEach(e=>{e.textContent=I18N[l][e.dataset.i18n]||e.dataset.i18n});
document.querySelectorAll("[data-lang]").forEach(b=>b.setAttribute("aria-pressed",String(b.dataset.lang===l)));
render(last);}
document.querySelectorAll("[data-lang]").forEach(b=>b.addEventListener("click",()=>apply(b.dataset.lang)));
async function analyze(){const payload={};KEYS.forEach((k,i)=>payload[k]=parseFloat(document.getElementById("in"+i).value));
const r=await fetch("/api/analyze",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(payload)});
render(await r.json());}
document.getElementById("run").addEventListener("click",analyze);
document.getElementById("demoBtn").addEventListener("click",async()=>{
KEYS.forEach((k,i)=>document.getElementById("in"+i).value=DEMO[i]);
const r=await fetch("/api/demo");render(await r.json());});
apply(lang);
</script></body></html>
"##;

pub fn clamp(x: f64) -> f64 {
    x.max(0.0).min(100.0)
}

pub fn verdict(score: f64) -> &'static str {
    if score >= 70.0 {
        "high"
    } else if score >= 40.0 {
        "mid"
    } else {
        "low"
    }
}

/// Testable core: returns (metrics, score). Inputs are sanitised so the
/// arithmetic never divides by zero.
pub fn analyze(a_in: f64, b_in: f64, c_in: f64) -> ([f64; 3], f64) {
    let a = if a_in.is_finite() { a_in } else { 0.0 };
    let b = if b_in.is_finite() && b_in > 0.0 { b_in } else { 1.0 };
    let c = if c_in.is_finite() { c_in } else { 0.0 };
    let matched_pct = 100.0 * a / b;
    let confidence = matched_pct * (c / 7.0).min(1.0);
    ([matched_pct, confidence, b - a], clamp(confidence))
}

fn fmt(x: f64) -> String {
    format!("{:.4}", x)
}

pub fn result_json(a: f64, b: f64, c: f64) -> String {
    let (m, score) = analyze(a, b, c);
    format!(
        "{{\n  \"agente\": \"ara1667\",\n  \"input\": {{\"traits_matched\": {}, \"traits_total\": {}, \"rank_depth_of_7\": {}}},\n  \"metrics\": [{}, {}, {}],\n  \"score\": {},\n  \"verdict\": \"{}\"\n}}",
        fmt(a), fmt(b), fmt(c), fmt(m[0]), fmt(m[1]), fmt(m[2]), fmt(score), verdict(score)
    )
}

pub fn demo_json() -> String {
    result_json(DEMO[0], DEMO[1], DEMO[2])
}

pub fn health_json() -> String {
    format!("{{\"ok\":true,\"agente\":\"ara1667\",\"porta\":{}}}", PORT)
}

/// Extract a numeric field from a flat JSON object (stdlib only).
pub fn parse_field(json: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let start = json.find(&pat)? + pat.len();
    let rest = &json[start..];
    let colon = rest.find(':')?;
    let tail = rest[colon + 1..].trim_start();
    let end = tail
        .find(|ch: char| !(ch.is_ascii_digit() || matches!(ch, '-' | '+' | '.' | 'e' | 'E')))
        .unwrap_or(tail.len());
    tail[..end].parse::<f64>().ok()
}

pub fn parse_input(json: &str) -> Option<[f64; 3]> {
    Some([
        parse_field(json, KEYS[0])?,
        parse_field(json, KEYS[1])?,
        parse_field(json, KEYS[2])?,
    ])
}

pub fn grafico_svg() -> String {
    let (m, score) = analyze(DEMO[0], DEMO[1], DEMO[2]);
    let vals = [m[0], m[1], m[2], score];
    let labels = [METRIC_LABELS[0], METRIC_LABELS[1], METRIC_LABELS[2], "Score"];
    let max = vals.iter().fold(1.0_f64, |acc, v| acc.max(v.abs()));
    let mut out = String::new();
    out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 760 420\" role=\"img\">\n");
    out.push_str("<rect width=\"760\" height=\"420\" rx=\"24\" fill=\"#0b1120\"/>\n");
    out.push_str(&format!(
        "<text x=\"36\" y=\"52\" font-family=\"sans-serif\" font-size=\"28\" font-weight=\"700\" fill=\"#f1f5f9\">ARA 1667 — Zoology Classification Lab</text>\n"
    ));
    for (i, v) in vals.iter().enumerate() {
        let y = 96 + i * 76;
        let w = v.abs() / max * 430.0;
        out.push_str(&format!(
            "<text x=\"36\" y=\"{}\" font-family=\"sans-serif\" font-size=\"17\" fill=\"#cbd5e1\">{}</text>\n",
            y + 22,
            labels[i]
        ));
        out.push_str(&format!(
            "<rect x=\"36\" y=\"{}\" width=\"{:.2}\" height=\"26\" rx=\"13\" fill=\"#38bdf8\"/>\n",
            y + 30,
            w
        ));
        out.push_str(&format!(
            "<text x=\"{:.2}\" y=\"{}\" font-family=\"sans-serif\" font-size=\"17\" font-weight=\"700\" fill=\"#f1f5f9\">{:.2}</text>\n",
            48.0 + w,
            y + 49,
            v
        ));
    }
    out.push_str("</svg>\n");
    out
}

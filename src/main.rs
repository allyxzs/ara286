use ara286::{demo, demo_dados, grafico_svg, organizar, parse_json};
use std::io::{Read, Write};
use std::net::TcpListener;

const PAGINA: &str = r##"<!doctype html><html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1"><title>ARA 286 · Crises &amp; Solidariedade</title>
<style>*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;color:#f3f4f6;background:radial-gradient(900px 480px at 85% -10%,#3a2418,#0c0c0e 60%)}
main{max-width:1120px;margin:auto;padding:28px}.pill{display:inline-block;padding:6px 14px;border:1px solid #7f1d1d;border-radius:999px;color:#fca5a5}
h1{font-size:50px;margin:14px 0 4px}.sub{color:#b6b9c0;max-width:740px;line-height:1.55}
.kpis{display:grid;grid-template-columns:repeat(4,1fr);gap:16px;margin:22px 0}@media(max-width:760px){.kpis{grid-template-columns:repeat(2,1fr)}}
.cartao{background:rgba(255,255,255,.05);border:1px solid rgba(255,255,255,.12);border-radius:22px;padding:20px;backdrop-filter:blur(10px)}
.numero{font-size:58px;font-weight:800;line-height:1}.vermelho{color:#f87171}.ambar{color:#fbbf24}.rot{color:#9ca3af}
.grade{display:grid;grid-template-columns:1.4fr 1fr;gap:16px}@media(max-width:760px){.grade{grid-template-columns:1fr}}
.urg{border-left:5px solid #ef4444}.med{border-left:5px solid #f59e0b}li{margin:9px 0;color:#e5e7eb}
textarea{width:100%;min-height:120px;background:#141417;color:#f3f4f6;border:1px solid #3f3f46;border-radius:16px;padding:12px}
button{background:#ef4444;color:#fff;border:0;border-radius:999px;padding:11px 20px;font-weight:700;cursor:pointer}
pre{white-space:pre-wrap;color:#d1d5db}.aviso{border-color:#92400e;background:rgba(245,158,11,.08);line-height:1.55}</style></head>
<body><main><span class="pill">● local e privado · 127.0.0.1:2860</span>
<h1>Crises &amp; Solidariedade</h1><p class="sub">Pedidos urgentes casados com ofertas da comunidade — prioridade por urgência, mesmo bairro primeiro, rotas fictícias de simulação.</p>
<div class="kpis"><div class="cartao"><div class="numero vermelho" id="cob">—</div><p class="rot">cobertura</p></div>
<div class="cartao"><div class="numero ambar" id="ped">—</div><p class="rot">pedidos</p></div>
<div class="cartao"><div class="numero" id="ate">—</div><p class="rot">unidades atendidas</p></div>
<div class="cartao"><div class="numero vermelho" id="pen">—</div><p class="rot">pendentes</p></div></div>
<div class="grade"><section class="cartao"><h2>Alocações (urgência primeiro)</h2><ul id="aloc"></ul><h2>Pendentes</h2><ul id="pend"></ul></section>
<aside><section class="cartao"><h2>Rotas fictícias</h2><svg width="100%" height="150" viewBox="0 0 360 150"><circle cx="50" cy="110" r="9" fill="#f59e0b"/><circle cx="180" cy="45" r="9" fill="#ef4444"/><circle cx="315" cy="105" r="9" fill="#fbbf24"/><path d="M50 110 Q120 30 180 45 T315 105" fill="none" stroke="#f87171" stroke-width="3" stroke-dasharray="7 6"/></svg><ul id="rotas"></ul></section>
<section class="cartao aviso" style="margin-top:16px"><b>Emergência real?</b><p>193 Bombeiros · 192 SAMU · 190 Polícia. Este agente só organiza ajuda local; rotas são fictícias.</p></section></aside></div>
<section class="cartao" style="margin-top:16px"><h2>Organizar pedidos × ofertas (JSON)</h2><textarea id="entrada"></textarea>
<p><button onclick="enviar()">Organizar localmente</button></p><pre id="saida"></pre></section></main>
<script>
async function carregar(){const r=await (await fetch('/api/demo')).json();const t=r.totais;
 cob.textContent=t.cobertura_pct+'%';ped.textContent=t.pedidos;ate.textContent=t.unidades_atendidas;pen.textContent=t.pendentes;
 aloc.innerHTML=r.alocacoes.map(a=>`<li class="${a.urgencia>=5?'urg':'med'}"><b>${a.tipo}</b> ×${a.quantidade} — ${a.de} → ${a.para} (${a.voluntario})</li>`).join('');
 pend.innerHTML=r.pendentes.map(p=>`<li><b>${p.tipo}</b> faltam ${p.faltam} em ${p.bairro}</li>`).join('')||'<li>nenhum</li>';
 rotas.innerHTML=r.rotas_ficticias.map(x=>`<li>${x.rota}: ${x.de} → ${x.para} (${x.quantidade} un.)</li>`).join('');}
async function enviar(){const resp=await fetch('/api/organizar',{method:'POST',headers:{'Content-Type':'application/json'},body:entrada.value});
 saida.textContent=JSON.stringify(await resp.json(),null,2);}
carregar();</script></body></html>"##;

pub fn atender(listener: TcpListener) {
    for stream in listener.incoming() {
        if let Ok(mut s) = stream { let _ = tratar(&mut s); }
    }
}

fn tratar(s: &mut std::net::TcpStream) -> std::io::Result<()> {
    let mut buf = vec![0u8; 65536];
    let n = s.read(&mut buf)?;
    let req = String::from_utf8_lossy(&buf[..n]).to_string();
    let mut partes = req.splitn(2, "\r\n\r\n");
    let cab = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("");
    let linha = cab.lines().next().unwrap_or("");
    let mut it = linha.split_whitespace();
    let metodo = it.next().unwrap_or(""); let caminho = it.next().unwrap_or("");
    let (codigo, tipo, corpo_resp): (u16, &str, String) = match (metodo, caminho) {
        ("GET", "/api/health") => (200, "application/json", "{\"ok\":true,\"agente\":\"ara286\",\"porta\":2860}".into()),
        ("GET", "/api/demo") => (200, "application/json", organizar(&demo_dados()).unwrap()),
        ("GET", "/") | ("GET", "/index.html") => (200, "text/html; charset=utf-8", PAGINA.into()),
        ("POST", "/api/organizar") => match parse_json(corpo).and_then(|v| organizar(&v)) {
            Ok(r) => (200, "application/json", r),
            Err(e) => (400, "application/json", format!("{{\"erro\":\"{}\"}}", ara286::esc(&e))),
        },
        _ => (404, "application/json", "{\"erro\":\"não encontrado\"}".into()),
    };
    let resp = format!("HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        codigo, tipo, corpo_resp.len(), corpo_resp);
    s.write_all(resp.as_bytes())
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    match a.first().map(|s| s.as_str()) {
        None | Some("-h") | Some("--help") => println!("Uso: ara286 <demo|organizar arquivo.json|grafico [saida.svg]|serve|--version>"),
        Some("--version") => println!("ara286 1.0.0"),
        Some("demo") => print!("{}", demo()),
        Some("organizar") => {
            let caminho = a.get(1).expect("informe o arquivo JSON");
            let texto = std::fs::read_to_string(caminho).expect("ler arquivo");
            match parse_json(&texto).and_then(|v| organizar(&v)) {
                Ok(r) => println!("{}", r),
                Err(e) => { eprintln!("erro: {e}"); std::process::exit(2); }
            }
        }
        Some("grafico") => {
            let destino = a.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(destino, grafico_svg()).expect("escrever gráfico");
            println!("gráfico em {destino}");
        }
        Some("serve") => {
            let porta: u16 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(2860);
            let listener = TcpListener::bind(("127.0.0.1", porta)).expect("abrir porta local");
            println!("ARA 286 em http://127.0.0.1:{porta} (Ctrl+C para parar)");
            atender(listener);
        }
        Some(outro) => { eprintln!("comando desconhecido: {outro}"); std::process::exit(2); }
    }
}

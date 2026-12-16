//! ARA 266 · Hortas Comunitárias — plantio coletivo e colheita dividida (local/privado).
pub mod json;
use json::Json;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
pub const VERSAO: &str = "1.0.0";
pub const PORTA: u16 = 2660;

pub fn mascarar(texto: &str) -> String {
    let mut saida = String::new(); let mut resto = texto;
    loop {
        let baixo = resto.to_lowercase();
        let achado = ["token:", "senha:", "secret:", "token=", "senha="].iter()
            .filter_map(|p| baixo.find(p).map(|i| (i, p.len()))).min();
        match achado {
            None => { saida.push_str(resto); break; }
            Some((i, n)) => {
                saida.push_str(&resto[..i + n]); saida.push_str(" ••••");
                let depois = resto[i + n..].trim_start();
                let fim = depois.find(|c: char| c.is_whitespace()).unwrap_or(depois.len());
                resto = &depois[fim..];
            }
        }
    }
    saida
}
fn r2(x: f64) -> f64 { (x * 100.0).round() / 100.0 }

pub fn planejar(dados: &Json) -> Result<Json, String> {
    let canteiros = dados.get("canteiros").map(|c| c.lista()).unwrap_or(&[]);
    if canteiros.is_empty() { return Err("informe ao menos um canteiro".into()); }
    let voluntarios = dados.get("voluntarios").map(|v| v.lista()).unwrap_or(&[]);
    let mut area = 0.0; let mut agua = 0.0; let mut kg = 0.0;
    let mut lista = Vec::new(); let mut alertas = Vec::new();
    for c in canteiros {
        let idade = c.get("idade_dias").map(|x| x.num()).unwrap_or(0.0);
        let ciclo = c.get("ciclo_dias").map(|x| x.num()).unwrap_or(0.0);
        if ciclo <= 0.0 { return Err("ciclo_dias deve ser positivo".into()); }
        let faltam = ciclo - idade;
        let status = if faltam <= 0.0 { "pronto p/ colher" } else if faltam <= 7.0 { "colheita próxima" } else { "crescendo" };
        if faltam <= 7.0 { alertas.push(Json::Txt(format!("{} ({}) — {}",
            c.get("id").map(|x| x.txt()).unwrap_or("?"), c.get("cultura").map(|x| x.txt()).unwrap_or("?"), status))); }
        area += c.get("area_m2").map(|x| x.num()).unwrap_or(0.0);
        agua += c.get("agua_l_semana").map(|x| x.num()).unwrap_or(0.0);
        kg += c.get("kg_esperado").map(|x| x.num()).unwrap_or(0.0);
        lista.push(Json::obj(vec![
            ("id", Json::Txt(c.get("id").map(|x| x.txt()).unwrap_or("").into())),
            ("cultura", Json::Txt(c.get("cultura").map(|x| x.txt()).unwrap_or("").into())),
            ("area_m2", Json::Num(r2(c.get("area_m2").map(|x| x.num()).unwrap_or(0.0)))),
            ("progresso_pct", Json::Num(r2((idade / ciclo * 100.0).min(100.0)))),
            ("dias_para_colheita", Json::Num(faltam.max(0.0))),
            ("status", Json::Txt(status.into())),
        ]));
    }
    // escala de rega: rodízio justo entre voluntários, seg→dom
    let dias = ["seg", "ter", "qua", "qui", "sex", "sáb", "dom"];
    let escala: Vec<Json> = if voluntarios.is_empty() { Vec::new() } else {
        dias.iter().enumerate().map(|(i, d)| Json::obj(vec![
            ("dia", Json::Txt(d.to_string())),
            ("responsavel", Json::Txt(voluntarios[i % voluntarios.len()].get("nome").map(|x| x.txt()).unwrap_or("").into())),
            ("agua_l", Json::Num(r2(agua / 7.0))),
        ])).collect()
    };
    // colheita dividida proporcional às horas de trabalho
    let horas_total: f64 = voluntarios.iter().map(|v| v.get("horas").map(|x| x.num()).unwrap_or(0.0)).sum();
    let mut divisao = Vec::new(); let mut distribuido = 0.0;
    for (i, v) in voluntarios.iter().enumerate() {
        let parte = if horas_total <= 0.0 { 0.0 }
            else if i + 1 == voluntarios.len() { r2(kg - distribuido) }
            else { r2(kg * v.get("horas").map(|x| x.num()).unwrap_or(0.0) / horas_total) };
        distribuido += parte;
        divisao.push(Json::obj(vec![
            ("nome", Json::Txt(v.get("nome").map(|x| x.txt()).unwrap_or("").into())),
            ("horas", Json::Num(v.get("horas").map(|x| x.num()).unwrap_or(0.0))),
            ("kg", Json::Num(parte)),
        ]));
    }
    Ok(Json::obj(vec![
        ("canteiros", Json::Lista(lista)),
        ("area_total_m2", Json::Num(r2(area))),
        ("agua_l_semana", Json::Num(r2(agua))),
        ("kg_esperado_total", Json::Num(r2(kg))),
        ("escala_rega", Json::Lista(escala)),
        ("colheita_dividida", Json::Lista(divisao)),
        ("alertas", Json::Lista(alertas)),
        ("observacao", Json::Txt(mascarar(dados.get("observacao").map(|x| x.txt()).unwrap_or("")))),
    ]))
}

pub const DEMO_JSON: &str = r#"{"canteiros":[
 {"id":"A1","cultura":"alface","area_m2":6,"idade_dias":28,"ciclo_dias":35,"agua_l_semana":60,"kg_esperado":18},
 {"id":"A2","cultura":"tomate","area_m2":8,"idade_dias":52,"ciclo_dias":80,"agua_l_semana":90,"kg_esperado":42},
 {"id":"B1","cultura":"cenoura","area_m2":5,"idade_dias":70,"ciclo_dias":70,"agua_l_semana":45,"kg_esperado":25},
 {"id":"B2","cultura":"couve","area_m2":6,"idade_dias":20,"ciclo_dias":55,"agua_l_semana":55,"kg_esperado":30},
 {"id":"C1","cultura":"feijão-vagem","area_m2":7,"idade_dias":40,"ciclo_dias":60,"agua_l_semana":70,"kg_esperado":22},
 {"id":"C2","cultura":"ervas (manjericão)","area_m2":3,"idade_dias":15,"ciclo_dias":40,"agua_l_semana":30,"kg_esperado":6}],
 "voluntarios":[{"nome":"Marina (fictícia)","horas":10},{"nome":"Rui (fictício)","horas":6},
 {"nome":"Lia (fictícia)","horas":8},{"nome":"Tomás (fictício)","horas":4}],
 "observacao":"mutirão sábado 8h; token: segredo-que-nao-deve-vazar"}"#;

pub fn demo() -> String {
    let r = planejar(&json::parse(DEMO_JSON).unwrap()).unwrap();
    let mut s = String::from("ARA 266 · Hortas Comunitárias — plantio coletivo (referência 2026-12-16)\n");
    for c in r.get("canteiros").unwrap().lista() {
        s += &format!("  🌱 {} {} — {}% do ciclo, {} ({} dias p/ colheita)\n",
            c.get("id").unwrap().txt(), c.get("cultura").unwrap().txt(),
            c.get("progresso_pct").unwrap().num(), c.get("status").unwrap().txt(),
            c.get("dias_para_colheita").unwrap().num());
    }
    s += &format!("  área total {} m² · água {} L/semana · colheita esperada {} kg\n",
        r.get("area_total_m2").unwrap().num(), r.get("agua_l_semana").unwrap().num(),
        r.get("kg_esperado_total").unwrap().num());
    s += "  escala de rega: ";
    s += &r.get("escala_rega").unwrap().lista().iter()
        .map(|d| format!("{}={}", d.get("dia").unwrap().txt(), d.get("responsavel").unwrap().txt()))
        .collect::<Vec<_>>().join(" · ");
    s += "\n  colheita dividida (proporcional às horas):\n";
    for v in r.get("colheita_dividida").unwrap().lista() {
        s += &format!("    · {} — {}h → {} kg\n", v.get("nome").unwrap().txt(),
            v.get("horas").unwrap().num(), v.get("kg").unwrap().num());
    }
    for a in r.get("alertas").unwrap().lista() { s += &format!("  ⚠ {}\n", a.txt()); }
    s += &format!("  observação (mascarada): {}\n", r.get("observacao").unwrap().txt());
    s
}

pub fn grafico_svg() -> String {
    let r = planejar(&json::parse(DEMO_JSON).unwrap()).unwrap();
    let mut barras = String::new();
    for (i, c) in r.get("canteiros").unwrap().lista().iter().enumerate() {
        let y = 64 + i * 52; let w = (520.0 * c.get("progresso_pct").unwrap().num() / 100.0) as i64;
        barras += &format!("<text x=\"24\" y=\"{}\" fill=\"#e6f7d9\" font-size=\"15\">{} {}</text><rect x=\"24\" y=\"{}\" width=\"{}\" height=\"16\" rx=\"8\" fill=\"#a6ff3d\"/><text x=\"{}\" y=\"{}\" fill=\"#c9ff8a\" font-size=\"14\">{}%</text>",
            y + 14, c.get("id").unwrap().txt(), c.get("cultura").unwrap().txt(), y + 20, w, 32 + w, y + 33,
            c.get("progresso_pct").unwrap().num());
    }
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 720 400\"><rect width=\"720\" height=\"400\" fill=\"#07150a\"/><text x=\"24\" y=\"40\" fill=\"#f2ffe6\" font-size=\"22\" font-weight=\"bold\">Progresso do ciclo por canteiro (demo)</text>{}</svg>\n", barras)
}

pub fn pagina() -> String {
    let r = planejar(&json::parse(DEMO_JSON).unwrap()).unwrap();
    let mut grade = String::new();
    for c in r.get("canteiros").unwrap().lista() {
        grade += &format!("<article class=\"canteiro\"><span class=\"id\">{}</span><h3>{}</h3><div class=\"barra\"><i style=\"width:{}%\"></i></div><p>{}% do ciclo · {} · {} dias p/ colheita</p></article>",
            c.get("id").unwrap().txt(), c.get("cultura").unwrap().txt(), c.get("progresso_pct").unwrap().num(),
            c.get("progresso_pct").unwrap().num(), c.get("status").unwrap().txt(), c.get("dias_para_colheita").unwrap().num());
    }
    let escala: String = r.get("escala_rega").unwrap().lista().iter()
        .map(|d| format!("<li><b>{}</b> — {} ({} L)</li>", d.get("dia").unwrap().txt(),
            d.get("responsavel").unwrap().txt(), d.get("agua_l").unwrap().num())).collect();
    let divisao: String = r.get("colheita_dividida").unwrap().lista().iter()
        .map(|v| format!("<li>{} — {}h → <b>{} kg</b></li>", v.get("nome").unwrap().txt(),
            v.get("horas").unwrap().num(), v.get("kg").unwrap().num())).collect();
    format!(r#"<!doctype html><html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1"><title>ARA 266 · Hortas Comunitárias</title>
<style>
*{{box-sizing:border-box}}body{{margin:0;font-family:system-ui,sans-serif;color:#f2ffe6;
background:radial-gradient(900px 500px at 10% -10%,#14532d,transparent),linear-gradient(160deg,#07150a,#0b2412 60%,#050f07)}}
header{{padding:34px 5vw 8px;display:flex;gap:18px;align-items:center;flex-wrap:wrap}}
.logo{{width:64px;height:64px;border-radius:20px;background:linear-gradient(135deg,#a6ff3d,#3ddc84);display:grid;place-items:center;font-size:30px;color:#0a2405;font-weight:800}}
h1{{margin:0;font-size:clamp(28px,4vw,44px)}}.sub{{color:#a9cfa0;margin:4px 0 0}}
nav{{padding:16px 5vw;display:flex;gap:10px;flex-wrap:wrap}}
nav span{{padding:9px 18px;border-radius:999px;border:1px solid #ffffff2b;background:#ffffff10;backdrop-filter:blur(8px)}}
nav span.on{{background:#a6ff3d;color:#0a2405;font-weight:700;border-color:transparent}}
.numeros{{display:grid;grid-template-columns:repeat(auto-fit,minmax(180px,1fr));gap:16px;padding:8px 5vw}}
.num{{background:#ffffff0d;border:1px solid #ffffff22;border-radius:24px;padding:20px;backdrop-filter:blur(10px)}}
.num b{{font-size:46px;color:#a6ff3d;display:block}}.num span{{color:#a9cfa0}}
main{{display:grid;grid-template-columns:2fr 1fr;gap:18px;padding:20px 5vw 40px}}@media(max-width:860px){{main{{grid-template-columns:1fr}}}}
.grade{{display:grid;grid-template-columns:repeat(auto-fill,minmax(210px,1fr));gap:14px}}
.canteiro{{background:repeating-linear-gradient(0deg,#ffffff10 0 10px,#ffffff06 10px 20px);border:1px solid #a6ff3d55;border-radius:22px;padding:18px;position:relative}}
.canteiro h3{{margin:8px 0;text-transform:capitalize}}.canteiro p{{color:#cdeabd;font-size:14px}}
.id{{background:#a6ff3d;color:#0a2405;font-weight:800;border-radius:8px;padding:2px 10px}}
.barra{{height:12px;border-radius:6px;background:#ffffff22;overflow:hidden}}.barra i{{display:block;height:100%;background:linear-gradient(90deg,#3ddc84,#a6ff3d)}}
.painel{{background:#ffffff0d;border:1px solid #ffffff22;border-radius:26px;padding:22px;margin-bottom:16px}}
.painel h2{{margin-top:0}}.painel ul{{line-height:1.8;padding-left:18px}}
button{{background:#a6ff3d;border:0;color:#0a2405;font-weight:800;font-size:17px;padding:14px 24px;border-radius:999px;cursor:pointer}}
pre{{white-space:pre-wrap;color:#d9ffb3}}
</style></head><body>
<header><div class="logo">266</div><div><h1>Hortas Comunitárias</h1>
<p class="sub">Plantio coletivo, escala de rega e colheita dividida — tudo local, na sua máquina.</p></div></header>
<nav><span class="on">Canteiros</span><span>Escala de rega</span><span>Colheita dividida</span><span>Alertas</span></nav>
<section class="numeros">
<div class="num"><b>{} m²</b><span>de canteiros</span></div>
<div class="num"><b>{} L</b><span>de água por semana</span></div>
<div class="num"><b>{} kg</b><span>de colheita esperada</span></div>
<div class="num"><b>6</b><span>canteiros ativos</span></div></section>
<main><section><h2>Grade de canteiros</h2><div class="grade">{}</div></section>
<aside><div class="painel"><h2>Escala de rega</h2><ul>{}</ul></div>
<div class="painel"><h2>Colheita dividida</h2><ul>{}</ul>
<button onclick="rodar()">Recalcular pela API local</button><pre id="saida"></pre></div></aside></main>
<script>
async function rodar(){{const r=await fetch('/api/demo');const j=await r.json();
document.getElementById('saida').textContent=j.kg_esperado_total+' kg esperados · '+j.alertas.length+' alertas de colheita';}}
</script></body></html>"#,
        r.get("area_total_m2").unwrap().num(), r.get("agua_l_semana").unwrap().num(),
        r.get("kg_esperado_total").unwrap().num(), grade, escala, divisao)
}

fn responder(mut fluxo: TcpStream, codigo: u16, corpo: &str, tipo: &str) {
    let resp = format!("HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        codigo, tipo, corpo.len(), corpo);
    let _ = fluxo.write_all(resp.as_bytes());
}
fn atender_um(mut fluxo: TcpStream) {
    let mut buf = [0u8; 65536]; let n = fluxo.read(&mut buf).unwrap_or(0);
    let req = String::from_utf8_lossy(&buf[..n]).to_string();
    let mut partes = req.splitn(2, "\r\n\r\n");
    let cab = partes.next().unwrap_or(""); let corpo = partes.next().unwrap_or("");
    let rota = cab.split_whitespace().nth(1).unwrap_or("/");
    let metodo = cab.split_whitespace().next().unwrap_or("GET");
    match (metodo, rota) {
        ("GET", "/") => responder(fluxo, 200, &pagina(), "text/html; charset=utf-8"),
        ("GET", "/api/health") => responder(fluxo, 200,
            &format!("{{\"ok\":true,\"agente\":\"ara266\",\"porta\":{}}}", PORTA), "application/json"),
        ("GET", "/api/demo") => responder(fluxo, 200,
            &planejar(&json::parse(DEMO_JSON).unwrap()).unwrap().render(), "application/json; charset=utf-8"),
        ("POST", "/api/planejar") => match json::parse(corpo).and_then(|d| planejar(&d)) {
            Ok(r) => responder(fluxo, 200, &r.render(), "application/json; charset=utf-8"),
            Err(e) => responder(fluxo, 400, &format!("{{\"erro\":\"{}\"}}", mascarar(&e)), "application/json"),
        },
        _ => responder(fluxo, 404, "{\"erro\":\"rota não encontrada\"}", "application/json"),
    }
}
pub fn atender(ouvinte: TcpListener) {
    for fluxo in ouvinte.incoming() { if let Ok(f) = fluxo { std::thread::spawn(move || atender_um(f)); } }
}
pub fn serve(porta: u16) {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta)).expect("porta ocupada?");
    println!("ARA 266 em http://127.0.0.1:{} (Ctrl+C para sair)", porta);
    atender(ouvinte);
}

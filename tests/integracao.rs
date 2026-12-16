use ara266::*;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
#[test] fn json_parse_e_render() {
    let j = json::parse(r#"{"a":[1,2.5,"xé"],"b":true}"#).unwrap();
    assert_eq!(j.get("a").unwrap().lista().len(), 3);
    assert!(j.render().contains("xé"));
}
#[test] fn json_invalido() { assert!(json::parse("{oops").is_err()); }
#[test] fn divisao_proporcional_soma_total() {
    let r = planejar(&json::parse(DEMO_JSON).unwrap()).unwrap();
    let soma: f64 = r.get("colheita_dividida").unwrap().lista().iter().map(|v| v.get("kg").unwrap().num()).sum();
    assert!((soma - r.get("kg_esperado_total").unwrap().num()).abs() < 0.01);
}
#[test] fn escala_cobre_semana() {
    let r = planejar(&json::parse(DEMO_JSON).unwrap()).unwrap();
    assert_eq!(r.get("escala_rega").unwrap().lista().len(), 7);
}
#[test] fn alerta_colheita_pronta() {
    let r = planejar(&json::parse(DEMO_JSON).unwrap()).unwrap();
    assert!(r.get("alertas").unwrap().lista().iter().any(|a| a.txt().contains("B1")));
}
#[test] fn mascara_segredo() {
    assert!(!demo().contains("segredo-que-nao-deve-vazar"));
    assert!(mascarar("token: abc def").contains("••••"));
}
#[test] fn demo_e_grafico_deterministicos() {
    assert_eq!(demo(), demo()); assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("alface"));
}
#[test] fn planejar_invalido() {
    assert!(planejar(&json::parse(r#"{"canteiros":[]}"#).unwrap()).is_err());
}
fn pedir(porta: u16, req: &str) -> String {
    let mut f = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    f.write_all(req.as_bytes()).unwrap();
    let mut s = String::new(); f.read_to_string(&mut s).unwrap(); s
}
#[test] fn servidor_health_demo_post_pagina() {
    let ouvinte = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    std::thread::spawn(move || atender(ouvinte));
    assert!(pedir(porta, "GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n").contains("\"agente\":\"ara266\""));
    assert!(pedir(porta, "GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n").contains("colheita_dividida"));
    assert!(pedir(porta, "GET / HTTP/1.1\r\nHost: x\r\n\r\n").contains("Hortas Comunitárias"));
    let corpo = DEMO_JSON;
    let req = format!("POST /api/planejar HTTP/1.1\r\nHost: x\r\nContent-Length: {}\r\n\r\n{}", corpo.len(), corpo);
    assert!(pedir(porta, &req).contains("escala_rega"));
}

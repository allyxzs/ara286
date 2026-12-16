use ara286::{demo, demo_dados, grafico_svg, mascarar, organizar, parse_json};
use std::io::{Read, Write};

#[test]
fn demo_deterministica_e_cobertura() {
    assert_eq!(demo(), demo());
    let r = organizar(&demo_dados()).unwrap();
    let v = parse_json(&r).unwrap();
    let t = v.get("totais").unwrap().clone();
    assert_eq!(t.num("unidades_pedidas", 0.0), 47.0);
    assert_eq!(t.num("unidades_atendidas", 0.0), 39.0);
    assert_eq!(t.num("cobertura_pct", 0.0), 82.0);
}

#[test]
fn urgencia_primeiro_e_mesmo_bairro() {
    let r = organizar(&demo_dados()).unwrap();
    let v = parse_json(&r).unwrap();
    let aloc = v.lista("alocacoes");
    assert_eq!(aloc[0].txt("pedido"), "P1"); // urgência 5, mais pessoas
    let abrigo = aloc.iter().find(|a| a.txt("tipo") == "abrigo").unwrap();
    assert_eq!(abrigo.txt("de"), abrigo.txt("para")); // mesmo bairro
}

#[test]
fn pendentes_e_rotas_ficticias() {
    let v = parse_json(&organizar(&demo_dados()).unwrap()).unwrap();
    assert_eq!(v.lista("pendentes").len(), 2); // alimento parcial + remedio sem oferta
    assert!(v.lista("rotas_ficticias").iter().all(|r| r.txt("nota").contains("fictícia")));
}

#[test]
fn mascaramento() {
    assert!(!mascarar("falar com ana@exemplo.invalid token=abc123").contains("abc123"));
    assert!(!mascarar("ana@exemplo.invalid").contains('@'));
}

#[test]
fn entrada_vazia_erro() {
    assert!(organizar(&parse_json("{}").unwrap()).is_err());
    assert!(parse_json("{quebrado").is_err());
}

#[test]
fn grafico_deterministico() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("<svg"));
}

#[test]
fn servidor_health_demo_post_pagina() {
    // sobe o binário compilado pelo cargo test em porta livre
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = listener.local_addr().unwrap().port();
    drop(listener);
    let exe = env!("CARGO_BIN_EXE_ara286");
    let mut filho = std::process::Command::new(exe).args(["serve", &porta.to_string()])
        .stdout(std::process::Stdio::null()).spawn().unwrap();
    let pedir = |req: &str| -> String {
        for _ in 0..50 {
            if let Ok(mut s) = std::net::TcpStream::connect(("127.0.0.1", porta)) {
                s.write_all(req.as_bytes()).unwrap();
                let mut resp = String::new();
                s.read_to_string(&mut resp).unwrap();
                return resp;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        panic!("servidor não subiu");
    };
    assert!(pedir("GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n").contains("\"agente\":\"ara286\""));
    assert!(pedir("GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n").contains("cobertura_pct"));
    assert!(pedir("GET / HTTP/1.1\r\nHost: x\r\n\r\n").contains("Crises"));
    let corpo = "{\"pedidos\":[{\"id\":\"P9\",\"tipo\":\"agua\",\"urgencia\":5,\"quantidade\":2,\"bairro\":\"X\"}],\"ofertas\":[{\"id\":\"O9\",\"tipo\":\"agua\",\"quantidade\":2,\"bairro\":\"X\"}]}";
    let req = format!("POST /api/organizar HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}", corpo.len(), corpo);
    assert!(pedir(&req).contains("\"cobertura_pct\":100"));
    filho.kill().unwrap();
}

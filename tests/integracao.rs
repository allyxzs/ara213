use ara213::grafico::grafico_svg;
use ara213::json;
use ara213::nucleo::{analisar, demo, demo_json, mascarar, relatorio_json, relatorio_texto, triar, Caso, Regra};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command};
use std::time::Duration;

fn caso(reinc: i64, den: i64, aten: bool) -> Caso {
    Caso { id: "X".into(), autor: "a".into(), regra: "R".into(), descricao: "d".into(),
           reincidencia: reinc, denuncias: den, atenuante: aten }
}
fn regra(sev: i64) -> Regra { Regra { id: "R".into(), titulo: "Regra".into(), severidade: sev } }

#[test]
fn pontuacao_explicavel_e_faixas() {
    assert_eq!(triar(&caso(0, 0, false), &regra(1)).pontuacao, 12);
    assert_eq!(triar(&caso(0, 0, false), &regra(1)).faixa, "arquivar");
    assert_eq!(triar(&caso(2, 5, false), &regra(2)).faixa, "advertencia"); // 24+12+5=41
    assert_eq!(triar(&caso(3, 8, false), &regra(3)).faixa, "suspensao"); // 36+18+8=62
    assert_eq!(triar(&caso(1, 9, false), &regra(5)).faixa, "escalonar"); // 60+6+9=75
}

#[test]
fn atenuante_e_tetos() {
    let t = triar(&caso(99, 99, true), &regra(5));
    assert_eq!(t.pontuacao, 60 + 24 + 10 - 15);
    assert!(t.parcelas.iter().any(|p| p.contains("atenuante")));
    assert_eq!(triar(&caso(0, 0, true), &regra(1)).pontuacao, 0); // clamp
}

#[test]
fn demo_ordenada_e_deterministica() {
    let r = demo();
    assert_eq!(r.fila.len(), 6);
    assert_eq!(r.fila[0].id, "C-03");
    assert!(r.fila.windows(2).all(|j| j[0].pontuacao >= j[1].pontuacao));
    assert_eq!(relatorio_texto(&demo()), relatorio_texto(&demo()));
    assert_eq!(grafico_svg(&demo()), grafico_svg(&demo()));
    let total: i64 = r.por_faixa.iter().map(|(_, n)| n).sum();
    assert_eq!(total, 6);
}

#[test]
fn segredo_mascarado_na_saida() {
    assert_eq!(mascarar("vazou token=abc123 no print"), "vazou token=•••• no print");
    assert!(!relatorio_json(&demo()).contains("exemplo-ficticio-123"));
    assert!(relatorio_json(&demo()).contains("token=••••"));
}

#[test]
fn decisao_sempre_humana() {
    let j = relatorio_json(&demo());
    assert!(j.contains("\"decisao_humana_obrigatoria\":true"));
    assert!(j.contains("\"acao_automatica\":false"));
    assert!(!j.contains("\"acao_automatica\":true"));
}

#[test]
fn erros_descritivos() {
    let sem_regra = json::parse(r#"{"regras":[],"casos":[]}"#).unwrap();
    assert!(analisar(&sem_regra).unwrap_err().contains("ao menos uma regra"));
    let desconhecida = json::parse(
        r#"{"regras":[{"id":"R1","titulo":"x","severidade":2}],"casos":[{"id":"C","regra":"R9"}]}"#).unwrap();
    assert!(analisar(&desconhecida).unwrap_err().contains("regra desconhecida"));
    let sev = json::parse(r#"{"regras":[{"id":"R1","titulo":"x","severidade":9}],"casos":[]}"#).unwrap();
    assert!(analisar(&sev).unwrap_err().contains("1–5"));
    assert!(json::parse("{quebrado").is_err());
    assert!(json::parse(demo_json()).is_ok());
}

struct Servidor(Child);
impl Drop for Servidor { fn drop(&mut self) { let _ = self.0.kill(); let _ = self.0.wait(); } }

fn pedir(req: &str) -> String {
    let mut s = TcpStream::connect("127.0.0.1:2130").expect("conectar");
    s.write_all(req.as_bytes()).unwrap();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    out
}

#[test]
fn servidor_health_demo_post_e_pagina() {
    let bin = env!("CARGO_BIN_EXE_ara213");
    let _srv = Servidor(Command::new(bin).arg("serve").spawn().expect("subir servidor"));
    let mut health = String::new();
    for _ in 0..50 {
        if TcpStream::connect("127.0.0.1:2130").is_ok() {
            health = pedir("GET /api/health HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n");
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(health.contains("\"ok\":true") && health.contains("\"porta\":2130"), "{health}");
    let demo_resp = pedir("GET /api/demo HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n");
    assert!(demo_resp.contains("C-03") && demo_resp.contains("decisao_humana_obrigatoria"));
    let corpo = demo_json();
    let post = pedir(&format!(
        "POST /api/triar HTTP/1.1\r\nHost: x\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()));
    assert!(post.contains("200") && post.contains("escalonar"), "{post}");
    let pagina = pedir("GET / HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n");
    assert!(pagina.contains("Moderação") && pagina.contains("balanca") || pagina.contains("Balança"));
}

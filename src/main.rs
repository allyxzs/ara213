//! ARA 213 · Moderação Justa — CLI + servidor local (127.0.0.1:2130).

use ara213::grafico::grafico_svg;
use ara213::json;
use ara213::nucleo::{self, relatorio_json, relatorio_texto};
use ara213::web::PAGINA;
use std::io::{Read, Write};
use std::net::TcpListener;

const PORTA: u16 = 2130;
const VERSAO: &str = "ara213 1.0.0";

/// Roteador puro (testável sem socket): (status, content-type, corpo).
pub fn responder(metodo: &str, rota: &str, corpo: &str) -> (u16, &'static str, String) {
    match (metodo, rota) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGINA.to_string()),
        ("GET", "/api/health") => (200, "application/json",
            format!("{{\"ok\":true,\"agente\":\"ara213\",\"porta\":{PORTA}}}")),
        ("GET", "/api/demo") => (200, "application/json", relatorio_json(&nucleo::demo())),
        ("POST", "/api/triar") => match json::parse(corpo).and_then(|v| nucleo::analisar(&v)) {
            Ok(r) => (200, "application/json", relatorio_json(&r)),
            Err(e) => (400, "application/json", format!("{{\"erro\":{}}}", json::texto(&e))),
        },
        _ => (404, "application/json", "{\"erro\":\"rota não encontrada\"}".to_string()),
    }
}

fn servir() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORTA))?;
    println!("⚖️  ARA 213 · Moderação Justa em http://127.0.0.1:{PORTA} (só local, Ctrl+C para parar)");
    for fluxo in listener.incoming() {
        let mut fluxo = match fluxo { Ok(f) => f, Err(_) => continue };
        let mut buf = Vec::new();
        let mut pedaco = [0u8; 4096];
        let mut cabecalho_fim = None;
        let mut tamanho_corpo = 0usize;
        loop {
            match fluxo.read(&mut pedaco) {
                Ok(0) => break,
                Ok(n) => {
                    buf.extend_from_slice(&pedaco[..n]);
                    if cabecalho_fim.is_none() {
                        if let Some(pos) = buf.windows(4).position(|j| j == b"\r\n\r\n") {
                            cabecalho_fim = Some(pos + 4);
                            let cab = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                            for linha in cab.lines() {
                                if let Some(v) = linha.strip_prefix("content-length:") {
                                    tamanho_corpo = v.trim().parse().unwrap_or(0);
                                }
                            }
                        }
                    }
                    if let Some(fim) = cabecalho_fim {
                        if buf.len() >= fim + tamanho_corpo { break; }
                    }
                    if buf.len() > 1_000_000 { break; }
                }
                Err(_) => break,
            }
        }
        let texto = String::from_utf8_lossy(&buf).to_string();
        let mut partes = texto.splitn(2, "\r\n\r\n");
        let cabecalho = partes.next().unwrap_or("");
        let corpo = partes.next().unwrap_or("");
        let mut linha = cabecalho.lines().next().unwrap_or("").split_whitespace();
        let metodo = linha.next().unwrap_or("GET");
        let rota = linha.next().unwrap_or("/").split('?').next().unwrap_or("/");
        let (status, tipo, resposta) = responder(metodo, rota, corpo);
        let _ = write!(fluxo,
            "HTTP/1.1 {status} OK\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{resposta}",
            resposta.len());
    }
    Ok(())
}

fn uso() {
    println!("ARA 213 · Moderação Justa — regras, conflitos e segurança em comunidades\n\n\
Uso:\n  ara213 demo                 triagem de demonstração (offline, fictícia)\n  \
ara213 triar <arquivo.json> tria regras+casos do arquivo\n  \
ara213 grafico [saida.svg]  gera o gráfico de faixas (padrão: assets/grafico.svg)\n  \
ara213 serve                sobe a UI em 127.0.0.1:{PORTA}\n  \
ara213 --version            versão\n\nRessalva: sugestão explicável; decisão final sempre humana.");
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        Some("demo") => print!("{}", relatorio_texto(&nucleo::demo())),
        Some("triar") => {
            let Some(caminho) = args.get(1) else {
                eprintln!("uso: ara213 triar <arquivo.json>"); std::process::exit(2);
            };
            let conteudo = std::fs::read_to_string(caminho).unwrap_or_else(|e| {
                eprintln!("não li {caminho}: {e}"); std::process::exit(1);
            });
            match json::parse(&conteudo).and_then(|v| nucleo::analisar(&v)) {
                Ok(r) => print!("{}", relatorio_texto(&r)),
                Err(e) => { eprintln!("erro: {e}"); std::process::exit(1); }
            }
        }
        Some("grafico") => {
            let saida = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            let svg = grafico_svg(&nucleo::demo());
            if saida == "-" { print!("{svg}"); } else {
                std::fs::write(saida, svg).unwrap_or_else(|e| {
                    eprintln!("não escrevi {saida}: {e}"); std::process::exit(1);
                });
                println!("gráfico escrito em {saida}");
            }
        }
        Some("serve") => { if let Err(e) = servir() { eprintln!("servidor: {e}"); std::process::exit(1); } }
        Some("--version") | Some("-V") => println!("{VERSAO}"),
        _ => uso(),
    }
}

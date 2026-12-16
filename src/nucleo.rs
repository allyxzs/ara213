//! Núcleo da Moderação Justa: triagem transparente de casos.
//!
//! A pontuação é explicável (cada parcela aparece no resultado) e a
//! faixa é apenas uma SUGESTÃO de encaminhamento: nenhuma ação é
//! automática e toda decisão final é humana.

use crate::json::{self, Valor};

#[derive(Debug, Clone, PartialEq)]
pub struct Regra { pub id: String, pub titulo: String, pub severidade: i64 }

#[derive(Debug, Clone, PartialEq)]
pub struct Caso {
    pub id: String,
    pub autor: String,
    pub regra: String,
    pub descricao: String,
    pub reincidencia: i64,
    pub denuncias: i64,
    pub atenuante: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Triado {
    pub id: String,
    pub autor: String,
    pub regra: String,
    pub regra_titulo: String,
    pub descricao: String,
    pub pontuacao: i64,
    pub faixa: String,
    pub sugestao: String,
    pub prazo_horas: i64,
    pub parcelas: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Relatorio {
    pub comunidade: String,
    pub fila: Vec<Triado>,
    pub por_faixa: Vec<(String, i64)>,
}

pub const FAIXAS: [&str; 4] = ["arquivar", "advertencia", "suspensao", "escalonar"];

/// Mascara segredos que aparecerem na descrição (token=…, senha=…,
/// Bearer …, api_key=…) antes de qualquer saída.
pub fn mascarar(texto: &str) -> String {
    let chaves = ["token", "senha", "secret", "api_key", "apikey", "chave", "password"];
    let mut saida: Vec<String> = Vec::new();
    let mut anterior_bearer = false;
    for palavra in texto.split_whitespace() {
        if anterior_bearer {
            saida.push("••••".to_string());
            anterior_bearer = false;
            continue;
        }
        anterior_bearer = palavra.eq_ignore_ascii_case("bearer");
        if let Some((k, _)) = palavra.split_once('=') {
            if chaves.iter().any(|c| k.to_lowercase().contains(c)) {
                saida.push(format!("{k}=••••"));
                continue;
            }
        }
        saida.push(palavra.to_string());
    }
    saida.join(" ")
}

fn campo_texto(v: &Valor, chave: &str) -> String {
    v.get(chave).and_then(|x| x.texto()).unwrap_or("").to_string()
}
fn campo_num(v: &Valor, chave: &str) -> i64 {
    v.get(chave).and_then(|x| x.numero()).unwrap_or(0.0) as i64
}

pub fn analisar(raiz: &Valor) -> Result<Relatorio, String> {
    let comunidade = {
        let c = campo_texto(raiz, "comunidade");
        if c.is_empty() { "comunidade sem nome".to_string() } else { c }
    };
    let regras_json = raiz.get("regras").and_then(|v| v.lista())
        .ok_or("campo 'regras' (lista) é obrigatório")?;
    let mut regras: Vec<Regra> = Vec::new();
    for r in regras_json {
        let sev = campo_num(r, "severidade");
        if !(1..=5).contains(&sev) {
            return Err(format!("severidade fora de 1–5 na regra {}", campo_texto(r, "id")));
        }
        regras.push(Regra { id: campo_texto(r, "id"), titulo: campo_texto(r, "titulo"), severidade: sev });
    }
    if regras.is_empty() { return Err("informe ao menos uma regra".to_string()); }
    let casos_json = raiz.get("casos").and_then(|v| v.lista())
        .ok_or("campo 'casos' (lista) é obrigatório")?;
    let mut fila: Vec<Triado> = Vec::new();
    for c in casos_json {
        let caso = Caso {
            id: campo_texto(c, "id"),
            autor: campo_texto(c, "autor"),
            regra: campo_texto(c, "regra"),
            descricao: campo_texto(c, "descricao"),
            reincidencia: campo_num(c, "reincidencia").max(0),
            denuncias: campo_num(c, "denuncias").max(0),
            atenuante: c.get("atenuante").and_then(|v| v.bool()).unwrap_or(false),
        };
        let regra = regras.iter().find(|r| r.id == caso.regra)
            .ok_or_else(|| format!("caso {} cita regra desconhecida: {}", caso.id, caso.regra))?;
        fila.push(triar(&caso, regra));
    }
    fila.sort_by(|a, b| b.pontuacao.cmp(&a.pontuacao).then(a.id.cmp(&b.id)));
    let por_faixa = FAIXAS.iter().map(|f| {
        (f.to_string(), fila.iter().filter(|t| &t.faixa == f).count() as i64)
    }).collect();
    Ok(Relatorio { comunidade, fila, por_faixa })
}

pub fn triar(caso: &Caso, regra: &Regra) -> Triado {
    let base = regra.severidade * 12;
    let reinc = caso.reincidencia.min(4) * 6;
    let den = caso.denuncias.min(10);
    let aten = if caso.atenuante { -15 } else { 0 };
    let pontuacao = (base + reinc + den + aten).clamp(0, 100);
    let (faixa, sugestao, prazo) = if pontuacao >= 75 {
        ("escalonar", "Escalonar para revisão humana urgente (possível risco à segurança)", 4)
    } else if pontuacao >= 50 {
        ("suspensao", "Sugerir suspensão temporária — confirmar com uma pessoa moderadora", 24)
    } else if pontuacao >= 25 {
        ("advertencia", "Advertência educativa citando a regra e oferecendo conversa", 48)
    } else {
        ("arquivar", "Arquivar com registro; sem sanção, manter histórico para contexto", 72)
    };
    let mut parcelas = vec![format!("severidade da regra {} × 12 = {base}", regra.severidade)];
    if reinc > 0 { parcelas.push(format!("reincidência ({}×, teto 4) = +{reinc}", caso.reincidencia)); }
    if den > 0 { parcelas.push(format!("denúncias ({}, teto 10) = +{den}", caso.denuncias)); }
    if aten < 0 { parcelas.push("contexto atenuante = −15".to_string()); }
    Triado {
        id: caso.id.clone(),
        autor: caso.autor.clone(),
        regra: caso.regra.clone(),
        regra_titulo: regra.titulo.clone(),
        descricao: mascarar(&caso.descricao),
        pontuacao,
        faixa: faixa.to_string(),
        sugestao: sugestao.to_string(),
        prazo_horas: prazo,
        parcelas,
    }
}

pub fn relatorio_json(r: &Relatorio) -> String {
    let fila: Vec<String> = r.fila.iter().map(|t| format!(
        "{{\"id\":{},\"autor\":{},\"regra\":{},\"regra_titulo\":{},\"descricao\":{},\"pontuacao\":{},\"faixa\":{},\"sugestao\":{},\"prazo_horas\":{},\"parcelas\":[{}],\"decisao_humana_obrigatoria\":true,\"acao_automatica\":false}}",
        json::texto(&t.id), json::texto(&t.autor), json::texto(&t.regra),
        json::texto(&t.regra_titulo), json::texto(&t.descricao), t.pontuacao,
        json::texto(&t.faixa), json::texto(&t.sugestao), t.prazo_horas,
        t.parcelas.iter().map(|p| json::texto(p)).collect::<Vec<_>>().join(",")
    )).collect();
    let faixas: Vec<String> = r.por_faixa.iter()
        .map(|(f, n)| format!("{{\"faixa\":{},\"total\":{n}}}", json::texto(f))).collect();
    format!(
        "{{\"comunidade\":{},\"total_casos\":{},\"fila\":[{}],\"por_faixa\":[{}],\"ressalva\":\"Triagem é sugestão explicável; nenhuma sanção é automática e a decisão final é sempre humana.\"}}",
        json::texto(&r.comunidade), r.fila.len(), fila.join(","), faixas.join(","))
}

pub fn relatorio_texto(r: &Relatorio) -> String {
    let mut s = format!("⚖️  Moderação Justa — {}\n{} caso(s) na fila (ordem de prioridade):\n",
        r.comunidade, r.fila.len());
    for t in &r.fila {
        s.push_str(&format!(
            "\n[{}] {} · {} ({}) — {} pts · faixa {}\n    {}\n    conta: {}\n    sugestão: {} · prazo {}h · decisão humana obrigatória\n",
            t.id, t.autor, t.regra_titulo, t.regra, t.pontuacao, t.faixa,
            t.descricao, t.parcelas.join("; "), t.sugestao, t.prazo_horas));
    }
    s.push_str("\nPor faixa: ");
    s.push_str(&r.por_faixa.iter().map(|(f, n)| format!("{f}={n}")).collect::<Vec<_>>().join(" · "));
    s.push_str("\nRessalva: triagem é sugestão explicável; nenhuma sanção é automática e a decisão final é sempre humana.\n");
    s
}

pub fn demo_json() -> &'static str {
    r#"{
  "comunidade": "Clube de Leitura Aurora (fictício)",
  "regras": [
    {"id": "R1", "titulo": "Respeito nas conversas", "severidade": 3},
    {"id": "R2", "titulo": "Sem spam nem autopromoção repetida", "severidade": 2},
    {"id": "R3", "titulo": "Segurança: sem expor dados pessoais de terceiros", "severidade": 5},
    {"id": "R4", "titulo": "Spoilers só no canal marcado", "severidade": 1}
  ],
  "casos": [
    {"id": "C-01", "autor": "participante-azul", "regra": "R4", "descricao": "Postou o final do livro no canal geral sem aviso.", "reincidencia": 0, "denuncias": 2, "atenuante": true},
    {"id": "C-02", "autor": "participante-verde", "regra": "R2", "descricao": "Divulgou o próprio curso 6 vezes na mesma tarde.", "reincidencia": 2, "denuncias": 5, "atenuante": false},
    {"id": "C-03", "autor": "participante-cinza", "regra": "R3", "descricao": "Publicou telefone de outra pessoa no tópico aberto.", "reincidencia": 1, "denuncias": 9, "atenuante": false},
    {"id": "C-04", "autor": "participante-rosa", "regra": "R1", "descricao": "Respondeu com ironia pesada numa discussão sobre o capítulo 8; pediu desculpas depois.", "reincidencia": 0, "denuncias": 3, "atenuante": true},
    {"id": "C-05", "autor": "participante-preto", "regra": "R1", "descricao": "Ataques pessoais repetidos a dois membros, mesmo após aviso.", "reincidencia": 3, "denuncias": 8, "atenuante": false},
    {"id": "C-06", "autor": "participante-amarelo", "regra": "R2", "descricao": "Link de afiliado sem declarar; token=exemplo-ficticio-123 vazou no print anexo.", "reincidencia": 0, "denuncias": 1, "atenuante": false}
  ]
}"#
}

pub fn demo() -> Relatorio {
    analisar(&json::parse(demo_json()).expect("demo válida")).expect("demo analisável")
}

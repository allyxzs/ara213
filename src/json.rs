//! JSON mínimo (só stdlib): parser recursivo + escape para saída.

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Texto(String),
    Bool(bool),
    Numero(f64),
    Lista(Vec<Valor>),
    Objeto(Vec<(String, Valor)>),
}

impl Valor {
    pub fn get(&self, chave: &str) -> Option<&Valor> {
        match self {
            Valor::Objeto(pares) => pares.iter().find(|(k, _)| k == chave).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn texto(&self) -> Option<&str> {
        match self { Valor::Texto(s) => Some(s), _ => None }
    }
    pub fn numero(&self) -> Option<f64> {
        match self { Valor::Numero(n) => Some(*n), _ => None }
    }
    pub fn bool(&self) -> Option<bool> {
        match self { Valor::Bool(b) => Some(*b), _ => None }
    }
    pub fn lista(&self) -> Option<&Vec<Valor>> {
        match self { Valor::Lista(l) => Some(l), _ => None }
    }
}

pub fn escapar(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub fn texto(s: &str) -> String { format!("\"{}\"", escapar(s)) }

struct Parser { chars: Vec<char>, i: usize }

impl Parser {
    fn pular(&mut self) {
        while self.i < self.chars.len() && self.chars[self.i].is_whitespace() { self.i += 1; }
    }
    fn espiar(&mut self) -> Option<char> { self.pular(); self.chars.get(self.i).copied() }
    fn ler_texto(&mut self) -> Result<String, String> {
        self.pular();
        if self.chars.get(self.i) != Some(&'"') {
            return Err(format!("esperado texto na posição {}", self.i));
        }
        self.i += 1;
        let mut s = String::new();
        while self.i < self.chars.len() {
            match self.chars[self.i] {
                '"' => { self.i += 1; return Ok(s); }
                '\\' => {
                    self.i += 1;
                    match self.chars.get(self.i) {
                        Some('n') => s.push('\n'),
                        Some('t') => s.push('\t'),
                        Some('r') => s.push('\r'),
                        Some('u') => {
                            let hex: String = self.chars.iter().skip(self.i + 1).take(4).collect();
                            let n = u32::from_str_radix(&hex, 16)
                                .map_err(|_| "escape \\u inválido".to_string())?;
                            s.push(char::from_u32(n).unwrap_or('�'));
                            self.i += 4;
                        }
                        Some(outro) => s.push(*outro),
                        None => break,
                    }
                    self.i += 1;
                }
                c => { s.push(c); self.i += 1; }
            }
        }
        Err("texto não fechado".to_string())
    }
    fn valor(&mut self) -> Result<Valor, String> {
        match self.espiar() {
            Some('{') => {
                self.i += 1;
                let mut pares = Vec::new();
                if self.espiar() == Some('}') { self.i += 1; return Ok(Valor::Objeto(pares)); }
                loop {
                    let chave = self.ler_texto()?;
                    if self.espiar() != Some(':') { return Err(format!("esperado ':' depois de {chave}")); }
                    self.i += 1;
                    let v = self.valor()?;
                    pares.push((chave, v));
                    match self.espiar() {
                        Some(',') => { self.i += 1; }
                        Some('}') => { self.i += 1; break; }
                        _ => return Err("esperado ',' ou '}'".to_string()),
                    }
                }
                Ok(Valor::Objeto(pares))
            }
            Some('[') => {
                self.i += 1;
                let mut itens = Vec::new();
                if self.espiar() == Some(']') { self.i += 1; return Ok(Valor::Lista(itens)); }
                loop {
                    itens.push(self.valor()?);
                    match self.espiar() {
                        Some(',') => { self.i += 1; }
                        Some(']') => { self.i += 1; break; }
                        _ => return Err("esperado ',' ou ']'".to_string()),
                    }
                }
                Ok(Valor::Lista(itens))
            }
            Some('"') => Ok(Valor::Texto(self.ler_texto()?)),
            Some(_) => {
                let inicio = self.i;
                while self.i < self.chars.len()
                    && !matches!(self.chars[self.i], ',' | '}' | ']' | ' ' | '\n' | '\t' | '\r') {
                    self.i += 1;
                }
                let bruto: String = self.chars[inicio..self.i].iter().collect();
                match bruto.as_str() {
                    "true" => Ok(Valor::Bool(true)),
                    "false" => Ok(Valor::Bool(false)),
                    "null" => Ok(Valor::Texto(String::new())),
                    _ => bruto.parse::<f64>().map(Valor::Numero)
                        .map_err(|_| format!("valor inválido: {bruto}")),
                }
            }
            None => Err("fim inesperado do JSON".to_string()),
        }
    }
}

pub fn parse(entrada: &str) -> Result<Valor, String> {
    let mut p = Parser { chars: entrada.chars().collect(), i: 0 };
    let v = p.valor()?;
    if p.espiar().is_some() { return Err("conteúdo extra depois do JSON".to_string()); }
    Ok(v)
}

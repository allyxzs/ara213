//! Gráfico SVG determinístico: casos por faixa de encaminhamento.

use crate::nucleo::Relatorio;

pub fn grafico_svg(r: &Relatorio) -> String {
    let cores = ["#5b6472", "#ffb020", "#ff5a3c", "#ff2244"];
    let rotulos = ["arquivar", "advertência", "suspensão*", "escalonar"];
    let max = r.por_faixa.iter().map(|(_, n)| *n).max().unwrap_or(1).max(1);
    let mut barras = String::new();
    for (i, (_, n)) in r.por_faixa.iter().enumerate() {
        let x = 90 + i * 150;
        let h = (*n as f64 / max as f64 * 220.0) as i64;
        let y = 300 - h;
        barras.push_str(&format!(
            "<rect x=\"{x}\" y=\"{y}\" width=\"90\" height=\"{h}\" rx=\"10\" fill=\"{}\"/>\
             <text x=\"{}\" y=\"{}\" fill=\"#f5f5f7\" font-size=\"30\" font-weight=\"bold\" text-anchor=\"middle\">{n}</text>\
             <text x=\"{}\" y=\"330\" fill=\"#a7adb8\" font-size=\"16\" text-anchor=\"middle\">{}</text>",
            cores[i], x + 45, y - 12, x + 45, rotulos[i]));
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"760\" height=\"380\" viewBox=\"0 0 760 380\">\
         <rect width=\"760\" height=\"380\" rx=\"24\" fill=\"#0a0a0c\"/>\
         <text x=\"40\" y=\"52\" fill=\"#f5f5f7\" font-size=\"26\" font-weight=\"bold\" font-family=\"sans-serif\">ARA 213 · Moderação Justa</text>\
         <text x=\"40\" y=\"80\" fill=\"#ff4455\" font-size=\"16\" font-family=\"sans-serif\">casos por faixa de encaminhamento (demo)</text>\
         <g font-family=\"sans-serif\">{barras}</g>\
         <text x=\"40\" y=\"362\" fill=\"#6b7280\" font-size=\"13\" font-family=\"sans-serif\">* suspensão é sugestão; decisão final sempre humana</text></svg>\n")
}

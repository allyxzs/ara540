//! Gráfico SVG gerado pelo próprio código: pontos de cada matéria do
//! briefing demo, em papel de jornal.

use crate::nucleo;

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

pub fn grafico_svg() -> String {
    let b = nucleo::demo();
    let largura = 820;
    let altura = 150 + 52 * b.selecionados.len() as i32 + 30;
    let max = b
        .selecionados
        .iter()
        .map(|s| s.pontos)
        .fold(1.0f64, f64::max);
    let mut out = String::new();
    out.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{largura}\" height=\"{altura}\" viewBox=\"0 0 {largura} {altura}\" role=\"img\">\n"
    ));
    out.push_str(&format!(
        "<rect width=\"{largura}\" height=\"{altura}\" fill=\"#f7f1de\"/>\n"
    ));
    out.push_str("<text x=\"36\" y=\"48\" font-family=\"Georgia,serif\" font-size=\"27\" font-weight=\"bold\" fill=\"#1d1a14\">ARA 540 · O BRIEFING SEM RUÍDO</text>\n");
    out.push_str("<line x1=\"36\" y1=\"62\" x2=\"784\" y2=\"62\" stroke=\"#1d1a14\" stroke-width=\"3\"/>\n");
    out.push_str("<line x1=\"36\" y1=\"68\" x2=\"784\" y2=\"68\" stroke=\"#1d1a14\" stroke-width=\"1\"/>\n");
    out.push_str(&format!(
        "<text x=\"36\" y=\"92\" font-family=\"Georgia,serif\" font-size=\"14\" fill=\"#5a5344\">{} textos recebidos · {} no briefing · {} descartados · leitura de {:.1} min</text>\n",
        b.total_recebidos,
        b.selecionados.len(),
        b.descartados.len(),
        b.minutos_total
    ));
    for (i, s) in b.selecionados.iter().enumerate() {
        let y = 118 + 52 * i as i32;
        let w = (360.0 * s.pontos / max).round() as i32;
        let titulo: String = s.artigo.titulo.chars().take(46).collect();
        out.push_str(&format!(
            "<text x=\"36\" y=\"{}\" font-family=\"Georgia,serif\" font-size=\"15\" fill=\"#1d1a14\">{}ª {}</text>\n",
            y + 16,
            i + 1,
            esc(&titulo)
        ));
        out.push_str(&format!(
            "<rect x=\"36\" y=\"{}\" width=\"{}\" height=\"14\" fill=\"#8c2f1b\"/>\n",
            y + 22,
            w.max(4)
        ));
        out.push_str(&format!(
            "<text x=\"{}\" y=\"{}\" font-family=\"Georgia,serif\" font-size=\"14\" fill=\"#1d1a14\">{:.1} pts · {} · {}</text>\n",
            44 + w.max(4),
            y + 34,
            s.pontos,
            esc(&s.artigo.fonte),
            esc(&s.artigo.tema)
        ));
    }
    out.push_str("</svg>\n");
    out
}

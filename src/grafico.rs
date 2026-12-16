//! Gráfico SVG determinístico: dispersão resistência × custo dos
//! candidatos da demo, com a fronteira de Pareto em destaque.

use crate::json::escapar;
use crate::materiais::resultado_demo;

pub fn grafico_svg() -> String {
    let r = resultado_demo();
    let (largura, altura) = (820, 500);
    let (x0, y_base, larg_util, alt_util) = (90.0_f64, 420.0_f64, 640.0_f64, 300.0_f64);
    let custo_max = 520.0;
    let resist_max = 1600.0;
    let px = |custo: f64| x0 + custo / custo_max * larg_util;
    let py = |resist: f64| y_base - resist / resist_max * alt_util;
    let mut s: Vec<String> = vec![
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\">",
            largura, altura, largura, altura
        ),
        "<rect width=\"100%\" height=\"100%\" fill=\"#e8f0ee\"/>".to_string(),
        "<text x=\"40\" y=\"40\" font-family=\"Georgia,serif\" font-size=\"21\" fill=\"#14524a\">\
ARA 971 · Materiais por IA — triagem simulada</text>"
            .to_string(),
        format!(
            "<text x=\"40\" y=\"64\" font-family=\"monospace\" font-size=\"12.5\" fill=\"#3d7a6e\">\
{} candidatos fictícios · {} na fronteira de Pareto (anel dourado) · não é descoberta real</text>",
            r.avaliados.len(),
            r.fronteira.len()
        ),
    ];
    // grade do azulejo
    for i in 0..=4 {
        let custo = custo_max * i as f64 / 4.0;
        s.push(format!(
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#b9d4cd\" stroke-width=\"1\"/>",
            px(custo), y_base - alt_util, px(custo), y_base
        ));
        s.push(format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"monospace\" font-size=\"11\" fill=\"#3d7a6e\" text-anchor=\"middle\">{:.0}</text>",
            px(custo), y_base + 20.0, custo
        ));
        let resist = resist_max * i as f64 / 4.0;
        s.push(format!(
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#b9d4cd\" stroke-width=\"1\"/>",
            x0, py(resist), x0 + larg_util, py(resist)
        ));
        s.push(format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"monospace\" font-size=\"11\" fill=\"#3d7a6e\" text-anchor=\"end\">{:.0}</text>",
            x0 - 8.0, py(resist) + 4.0, resist
        ));
    }
    s.push(format!(
        "<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"monospace\" font-size=\"12\" fill=\"#14524a\" text-anchor=\"middle\">custo fictício (R$/kg) →</text>",
        x0 + larg_util / 2.0, y_base + 44.0
    ));
    s.push(format!(
        "<text x=\"26\" y=\"{:.1}\" font-family=\"monospace\" font-size=\"12\" fill=\"#14524a\" transform=\"rotate(-90 26 {:.1})\" text-anchor=\"middle\">resistência fictícia (MPa) →</text>",
        y_base - alt_util / 2.0, y_base - alt_util / 2.0
    ));
    for a in &r.avaliados {
        let c = &a.candidato;
        let (cx, cy) = (px(c.custo_kg), py(c.resistencia_mpa));
        if a.pareto {
            s.push(format!(
                "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"15\" fill=\"none\" stroke=\"#c99700\" stroke-width=\"3\"/>",
                cx, cy
            ));
        }
        s.push(format!(
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"9\" fill=\"{}\" stroke=\"#14524a\" stroke-width=\"1.5\"/>",
            cx, cy, if a.pareto { "#f2b705" } else { "#2a9d8f" }
        ));
        s.push(format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"monospace\" font-size=\"11\" fill=\"#14524a\">{}. {}</text>",
            cx + 13.0, cy + 4.0, a.posicao, escapar(&c.nome)
        ));
    }
    s.push(format!(
        "<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"11.5\" fill=\"#3d7a6e\">\
número = posição no ranking por score · propriedades de brinquedo com incerteza declarada</text>",
        altura - 14
    ));
    s.push("</svg>".to_string());
    s.join("\n") + "\n"
}

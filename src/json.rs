//! JSON mínimo escrito à mão (sem crates): serialização da API.

use crate::materiais::{Avaliado, Candidato, Resultado, AVISO};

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

fn aspas(s: &str) -> String {
    format!("\"{}\"", escapar(s))
}

pub fn candidato_json(c: &Candidato) -> String {
    format!(
        "{{\"nome\":{},\"composicao\":{},\"resistenciaMPa\":{},\"condutividade\":{},\
\"custoKg\":{},\"densidade\":{},\"incertezaPct\":{}}}",
        aspas(&c.nome),
        aspas(&c.composicao),
        c.resistencia_mpa,
        c.condutividade,
        c.custo_kg,
        c.densidade,
        c.incerteza_pct
    )
}

fn avaliado_json(a: &Avaliado) -> String {
    let c = &a.candidato;
    format!(
        "{{\"posicao\":{},\"nome\":{},\"composicao\":{},\"resistenciaMPa\":{},\
\"condutividade\":{},\"custoKg\":{},\"densidade\":{},\"incertezaPct\":{},\
\"score\":{:.4},\"scoreMin\":{:.4},\"scoreMax\":{:.4},\"pareto\":{}}}",
        a.posicao,
        aspas(&c.nome),
        aspas(&c.composicao),
        c.resistencia_mpa,
        c.condutividade,
        c.custo_kg,
        c.densidade,
        c.incerteza_pct,
        a.score,
        a.score_min,
        a.score_max,
        a.pareto
    )
}

pub fn resultado_json(r: &Resultado) -> String {
    let avaliados: Vec<String> = r.avaliados.iter().map(avaliado_json).collect();
    let fronteira: Vec<String> = r.fronteira.iter().map(|n| aspas(n)).collect();
    format!(
        "{{\"aviso\":{},\"pesos\":{{\"resistencia\":{:.4},\"condutividade\":{:.4},\
\"custo\":{:.4},\"densidade\":{:.4}}},\"avaliados\":[{}],\"fronteira\":[{}]}}",
        aspas(AVISO),
        r.pesos.resistencia,
        r.pesos.condutividade,
        r.pesos.custo,
        r.pesos.densidade,
        avaliados.join(","),
        fronteira.join(",")
    )
}

pub fn demo_json() -> String {
    let candidatos: Vec<String> = crate::materiais::candidatos_demo()
        .iter()
        .map(candidato_json)
        .collect();
    format!(
        "{{\"candidatos\":[{}],\"resultado\":{}}}",
        candidatos.join(","),
        resultado_json(&crate::materiais::resultado_demo())
    )
}

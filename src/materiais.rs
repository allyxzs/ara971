//! Núcleo do ARA 971 — Materiais por IA.
//!
//! Triagem SIMULADA e rotulada de candidatos fictícios: propriedades
//! estimadas por regras de brinquedo (normalização min–max e pesos),
//! fronteira de Pareto e incerteza declarada por candidato.
//! Não é descoberta real de materiais, não roda simulação física,
//! não usa IA de verdade nem rede, e não substitui ensaio em laboratório.

pub const AVISO: &str = "Simulação rotulada: candidatos fictícios e propriedades estimadas \
por regras de brinquedo. Não é descoberta real de materiais, não usa IA de verdade \
nem substitui ensaio em laboratório.";

#[derive(Debug, Clone, PartialEq)]
pub struct Candidato {
    pub nome: String,
    pub composicao: String,
    pub resistencia_mpa: f64,
    pub condutividade: f64, // MS/m (fictício)
    pub custo_kg: f64,      // R$/kg (fictício)
    pub densidade: f64,     // g/cm³ (fictício)
    pub incerteza_pct: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pesos {
    pub resistencia: f64,
    pub condutividade: f64,
    pub custo: f64,
    pub densidade: f64,
}

impl Default for Pesos {
    fn default() -> Self {
        Pesos { resistencia: 0.40, condutividade: 0.30, custo: 0.20, densidade: 0.10 }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Avaliado {
    pub candidato: Candidato,
    pub score: f64,       // 0..1
    pub score_min: f64,   // score com a incerteza declarada
    pub score_max: f64,
    pub pareto: bool,
    pub posicao: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Resultado {
    pub pesos: Pesos, // já normalizados (soma 1)
    pub avaliados: Vec<Avaliado>, // ordenados por score desc
    pub fronteira: Vec<String>,   // nomes na fronteira de Pareto
}

pub fn validar(candidatos: &[Candidato]) -> Result<(), String> {
    if candidatos.is_empty() {
        return Err("nenhum candidato na lista".to_string());
    }
    if candidatos.len() > 200 {
        return Err("no máximo 200 candidatos".to_string());
    }
    let mut nomes: Vec<String> = Vec::new();
    for c in candidatos {
        if c.nome.trim().is_empty() {
            return Err("candidato sem nome".to_string());
        }
        let chave = c.nome.to_lowercase();
        if nomes.contains(&chave) {
            return Err(format!("candidato duplicado: '{}'", c.nome));
        }
        nomes.push(chave);
        for (campo, valor) in [
            ("resistenciaMPa", c.resistencia_mpa),
            ("condutividade", c.condutividade),
            ("custoKg", c.custo_kg),
            ("densidade", c.densidade),
            ("incertezaPct", c.incerteza_pct),
        ] {
            if !valor.is_finite() || valor < 0.0 {
                return Err(format!("'{}': campo {} precisa ser número >= 0", c.nome, campo));
            }
        }
        if c.incerteza_pct > 100.0 {
            return Err(format!("'{}': incertezaPct precisa estar entre 0 e 100", c.nome));
        }
    }
    Ok(())
}

fn normalizar_pesos(p: Pesos) -> Result<Pesos, String> {
    let soma = p.resistencia + p.condutividade + p.custo + p.densidade;
    if ![p.resistencia, p.condutividade, p.custo, p.densidade]
        .iter()
        .all(|v| v.is_finite() && *v >= 0.0)
        || soma <= 0.0
    {
        return Err("pesos precisam ser números >= 0 com soma positiva".to_string());
    }
    Ok(Pesos {
        resistencia: p.resistencia / soma,
        condutividade: p.condutividade / soma,
        custo: p.custo / soma,
        densidade: p.densidade / soma,
    })
}

/// Domina = pelo menos tão bom em tudo (resistência/condutividade altas,
/// custo/densidade baixos) e estritamente melhor em algo.
pub fn domina(a: &Candidato, b: &Candidato) -> bool {
    let nao_pior = a.resistencia_mpa >= b.resistencia_mpa
        && a.condutividade >= b.condutividade
        && a.custo_kg <= b.custo_kg
        && a.densidade <= b.densidade;
    let melhor_em_algo = a.resistencia_mpa > b.resistencia_mpa
        || a.condutividade > b.condutividade
        || a.custo_kg < b.custo_kg
        || a.densidade < b.densidade;
    nao_pior && melhor_em_algo
}

fn faixa(valores: &[f64]) -> (f64, f64) {
    let min = valores.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = valores.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    (min, max)
}

/// Normaliza para 0..1; faixa degenerada (todos iguais) vale 0,5.
fn norm(valor: f64, min: f64, max: f64) -> f64 {
    if (max - min).abs() < f64::EPSILON {
        0.5
    } else {
        (valor - min) / (max - min)
    }
}

pub fn triar(candidatos: &[Candidato], pesos: Pesos) -> Result<Resultado, String> {
    validar(candidatos)?;
    let pesos = normalizar_pesos(pesos)?;
    let (rmin, rmax) = faixa(&candidatos.iter().map(|c| c.resistencia_mpa).collect::<Vec<_>>());
    let (cmin, cmax) = faixa(&candidatos.iter().map(|c| c.condutividade).collect::<Vec<_>>());
    let (umin, umax) = faixa(&candidatos.iter().map(|c| c.custo_kg).collect::<Vec<_>>());
    let (dmin, dmax) = faixa(&candidatos.iter().map(|c| c.densidade).collect::<Vec<_>>());

    let mut avaliados: Vec<Avaliado> = candidatos
        .iter()
        .map(|c| {
            let score = pesos.resistencia * norm(c.resistencia_mpa, rmin, rmax)
                + pesos.condutividade * norm(c.condutividade, cmin, cmax)
                + pesos.custo * (1.0 - norm(c.custo_kg, umin, umax))
                + pesos.densidade * (1.0 - norm(c.densidade, dmin, dmax));
            let margem = score * c.incerteza_pct / 100.0;
            let pareto = !candidatos.iter().any(|outro| domina(outro, c));
            Avaliado {
                candidato: c.clone(),
                score,
                score_min: (score - margem).max(0.0),
                score_max: (score + margem).min(1.0),
                pareto,
                posicao: 0,
            }
        })
        .collect();
    avaliados.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.candidato.nome.cmp(&b.candidato.nome))
    });
    for (i, a) in avaliados.iter_mut().enumerate() {
        a.posicao = i + 1;
    }
    let fronteira = avaliados
        .iter()
        .filter(|a| a.pareto)
        .map(|a| a.candidato.nome.clone())
        .collect();
    Ok(Resultado { pesos, avaliados, fronteira })
}

/// Candidatos fictícios da demo (determinísticos, rotulados).
pub fn candidatos_demo() -> Vec<Candidato> {
    let dados: [(&str, &str, f64, f64, f64, f64, f64); 10] = [
        ("Liga Aurora-9", "Al-Li fictícia", 620.0, 18.0, 145.0, 2.6, 12.0),
        ("Cerâmica Vale", "SiC fictícia", 890.0, 0.4, 340.0, 4.8, 18.0),
        ("Aço Litoral X", "Fe-Cr fictício", 540.0, 7.0, 18.0, 7.8, 6.0),
        ("Polímero Rede Viva", "polímero fictício", 180.0, 0.02, 90.0, 1.9, 22.0),
        ("Titânio Serra", "Ti fictício", 980.0, 2.4, 320.0, 4.5, 9.0),
        ("Cobre-Grafite CG-3", "Cu-C fictício", 310.0, 48.0, 96.0, 6.9, 8.0),
        ("Vidro Metálico Neblina", "liga amorfa fictícia", 1450.0, 0.9, 480.0, 6.1, 25.0),
        ("Magnésio Pluma", "Mg fictício", 290.0, 12.0, 74.0, 1.7, 14.0),
        ("Superliga Fornalha", "Ni fictícia", 600.0, 4.0, 300.0, 8.4, 10.0),
        ("Espuma Cerâmica Oca", "espuma fictícia", 95.0, 0.05, 41.0, 0.6, 20.0),
    ];
    dados
        .iter()
        .map(|(nome, comp, r, cond, custo, dens, inc)| Candidato {
            nome: nome.to_string(),
            composicao: comp.to_string(),
            resistencia_mpa: *r,
            condutividade: *cond,
            custo_kg: *custo,
            densidade: *dens,
            incerteza_pct: *inc,
        })
        .collect()
}

pub fn resultado_demo() -> Resultado {
    triar(&candidatos_demo(), Pesos::default()).expect("demo válida")
}

/// Formata com vírgula decimal (pt-BR), 4 casas.
pub fn fmt4(v: f64) -> String {
    format!("{:.4}", v).replace('.', ",")
}

pub fn relatorio(r: &Resultado) -> String {
    let mut s = String::new();
    s.push_str("ARA 971 — Materiais por IA (azulejos de laboratório)\n");
    s.push_str(AVISO);
    s.push('\n');
    s.push_str(&format!(
        "pesos: resistencia={} condutividade={} custo={} densidade={}\n",
        fmt4(r.pesos.resistencia),
        fmt4(r.pesos.condutividade),
        fmt4(r.pesos.custo),
        fmt4(r.pesos.densidade)
    ));
    s.push_str(&format!("candidatos: {}\n", r.avaliados.len()));
    for a in &r.avaliados {
        let c = &a.candidato;
        s.push_str(&format!(
            "{:>2}. {:<24} score {} (faixa {}–{}, incerteza ±{:.0}%){} · {} MPa · {} MS/m · R$ {:.0}/kg · {} g/cm³ · {}\n",
            a.posicao,
            c.nome,
            fmt4(a.score),
            fmt4(a.score_min),
            fmt4(a.score_max),
            c.incerteza_pct,
            if a.pareto { " · PARETO" } else { "" },
            c.resistencia_mpa,
            c.condutividade,
            c.custo_kg,
            c.densidade,
            c.composicao
        ));
    }
    s.push_str(&format!(
        "fronteira_de_pareto: {} candidato(s): {}\n",
        r.fronteira.len(),
        r.fronteira.join(", ")
    ));
    s
}

// ---- leitura mínima de JSON (sem crates) ----

fn campo_texto(trecho: &str, chave: &str) -> Option<String> {
    let padrao = format!("\"{}\"", chave);
    let pos = trecho.find(&padrao)? + padrao.len();
    let resto = trecho[pos..].trim_start();
    let resto = resto.strip_prefix(':')?.trim_start();
    let resto = resto.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = resto.chars();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => return Some(out),
            '\\' => match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some(outro) => out.push(outro),
                None => return None,
            },
            outro => out.push(outro),
        }
    }
    None
}

fn campo_numero(trecho: &str, chave: &str) -> Option<f64> {
    let padrao = format!("\"{}\"", chave);
    let pos = trecho.find(&padrao)? + padrao.len();
    let resto = trecho[pos..].trim_start();
    let resto = resto.strip_prefix(':')?.trim_start();
    let fim = resto
        .find(|ch: char| !(ch.is_ascii_digit() || matches!(ch, '-' | '+' | '.' | 'e' | 'E')))
        .unwrap_or(resto.len());
    if fim == 0 {
        return None;
    }
    resto[..fim].parse::<f64>().ok()
}

/// Lê candidatos de um JSON: lista pura ou `{"candidatos":[...]}`,
/// com pesos opcionais `pesoResistencia` etc. no nível de cima.
pub fn analisar_json(texto: &str) -> Result<(Vec<Candidato>, Pesos), String> {
    let mut candidatos = Vec::new();
    for trecho in texto.split('{').skip(1) {
        let nome = match campo_texto(trecho, "nome") {
            Some(n) => n,
            None => continue, // objeto de pesos / invólucro
        };
        let obrigatorio = |chave: &str| -> Result<f64, String> {
            campo_numero(trecho, chave)
                .ok_or_else(|| format!("candidato '{}': campo {} ausente ou inválido", nome, chave))
        };
        candidatos.push(Candidato {
            composicao: campo_texto(trecho, "composicao").unwrap_or_else(|| "não informada".to_string()),
            resistencia_mpa: obrigatorio("resistenciaMPa")?,
            condutividade: obrigatorio("condutividade")?,
            custo_kg: obrigatorio("custoKg")?,
            densidade: obrigatorio("densidade")?,
            incerteza_pct: campo_numero(trecho, "incertezaPct").unwrap_or(15.0),
            nome,
        });
    }
    if candidatos.is_empty() {
        return Err("nenhum candidato encontrado no JSON (esperado lista com \"nome\", \
\"resistenciaMPa\", \"condutividade\", \"custoKg\", \"densidade\")"
            .to_string());
    }
    let padrao = Pesos::default();
    let pesos = Pesos {
        resistencia: campo_numero(texto, "pesoResistencia").unwrap_or(padrao.resistencia),
        condutividade: campo_numero(texto, "pesoCondutividade").unwrap_or(padrao.condutividade),
        custo: campo_numero(texto, "pesoCusto").unwrap_or(padrao.custo),
        densidade: campo_numero(texto, "pesoDensidade").unwrap_or(padrao.densidade),
    };
    validar(&candidatos)?;
    Ok((candidatos, pesos))
}

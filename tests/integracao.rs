//! Testes de integração do ARA 971: núcleo, Pareto, JSON, API e página.

use ara971::grafico::grafico_svg;
use ara971::json::{demo_json, resultado_json};
use ara971::materiais::{
    analisar_json, candidatos_demo, domina, relatorio, resultado_demo, triar, Candidato, Pesos,
};
use ara971::web::{pagina, rotear};

fn perto(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() < tol
}

fn candidato(nome: &str, r: f64, cond: f64, custo: f64, dens: f64) -> Candidato {
    Candidato {
        nome: nome.to_string(),
        composicao: "fictícia".to_string(),
        resistencia_mpa: r,
        condutividade: cond,
        custo_kg: custo,
        densidade: dens,
        incerteza_pct: 10.0,
    }
}

#[test]
fn demo_ancoras() {
    let r = resultado_demo();
    assert_eq!(r.avaliados.len(), 10);
    assert_eq!(r.avaliados[0].candidato.nome, "Cobre-Grafite CG-3");
    assert!(perto(r.avaliados[0].score, 0.5489, 0.0005));
    assert_eq!(r.avaliados[1].candidato.nome, "Liga Aurora-9");
    assert!(perto(r.avaliados[1].score, 0.4868, 0.0005));
    assert_eq!(r.avaliados[9].candidato.nome, "Superliga Fornalha");
    assert_eq!(r.fronteira.len(), 7);
    assert!(r.fronteira.contains(&"Vidro Metálico Neblina".to_string()));
    assert!(!r.fronteira.contains(&"Cerâmica Vale".to_string()));
    assert!(!r.fronteira.contains(&"Polímero Rede Viva".to_string()));
    // Scores em ordem decrescente e dentro de 0..1.
    for par in r.avaliados.windows(2) {
        assert!(par[0].score >= par[1].score);
    }
    assert!(r.avaliados.iter().all(|a| (0.0..=1.0).contains(&a.score)));
    // Faixa de incerteza envolve o score.
    assert!(r
        .avaliados
        .iter()
        .all(|a| a.score_min <= a.score && a.score <= a.score_max));
}

#[test]
fn demo_deterministica() {
    assert_eq!(resultado_demo(), resultado_demo());
    assert_eq!(candidatos_demo(), candidatos_demo());
}

#[test]
fn dominancia_e_pareto() {
    let forte = candidato("Forte", 900.0, 20.0, 100.0, 3.0);
    let fraco = candidato("Fraco", 500.0, 10.0, 200.0, 5.0);
    let barato = candidato("Barato", 300.0, 1.0, 10.0, 9.0);
    assert!(domina(&forte, &fraco));
    assert!(!domina(&fraco, &forte));
    assert!(!domina(&forte, &barato)); // barato ganha no custo
    assert!(!domina(&forte, &forte)); // igual não domina
    let r = triar(&[forte, fraco, barato], Pesos::default()).unwrap();
    assert_eq!(r.fronteira.len(), 2);
    assert!(!r.fronteira.contains(&"Fraco".to_string()));
}

#[test]
fn pesos_mudam_o_ranking_e_normalizam() {
    let lista = candidatos_demo();
    let so_custo = Pesos { resistencia: 0.0, condutividade: 0.0, custo: 5.0, densidade: 0.0 };
    let r = triar(&lista, so_custo).unwrap();
    assert_eq!(r.avaliados[0].candidato.nome, "Aço Litoral X"); // o mais barato
    assert!(perto(r.pesos.custo, 1.0, 1e-9));
    let so_resistencia = Pesos { resistencia: 2.0, condutividade: 0.0, custo: 0.0, densidade: 0.0 };
    let r = triar(&lista, so_resistencia).unwrap();
    assert_eq!(r.avaliados[0].candidato.nome, "Vidro Metálico Neblina");
    assert!(triar(&lista, Pesos { resistencia: 0.0, condutividade: 0.0, custo: 0.0, densidade: 0.0 }).is_err());
}

#[test]
fn candidato_unico_e_faixa_degenerada() {
    let r = triar(&[candidato("Solo", 100.0, 1.0, 50.0, 2.0)], Pesos::default()).unwrap();
    assert!(perto(r.avaliados[0].score, 0.5, 1e-9));
    assert!(r.avaliados[0].pareto);
}

#[test]
fn validacao() {
    assert!(triar(&[], Pesos::default()).is_err());
    let dup = vec![candidato("X", 1.0, 1.0, 1.0, 1.0), candidato("x", 2.0, 2.0, 2.0, 2.0)];
    assert!(triar(&dup, Pesos::default()).unwrap_err().contains("duplicado"));
    let mut ruim = candidato("Ruim", -5.0, 1.0, 1.0, 1.0);
    assert!(triar(&[ruim.clone()], Pesos::default()).is_err());
    ruim.resistencia_mpa = 10.0;
    ruim.incerteza_pct = 150.0;
    assert!(triar(&[ruim], Pesos::default()).is_err());
}

#[test]
fn leitura_json_lista_e_involucro_com_pesos() {
    let lista = r#"[{"nome":"Liga X","composicao":"fictícia","resistenciaMPa":620,
        "condutividade":18,"custoKg":145,"densidade":2.6,"incertezaPct":12}]"#;
    let (candidatos, pesos) = analisar_json(lista).unwrap();
    assert_eq!(candidatos.len(), 1);
    assert_eq!(candidatos[0].nome, "Liga X");
    assert!(perto(pesos.resistencia, 0.40, 1e-9));

    let involucro = r#"{"candidatos":[{"nome":"A","resistenciaMPa":100,"condutividade":1,
        "custoKg":10,"densidade":2}],"pesoCusto":90,"pesoResistencia":10}"#;
    let (candidatos, pesos) = analisar_json(involucro).unwrap();
    assert_eq!(candidatos.len(), 1);
    assert_eq!(candidatos[0].incerteza_pct, 15.0); // padrão declarado
    assert!(perto(pesos.custo, 90.0, 1e-9));

    assert!(analisar_json("{}").is_err());
    assert!(analisar_json(r#"[{"nome":"Sem custo","resistenciaMPa":1}]"#).is_err());
}

#[test]
fn relatorio_e_json_da_demo() {
    let texto = relatorio(&resultado_demo());
    for trecho in [
        "Simulação rotulada",
        "1. Cobre-Grafite CG-3",
        "score 0,5489",
        "PARETO",
        "fronteira_de_pareto: 7 candidato(s)",
    ] {
        assert!(texto.contains(trecho), "faltou '{}'", trecho);
    }
    let json = resultado_json(&resultado_demo());
    assert!(json.contains("\"fronteira\""));
    assert!(json.contains("Cobre-Grafite CG-3"));
    assert!(demo_json().contains("\"candidatos\""));
}

#[test]
fn grafico_deterministico() {
    let a = grafico_svg();
    assert_eq!(a, grafico_svg());
    assert!(a.contains("<svg"));
    assert!(a.contains("fronteira de Pareto"));
    assert!(a.contains("não é descoberta real"));
}

#[test]
fn api_health_demo_triar_e_erros() {
    let (status, _, corpo) = rotear("GET", "/api/health", "");
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("\"ok\":true"));
    assert!(corpo.contains("\"porta\":9710"));

    let (status, _, corpo) = rotear("GET", "/api/demo", "");
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("Liga Aurora-9"));

    let corpo_post = r#"{"candidatos":[{"nome":"Liga X","resistenciaMPa":620,
        "condutividade":18,"custoKg":145,"densidade":2.6}]}"#;
    let (status, _, corpo) = rotear("POST", "/api/triar", corpo_post);
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("Liga X"));

    assert_eq!(rotear("POST", "/api/triar", "{}").0, "400 Bad Request");
    assert_eq!(rotear("GET", "/nada", "").0, "404 Not Found");
    assert_eq!(rotear("POST", "/api/demo", "").0, "405 Method Not Allowed");
}

#[test]
fn pagina_azulejos_rotulada() {
    let html = pagina();
    assert!(html.contains("Azulejos de Laboratório"));
    assert!(html.contains("SIMULAÇÃO ROTULADA"));
    assert!(html.contains("fronteira de Pareto"));
    assert!(html.contains("/api/triar"));
}

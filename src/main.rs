//! CLI do ARA 971 · Materiais por IA: demo, triar, grafico, serve,
//! --version/--help.

use std::process::ExitCode;

use ara971::grafico::grafico_svg;
use ara971::materiais::{analisar_json, relatorio, resultado_demo, triar};
use ara971::web::{servir, PORTA_PADRAO};

const VERSAO: &str = "ara971 1.0.0";

const AJUDA: &str = "\
ARA 971 · Materiais por IA — azulejos de laboratório
Triagem simulada e rotulada de candidatos fictícios: score por regras
de brinquedo, fronteira de Pareto e incerteza declarada. Sem IA de
verdade, sem simulação física, sem rede.

Uso:
  ara971 demo                     triagem dos 10 candidatos fictícios da demo
  ara971 triar exemplo/candidatos.json
                                  tria os seus candidatos (JSON)
  ara971 grafico [saida.svg]      dispersão resistência × custo da demo
                                  (padrão: assets/grafico.svg)
  ara971 serve [porta]            azulejos interativos em http://127.0.0.1:9710/
  ara971 --version                versão
  ara971 --help                   esta ajuda

Formato dos candidatos (veja exemplo/candidatos.json):
  {\"candidatos\":[{\"nome\":\"Liga X\",\"composicao\":\"fictícia\",
    \"resistenciaMPa\":620,\"condutividade\":18,\"custoKg\":145,
    \"densidade\":2.6,\"incertezaPct\":12}],
   \"pesoResistencia\":40,\"pesoCondutividade\":30,
   \"pesoCusto\":20,\"pesoDensidade\":10}

Nada sai da sua máquina: o servidor escuta só em 127.0.0.1 e não há rede,
contas nem telemetria. Sem crates externas — só a stdlib do Rust.";

fn erro(msg: &str) -> ExitCode {
    eprintln!("erro: {}", msg);
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    let resto: &[String] = if args.is_empty() { &[] } else { &args[1..] };

    match comando {
        "--help" | "-h" | "help" => {
            println!("{}", AJUDA);
            ExitCode::SUCCESS
        }
        "--version" | "-V" | "version" => {
            println!("{}", VERSAO);
            ExitCode::SUCCESS
        }
        "demo" => {
            print!("{}", relatorio(&resultado_demo()));
            ExitCode::SUCCESS
        }
        "triar" => {
            let caminho = match resto.first() {
                Some(c) => c,
                None => return erro("uso: ara971 triar arquivo.json"),
            };
            let texto = match std::fs::read_to_string(caminho) {
                Ok(t) => t,
                Err(e) => return erro(&format!("não consegui ler '{}': {}", caminho, e)),
            };
            match analisar_json(&texto).and_then(|(c, p)| triar(&c, p)) {
                Ok(resultado) => {
                    print!("{}", relatorio(&resultado));
                    ExitCode::SUCCESS
                }
                Err(msg) => erro(&msg),
            }
        }
        "grafico" => {
            let saida = resto
                .first()
                .cloned()
                .unwrap_or_else(|| "assets/grafico.svg".to_string());
            match std::fs::write(&saida, grafico_svg()) {
                Ok(()) => {
                    println!("dispersão gravada em {}", saida);
                    ExitCode::SUCCESS
                }
                Err(e) => erro(&format!("não consegui gravar '{}': {}", saida, e)),
            }
        }
        "serve" => {
            let porta = match resto.first() {
                None => PORTA_PADRAO,
                Some(v) => match v.parse::<u16>() {
                    Ok(p) => p,
                    Err(_) => return erro(&format!("porta inválida: '{}'", v)),
                },
            };
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => erro(&format!("não consegui subir o servidor: {}", e)),
            }
        }
        outro => erro(&format!(
            "comando desconhecido: '{}' (tente ara971 --help)",
            outro
        )),
    }
}

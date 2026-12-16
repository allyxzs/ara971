<p align="center">
  <img src="assets/demo.gif" width="820" alt="Azulejos de laboratório sendo revelados um a um, com símbolo, score e estrela dourada nos candidatos da fronteira de Pareto">
</p>

<p align="center">
  <img src="assets/logo.svg" width="96" alt="Quatro azulejos de laboratório com símbolos de amostras e estrelas de Pareto">
</p>

<h1 align="center">ARA 971 — Materiais por IA</h1>

<p align="center"><em>Novos materiais descobertos por simulação e IA — em simulação rotulada, sem IA de verdade, na sua máquina.</em></p>

<p align="center">
  <img src="assets/print.png" width="820" alt="Tabela de dez azulejos-amostra com símbolo, nome, score com incerteza, frasco de nível e estrelas de Pareto">
</p>

O **Materiais por IA** faz a **triagem simulada** de candidatos a novos
materiais: cada candidato fictício traz resistência, condutividade,
custo e densidade **estimados por regras de brinquedo**, ganha um
**score** por normalização min–max com pesos que você ajusta, uma
**faixa de incerteza declarada** e um lugar (ou não) na **fronteira de
Pareto** — o conjunto de candidatos que ninguém domina em tudo. Tudo
**100% na sua máquina**, em Rust só com a biblioteca padrão, sem crates.

> **Honestidade científica:** é uma **simulação rotulada**. Não há
> simulação física, IA de verdade, rede nem descoberta real: os
> candidatos da demo são fictícios e as propriedades são inventadas.
> Score alto aqui é **regra de brinquedo**, não promessa — não substitui
> ensaio em laboratório.

É o agente **971** da família ARA (9xx — Inteligência & Pesquisa).

## A demonstração

`./bin/ara971 demo` tria 10 candidatos fictícios com os pesos padrão
(resistência 0,40 · condutividade 0,30 · custo 0,20 · densidade 0,10),
sempre com os mesmos valores:

| # | Candidato (fictício) | Score | Faixa (±incerteza) | Pareto |
|---|---|---|---|---|
| 1 | Cobre-Grafite CG-3 | 0,5489 | 0,5050–0,5928 (±8%) | ★ |
| 2 | Liga Aurora-9 | 0,4868 | 0,4284–0,5452 (±12%) | ★ |
| 3 | Vidro Metálico Neblina | 0,4350 | 0,3262–0,5437 (±25%) | ★ |
| 4 | Titânio Serra | 0,3954 | 0,3598–0,4310 (±9%) | ★ |
| 5 | Magnésio Pluma | 0,3941 | 0,3389–0,4493 (±14%) | ★ |
| 6 | Aço Litoral X | 0,3827 | 0,3597–0,4057 (±6%) | ★ |
| 7 | Cerâmica Vale | 0,3438 | 0,2819–0,4057 (±18%) | — |
| 8 | Espuma Cerâmica Oca | 0,2902 | 0,2322–0,3483 (±20%) | ★ |
| 9 | Polímero Rede Viva | 0,2773 | 0,2163–0,3383 (±22%) | — |
| 10 | Superliga Fornalha | 0,2519 | 0,2267–0,2771 (±10%) | — |

**Fronteira de Pareto: 7 de 10.** Cerâmica Vale é dominada pelo Titânio
Serra, o Polímero Rede Viva pelo Magnésio Pluma e a Superliga Fornalha
pela Liga Aurora-9 — repare que as faixas de incerteza se sobrepõem:
o ranking é uma **triagem para pensar**, não um veredito.

<p align="center">
  <img src="assets/grafico.svg" width="820" alt="Dispersão resistência × custo dos candidatos da demo, com anel dourado na fronteira de Pareto">
</p>

## Como a triagem funciona

1. **Normalização min–max** de cada propriedade entre os candidatos
   (faixa degenerada, todos iguais, vale 0,5).
2. **Score** = pesos × (resistência + condutividade + custo invertido +
   densidade invertida); pesos são normalizados para somar 1.
3. **Incerteza**: a faixa é `score ± incertezaPct` do candidato,
   limitada a 0–1.
4. **Pareto**: um candidato domina outro se é pelo menos tão bom em
   tudo (resistência/condutividade altas, custo/densidade baixos) e
   estritamente melhor em algo. Quem ninguém domina está na fronteira.

## Como rodar

Pré-requisito: Rust/cargo (zero crates externas).

```sh
./bin/ara971 demo                          # triagem da demo
./bin/ara971 triar exemplo/candidatos.json # tria os seus candidatos (JSON)
./bin/ara971 grafico assets/grafico.svg    # dispersão SVG da demo
./bin/ara971 serve                         # azulejos web em http://127.0.0.1:9710
./bin/ara971 --help                        # ajuda completa
```

Formato dos candidatos (veja `exemplo/candidatos.json`):

```json
{"candidatos":[{"nome":"Liga X","composicao":"fictícia","resistenciaMPa":620,
  "condutividade":18,"custoKg":145,"densidade":2.6,"incertezaPct":12}],
 "pesoResistencia":40,"pesoCondutividade":30,"pesoCusto":20,"pesoDensidade":10}
```

Também dá para usar o `Makefile`: `make demo`, `make serve`,
`make test`, `make check`.

## Os azulejos web

`./bin/ara971 serve` abre o laboratório em **http://127.0.0.1:9710** —
só nesta máquina, nunca na rede. A interface é a **tabela periódica em
azulejos de laboratório**: cada amostra é um azulejo de cerâmica com
**símbolo**, posição, score e um **frasco** com o nível do score;
azulejo **dourado com ★** está na fronteira de Pareto. Clique num
azulejo para abrir a **ficha da amostra**, veja a dispersão resistência
× custo e ajuste os pesos para retriar. Tudo desenhado à mão em CSS,
fontes do sistema, zero CDN — funciona offline.

### API JSON

| Rota | Método | O que faz |
|---|---|---|
| `/` | GET | os azulejos (HTML) |
| `/api/health` | GET | `{"ok":true, ...}` |
| `/api/demo` | GET | candidatos da demo + resultado |
| `/api/triar` | POST | `{"candidatos":[...],"pesoCusto":90}` → ranking, faixas, fronteira |

Respostas: `200` sucesso, `400` candidatos inválidos, `404` rota
desconhecida, `405` método errado. `Cache-Control: no-store`.

```sh
curl -s http://127.0.0.1:9710/api/health
```

## Testes

```sh
make test    # cargo test
make check   # testes + grafico byte a byte + demo + triar no exemplo
```

Os testes cobrem âncoras da demo, determinismo, dominância e Pareto,
pesos mudando o ranking, candidato único, validação, leitura de JSON
(lista e invólucro com pesos), relatório, gráfico determinístico e a
API (health, demo, triar e erros) com a página rotulada.

## Privacidade

Local e privado por construção: o servidor escuta só em `127.0.0.1`,
não há chamadas de rede, CDN, fonte externa, conta ou telemetria. Seus
candidatos não saem da máquina.

## Licença

MIT — veja [LICENSE](LICENSE). Copyright (c) 2026 allyxzs.

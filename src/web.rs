//! Servidor web local (só 127.0.0.1) e a tabela de azulejos do laboratório.
//! Sem CDN, sem fontes externas: 100% offline, CSS desenhado à mão.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::json::{demo_json, escapar, resultado_json};
use crate::materiais::{analisar_json, triar};

pub const PORTA_PADRAO: u16 = 9710;
const JSON: &str = "application/json; charset=utf-8";

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!(
        "ARA 971 · Materiais por IA — azulejos de laboratório em http://127.0.0.1:{}/ (Ctrl+C para fechar)",
        porta
    );
    println!("Simulação rotulada: candidatos fictícios, sem IA de verdade.");
    for fluxo in listener.incoming() {
        match fluxo {
            Ok(mut s) => {
                let _ = atender(&mut s);
            }
            Err(_) => continue,
        }
    }
    Ok(())
}

fn atender(s: &mut TcpStream) -> std::io::Result<()> {
    let mut dados: Vec<u8> = Vec::new();
    let mut buf = [0u8; 8192];
    let mut fim_cabecalho: Option<usize> = None;
    let mut tamanho_corpo = 0usize;
    loop {
        let lidos = s.read(&mut buf)?;
        if lidos == 0 {
            break;
        }
        dados.extend_from_slice(&buf[..lidos]);
        if dados.len() > 262_144 {
            break;
        }
        if fim_cabecalho.is_none() {
            if let Some(pos) = dados.windows(4).position(|w| w == b"\r\n\r\n") {
                fim_cabecalho = Some(pos + 4);
                let cab = String::from_utf8_lossy(&dados[..pos]).to_lowercase();
                for linha in cab.lines() {
                    if let Some(v) = linha.strip_prefix("content-length:") {
                        tamanho_corpo = v.trim().parse().unwrap_or(0);
                    }
                }
            }
        }
        if let Some(fim) = fim_cabecalho {
            if dados.len() >= fim + tamanho_corpo {
                break;
            }
        }
    }
    let pedido = String::from_utf8_lossy(&dados).to_string();
    let mut partes = pedido.split_whitespace();
    let metodo = partes.next().unwrap_or("").to_string();
    let caminho = partes.next().unwrap_or("/").to_string();
    let corpo = pedido.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
    let (status, tipo, texto) = rotear(&metodo, &caminho, &corpo);
    let resposta = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nCache-Control: no-store\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status,
        tipo,
        texto.len(),
        texto
    );
    s.write_all(resposta.as_bytes())
}

fn erro(status: &'static str, msg: &str) -> (&'static str, &'static str, String) {
    (status, JSON, format!("{{\"erro\":\"{}\"}}", escapar(msg)))
}

/// Roteamento puro, testável sem socket: (status, content-type, corpo).
pub fn rotear(metodo: &str, caminho: &str, corpo: &str) -> (&'static str, &'static str, String) {
    let rota = caminho.split('?').next().unwrap_or("/");
    match (metodo, rota) {
        ("GET", "/") => ("200 OK", "text/html; charset=utf-8", pagina()),
        ("GET", "/api/health") => (
            "200 OK",
            JSON,
            "{\"ok\":true,\"status\":\"ok\",\"agente\":\"ara971\",\"nome\":\"Materiais por IA\",\"porta\":9710,\"simulacao\":true}"
                .to_string(),
        ),
        ("GET", "/api/demo") => ("200 OK", JSON, demo_json()),
        ("POST", "/api/triar") => match analisar_json(corpo).and_then(|(c, p)| triar(&c, p)) {
            Ok(resultado) => ("200 OK", JSON, resultado_json(&resultado)),
            Err(msg) => erro("400 Bad Request", &msg),
        },
        _ => {
            let conhecidas = ["/", "/api/health", "/api/demo", "/api/triar"];
            if conhecidas.contains(&rota) {
                erro("405 Method Not Allowed", "método não aceito nesta rota")
            } else {
                erro("404 Not Found", "rota não existe neste laboratório")
            }
        }
    }
}

pub fn pagina() -> String {
    PAGINA.to_string()
}

const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 971 — Azulejos de Laboratório · Materiais por IA</title>
<style>
  *{box-sizing:border-box}
  body{margin:0;color:#123b34;font-family:Georgia,'Times New Roman',serif;
    background:#dfeeea;background-image:
      repeating-linear-gradient(0deg,rgba(20,82,74,.16) 0 2px,transparent 2px 64px),
      repeating-linear-gradient(90deg,rgba(20,82,74,.16) 0 2px,transparent 2px 64px)}
  .bancada{max-width:1060px;margin:24px auto;padding:24px 28px 30px;background:rgba(244,250,248,.94);
    border:3px solid #14524a;box-shadow:0 18px 48px rgba(18,59,52,.35)}
  h1{margin:0;font-size:29px;color:#14524a}
  .sub{font-style:italic;color:#3d7a6e;margin-top:4px}
  .aviso{font-family:ui-monospace,Menlo,monospace;font-size:12.5px;border:1px dashed #b8860b;
    background:#fff8e1;color:#5d4037;padding:9px 13px;margin:16px 0}
  .tabela{display:grid;grid-template-columns:repeat(5,1fr);gap:10px}
  @media(max-width:760px){.tabela{grid-template-columns:repeat(2,1fr)}}
  .azulejo{position:relative;aspect-ratio:1;padding:10px;cursor:pointer;color:#0d2f2a;
    border:2px solid #14524a;box-shadow:inset 0 0 0 3px rgba(255,255,255,.55),0 5px 12px rgba(18,59,52,.25);
    background:linear-gradient(145deg,#eafaf3,#bfe6da)}
  .azulejo:hover{transform:translateY(-3px)}
  .azulejo.pareto{background:linear-gradient(145deg,#fff6d6,#f7dd8a);border-color:#c99700}
  .azulejo .pos{position:absolute;top:7px;left:9px;font-family:ui-monospace,monospace;font-size:12px}
  .azulejo .estrela{position:absolute;top:5px;right:9px;color:#c99700;font-size:19px}
  .azulejo .simbolo{font-size:42px;font-weight:bold;text-align:center;margin-top:16px;color:#14524a}
  .azulejo.pareto .simbolo{color:#7a5c00}
  .azulejo .nome{text-align:center;font-size:13.5px;line-height:1.25;min-height:34px}
  .azulejo .score{text-align:center;font-family:ui-monospace,monospace;font-size:13px;margin-top:4px}
  .azulejo .frasco{position:absolute;bottom:8px;right:10px;width:14px;height:24px;
    border:2px solid #14524a;border-top:none;border-radius:0 0 6px 6px;overflow:hidden;background:#fff}
  .azulejo .frasco i{display:block;position:absolute;bottom:0;left:0;right:0;background:#2a9d8f}
  .painel{display:grid;grid-template-columns:1fr 340px;gap:22px;margin-top:22px;align-items:start}
  @media(max-width:860px){.painel{grid-template-columns:1fr}}
  .ficha{border:2px solid #14524a;background:#fff;padding:16px 18px;min-height:190px;
    font-family:ui-monospace,Menlo,monospace;font-size:13.5px;line-height:1.9}
  .ficha h2{font-family:Georgia,serif;color:#14524a;margin:0 0 6px;font-size:20px}
  .ficha b{color:#14524a}
  .dispersao{border:2px solid #14524a;background:#e8f0ee;padding:10px}
  .dispersao h3{margin:2px 4px 6px;font-size:15px;color:#14524a}
  .controles{display:flex;gap:18px;flex-wrap:wrap;margin-top:20px;align-items:end;
    font-family:ui-monospace,monospace;font-size:12px}
  .controles label{display:block;color:#3d7a6e;letter-spacing:1px}
  input[type=range]{accent-color:#2a9d8f;width:150px}
  button{background:#14524a;color:#eafaf3;border:2px solid #0d2f2a;padding:9px 18px;
    font-family:inherit;letter-spacing:1.5px;cursor:pointer}
  button:hover{background:#1d6a5f}
  footer{margin-top:18px;text-align:center;font-style:italic;color:#3d7a6e;font-size:13px}
</style>
</head>
<body>
<div class="bancada">
  <h1>ARA 971 · Azulejos de Laboratório</h1>
  <div class="sub">Materiais por IA — novos materiais descobertos por simulação e IA (simulado, sem IA de verdade)</div>
  <div class="aviso">⚠ SIMULAÇÃO ROTULADA: candidatos fictícios e propriedades estimadas por
  regras de brinquedo nesta máquina (127.0.0.1:9710), sem simulação física, sem IA de verdade
  e sem rede. Não é descoberta real de materiais nem substitui ensaio em laboratório.
  ★ = fronteira de Pareto; o frasco mostra o score e a faixa declara a incerteza.</div>
  <div class="tabela" id="tabela"></div>
  <div class="painel">
    <div class="ficha" id="ficha">Clique num azulejo para abrir a ficha da amostra.</div>
    <div class="dispersao">
      <h3>Resistência × custo (fictícios)</h3>
      <svg id="grafico" viewBox="0 0 320 240" width="100%"></svg>
    </div>
  </div>
  <div class="controles">
    <div><label for="pr">PESO RESISTÊNCIA <b id="prVal">40</b></label>
      <input type="range" id="pr" min="0" max="100" step="5" value="40"></div>
    <div><label for="pc">PESO CONDUTIVIDADE <b id="pcVal">30</b></label>
      <input type="range" id="pc" min="0" max="100" step="5" value="30"></div>
    <div><label for="pu">PESO CUSTO <b id="puVal">20</b></label>
      <input type="range" id="pu" min="0" max="100" step="5" value="20"></div>
    <div><label for="pd">PESO DENSIDADE <b id="pdVal">10</b></label>
      <input type="range" id="pd" min="0" max="100" step="5" value="10"></div>
    <button id="retriar">RETRIAR AMOSTRAS</button>
  </div>
  <footer>azulejo dourado = ninguém domina essa amostra em tudo · score é regra de brinquedo, não promessa</footer>
</div>
<script>
let candidatosDemo=null;
function simbolo(nome){
  const palavras=nome.replace(/[^A-Za-zÀ-ÿ ]/g,'').split(' ').filter(Boolean);
  if(palavras.length>=2) return palavras[0][0].toUpperCase()+palavras[1][0].toLowerCase();
  return nome.slice(0,2);
}
function ficha(a){
  document.getElementById('ficha').innerHTML=
    '<h2>'+a.posicao+'. '+a.nome+(a.pareto?' ★':'')+'</h2>'+
    'composição: <b>'+a.composicao+'</b><br>'+
    'resistência fictícia: <b>'+a.resistenciaMPa+' MPa</b> · condutividade: <b>'+a.condutividade+' MS/m</b><br>'+
    'custo fictício: <b>R$ '+a.custoKg+'/kg</b> · densidade: <b>'+a.densidade+' g/cm³</b><br>'+
    'score de brinquedo: <b>'+a.score.toFixed(4)+'</b> · faixa com incerteza ±'+a.incertezaPct+
    '%: <b>'+a.scoreMin.toFixed(4)+'–'+a.scoreMax.toFixed(4)+'</b><br>'+
    (a.pareto?'★ está na <b>fronteira de Pareto</b>: nenhum candidato é melhor ou igual em tudo e melhor em algo.'
             :'fora da fronteira de Pareto: algum candidato domina esta amostra.');
}
function desenhar(r){
  const tabela=document.getElementById('tabela');
  tabela.innerHTML='';
  for(const a of r.avaliados){
    const d=document.createElement('div');
    d.className='azulejo'+(a.pareto?' pareto':'');
    d.innerHTML='<span class="pos">'+a.posicao+'</span>'+
      (a.pareto?'<span class="estrela">★</span>':'')+
      '<div class="simbolo">'+simbolo(a.nome)+'</div>'+
      '<div class="nome">'+a.nome+'</div>'+
      '<div class="score">'+a.score.toFixed(4)+'</div>'+
      '<span class="frasco"><i style="height:'+Math.round(a.score*100)+'%"></i></span>';
    d.onclick=()=>ficha(a);
    tabela.appendChild(d);
  }
  ficha(r.avaliados[0]);
  const svg=document.getElementById('grafico');
  const px=c=>36+c/520*268, py=v=>208-v/1600*180;
  let g='<line x1="36" y1="208" x2="304" y2="208" stroke="#14524a"/>'+
        '<line x1="36" y1="28" x2="36" y2="208" stroke="#14524a"/>'+
        '<text x="304" y="226" font-size="10" text-anchor="end" fill="#3d7a6e">custo R$/kg</text>'+
        '<text x="8" y="24" font-size="10" fill="#3d7a6e">MPa</text>';
  for(const a of r.avaliados){
    if(a.pareto) g+='<circle cx="'+px(a.custoKg)+'" cy="'+py(a.resistenciaMPa)+'" r="10" fill="none" stroke="#c99700" stroke-width="2.5"/>';
    g+='<circle cx="'+px(a.custoKg)+'" cy="'+py(a.resistenciaMPa)+'" r="6" fill="'+
       (a.pareto?'#f2b705':'#2a9d8f')+'" stroke="#14524a"/>'+
       '<text x="'+(px(a.custoKg)+9)+'" y="'+(py(a.resistenciaMPa)+3)+'" font-size="10" fill="#14524a">'+a.posicao+'</text>';
  }
  svg.innerHTML=g;
}
async function carregar(){
  const r=await (await fetch('/api/demo')).json();
  candidatosDemo=r.candidatos;
  desenhar(r.resultado);
}
async function retriar(){
  if(!candidatosDemo) return;
  const corpo={candidatos:candidatosDemo,
    pesoResistencia:Number(document.getElementById('pr').value),
    pesoCondutividade:Number(document.getElementById('pc').value),
    pesoCusto:Number(document.getElementById('pu').value),
    pesoDensidade:Number(document.getElementById('pd').value)};
  const resp=await fetch('/api/triar',{method:'POST',headers:{'Content-Type':'application/json'},
    body:JSON.stringify(corpo)});
  const dados=await resp.json();
  if(resp.ok) desenhar(dados);
  else document.getElementById('ficha').textContent='erro: '+(dados.erro||resp.status);
}
for(const id of ['pr','pc','pu','pd']){
  document.getElementById(id).oninput=e=>{
    document.getElementById(id+'Val').textContent=e.target.value;};
}
document.getElementById('retriar').onclick=retriar;
carregar();
</script>
</body>
</html>
"##;

//! CLI e servidor local do ARA 540 — Curador de Notícias (só stdlib).

use ara540::{grafico, nucleo, web};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::ExitCode;

const PORTA: u16 = 5400;

const AJUDA: &str = "\
ARA 540 Curador de Notícias — briefing sem ruído, do seu próprio arquivo.

Uso: ara540 <comando> [opções]

Comandos:
  demo                          edição demo offline (8 textos locais fictícios)
  curar ARQUIVO [interesses]    briefing de um arquivo seu; interesses separados
                                por vírgula (ex.: curar noticias.txt rio,café)
  grafico [ARQUIVO]             gera assets/grafico.svg (ou o caminho dado)
  serve [--porta N]             jornal web em 127.0.0.1:5400
  --version                     versão
  help                          esta ajuda

Formato do arquivo: blocos separados por ---, com titulo:, fonte:, data:
(AAAA-MM-DD), tema: e texto:. Sem rede e sem dados ao vivo: o curador só
trabalha com textos que você fornece.
";

fn imprimir_briefing(b: &nucleo::Briefing) {
    println!(
        "🗞️  O BRIEFING SEM RUÍDO — {} de {} textos · leitura de {:.1} min\n",
        b.selecionados.len(),
        b.total_recebidos,
        b.minutos_total
    );
    for (i, s) in b.selecionados.iter().enumerate() {
        println!(
            "{}. [{} · {} · {}] {:.1} pts",
            i + 1,
            s.artigo.tema,
            s.artigo.fonte,
            s.artigo.data,
            s.pontos
        );
        println!("   {}", s.artigo.titulo);
        println!("   {}", s.resumo);
        println!("   ({})", s.motivos.join(" · "));
    }
    if !b.descartados.is_empty() {
        println!("\nFora do jornal:");
        for (titulo, motivo) in &b.descartados {
            println!("  ✕ {} — {}", titulo, motivo);
        }
    }
}

/// Extrai um campo string de um JSON simples, com desescape básico.
fn campo_json(corpo: &str, campo: &str) -> Option<String> {
    let chave = format!("\"{}\"", campo);
    let inicio = corpo.find(&chave)? + chave.len();
    let resto = corpo[inicio..].trim_start().strip_prefix(':')?.trim_start();
    let mut chars = resto.strip_prefix('"')?.chars();
    let mut out = String::new();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'u' => {
                    let hex: String = chars.by_ref().take(4).collect();
                    let n = u32::from_str_radix(&hex, 16).ok()?;
                    out.push(char::from_u32(n).unwrap_or('�'));
                }
                outro => out.push(outro),
            },
            c => out.push(c),
        }
    }
    None
}

/// Extrai um campo array de strings de um JSON simples.
fn lista_json(corpo: &str, campo: &str) -> Vec<String> {
    let chave = format!("\"{}\"", campo);
    let Some(pos) = corpo.find(&chave) else { return Vec::new() };
    let Some(abre) = corpo[pos..].find('[') else { return Vec::new() };
    let Some(fecha) = corpo[pos + abre..].find(']') else { return Vec::new() };
    let dentro = &corpo[pos + abre + 1..pos + abre + fecha];
    let mut itens = Vec::new();
    let mut resto = dentro;
    while let Some(i) = resto.find('"') {
        let trecho = format!("{{\"x\":{}}}", &resto[i..]);
        match campo_json(&trecho, "x") {
            Some(v) => {
                let consumido = v.chars().count() + 2;
                itens.push(v);
                let avanco = resto[i..]
                    .char_indices()
                    .nth(consumido)
                    .map(|(idx, _)| idx)
                    .unwrap_or(resto.len() - i);
                resto = &resto[i + avanco..];
            }
            None => break,
        }
    }
    itens
}

fn responder(stream: &mut std::net::TcpStream, codigo: u16, tipo: &str, corpo: &str) {
    let status = match codigo {
        200 => "200 OK",
        400 => "400 Bad Request",
        _ => "404 Not Found",
    };
    let resposta = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status,
        tipo,
        corpo.len(),
        corpo
    );
    let _ = stream.write_all(resposta.as_bytes());
}

fn servir(porta: u16) -> Result<(), String> {
    let listener = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("não consegui abrir 127.0.0.1:{}: {}", porta, e))?;
    println!("ARA 540 Curador de Notícias em http://127.0.0.1:{} (Ctrl+C para parar)", porta);
    for conexao in listener.incoming() {
        let Ok(mut stream) = conexao else { continue };
        let mut buf = Vec::new();
        let mut pedaco = [0u8; 8192];
        // Lê cabeçalho e, se houver, o corpo inteiro (Content-Length).
        let mut tamanho_corpo = 0usize;
        let mut cabecalho_fim = None;
        loop {
            match stream.read(&mut pedaco) {
                Ok(0) => break,
                Ok(n) => {
                    buf.extend_from_slice(&pedaco[..n]);
                    if cabecalho_fim.is_none() {
                        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                            cabecalho_fim = Some(pos + 4);
                            let cab = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                            for linha in cab.lines() {
                                if let Some(v) = linha.strip_prefix("content-length:") {
                                    tamanho_corpo = v.trim().parse().unwrap_or(0);
                                }
                            }
                        }
                    }
                    if let Some(fim) = cabecalho_fim {
                        if buf.len() >= fim + tamanho_corpo {
                            break;
                        }
                    }
                    if buf.len() > 4_000_000 {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
        let requisicao = String::from_utf8_lossy(&buf).to_string();
        let mut partes = requisicao.splitn(2, "\r\n\r\n");
        let cabecalho = partes.next().unwrap_or("");
        let corpo = partes.next().unwrap_or("");
        let mut linha = cabecalho.split_whitespace();
        let metodo = linha.next().unwrap_or("");
        let caminho = linha.next().unwrap_or("");
        match (metodo, caminho) {
            ("GET", "/") | ("GET", "/index.html") => {
                responder(&mut stream, 200, "text/html; charset=utf-8", web::HTML)
            }
            ("GET", "/api/health") => responder(
                &mut stream,
                200,
                "application/json; charset=utf-8",
                &format!(
                    "{{\"ok\":true,\"agente\":\"ara540\",\"versao\":\"{}\",\"porta\":{}}}",
                    nucleo::VERSAO,
                    porta
                ),
            ),
            ("GET", "/api/demo") => {
                let interesses: Vec<String> =
                    nucleo::DEMO_INTERESSES.iter().map(|s| format!("\"{}\"", s)).collect();
                responder(
                    &mut stream,
                    200,
                    "application/json; charset=utf-8",
                    &format!(
                        "{{\"texto\":\"{}\",\"interesses\":[{}],\"briefing\":{}}}",
                        nucleo::escapar_json(nucleo::DEMO_TEXTO),
                        interesses.join(","),
                        nucleo::briefing_json(&nucleo::demo())
                    ),
                )
            }
            ("POST", "/api/curar") => {
                let texto = campo_json(corpo, "texto").unwrap_or_default();
                let interesses = lista_json(corpo, "interesses");
                match nucleo::ler_artigos(&texto) {
                    Ok(artigos) => {
                        let b = nucleo::curar(artigos, &interesses, 5);
                        responder(
                            &mut stream,
                            200,
                            "application/json; charset=utf-8",
                            &nucleo::briefing_json(&b),
                        )
                    }
                    Err(e) => responder(
                        &mut stream,
                        400,
                        "application/json; charset=utf-8",
                        &format!("{{\"erro\":\"{}\"}}", nucleo::escapar_json(&e)),
                    ),
                }
            }
            _ => responder(
                &mut stream,
                404,
                "application/json; charset=utf-8",
                "{\"erro\":\"rota não encontrada\"}",
            ),
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("help");
    let resultado: Result<(), String> = (|| {
        match comando {
            "help" | "-h" | "--help" => {
                print!("{}", AJUDA);
                Ok(())
            }
            "--version" | "-V" | "version" => {
                println!("ara540 {}", nucleo::VERSAO);
                Ok(())
            }
            "demo" => {
                imprimir_briefing(&nucleo::demo());
                Ok(())
            }
            "curar" => {
                let arquivo = args.get(1).ok_or("informe o arquivo de textos")?;
                let texto = std::fs::read_to_string(arquivo)
                    .map_err(|e| format!("não consegui ler {}: {}", arquivo, e))?;
                let interesses: Vec<String> = args
                    .get(2)
                    .map(|s| {
                        s.split(',')
                            .map(|p| p.trim().to_string())
                            .filter(|p| !p.is_empty())
                            .collect()
                    })
                    .unwrap_or_default();
                let artigos = nucleo::ler_artigos(&texto)?;
                imprimir_briefing(&nucleo::curar(artigos, &interesses, 5));
                Ok(())
            }
            "grafico" => {
                let destino = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
                if let Some(pai) = std::path::Path::new(destino).parent() {
                    if !pai.as_os_str().is_empty() {
                        std::fs::create_dir_all(pai).map_err(|e| e.to_string())?;
                    }
                }
                std::fs::write(destino, grafico::grafico_svg()).map_err(|e| e.to_string())?;
                println!("Gráfico gerado em {}", destino);
                Ok(())
            }
            "serve" => {
                let mut porta = PORTA;
                let mut i = 1;
                while i < args.len() {
                    if args[i] == "--porta" {
                        porta = args
                            .get(i + 1)
                            .and_then(|v| v.parse().ok())
                            .ok_or("--porta precisa de um número")?;
                        i += 1;
                    }
                    i += 1;
                }
                servir(porta)
            }
            outro => Err(format!("comando desconhecido: {}\n\n{}", outro, AJUDA)),
        }
    })();
    match resultado {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {}", e);
            ExitCode::FAILURE
        }
    }
}

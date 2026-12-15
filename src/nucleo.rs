//! Núcleo do ARA 540 — Curador de Notícias.
//!
//! Briefing sem ruído a partir de textos que VOCÊ fornece (arquivo local
//! ou colados na interface): deduplica matérias parecidas, pontua por
//! palavras de interesse, recência e qualidade, penaliza clickbait e
//! resume de forma extrativa. Sem rede, sem dados ao vivo, sem IA:
//! é contagem de palavras, transparente e reproduzível.

use std::collections::{BTreeMap, BTreeSet};

pub const VERSAO: &str = "1.0.0";

pub const DEMO_TEXTO: &str = "\
titulo: Prefeitura anuncia novo parque linear às margens do rio
fonte: Jornal da Cidade
data: 2026-12-14
tema: cidade
texto: A prefeitura anunciou nesta segunda-feira o projeto do parque linear às margens do rio, com ciclovia, quadras e área de preservação. A obra deve começar em março e empregar cerca de duzentas pessoas da região. Moradores do bairro pediam o parque há mais de dez anos. O projeto prevê ainda a recuperação da mata ciliar e dois pontos de observação de aves.
---
titulo: Novo parque linear às margens do rio é anunciado pela prefeitura
fonte: Portal do Bairro
data: 2026-12-14
tema: cidade
texto: A prefeitura anunciou o projeto do parque linear às margens do rio, com ciclovia, quadras e área de preservação. A obra começa em março e deve empregar duzentas pessoas. Moradores pediam o parque há dez anos e comemoraram o anúncio.
---
titulo: Você não vai acreditar no que aconteceu com o preço do café!!!
fonte: Clique Fácil
data: 2026-12-15
tema: economia
texto: O preço do café subiu de novo. Veja.
---
titulo: Safra de café deve crescer 8% com chuvas regulares, estima cooperativa
fonte: Agência Campo
data: 2026-12-13
tema: economia
texto: A cooperativa de cafeicultores estima crescimento de 8% na próxima safra de café, graças às chuvas regulares e à renovação dos cafezais. O preço pago ao produtor subiu pelo terceiro mês seguido. Técnicos recomendam atenção ao manejo da água nos meses secos. A exportação deve acompanhar o ritmo da colheita.
---
titulo: Biblioteca municipal amplia horário e abre clube de leitura aos sábados
fonte: Jornal da Cidade
data: 2026-12-12
tema: cultura
texto: A biblioteca municipal passará a funcionar também aos sábados, das nove às dezoito horas. O novo clube de leitura estreia com romances brasileiros contemporâneos. A direção espera dobrar o número de empréstimos no primeiro semestre. Inscrições gratuitas podem ser feitas na recepção ou pelo telefone da biblioteca.
---
titulo: Time da casa vence por dois a zero e assume a liderança do campeonato
fonte: Esporte Total
data: 2026-12-14
tema: esporte
texto: Com dois gols no segundo tempo, o time da casa venceu por dois a zero e assumiu a liderança do campeonato regional. O goleiro fez três defesas decisivas. A torcida lotou o estádio municipal pela primeira vez no ano. O próximo jogo é fora de casa, no domingo.
---
titulo: Pesquisadores mapeiam nascentes e propõem corredores de mata nativa
fonte: Revista Ambiente
data: 2026-12-10
tema: meio ambiente
texto: Pesquisadores da universidade mapearam quarenta e duas nascentes na bacia do rio e propõem corredores de mata nativa ligando os fragmentos florestais. O estudo levou três anos e envolveu escolas da região. Os corredores ajudariam a proteger a água e a circulação de animais silvestres. O relatório completo foi entregue à prefeitura.
---
titulo: Feira de produtores locais ganha banca de queijos artesanais
fonte: Portal do Bairro
data: 2026-12-11
tema: cidade
texto: A feira de produtores locais, que acontece aos sábados na praça central, ganhou uma banca de queijos artesanais de três sítios da região. Os produtores também vendem mel, ovos caipiras e hortaliças sem agrotóxicos. A feira completa cinco anos no mês que vem.
";

pub const DEMO_INTERESSES: &[&str] = &["rio", "parque", "café", "biblioteca", "água"];

#[derive(Debug, Clone, PartialEq)]
pub struct Artigo {
    pub titulo: String,
    pub fonte: String,
    pub data: String, // AAAA-MM-DD (pode ser vazia)
    pub tema: String,
    pub texto: String,
}

#[derive(Debug, Clone)]
pub struct Avaliado {
    pub artigo: Artigo,
    pub pontos: f64,
    pub motivos: Vec<String>,
    pub resumo: String,
    pub minutos_leitura: f64,
    pub palavras: usize,
}

#[derive(Debug, Clone)]
pub struct Briefing {
    pub selecionados: Vec<Avaliado>,
    pub descartados: Vec<(String, String)>, // (título, motivo)
    pub temas: BTreeMap<String, usize>,
    pub total_recebidos: usize,
    pub minutos_total: f64,
}

fn sem_acento(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' => 'o',
        'ú' | 'ù' | 'û' => 'u',
        'ç' => 'c',
        'ñ' => 'n',
        outro => outro,
    }
}

pub fn normalizar(s: &str) -> String {
    s.to_lowercase().chars().map(sem_acento).collect()
}

const PARADAS: &[&str] = &[
    "a", "o", "e", "de", "do", "da", "dos", "das", "em", "no", "na", "nos", "nas", "um", "uma",
    "uns", "umas", "para", "por", "com", "sem", "que", "se", "ao", "aos", "as", "os", "foi",
    "ser", "sao", "como", "mais", "tambem", "ja", "pelo", "pela", "pelos", "pelas", "sobre",
    "entre", "apos", "ate", "seu", "sua", "seus", "suas", "ele", "ela", "isso", "este", "esta",
];

pub fn tokens(s: &str) -> Vec<String> {
    normalizar(s)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| t.chars().count() >= 3 && !PARADAS.contains(t))
        .map(|t| t.to_string())
        .collect()
}

/// Similaridade de Jaccard entre os conjuntos de tokens de dois textos.
pub fn similaridade(a: &str, b: &str) -> f64 {
    let sa: BTreeSet<String> = tokens(a).into_iter().collect();
    let sb: BTreeSet<String> = tokens(b).into_iter().collect();
    if sa.is_empty() && sb.is_empty() {
        return 1.0;
    }
    let inter = sa.intersection(&sb).count() as f64;
    let uniao = sa.union(&sb).count() as f64;
    if uniao == 0.0 { 0.0 } else { inter / uniao }
}

/// Dias desde a época civil (algoritmo de Howard Hinnant), p/ recência.
pub fn dias_civis(ano: i64, mes: i64, dia: i64) -> i64 {
    let a = if mes <= 2 { ano - 1 } else { ano };
    let era = if a >= 0 { a } else { a - 399 } / 400;
    let yoe = a - era * 400;
    let mp = (mes + 9) % 12;
    let doy = (153 * mp + 2) / 5 + dia - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe
}

pub fn parse_data(s: &str) -> Option<i64> {
    let partes: Vec<&str> = s.trim().split('-').collect();
    if partes.len() != 3 {
        return None;
    }
    let (a, m, d) = (
        partes[0].parse::<i64>().ok()?,
        partes[1].parse::<i64>().ok()?,
        partes[2].parse::<i64>().ok()?,
    );
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    Some(dias_civis(a, m, d))
}

/// Formato local: blocos separados por `---`, campos `titulo:`, `fonte:`,
/// `data:`, `tema:` e `texto:` (o texto pode continuar nas linhas seguintes).
pub fn ler_artigos(entrada: &str) -> Result<Vec<Artigo>, String> {
    let mut artigos = Vec::new();
    for bloco in entrada.split("\n---") {
        let bloco = bloco.trim().trim_start_matches("---").trim();
        if bloco.is_empty() {
            continue;
        }
        let mut art = Artigo {
            titulo: String::new(),
            fonte: "fonte não informada".into(),
            data: String::new(),
            tema: "geral".into(),
            texto: String::new(),
        };
        let mut no_texto = false;
        for linha in bloco.lines() {
            let l = linha.trim();
            if no_texto {
                if !art.texto.is_empty() {
                    art.texto.push(' ');
                }
                art.texto.push_str(l);
                continue;
            }
            let campo = |nome: &str| -> Option<String> {
                l.to_lowercase()
                    .strip_prefix(nome)
                    .map(|resto| resto.trim_start_matches(':').trim().to_string())
                    .filter(|_| l.len() > nome.len())
                    .map(|_| l[nome.len()..].trim_start_matches(':').trim().to_string())
            };
            if let Some(v) = campo("titulo") {
                art.titulo = v;
            } else if let Some(v) = campo("título") {
                art.titulo = v;
            } else if let Some(v) = campo("fonte") {
                if !v.is_empty() { art.fonte = v; }
            } else if let Some(v) = campo("data") {
                art.data = v;
            } else if let Some(v) = campo("tema") {
                if !v.is_empty() { art.tema = v.to_lowercase(); }
            } else if let Some(v) = campo("texto") {
                art.texto = v;
                no_texto = true;
            } else if art.titulo.is_empty() && !l.is_empty() {
                art.titulo = l.to_string(); // primeira linha solta vira título
            } else if !l.is_empty() {
                if !art.texto.is_empty() {
                    art.texto.push(' ');
                }
                art.texto.push_str(l);
            }
        }
        if art.titulo.is_empty() {
            return Err("artigo sem título: cada bloco precisa de `titulo:`".into());
        }
        artigos.push(art);
    }
    if artigos.is_empty() {
        return Err("nenhum artigo encontrado (separe blocos com ---)".into());
    }
    Ok(artigos)
}

const CLICKBAIT: &[&str] = &[
    "voce nao vai acreditar",
    "nao vai acreditar",
    "chocante",
    "imperdivel",
    "veja o que aconteceu",
    "o que aconteceu depois",
    "!!!",
    "urgente!!!",
];

fn penalidade_ruido(art: &Artigo) -> (f64, Vec<String>) {
    let mut pen = 0.0;
    let mut motivos = Vec::new();
    let titulo_norm = normalizar(&art.titulo);
    for marca in CLICKBAIT {
        if titulo_norm.contains(marca) || art.titulo.contains(marca) {
            pen += 6.0;
            motivos.push(format!("clickbait: “{}”", marca));
            break;
        }
    }
    let letras: Vec<char> = art.titulo.chars().filter(|c| c.is_alphabetic()).collect();
    if letras.len() > 12 {
        let maiusculas = letras.iter().filter(|c| c.is_uppercase()).count();
        if maiusculas as f64 / letras.len() as f64 > 0.6 {
            pen += 3.0;
            motivos.push("título em caixa alta".into());
        }
    }
    let palavras = art.texto.split_whitespace().count();
    if palavras < 25 {
        pen += 4.0;
        motivos.push(format!("texto muito curto ({} palavras)", palavras));
    }
    (pen, motivos)
}

/// Resumo extrativo: pontua frases pela frequência dos seus tokens no
/// próprio texto e devolve as 2 melhores, na ordem original.
pub fn resumir(texto: &str, max_frases: usize) -> String {
    let frases: Vec<String> = texto
        .split_inclusive(['.', '!', '?'])
        .map(|f| f.trim().to_string())
        .filter(|f| f.chars().count() >= 20)
        .collect();
    if frases.len() <= max_frases {
        return frases.join(" ");
    }
    let mut freq: BTreeMap<String, usize> = BTreeMap::new();
    for t in tokens(texto) {
        *freq.entry(t).or_insert(0) += 1;
    }
    let mut pontuadas: Vec<(usize, f64)> = frases
        .iter()
        .enumerate()
        .map(|(i, f)| {
            let toks = tokens(f);
            let soma: usize = toks.iter().map(|t| freq.get(t).copied().unwrap_or(0)).sum();
            let media = if toks.is_empty() { 0.0 } else { soma as f64 / toks.len() as f64 };
            // Leve bônus para a abertura (lide costuma resumir a matéria).
            (i, media + if i == 0 { 0.5 } else { 0.0 })
        })
        .collect();
    pontuadas.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then(a.0.cmp(&b.0)));
    let mut escolhidas: Vec<usize> = pontuadas.iter().take(max_frases).map(|p| p.0).collect();
    escolhidas.sort_unstable();
    escolhidas
        .iter()
        .map(|&i| frases[i].clone())
        .collect::<Vec<_>>()
        .join(" ")
}

fn pontuar(art: &Artigo, interesses: &[String], data_max: Option<i64>) -> Avaliado {
    let mut pontos = 0.0;
    let mut motivos = Vec::new();
    // Casamento por palavra inteira: "rio" não pode casar com "horário".
    let titulo_tokens: BTreeSet<String> = tokens(&art.titulo).into_iter().collect();
    let texto_tokens: BTreeSet<String> = tokens(&art.texto).into_iter().collect();
    for interesse in interesses {
        let termo = normalizar(interesse);
        if termo.is_empty() {
            continue;
        }
        if titulo_tokens.contains(&termo) {
            pontos += 3.0;
            motivos.push(format!("“{}” no título (+3)", interesse));
        } else if texto_tokens.contains(&termo) {
            pontos += 1.5;
            motivos.push(format!("“{}” no texto (+1,5)", interesse));
        }
    }
    if let (Some(d), Some(max)) = (parse_data(&art.data), data_max) {
        let idade = (max - d).max(0) as f64;
        let recencia = 3.0 * (-idade / 4.0).exp(); // meia-vida curta: ~2,8 dias
        pontos += recencia;
        motivos.push(format!("recência +{:.1} ({} dia(s))", recencia, idade as i64));
    }
    let palavras = art.texto.split_whitespace().count();
    let substancia = (palavras as f64 / 60.0).min(2.0);
    pontos += substancia;
    motivos.push(format!("substância +{:.1} ({} palavras)", substancia, palavras));
    let (pen, ruido) = penalidade_ruido(art);
    pontos -= pen;
    for m in ruido {
        motivos.push(format!("ruído: {}", m));
    }
    Avaliado {
        resumo: resumir(&art.texto, 2),
        minutos_leitura: (palavras as f64 / 200.0 * 10.0).round() / 10.0,
        palavras,
        artigo: art.clone(),
        pontos: (pontos * 10.0).round() / 10.0,
        motivos,
    }
}

/// Curadoria completa: pontua, deduplica (Jaccard ≥ 0,45 no título+texto
/// fica a de maior pontuação), descarta ruído líquido negativo e seleciona
/// até `limite` com penalidade de repetição de fonte/tema (diversidade).
pub fn curar(artigos: Vec<Artigo>, interesses: &[String], limite: usize) -> Briefing {
    let total = artigos.len();
    let data_max = artigos.iter().filter_map(|a| parse_data(&a.data)).max();
    let mut avaliados: Vec<Avaliado> =
        artigos.iter().map(|a| pontuar(a, interesses, data_max)).collect();
    avaliados.sort_by(|a, b| {
        b.pontos
            .partial_cmp(&a.pontos)
            .unwrap()
            .then(a.artigo.titulo.cmp(&b.artigo.titulo))
    });

    let mut mantidos: Vec<Avaliado> = Vec::new();
    let mut descartados: Vec<(String, String)> = Vec::new();
    for av in avaliados {
        if av.pontos < 0.0 {
            descartados.push((av.artigo.titulo.clone(),
                              format!("ruído maior que o sinal ({:.1} pts)", av.pontos)));
            continue;
        }
        let duplicado_de = mantidos.iter().find(|m| {
            similaridade(
                &format!("{} {}", m.artigo.titulo, m.artigo.texto),
                &format!("{} {}", av.artigo.titulo, av.artigo.texto),
            ) >= 0.45
        });
        if let Some(original) = duplicado_de {
            descartados.push((av.artigo.titulo.clone(),
                              format!("duplicada de “{}”", original.artigo.titulo)));
        } else {
            mantidos.push(av);
        }
    }

    // Seleção gulosa com diversidade: repetir fonte custa 1,5; tema, 0,8.
    let mut selecionados: Vec<Avaliado> = Vec::new();
    let mut restantes = mantidos;
    while selecionados.len() < limite && !restantes.is_empty() {
        let mut melhor = 0usize;
        let mut melhor_valor = f64::MIN;
        for (i, cand) in restantes.iter().enumerate() {
            let rep_fonte = selecionados.iter().filter(|s| s.artigo.fonte == cand.artigo.fonte).count();
            let rep_tema = selecionados.iter().filter(|s| s.artigo.tema == cand.artigo.tema).count();
            let valor = cand.pontos - 1.5 * rep_fonte as f64 - 0.8 * rep_tema as f64;
            if valor > melhor_valor {
                melhor_valor = valor;
                melhor = i;
            }
        }
        selecionados.push(restantes.remove(melhor));
    }
    for resto in restantes {
        descartados.push((resto.artigo.titulo.clone(), "fora do corte do briefing".into()));
    }

    let mut temas: BTreeMap<String, usize> = BTreeMap::new();
    for s in &selecionados {
        *temas.entry(s.artigo.tema.clone()).or_insert(0) += 1;
    }
    let minutos_total =
        (selecionados.iter().map(|s| s.minutos_leitura).sum::<f64>() * 10.0).round() / 10.0;
    Briefing {
        selecionados,
        descartados,
        temas,
        total_recebidos: total,
        minutos_total,
    }
}

pub fn demo() -> Briefing {
    let artigos = ler_artigos(DEMO_TEXTO).expect("demo embutida é válida");
    let interesses: Vec<String> = DEMO_INTERESSES.iter().map(|s| s.to_string()).collect();
    curar(artigos, &interesses, 5)
}

pub fn escapar_json(s: &str) -> String {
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

pub fn briefing_json(b: &Briefing) -> String {
    let itens: Vec<String> = b
        .selecionados
        .iter()
        .map(|s| {
            let motivos: Vec<String> =
                s.motivos.iter().map(|m| format!("\"{}\"", escapar_json(m))).collect();
            format!(
                "{{\"titulo\":\"{}\",\"fonte\":\"{}\",\"data\":\"{}\",\"tema\":\"{}\",\"pontos\":{:.1},\"palavras\":{},\"minutos_leitura\":{:.1},\"resumo\":\"{}\",\"motivos\":[{}]}}",
                escapar_json(&s.artigo.titulo),
                escapar_json(&s.artigo.fonte),
                escapar_json(&s.artigo.data),
                escapar_json(&s.artigo.tema),
                s.pontos,
                s.palavras,
                s.minutos_leitura,
                escapar_json(&s.resumo),
                motivos.join(",")
            )
        })
        .collect();
    let desc: Vec<String> = b
        .descartados
        .iter()
        .map(|(t, m)| format!("{{\"titulo\":\"{}\",\"motivo\":\"{}\"}}", escapar_json(t), escapar_json(m)))
        .collect();
    let temas: Vec<String> = b
        .temas
        .iter()
        .map(|(t, n)| format!("\"{}\":{}", escapar_json(t), n))
        .collect();
    format!(
        "{{\"total_recebidos\":{},\"selecionados\":[{}],\"descartados\":[{}],\"temas\":{{{}}},\"minutos_total\":{:.1}}}",
        b.total_recebidos,
        itens.join(","),
        desc.join(","),
        temas.join(","),
        b.minutos_total
    )
}

use ara540::{grafico, nucleo};

#[test]
fn demo_valores_conferidos() {
    let b = nucleo::demo();
    assert_eq!(b.total_recebidos, 8);
    assert_eq!(b.selecionados.len(), 5);
    assert_eq!(b.descartados.len(), 3);
    assert_eq!(
        b.selecionados[0].artigo.titulo,
        "Prefeitura anuncia novo parque linear às margens do rio"
    );
    assert!((b.selecionados[0].pontos - 9.4).abs() < 0.01);
    assert!((b.minutos_total - 1.3).abs() < 0.01);
}

#[test]
fn duplicada_e_clickbait_fora_do_jornal() {
    let b = nucleo::demo();
    let motivos: Vec<&str> = b.descartados.iter().map(|(_, m)| m.as_str()).collect();
    assert!(motivos.iter().any(|m| m.starts_with("duplicada de")), "{motivos:?}");
    assert!(motivos.iter().any(|m| m.contains("ruído maior")), "{motivos:?}");
    assert!(motivos.iter().any(|m| m.contains("fora do corte")), "{motivos:?}");
}

#[test]
fn interesse_casa_palavra_inteira() {
    // "rio" não pode pontuar dentro de "horário".
    let artigos = nucleo::ler_artigos(
        "titulo: Biblioteca amplia horário de sábado\nfonte: X\ndata: 2026-12-14\ntema: cultura\n\
         texto: A biblioteca abre aos sábados para leitura e estudo da comunidade do bairro inteiro, com sala de computadores, empréstimo de livros infantis e um clube de leitura para adolescentes e idosos da região.",
    )
    .unwrap();
    let b = nucleo::curar(artigos, &["rio".to_string()], 5);
    assert!(!b.selecionados[0].motivos.iter().any(|m| m.contains("rio")));
}

#[test]
fn similaridade_e_datas() {
    assert!(nucleo::similaridade("parque do rio", "parque do rio") > 0.99);
    assert!(nucleo::similaridade("parque do rio", "safra de café") < 0.1);
    let a = nucleo::parse_data("2026-12-14").unwrap();
    let b = nucleo::parse_data("2026-12-10").unwrap();
    assert_eq!(a - b, 4);
    assert!(nucleo::parse_data("14/12/2026").is_none());
}

#[test]
fn resumo_extrativo_respeita_limite() {
    let texto = "O rio subiu depois da chuva forte na serra. \
                 Moradores ribeirinhos foram avisados pela defesa civil. \
                 A ponte antiga segue interditada para veículos pesados. \
                 Escolas do bairro suspenderam as aulas de hoje.";
    let r = nucleo::resumir(texto, 2);
    assert_eq!(r.matches('.').count(), 2);
    assert!(r.contains("rio") || r.contains("Moradores"));
}

#[test]
fn leitura_de_blocos_e_erros() {
    let artigos = nucleo::ler_artigos(nucleo::DEMO_TEXTO).unwrap();
    assert_eq!(artigos.len(), 8);
    assert_eq!(artigos[0].fonte, "Jornal da Cidade");
    assert!(nucleo::ler_artigos("").is_err());
    assert!(nucleo::ler_artigos("fonte: X\ntexto: sem título aqui").is_err());
}

#[test]
fn json_e_grafico_deterministicos() {
    let json = nucleo::briefing_json(&nucleo::demo());
    assert!(json.contains("\"total_recebidos\":8"));
    assert!(json.contains("Prefeitura anuncia"));
    assert_eq!(grafico::grafico_svg(), grafico::grafico_svg());
    assert!(grafico::grafico_svg().starts_with("<svg"));
}

#[test]
fn diversidade_prefere_fonte_nova() {
    // Duas matérias fortes da mesma fonte e uma um pouco mais fraca de
    // outra: com limite 2, a segunda vaga tende à fonte nova.
    let texto = "\
titulo: Rio ganha parque novo na margem leste
fonte: Mesmo Jornal
data: 2026-12-14
tema: cidade
texto: O rio ganhou um parque novo com ciclovia, quadras poliesportivas e gramado para piqueniques dos moradores do bairro leste durante os fins de semana ensolarados.
---
titulo: Parque recebe feira de artesanato no sábado
fonte: Mesmo Jornal
data: 2026-12-14
tema: cultura
texto: Artesãos expõem cerâmica, tecelagem e doces caseiros na feira montada perto da margem do rio, com música ao vivo e oficinas gratuitas para crianças pequenas.
---
titulo: Rio é tema de exposição de fotografia antiga
fonte: Outro Jornal
data: 2026-12-14
tema: cultura
texto: Fotografias antigas ocupam o museu municipal com imagens de pescadores, pontes de madeira e banhistas; um parque aparece ao fundo de vários registros históricos raros.
";
    let artigos = nucleo::ler_artigos(texto).unwrap();
    let b = nucleo::curar(artigos, &["rio".to_string(), "parque".to_string()], 2);
    assert_eq!(b.selecionados.len(), 2);
    assert_ne!(b.selecionados[0].artigo.fonte, b.selecionados[1].artigo.fonte);
}

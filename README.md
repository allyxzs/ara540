# ARA 540 — Curador de Notícias

![Demonstração do Curador de Notícias](assets/demo.gif)

<img src="assets/logo.svg" width="96" align="left" alt="Logo do ARA 540">

**O jornal que você mesmo abastece — briefing sem ruído.**

O Curador de Notícias monta um briefing curto a partir de textos que
**você** fornece (arquivo local ou colados na interface): deduplica
matérias parecidas de fontes diferentes, pontua cada texto pelos seus
interesses, pela recência e pela substância, penaliza clickbait e texto
raso, resume de forma extrativa e monta o jornal com diversidade de fonte
e tema — mostrando o porquê de cada escolha e de cada descarte.

> **Sem dados ao vivo, sem IA, sem rede.** Este agente não busca notícia
> nenhuma na internet e não finge que busca. É contagem de palavras,
> transparente e reproduzível: os textos são os que você trouxer, e cada
> ponto da pontuação vem explicado. A demo usa 8 textos locais fictícios.

![Jornal impresso dobrado do ARA 540](assets/print.png)

## Como a curadoria funciona

1. **Pontuação** de cada texto:
   - palavra de interesse no título: **+3**; no texto: **+1,5**
     (casamento por palavra inteira — "rio" não casa com "horário");
   - **recência**: até +3, decaindo com a idade em relação ao texto mais
     novo do lote;
   - **substância**: até +2 pelo tamanho do texto;
   - **ruído**: −6 por marca de clickbait ("você não vai acreditar", "!!!"),
     −3 por título em caixa alta, −4 por texto com menos de 25 palavras.
2. **Deduplicação**: matérias com similaridade de Jaccard ≥ 0,45
   (título+texto) são a mesma notícia — fica a de maior pontuação, a outra
   sai como "duplicada de …".
3. **Corte**: pontuação líquida negativa é ruído e sai do jornal.
4. **Seleção com diversidade**: até 5 matérias, com penalidade por repetir
   fonte (−1,5) e tema (−0,8), para o briefing não virar um jornal só.
5. **Resumo extrativo**: as 2 frases mais representativas do próprio texto
   (frequência de termos + bônus de lide), na ordem original. Nada é
   reescrito por modelo nenhum.

## Exemplos reais (demo offline, valores conferidos)

A demo traz **8 textos fictícios** e os interesses `rio, parque, café,
biblioteca, água`. O briefing sai com **5 matérias, 1,3 min de leitura**:

| # | Matéria | Fonte | Tema | Pontos |
|---|---|---|---|---|
| 1 | Prefeitura anuncia novo parque linear às margens do rio | Jornal da Cidade | cidade | 9,4 |
| 2 | Safra de café deve crescer 8% com chuvas regulares | Agência Campo | economia | 7,2 |
| 3 | Pesquisadores mapeiam nascentes e propõem corredores de mata | Revista Ambiente | meio ambiente | 4,7 |
| 4 | Biblioteca municipal amplia horário e abre clube de leitura | Jornal da Cidade | cultura | 5,2 |
| 5 | Time da casa vence por dois a zero e assume a liderança | Esporte Total | esporte | 3,1 |

Fora do jornal, com motivo:

- *Novo parque linear… é anunciado pela prefeitura* (Portal do Bairro) —
  **duplicada** da manchete.
- *Você não vai acreditar no que aconteceu com o preço do café!!!* —
  **ruído maior que o sinal** (−3,9 pts: clickbait + texto curto).
- *Feira de produtores locais ganha banca de queijos* — fora do corte.

Repare que a biblioteca (5,2) entra depois das nascentes (4,7): é a
penalidade de diversidade, porque o Jornal da Cidade já tinha a manchete.

![Gráfico do briefing](assets/grafico.svg)

## Como rodar

Só Rust (stdlib, zero crates externas). O lançador usa o binário de
release se existir, senão compila com o cargo do sistema.

```bash
./bin/ara540 demo                                    # edição demo, offline
./bin/ara540 curar exemplo/noticias.txt rio,parque,café,biblioteca,água
./bin/ara540 curar meus-textos.txt tecnologia,saúde  # seus textos, seus interesses
./bin/ara540 grafico                                 # gera assets/grafico.svg
./bin/ara540 serve                                   # jornal web local
./bin/ara540 --version
```

### Formato dos textos

Blocos separados por `---`, com campos simples (exemplo completo em
`exemplo/noticias.txt`):

```text
titulo: Prefeitura anuncia novo parque linear às margens do rio
fonte: Jornal da Cidade
data: 2026-12-14
tema: cidade
texto: A prefeitura anunciou nesta segunda-feira o projeto do parque...
---
titulo: Próxima matéria
...
```

## Interface web

`./bin/ara540 serve` sobe o jornal impresso dobrado em
**http://127.0.0.1:5400** (só localhost): cabeçalho de jornal, manchete,
matérias em colunas com a dobra no meio, a lista do que ficou fora — e a
mesa do editor, onde você cola seus textos, ajusta os interesses e remonta
o briefing na hora.

## API JSON (local)

| Rota | O que devolve |
|---|---|
| `GET /api/health` | `{"ok": true, "agente": "ara540", ...}` |
| `GET /api/demo` | textos da demo + interesses + briefing |
| `POST /api/curar` | corpo `{"texto": "...", "interesses": ["rio"]}` → briefing |

## Testes

```bash
make test    # cargo test: curadoria, dedup, clickbait, resumo, diversidade
make check   # testes + gráfico byte a byte igual ao assets/grafico.svg
```

## Privacidade

Local e privado: nenhum texto sai da máquina, nenhuma requisição externa,
nenhuma crate além da biblioteca padrão do Rust. O servidor escuta só em
`127.0.0.1`.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja `LICENSE`.

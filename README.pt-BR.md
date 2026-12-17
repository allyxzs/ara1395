<p align="center"><img src="assets/demo.gif" alt="ARA 1395 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1395 logo" width="120"></p>

# ARA 1395 — Curador de Memória da Internet

**Escolha as páginas que contam a história inteira da web — a partir de metadados que você já tem, só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1395/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1395 faz a curadoria de acervos de memória da internet a partir de **metadados locais fornecidos por você** (título, URL, ano, tema, qualidade 0–10, descrição). Ele nunca busca uma URL. Cada item recebe uma nota — qualidade 45%, contexto/descrição 25%, idade 15%, raridade do tema 15% — e uma seleção gulosa monta a parede da exposição diversificando tema e era (pioneers, early-web, web2-rise, social-mobile, platform-era), sem repetir URL normalizada. Duplicatas são detectadas normalizando esquema, `www.`, fragmento, parâmetros de rastreamento e barra final, e cada escolhido ganha um cartão de contexto.

- Pontuação com pesos transparentes + cartões de contexto por peça
- Seleção gulosa diversificada da parede (penalidades de tema/era)
- Detecção de duplicatas por URL normalizada; contagens de temas e eras
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo offline determinística, gráfico SVG do próprio código

## Interface

![ARA 1395](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust, zero crates externas)

```bash
./bin/ara1395 demo
./bin/ara1395 curate exemplo/acervo.json
./bin/ara1395 grafico assets/grafico.svg
./bin/ara1395 serve   # http://127.0.0.1:13950
./bin/ara1395 demo --lang pt
make check
```

## Demo determinística

```text
ARA 1395 — Internet Memory Curator (demo, 2026-12-17)
Exhibition wall (diversified by theme/era):
- 2003 Fan forum thread archive     score  8.12 [web2-rise     communities ] web2-rise · communities · well contextualised; high capture quality
- 1998 Dial-up portal front page    score  8.07 [early-web     portals     ] early-web · portals · early capture, scarce survival; rare theme in this collection; well contextualised; high capture quality
- 1993 First homepage sketch        score  7.73 [pioneers      origins     ] pioneers · origins · early capture, scarce survival; rare theme in this collection; well contextualised
- 2006 Photo blog daily series      score  8.05 [web2-rise     blogs       ] web2-rise · blogs · rare theme in this collection; well contextualised; high capture quality
- 2009 Community wiki main page     score  8.05 [social-mobile communities ] social-mobile · communities · well contextualised; high capture quality
- 2005 Flash game splash page       score  7.65 [web2-rise     games       ] web2-rise · games · rare theme in this collection; well contextualised
duplicate x2 portal.example/home
10 items · 9 unique · 1 duplicate group(s) · mean score 7.22
```

## Exemplo de entrada

Veja [`exemplo/acervo.json`](exemplo/acervo.json) — dados fictícios e fixos (URLs `.example`, ano de referência 2026), totalmente offline. `limit` define o tamanho da parede.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1395","porta":13950}` |
| GET | `/api/demo` | deterministic demo curation |
| POST | `/api/curate` | curate `{"limit":6,"items":[...]}` metadata |

## Testes

`cargo test` (ou `make check`) cobre pontuação, eras, normalização de URL, duplicatas, seleção diversificada, o gráfico determinístico, a página trilíngue (mesmo conjunto de chaves i18n em EN/PT/ES) e os três READMEs linkados. O `make check` também compara o gráfico regenerado e roda a demo e o exemplo — sem tocar em `/tmp`.

## Privacidade

Local e privado: o servidor escuta só em `127.0.0.1:13950`. Sem rede externa, sem CDN, sem telemetria, e nenhuma URL é buscada — a curadoria roda só sobre os metadados que você fornece.

## Limites honestos

As notas são uma heurística transparente, não um juízo arquivístico: qualidade e descrição são o que você registrou, a raridade é relativa ao seu acervo e as eras são faixas grossas. Ele não verifica se uma captura existe, não checa direitos/consentimento e não substitui um arquivista profissional nem um arquivo web de verdade.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).

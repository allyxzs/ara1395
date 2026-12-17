<p align="center"><img src="assets/demo.gif" alt="ARA 1395 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1395 logo" width="120"></p>

# ARA 1395 — Curador de Memoria de Internet

**Elige las páginas que cuentan la historia completa de la web, desde metadatos que ya tienes, solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1395/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1395 cura colecciones de memoria de internet desde **metadatos locales que tú proporcionas** (título, URL, año, tema, calidad 0–10, descripción). Nunca busca una URL. Cada elemento se puntúa — calidad 45%, contexto/descripción 25%, edad 15%, rareza del tema 15% — y una selección voraz arma el muro de la exposición diversificando tema y era (pioneers, early-web, web2-rise, social-mobile, platform-era), sin repetir una URL normalizada. Los duplicados se detectan normalizando esquema, `www.`, fragmento, parámetros de rastreo y barra final, y cada elegido recibe una tarjeta de contexto.

- Puntuación con pesos transparentes + tarjetas de contexto por pieza
- Selección voraz diversificada del muro (penalizaciones de tema/era)
- Detección de duplicados por URL normalizada; conteos de temas y eras
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo offline determinista, gráfico SVG del propio código

## Interfaz

![ARA 1395](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Cómo ejecutarlo

Sin dependencias externas. Solo biblioteca estándar. (Rust, cero crates externas)

```bash
./bin/ara1395 demo
./bin/ara1395 curate exemplo/acervo.json
./bin/ara1395 grafico assets/grafico.svg
./bin/ara1395 serve   # http://127.0.0.1:13950
./bin/ara1395 demo --lang pt
make check
```

## Demo determinista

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

## Ejemplo de entrada

Mira [`exemplo/acervo.json`](exemplo/acervo.json): datos ficticios y fijos (URLs `.example`, año de referencia 2026), totalmente offline. `limit` define el tamaño del muro.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1395","porta":13950}` |
| GET | `/api/demo` | deterministic demo curation |
| POST | `/api/curate` | curate `{"limit":6,"items":[...]}` metadata |

## Pruebas

`cargo test` (o `make check`) cubre puntuación, eras, normalización de URL, duplicados, selección diversificada, el gráfico determinista, la página trilingüe (mismo conjunto de claves i18n en EN/PT/ES) y los tres READMEs enlazados. `make check` también compara el gráfico regenerado y ejecuta la demo y el ejemplo, sin tocar `/tmp`.

## Privacidad

Local y privado: el servidor escucha solo en `127.0.0.1:13950`. Sin red externa, sin CDN, sin telemetría, y nunca se busca una URL: la curación corre solo sobre los metadatos que proporcionas.

## Límites honestos

Las notas son una heurística transparente, no un juicio archivístico: calidad y descripción son lo que registraste, la rareza es relativa a tu colección y las eras son franjas gruesas. No verifica que una captura exista, no revisa derechos/consentimiento y no sustituye a un archivista profesional ni a un archivo web real.

## Licencia

MIT — Copyright (c) 2026 allyxzs. Mira [LICENSE](LICENSE).

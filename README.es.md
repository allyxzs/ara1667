<p align="center"><img src="assets/demo.gif" alt="ARA 1667 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1667 logo" width="120"></p>

# ARA 1667 — Laboratorio de Clasificación Zoológica

**Sube los taxones, cuenta los rasgos.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1667/actions/workflows/ci.yml/badge.svg)

## Qué hace

Puntúa una clasificación animal ficticia desde rasgos diagnósticos coincidentes y cuán hondo en los siete taxones clásicos llega la ubicación.

- **Coincidencia de rasgos (%)**
- **Confianza de la clasificación**
- **Rasgos aún sin coincidencia**
- Trilingual interface EN (default) / PT / ES with saved preference
- CLI + local JSON API, deterministic offline demo, chart SVG from the code itself

## Interfaz

![ARA 1667](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Solo biblioteca estándar, cero dependencias. (Rust)

```bash
./bin/ara1667 demo
./bin/ara1667 analyze exemplo/input.json
./bin/ara1667 grafico assets/grafico.svg
./bin/ara1667 serve   # http://127.0.0.1:16670
make check
```

## Demo determinista (datos ficticios, 2026-12-18)

```json
{
  "agente": "ara1667",
  "input": {
    "traits_matched": 17,
    "traits_total": 20,
    "rank_depth_of_7": 6
  },
  "metrics": [
    85.0,
    72.8571,
    3
  ],
  "score": 72.8571,
  "verdict": "high"
}
```

## Entrada de ejemplo

Mira [`exemplo/input.json`](exemplo/input.json) — datos ficticios y fijos, totalmente sin conexión.

| Field | Meaning | Demo value |
|---|---|---|
| `traits_matched` | Rasgos diagnósticos coincidentes | 17 |
| `traits_total` | Rasgos diagnósticos verificados | 20 |
| `rank_depth_of_7` | Profundidad del taxón (de 7) | 6 |

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1667","porta":16670}` — verificación de salud |
| GET | `/api/demo` | resumen de la demo determinista |
| POST | `/api/analyze` | analiza tu entrada JSON |

## Cómo funciona

Coincidencia = 100 x coincidentes/total; confianza = coincidencia x min(1, profundidad/7).

## Pruebas

```bash
make check
```

Fórmulas del núcleo, diccionarios trilingües de la página (mismas claves EN/PT/ES), los tres README y sus enlaces, gráfico determinista, endpoints health/demo/analyze.

## Privacidad

Funciona solo en `127.0.0.1`, no envía nada a ningún sitio, sin telemetría, sin cuentas. Tus números nunca salen de esta máquina.

## Límites honestos

> Aritmética taxonómica educativa; la clasificación real sigue sistemática revisada por pares, no solo conteo de rasgos.

## Licencia

MIT — mira [LICENSE](LICENSE).

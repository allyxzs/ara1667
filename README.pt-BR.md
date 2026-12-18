<p align="center"><img src="assets/demo.gif" alt="ARA 1667 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1667 logo" width="120"></p>

# ARA 1667 — Laboratório de Classificação Zoológica

**Suba os táxons, conte os traços.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1667/actions/workflows/ci.yml/badge.svg)

## O que faz

Pontua uma classificação animal fictícia a partir de traços diagnósticos coincidentes e de quão fundo nos sete táxons clássicos chega a colocação.

- **Coincidência de traços (%)**
- **Confiança da classificação**
- **Traços ainda sem coincidência**
- Trilingual interface EN (default) / PT / ES with saved preference
- CLI + local JSON API, deterministic offline demo, chart SVG from the code itself

## Interface

![ARA 1667](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

Só biblioteca padrão, zero dependências. (Rust)

```bash
./bin/ara1667 demo
./bin/ara1667 analyze exemplo/input.json
./bin/ara1667 grafico assets/grafico.svg
./bin/ara1667 serve   # http://127.0.0.1:16670
make check
```

## Demo determinística (dados fictícios, 2026-12-18)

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

## Entrada de exemplo

Veja [`exemplo/input.json`](exemplo/input.json) — dados fictícios e fixos, totalmente offline.

| Field | Meaning | Demo value |
|---|---|---|
| `traits_matched` | Traços diagnósticos coincidentes | 17 |
| `traits_total` | Traços diagnósticos verificados | 20 |
| `rank_depth_of_7` | Profundidade do táxon (de 7) | 6 |

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1667","porta":16670}` — verificação de saúde |
| GET | `/api/demo` | resumo da demo determinística |
| POST | `/api/analyze` | analisa sua entrada JSON |

## Como funciona

Coincidência = 100 x coincidentes/total; confiança = coincidência x min(1, profundidade/7).

## Testes

```bash
make check
```

Fórmulas do núcleo, dicionários trilíngues da página (mesmas chaves EN/PT/ES), os três READMEs e seus links, gráfico determinístico, endpoints health/demo/analyze.

## Privacidade

Roda só em `127.0.0.1`, não envia nada para lugar nenhum, sem telemetria, sem contas. Seus números nunca saem desta máquina.

## Limites honestos

> Aritmética taxonômica educativa; classificação real segue sistemática revisada por pares, não só contagem de traços.

## Licença

MIT — veja [LICENSE](LICENSE).

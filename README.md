# ARA 286 · Crises & Solidariedade

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="84" alt="logo">

**Ajuda rápida e organizada em emergências: pedidos urgentes casados com ofertas da comunidade.**

Agente local e privado da família ARA (Comunicação & Comunidades). Roda só na sua máquina, em `127.0.0.1:2860`, sem rede externa e sem telemetria. Rust, só biblioteca padrão, zero crates.

> **Emergência real?** Ligue **193 (Bombeiros)**, **192 (SAMU)** ou **190 (Polícia)**. Este agente apenas organiza ajuda entre pessoas; as rotas são **fictícias** (simulação local, sem mapa nem endereço real).

## O que faz

- Recebe **pedidos** (tipo, urgência 1–5, pessoas, quantidade, bairro) e **ofertas** (tipo, quantidade, bairro, voluntário).
- Casa por tipo com **prioridade de urgência** (e mais pessoas primeiro); **mesmo bairro** é atendido antes.
- Alocação parcial quando a oferta não cobre tudo; o que falta vira **pendente** explícito.
- Agrupa **rotas fictícias** origem → destino para planejar a logística, sem geolocalização.
- Contatos e segredos na entrada são **mascarados** na saída.
- Demo determinística offline com dados fictícios.

## Demo conferida

```text
ARA 286 · Crises & Solidariedade — demo (dados fictícios, offline)
Pedidos: 4 · ofertas: 3 · unidades pedidas: 47 · atendidas: 39 · cobertura: 82% · pendentes: 2
Prioridade: urgência maior primeiro; mesmo bairro atendido antes.
Rotas fictícias de simulação (sem mapa real):
  R1 · Alto da Serra (fictício) → Alto da Serra (fictício) (10 un.)
  R2 · Centro (fictício) → Vila Rio (fictício) (24 un.)
  R3 · Vila Rio (fictício) → Vila Rio (fictício) (5 un.)
Ressalva: em emergência real ligue 193 (Bombeiros), 192 (SAMU) ou 190 (Polícia).
```

![print da interface](assets/print.png)

![gráfico](assets/grafico.svg)

## Como rodar

```bash
make demo        # demo offline
make serve       # http://127.0.0.1:2860
./bin/ara286 organizar exemplo/crise.json
./bin/ara286 grafico assets/grafico.svg
make check       # testes + demo + exemplo + diff do gráfico
```

## API local

- `GET /api/health` → `{"ok":true,"agente":"ara286","porta":2860}`
- `GET /api/demo` → alocações, pendentes e rotas fictícias da demo
- `POST /api/organizar` → corpo `{"pedidos":[...],"ofertas":[...]}` como em `exemplo/crise.json`

## Testes e privacidade

`make test` cobre prioridade, mesmo bairro, pendentes, mascaramento, gráfico determinístico e o servidor (health/demo/POST/página). Nada sai da máquina.

## Licença

MIT © 2026 allyxzs

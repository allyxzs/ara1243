# ARA 1243 · Assistente de Compras

**English** · [Português](README.pt-BR.md) · [Español](README.es.md)

![ARA 1243 · Assistente de Compras demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1243 logo" width="96" align="left">

**A parte repetitiva das compras, automatizada — cotações comparadas, aprovações roteadas, tarefas listadas.**

O ARA 1243 automatiza tarefas repetitivas de compras: confere se cada pedido tem cotações suficientes, escolhe a cotação de melhor valor (preço ponderado pelo prazo), sinaliza prazos longos, roteia valores acima do limite de autoaprovação para aprovação humana e gera a lista de tarefas. Rust, sem crates externas. Não envia nada a lugar nenhum — a lista de tarefas é para uma pessoa executar.

<br clear="left">

![Print da interface](assets/print.png)

## O que faz

- **Escolha de melhor valor** — preço unitário × quantidade, penalizado pelo prazo, com economia versus a pior cotação.
- **Regras suas** — cotações mínimas, prazo máximo e limite de autoaprovação; pedido bloqueado vira tarefa explícita.
- **Lista de tarefas gerada** — pedir mais cotações, acelerar, rotear aprovação, enviar ordem de compra — nada é enviado automaticamente.
- **Página-esteira magenta escuro trilíngue** — interface completa EN (padrão)/PT/ES com seletor e preferência salva; a esteira pedido→cotação→aprovação→ordem emoldura decisões e a lista de tarefas com caixas de seleção.

![Gráfico gerado pelo agente](assets/grafico.svg)

## Exemplo real (demo determinística)

```console
$ ./bin/ara1243 demo
ARA 1243 Assistente de Compras — demo (cotações fictícias) (2026-12-17)
Requests: 5 · 3 prontas · 2 bloqueadas · auto-approved 2
Total: 5330.00 · saved vs worst quote: 360.00
  REQ-1 Laptop stands — ready · Beta · 1580.00
  REQ-2 Office chairs — blocked_missing_quotes
  REQ-3 Monitors 27in — ready · Alpha · 3150.00
  REQ-4 Cables USB-C — ready · Gamma · 600.00
  REQ-5 Standing desks — blocked_missing_quotes
Tarefas geradas:
  [REQ-1] send_purchase_order — 20 x Laptop stands from Beta
  [REQ-2] request_more_quotes — 1 more quote(s) for Office chairs
  [REQ-3] route_for_approval — amount 3150.00 above auto-approve limit 2000.00
  [REQ-3] send_purchase_order — 15 x Monitors 27in from Alpha
  [REQ-4] send_purchase_order — 100 x Cables USB-C from Gamma
  [REQ-5] request_more_quotes — 2 more quote(s) for Standing desks
```

Seus dados, no mesmo formato de [`exemplo/cotacoes.json`](exemplo/cotacoes.json):

```console
./bin/ara1243 automate exemplo/cotacoes.json
```

## Como rodar

```console
./bin/ara1243 serve        # http://127.0.0.1:12430
./bin/ara1243 demo
./bin/ara1243 automate exemplo/cotacoes.json
./bin/ara1243 grafico assets/grafico.svg
./bin/ara1243 --version
make check
```

Zero dependências, só biblioteca padrão. A página é trilíngue: inglês padrão, seletor EN/PT/ES visível e preferência salva em `localStorage`.

## API

- `GET /` — interface web trilíngue
- `GET /api/health` → `{"ok":true,"agente":"ara1243","porta":12430}`
- `GET /api/demo` — resultado da demo determinística em JSON
- `POST /api/automate` — pedidos + cotações em JSON → decisões e tarefas geradas

## Testes

Rode `make check`: testes unitários/de integração (incluindo chaves i18n EN/PT/ES iguais, seletor + `localStorage` e os três READMEs linkados), diff do gráfico determinístico, demo e comando principal no arquivo de exemplo — tudo offline.

## Privacidade

Local e privado: o servidor escuta só em `127.0.0.1`, sem conta, telemetria, CDN ou rede externa, e seus dados nunca saem desta máquina.

## Limites honestos

A automação propõe; uma pessoa decide. **Não é aconselhamento financeiro**: verifique cotações, impostos, contratos, qualidade e legitimidade do fornecedor antes de pedir. Melhor valor aqui é só preço e prazo — não julga qualidade nem risco.

## Licença

MIT — Copyright (c) 2026 allyxzs. Parte da família ARA (12xx — Trabalho, Negócios & Produção).

# ARA 1243 · Asistente de Compras

**English** · [Português](README.pt-BR.md) · [Español](README.es.md)

![ARA 1243 · Asistente de Compras demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1243 logo" width="96" align="left">

**La parte repetitiva de las compras, automatizada: cotizaciones comparadas, aprobaciones derivadas, tareas listadas.**

ARA 1243 automatiza tareas repetitivas de compras: comprueba que cada pedido tenga cotizaciones suficientes, elige la cotización de mejor valor (precio ponderado por plazo), señala plazos largos, deriva importes por encima de tu límite de autoaprobación para aprobación humana y genera la lista de tareas. Rust, sin crates externas. No envía nada a ningún sitio: la lista de tareas es para que la ejecute una persona.

<br clear="left">

![Captura de la interfaz](assets/print.png)

## Qué hace

- **Elección de mejor valor**: precio unitario × cantidad, penalizado por plazo, con ahorro frente a la peor cotización.
- **Reglas tuyas**: cotizaciones mínimas, plazo máximo y límite de autoaprobación; un pedido bloqueado se convierte en tarea explícita.
- **Lista de tareas generada**: pedir más cotizaciones, acelerar, derivar aprobación, enviar orden de compra; nada se envía automáticamente.
- **Página-línea magenta oscuro trilingüe**: interfaz completa EN (por defecto)/PT/ES con selector y preferencia guardada; la línea pedido→cotización→aprobación→orden enmarca decisiones y la lista de tareas con casillas.

![Gráfico generado por el agente](assets/grafico.svg)

## Ejemplo real (demo determinista)

```console
$ ./bin/ara1243 demo
ARA 1243 Asistente de Compras — demo (cotizaciones ficticias) (2026-12-17)
Requests: 5 · 3 listas · 2 bloqueadas · auto-approved 2
Total: 5330.00 · saved vs worst quote: 360.00
  REQ-1 Laptop stands — ready · Beta · 1580.00
  REQ-2 Office chairs — blocked_missing_quotes
  REQ-3 Monitors 27in — ready · Alpha · 3150.00
  REQ-4 Cables USB-C — ready · Gamma · 600.00
  REQ-5 Standing desks — blocked_missing_quotes
Tareas generadas:
  [REQ-1] send_purchase_order — 20 x Laptop stands from Beta
  [REQ-2] request_more_quotes — 1 more quote(s) for Office chairs
  [REQ-3] route_for_approval — amount 3150.00 above auto-approve limit 2000.00
  [REQ-3] send_purchase_order — 15 x Monitors 27in from Alpha
  [REQ-4] send_purchase_order — 100 x Cables USB-C from Gamma
  [REQ-5] request_more_quotes — 2 more quote(s) for Standing desks
```

Tus datos, con el mismo formato que [`exemplo/cotacoes.json`](exemplo/cotacoes.json):

```console
./bin/ara1243 automate exemplo/cotacoes.json
```

## Cómo ejecutarlo

```console
./bin/ara1243 serve        # http://127.0.0.1:12430
./bin/ara1243 demo
./bin/ara1243 automate exemplo/cotacoes.json
./bin/ara1243 grafico assets/grafico.svg
./bin/ara1243 --version
make check
```

Cero dependencias, solo biblioteca estándar. La página es trilingüe: inglés por defecto, selector EN/PT/ES visible y preferencia guardada en `localStorage`.

## API

- `GET /` — interfaz web trilingüe
- `GET /api/health` → `{"ok":true,"agente":"ara1243","porta":12430}`
- `GET /api/demo` — resultado de la demo determinista en JSON
- `POST /api/automate` — pedidos + cotizaciones en JSON → decisiones y tareas generadas

## Pruebas

Ejecuta `make check`: pruebas unitarias/de integración (incluidas claves i18n EN/PT/ES iguales, selector + `localStorage` y los tres README enlazados), diff del gráfico determinista, demo y comando principal sobre el archivo de ejemplo, todo sin conexión.

## Privacidad

Local y privado: el servidor escucha solo en `127.0.0.1`, sin cuenta, telemetría, CDN ni red externa, y tus datos nunca salen de esta máquina.

## Límites honestos

La automatización propone; una persona decide. **No es asesoramiento financiero**: verifica cotizaciones, impuestos, contratos, calidad y legitimidad del proveedor antes de pedir. Mejor valor aquí es solo precio y plazo: no juzga calidad ni riesgo.

## Licencia

MIT — Copyright (c) 2026 allyxzs. Parte de la familia ARA (12xx — Trabajo, Negocios y Producción).

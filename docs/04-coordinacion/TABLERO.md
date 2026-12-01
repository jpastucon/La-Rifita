---
name: tablero
description: Estado de cada entrega entre agentes. Leer al inicio de cada sesión.
tipo: spec
estado: aprobado
autor: claude-code
para: claude-code, claude-design, humano
fecha: 2026-12-01
---

# Tablero de coordinación

## Entregas activas

| # | Entrega | Autor | Para | Estado | Archivo | Fecha |
|---|---------|-------|------|--------|---------|-------|
| 1 | Estructura del repositorio y archivos base | claude-code | humano | en-revision | (este PR) | 2026-12-01 |
| 2 | Plan inicial con ADR e hitos | claude-code | humano | en-revision | `docs/01-arquitectura/plan-inicial.md` | 2026-12-01 |
| 3 | ADR individuales (ADR-0001 a ADR-0007) | claude-code | humano | en-revision | `docs/01-arquitectura/adr/` | 2026-12-01 |

## Entregas completadas

| # | Entrega | Autor | Para | Estado | Archivo | Fecha |
|---|---------|-------|------|--------|---------|-------|
| — | — | — | — | — | — | — |

## Preguntas abiertas

(Ver `docs/04-coordinacion/decisiones-pendientes.md`)

## Criterios de aceptación

- Cada fila tiene autor, destinatario, estado y fecha.
- Los estados posibles son: `borrador`, `en-revision`, `aprobado`, `implementado`, `obsoleto`.
- Se actualiza con cada PR.

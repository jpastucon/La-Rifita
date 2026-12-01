# AGENTS.md — Protocolo de coordinación entre agentes

## Agentes activos

| Agente | Responsabilidad | Herramienta |
|--------|----------------|-------------|
| Claude Code | Código, infraestructura, documentación técnica, versionamiento | Claude Code (sesión en la nube) |
| Claude Design | Marca, UI/UX, sistema de diseño, flujos, pantallas | Claude Design (conversación de diseño) |

## Regla de oro

Un agente **nunca edita** un archivo de entrega del otro. Responde con un archivo nuevo que enlaza al original y actualiza su fila en `TABLERO.md`.

## Comunicación

Toda la coordinación ocurre por archivos Markdown en `docs/04-coordinacion/`:

- `TABLERO.md` — estado de cada entrega entre agentes.
- `decisiones-pendientes.md` — contradicciones o dudas que necesitan decisión humana.
- `diseno-a-codigo/` — entregas de Claude Design para Claude Code (pantallas aprobadas, tokens, componentes).
- `codigo-a-diseno/` — pedidos o restricciones de Claude Code para Claude Design.

## Formato común de archivos

Todo archivo en `docs/` empieza con este encabezado YAML:

```yaml
---
name: nombre-del-archivo
description: Una línea que diga qué contiene y cuándo leerlo
tipo: brief | flujo | pantalla | componente | adr | entrega | spec
estado: borrador | en-revision | aprobado | implementado | obsoleto
autor: claude-code | claude-design | humano
para: claude-code | claude-design | humano
fecha: AAAA-MM-DD
relacionado: [[otro-archivo]]
---
```

Y cierra con dos secciones fijas:

```markdown
## Preguntas abiertas

(Dudas pendientes)

## Criterios de aceptación

(Qué se necesita para dar por terminado este entregable)
```

## Flujo de entregas

1. El agente autor crea el archivo con `estado: en-revision`.
2. Actualiza `TABLERO.md` con la nueva fila.
3. El humano revisa y cambia el estado a `aprobado` o devuelve con comentarios.
4. El agente destinatario lo lee y trabaja sobre él.
5. Al terminar, cambia el estado a `implementado`.

## Fuente de verdad

La propuesta en `docs/00-spec/propuesta.md` manda. Si el código o el diseño se contradicen con ella, gana la propuesta. Las diferencias se registran en `docs/04-coordinacion/decisiones-pendientes.md` y se consultan al humano.

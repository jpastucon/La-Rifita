---
name: ADR-0003-realtime
description: Decisión de tiempo real entre cliente y servidor. Leer antes de implementar SSE, WebSocket o notificaciones push.
tipo: adr
estado: en-revision
autor: claude-code
para: humano
fecha: 2026-12-01
relacionado: [[propuesta]], [[ADR-0001-stack]]
---

# ADR-0003: Tiempo real — SSE con Redis como broker

## Estado

Propuesta

## Contexto

El portal necesita actualizar en tiempo real el talonario, el avance de la meta y el estado del sorteo. La app Android necesitará lo mismo. Vercel no mantiene conexiones HTTP abiertas por más de ~30 segundos en funciones serverless, así que el tiempo real no puede pasar por el portal.

Opciones evaluadas:

| Opción | Ventajas | Desventajas |
|--------|----------|-------------|
| SSE (Server-Sent Events) desde la API en Render | Simple, unidireccional, funciona con HTTP/2, reconexión automática en el navegador | Solo servidor → cliente; para el otro sentido se usa una petición REST normal |
| WebSocket desde la API en Render | Bidireccional | Más complejo, proxy y balanceadores necesitan configuración, no reconecta solo |
| Polling desde el portal | Ninguna infraestructura adicional | Desperdicia recursos, latencia alta, no escala |
| Servicio externo (Pusher, Ably) | Escalable, administrado | Dependencia y costo externo; los datos pasan por un tercero |

## Decisión

SSE como protocolo principal, con WebSocket disponible para casos que requieran bidireccionalidad (como la transmisión en vivo del sorteo). Redis Pub/Sub como broker entre instancias de la API.

## Justificación

1. **Vercel no sirve para conexiones largas:** el portal en Next.js hace rewrite de `/api/*` a Render, pero las conexiones SSE/WS van directo a la API (`NEXT_PUBLIC_REALTIME_URL`).
2. **SSE es suficiente para el 90% de los casos:** el talonario, el avance y los estados se actualizan del servidor al cliente. El cliente envía acciones por REST.
3. **Redis Pub/Sub entre instancias:** si Render escala la API a dos o más instancias, un evento publicado en una llega a los clientes conectados a la otra.
4. **Ticket firmado para autorización:** la API emite un token de corta vida que el cliente presenta al abrir la conexión SSE. Evita enviar la cookie de sesión a un dominio diferente.

## Consecuencias

- El portal necesita dos URLs de backend: `API_BASE_URL` para las llamadas REST (vía rewrite de Next.js) y `NEXT_PUBLIC_REALTIME_URL` para SSE directo.
- CORS debe permitir el origen del portal en la API de Render.
- Redis Key-Value de Render se usa tanto para Pub/Sub como para caché.
- Si Redis cae, el tiempo real se degrada pero la API sigue funcionando (las actualizaciones llegan al recargar la página).

## Preguntas abiertas

(Ninguna)

## Criterios de aceptación

- Un cliente SSE recibe eventos cuando cambia el estado de una rifa.
- Dos instancias de la API (en docker compose con `--scale api=2`) entregan el mismo evento a sus respectivos clientes.
- El ticket de autorización expira en 60 segundos y no se puede reutilizar.

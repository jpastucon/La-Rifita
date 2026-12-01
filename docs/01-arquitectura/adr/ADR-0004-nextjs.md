---
name: ADR-0004-nextjs
description: Decisión de framework para el portal web. Leer antes de modificar la estructura del frontend.
tipo: adr
estado: en-revision
autor: claude-code
para: humano
fecha: 2026-12-01
relacionado: [[propuesta]], [[ADR-0001-stack]], [[ADR-0003-realtime]]
---

# ADR-0004: Portal web — Next.js en Vercel

## Estado

Propuesta

## Contexto

El portal público necesita renderizado en servidor para SEO (fichas de rifas indexadas por Google), carga rápida y una experiencia interactiva (talonario en tiempo real, filtros, compra). Las rifas de modalidad D deben llevar `noindex`.

## Decisión

Next.js (App Router) desplegado en Vercel vía integración Git.

## Justificación

1. **SSR para SEO:** las fichas de rifa se renderizan en el servidor con metadata (Open Graph, JSON-LD) para buscadores y redes sociales.
2. **Rewrites:** `/api/*` se redirige a la API en Render, simplificando CORS para las llamadas REST del portal.
3. **Despliegue automático:** Vercel importa `apps/web` y despliega en cada push a `main`. Los previews de PR facilitan la revisión visual.
4. **`noindex` condicional:** las páginas de rifas de modalidad D renderizan `<meta name="robots" content="noindex">` y no aparecen en el sitemap.

## Consecuencias

- Vercel no mantiene conexiones largas: el tiempo real (SSE/WS) va directo a Render (ver ADR-0003).
- El portal necesita `NEXT_PUBLIC_REALTIME_URL` como variable pública para que el cliente conecte directamente a Render.
- Los clientes TypeScript se generan desde la especificación OpenAPI para mantener el tipado con la API.
- Las URLs de Vercel preview se incluyen en `ALLOWED_ORIGINS` de la API.

## Preguntas abiertas

(Ninguna)

## Criterios de aceptación

- `next dev` arranca sin errores y la ficha de una rifa se renderiza en el servidor.
- El rewrite de `/api/*` conecta con la API local.
- Una rifa de modalidad D tiene `noindex` en el HTML y no aparece en el sitemap.

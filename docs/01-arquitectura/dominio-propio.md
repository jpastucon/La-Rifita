---
name: dominio-propio
description: Pasos para migrar de subdominios de Vercel y Render a rifita.cl. Consultar cuando se decida el lanzamiento.
tipo: adr
estado: borrador
autor: claude-code
para: humano
fecha: 2026-12-01
relacionado: [[infraestructura]]
---

# Migración a dominio propio (rifita.cl)

Mientras no haya dominio propio, el portal usa el subdominio de Vercel y la API el de Render. Ninguna URL va escrita en el código: todo sale de variables de entorno.

## Pasos cuando se inscriba rifita.cl

### 1. Inscribir el dominio

- Registrar `rifita.cl` en [NIC Chile](https://www.nic.cl).
- Costo: ~$15.000 CLP/año.

### 2. Configurar DNS en Vercel (portal web)

1. En el panel de Vercel, ir a **Settings → Domains**.
2. Agregar `rifita.cl` y `www.rifita.cl`.
3. Configurar los registros DNS en NIC Chile:
   - `A` → IP de Vercel (el panel lo indica).
   - `CNAME www` → `cname.vercel-dns.com`.
4. Vercel emite certificados TLS automáticamente.

### 3. Configurar DNS en Render (API)

1. En el panel de Render, ir al servicio de la API → **Settings → Custom Domains**.
2. Agregar `api.rifita.cl`.
3. Configurar en NIC Chile:
   - `CNAME api` → el valor que indique Render.
4. Render emite certificados TLS automáticamente.

### 4. Actualizar variables de entorno

| Variable | Valor anterior | Valor nuevo |
|----------|---------------|-------------|
| `PUBLIC_SITE_URL` | `https://la-rifita.vercel.app` | `https://rifita.cl` |
| `API_BASE_URL` | `https://la-rifita-api.onrender.com` | `https://api.rifita.cl` |
| `ALLOWED_ORIGINS` | URLs de Vercel | `https://rifita.cl,https://www.rifita.cl` + previews |
| `NEXT_PUBLIC_SITE_URL` | ídem | `https://rifita.cl` |
| `NEXT_PUBLIC_REALTIME_URL` | ídem | `https://api.rifita.cl` |

### 5. Redirecciones 301

- Configurar redirección 301 de `www.rifita.cl` → `rifita.cl` (Vercel lo hace con un clic).
- Configurar redirección 301 de las URLs antiguas de Vercel y Render (si se quieren mantener).

### 6. Verificar

- URLs canónicas en el sitemap generadas desde `PUBLIC_SITE_URL`.
- Open Graph tags con la URL correcta.
- Google Search Console: agregar el nuevo dominio y pedir indexación.
- Pantalla de consentimiento de Google: actualizar las URLs autorizadas.

## Preguntas abiertas

- ¿Se necesita también un subdominio para el tiempo real (ej: `rt.rifita.cl`) o `api.rifita.cl` sirve para todo?

## Criterios de aceptación

- El cambio de dominio no requiere tocar código, solo variables de entorno.
- Las redirecciones 301 están configuradas.
- El sitemap y los enlaces usan la URL canónica.

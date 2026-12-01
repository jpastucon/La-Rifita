---
name: infraestructura
description: Configuración de infraestructura en Render y Vercel. Pasos manuales y variables de entorno.
tipo: adr
estado: en-revision
autor: claude-code
para: humano
fecha: 2026-12-01
relacionado: [[plan-inicial]]
---

# Infraestructura

## Resumen

La Rifita usa Render para la API, el worker, PostgreSQL y Redis, y Vercel para el portal web (Next.js). El despliegue va por integración con GitHub: cada fusión a `main` despliega automáticamente.

## URLs de los servicios

(Se llenan cuando se creen los recursos)

| Servicio | URL | Estado |
|----------|-----|--------|
| Portal web (Vercel) | — | Pendiente de crear |
| API (Render) | — | Pendiente de crear |
| Worker (Render) | — | Pendiente de crear |

## Protección de la rama main

La sesión en la nube no tiene permiso para configurar la protección de ramas. Pasos manuales:

1. Ir a **Settings → Branches** en el repositorio de GitHub.
2. Agregar regla para la rama `main`.
3. Activar:
   - **Require a pull request before merging**: mínimo 1 aprobación.
   - **Dismiss stale pull request approvals when new commits are pushed**.
   - **Require status checks to pass before merging**: marcar `ci` como obligatorio (se creará con el workflow de GitHub Actions).
   - **Require branches to be up to date before merging**.
4. No activar "Restrict who can push" ni "Include administrators" por ahora.

## Render: pasos para configurar

### 1. Crear el Blueprint

1. Ir a [dashboard.render.com](https://dashboard.render.com).
2. Seleccionar **Blueprints → New Blueprint Instance**.
3. Conectar el repositorio `jpastucon/La-Rifita`.
4. Render detectará `infra/render.yaml` y creará los servicios definidos.

### 2. Variables de entorno en Render

Configurar en cada servicio (API y worker):

| Variable | Valor | Dónde |
|----------|-------|-------|
| `DATABASE_URL` | (Render la inyecta automáticamente al vincular la base de datos) | API, worker |
| `REDIS_URL` | (Render la inyecta automáticamente al vincular Redis) | API, worker |
| `PUBLIC_SITE_URL` | URL del portal en Vercel (ej: `https://la-rifita.vercel.app`) | API |
| `ALLOWED_ORIGINS` | `https://la-rifita.vercel.app` (agregar URLs de preview de Vercel con patrón) | API |
| `SESSION_SECRET` | Generar con `openssl rand -base64 32` | API |
| `GOOGLE_CLIENT_ID` | Desde la consola de Google Cloud | API |
| `GOOGLE_CLIENT_SECRET` | Desde la consola de Google Cloud | API |
| `TOTP_ENCRYPTION_KEY` | Generar con `openssl rand -base64 32` | API |
| `DRAND_CHAIN_URL` | `https://api.drand.sh` | API, worker |

### 3. Planes de Render

| Servicio | Plan desarrollo | Plan producción |
|----------|----------------|-----------------|
| API (web service) | Free | Starter ($7/mes) o Standard ($25/mes) |
| Worker (background worker) | Free | Starter ($7/mes) |
| PostgreSQL | Free (90 días, 1 GB) | Starter ($7/mes, 1 GB) |
| Redis (Key-Value) | Free (25 MB) | Starter ($10/mes) |
| Cron Jobs | Free | Incluido en el plan |

**Importante:** el plan Free suspende los servicios inactivos tras 15 minutos sin tráfico. El primer request tras la suspensión tarda hasta 30 segundos. Producción necesita al menos el plan Starter.

## Vercel: pasos para configurar

### 1. Importar el proyecto

1. Ir a [vercel.com/new](https://vercel.com/new).
2. Seleccionar **Import Git Repository** → `jpastucon/La-Rifita`.
3. Configurar:
   - **Framework Preset:** Next.js
   - **Root Directory:** `apps/web`
   - **Build Command:** `npm run build` (o el que defina el proyecto)
   - **Output Directory:** `.next`

### 2. Variables de entorno en Vercel

| Variable | Valor | Entorno |
|----------|-------|---------|
| `NEXT_PUBLIC_SITE_URL` | URL del portal (ej: `https://la-rifita.vercel.app`) | Todos |
| `API_BASE_URL` | URL de la API en Render (ej: `https://la-rifita-api.onrender.com`) | Todos |
| `NEXT_PUBLIC_REALTIME_URL` | Igual que `API_BASE_URL` (tiempo real va directo a Render) | Todos |

### 3. Rewrites de Next.js

El archivo `next.config.js` configura rewrites para que el navegador hable con un solo origen:

```js
// Las llamadas a /api/* se redirigen a Render
rewrites: async () => [
  {
    source: '/api/:path*',
    destination: `${process.env.API_BASE_URL}/api/:path*`,
  },
],
```

El tiempo real (SSE/WebSocket) va directo a Render porque Vercel no mantiene conexiones largas.

### 4. CORS para previews de Vercel

Vercel crea URLs de preview para cada pull request (ej: `la-rifita-abc123.vercel.app`). La API debe aceptarlas en CORS.

Opciones:
- Agregar el patrón `https://la-rifita-*.vercel.app` a `ALLOWED_ORIGINS` (si la API lo soporta con wildcards).
- O listar las URLs de preview manualmente.

## Comunicación entre servicios

```
[Navegador] → [Vercel (Next.js)] → rewrite /api/* → [Render (API)]
[Navegador] → [Render (SSE/WS)] ← ticket firmado ← [Render (API)]
[Worker]    → [Render (API)] (colas internas vía Redis)
```

- El navegador ve un solo origen (Vercel) para las llamadas REST.
- El tiempo real va directo a Render, autorizado con un ticket firmado de vida corta.
- CORS en la API solo para los orígenes de `ALLOWED_ORIGINS`.

## Notas sobre transferencia internacional de datos

Render y Vercel procesan datos fuera de Chile. Según la Ley 21.719:

- Declarar la transferencia internacional en la política de privacidad.
- Firmar los acuerdos de tratamiento de datos (DPA) de ambos proveedores.
- Elegir la región más cercana disponible (US East para Render, automático para Vercel).

## Preguntas abiertas

1. ¿Crear los recursos de Render y Vercel ahora o esperar a que el código base esté listo?
2. ¿Plan Free para desarrollo o directamente Starter?

## Criterios de aceptación

- Cada servicio tiene su URL registrada en esta tabla.
- Las variables de entorno están documentadas sin valores secretos.
- Los pasos son reproducibles por alguien que no participó en la configuración.

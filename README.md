# La Rifita

Plataforma open source de rifas solidarias para personas naturales en Chile, con sorteo verificable y premios donados por la comunidad.

## Qué es

La Rifita permite que una persona natural reciba ayuda de su comunidad mediante rifas solidarias. La ley chilena no reconoce rifas organizadas por personas naturales, por eso la plataforma ofrece cuatro modalidades ordenadas de menor a mayor riesgo y guía al usuario hacia la más segura que le sirva.

El sorteo no depende de la confianza en el organizador: la lista de boletos se sella antes del cierre y el ganador sale de un número aleatorio público que nadie controla ([drand](https://drand.love)).

## Modalidades

| Modalidad | Descripción | Riesgo |
|-----------|------------|--------|
| A. Patrocinada | Una organización (junta de vecinos, club, centro de padres) organiza formalmente | Bajo |
| B. Colecta | Donación libre con agradecimientos por tramos, sin azar | Bajo |
| C. Sorteo gratuito | Cualquiera participa gratis; donar es aparte y no da más opciones | Medio |
| D. Rifa directa | Venta de números entre conocidos, con enlace directo | Alto |

## Stack técnico

- **API:** Rust con Axum, Tokio y SQLx
- **Motor de sorteo:** Rust, compilado a WebAssembly (verificador web) y Kotlin vía UniFFI (Android)
- **Base de datos:** PostgreSQL
- **Tiempo real:** SSE/WebSocket con Redis como broker
- **Portal web:** Next.js en Vercel
- **App Android:** Kotlin y Jetpack Compose (versión 2)
- **Infraestructura:** Docker, Render (API y worker), Vercel (portal)

## Desarrollo local

```bash
# Clonar el repositorio
git clone https://github.com/jpastucon/La-Rifita.git
cd La-Rifita

# Levantar los servicios
docker compose up -d

# La API queda en http://localhost:3000
# El portal queda en http://localhost:3001
# Postgres en localhost:5432
# Redis en localhost:6379
```

Requisitos: Docker y Docker Compose.

## Estructura del repositorio

```
crates/
  dominio/       Reglas de modalidades, límites y permisos
  sorteo/        Algoritmo verificable (WASM y UniFFI)
  api/           Axum: endpoints del portal y administración
  worker/        Tareas programadas (cierre, sorteo, avisos)
apps/
  web/           Next.js para Vercel
  android/       Kotlin y Compose (versión 2)
infra/
  docker/        Dockerfiles multietapa
  compose.yaml   Desarrollo local
  render.yaml    Blueprint de Render
docs/            Documentación completa
```

## Documentación

- [Propuesta completa](docs/00-spec/propuesta.md)
- [Plan inicial](docs/01-arquitectura/plan-inicial.md)
- [Decisiones de arquitectura (ADR)](docs/01-arquitectura/adr/)
- [API (OpenAPI)](docs/02-api/openapi.yaml)

## Licencia

[AGPL-3.0](LICENSE) — Si ofreces una versión modificada como servicio, debes publicar el código fuente.

## Contribuir

El proyecto está en desarrollo activo. Antes de contribuir, lee la propuesta completa y las decisiones de arquitectura.

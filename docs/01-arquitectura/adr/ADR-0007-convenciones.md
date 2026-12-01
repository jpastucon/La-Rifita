---
name: ADR-0007-convenciones
description: Convenciones de código, idioma y commits. Leer antes de contribuir.
tipo: adr
estado: en-revision
autor: claude-code
para: humano
fecha: 2026-12-01
relacionado: [[propuesta]], [[plan-inicial]]
---

# ADR-0007: Convenciones de código e idioma

## Estado

Propuesta

## Contexto

Dos agentes (Claude Code y Claude Design) y un humano trabajan en el mismo repositorio. Se necesitan reglas claras para evitar conflictos de estilo y facilitar la revisión.

## Decisión

### Idioma

| Elemento | Idioma |
|----------|--------|
| Código (variables, funciones, tipos, módulos) | Inglés |
| Commits | Inglés (Conventional Commits) |
| Documentación en `docs/` | Español de Chile |
| Comentarios en código | Inglés, solo cuando el "por qué" no es obvio |
| README.md | Español de Chile |
| OpenAPI (descripciones de endpoints) | Inglés |
| Mensajes de error de la API | Inglés (el portal los traduce) |

### Commits

Formato: [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/)

```
tipo(alcance): descripción corta en inglés

Cuerpo opcional con más detalle.

Refs: #123
```

Tipos: `feat`, `fix`, `docs`, `refactor`, `test`, `ci`, `chore`, `perf`.

Alcances: `sorteo`, `dominio`, `api`, `worker`, `web`, `android`, `infra`, `docs`.

### Rust

- Formatter: `rustfmt` con la configuración por defecto.
- Linter: `clippy` sin warnings permitidos (`#![deny(clippy::all)]`).
- Pruebas: `cargo test` en CI; doctests para funciones públicas del motor de sorteo.
- Dependencias: `cargo-audit` y `cargo-deny` en CI para vulnerabilidades y licencias.

### TypeScript (Next.js)

- Formatter y linter: configuración del proyecto (ESLint + Prettier o Biome).
- Tipos estrictos: `strict: true` en `tsconfig.json`.

### Versionamiento

- Semántico (`MAJOR.MINOR.PATCH`), gestionado por release-please.
- El CHANGELOG se genera automáticamente desde los commits.
- La API lleva prefijo de versión (`/v1`, `/v2`).

## Consecuencias

- Los mensajes de commit en inglés facilitan que release-please genere el CHANGELOG.
- La documentación en español de Chile es accesible para la comunidad objetivo.
- Clippy sin warnings asegura consistencia y detecta errores comunes.

## Preguntas abiertas

(Ninguna)

## Criterios de aceptación

- CI falla si `cargo fmt --check` detecta diferencias.
- CI falla si `cargo clippy` produce warnings.
- CI falla si `cargo audit` o `cargo deny check` encuentra problemas.
- Los commits del repositorio siguen el formato Conventional Commits.

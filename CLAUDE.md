# CLAUDE.md — Reglas para Claude Code

## Proyecto

La Rifita: plataforma open source de rifas solidarias para personas naturales en Chile.
Licencia AGPL-3.0. Monorepo con Rust (API, dominio, sorteo, worker), Next.js (portal) y Kotlin (Android, versión 2).

## Fuente de verdad

1. La propuesta completa está en `docs/00-spec/propuesta.md`. Ante cualquier contradicción entre el código y la propuesta, gana la propuesta.
2. Lee `AGENTS.md` y `docs/04-coordinacion/TABLERO.md` al inicio de cada sesión.
3. Si una contradicción no es obvia, regístrala en `docs/04-coordinacion/decisiones-pendientes.md` y pregunta.

## Reglas que no se negocian

- La plataforma **no custodia dinero** en el MVP. La billetera existe como módulo detrás de una función activable, apagada por defecto.
- **No hay entrada ni salida en criptomonedas.** Blockchain solo se usa para sellar la huella del sorteo (OpenTimestamps).
- Las rifas de **modalidad D** nunca aparecen en el listado, el buscador ni el sitemap, y llevan `noindex`.
- Las **apps móviles no venden boletos**: la compra solo ocurre en el portal web.
- Solo entran al sorteo los **boletos pagados y confirmados**, con dos suplentes por premio.
- El **límite de boletos por persona** se valida en el servidor, dentro de la misma transacción que reserva el número, contado por persona verificada.
- En la **modalidad C**, el motor del sorteo no puede leer datos de donaciones. Debe existir una prueba que falle si se intenta.
- Una **lista sellada y un resultado de sorteo son inmutables**, incluso para el superadministrador.
- Toda acción administrativa queda en un **registro de auditoría de solo inserción**.
- **Datos personales mínimos** y alias en todo lo público (Ley 21.719).

## Convenciones de código

- **Idioma del código:** inglés para identificadores, tipos y nombres de archivo de código fuente.
- **Idioma de la documentación:** español de Chile.
- **Commits:** Conventional Commits en inglés (`feat:`, `fix:`, `docs:`, `chore:`, `test:`, `refactor:`, `ci:`).
- **Ramas:** `feat/nombre`, `fix/nombre`, `docs/nombre`, `chore/nombre`.
- **Formato Rust:** `cargo fmt` con la configuración por defecto.
- **Linting Rust:** `cargo clippy -- -D warnings`.
- **Formato TypeScript/JavaScript:** Prettier con la configuración del proyecto.
- **Linting TypeScript:** ESLint con la configuración del proyecto.
- **Pruebas:** cada PR debe incluir pruebas relevantes. Los PRs no pasan CI sin pruebas cuando el cambio afecta lógica.

## Estructura del repositorio

```
crates/          Rust: dominio, sorteo, api, worker
apps/web/        Next.js (Vercel)
apps/android/    Kotlin + Compose (versión 2)
infra/           Docker, compose.yaml, render.yaml
docs/            Documentación (propuesta, arquitectura, API, diseño, coordinación, cambios)
```

## Variables de entorno (nunca en el código)

- `DATABASE_URL` — conexión a Postgres
- `REDIS_URL` — conexión a Key-Value (Redis)
- `API_BASE_URL` — URL base de la API (subdominio de Render)
- `PUBLIC_SITE_URL` — URL del portal (subdominio de Vercel)
- `ALLOWED_ORIGINS` — orígenes permitidos para CORS, separados por coma
- `DRAND_CHAIN_URL` — URL de la cadena drand
- `SESSION_SECRET` — secreto para firmar cookies de sesión
- `GOOGLE_CLIENT_ID` / `GOOGLE_CLIENT_SECRET` — OpenID Connect con Google
- `TOTP_ENCRYPTION_KEY` — clave para cifrar secretos TOTP en la base

## Seguridad

- Nunca escribir secretos en el repositorio, logs ni archivos `.md`.
- Validar toda entrada del usuario en el servidor.
- Usar consultas parametrizadas (SQLx las verifica en compilación).
- CORS solo para `ALLOWED_ORIGINS`.
- Tiempo real autorizado con ticket firmado de vida corta, no con cookies de terceros.
- Argon2id para contraseñas. TOTP cifrado en la base.

## Coordinación con Claude Design

- Antes de construir cualquier pantalla, leer `docs/03-diseno/` y `docs/04-coordinacion/diseno-a-codigo/` en estado "aprobado".
- Para pedir algo al diseño o informar una restricción técnica: crear archivo en `docs/04-coordinacion/codigo-a-diseno/` y actualizar `TABLERO.md`.
- No inventar pantallas que el diseño no definió.

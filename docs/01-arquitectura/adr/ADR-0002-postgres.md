---
name: ADR-0002-postgres
description: Decisión de base de datos relacional. Leer antes de modificar el esquema o elegir almacenamiento.
tipo: adr
estado: en-revision
autor: claude-code
para: humano
fecha: 2026-12-01
relacionado: [[propuesta]], [[ADR-0001-stack]]
---

# ADR-0002: Base de datos — PostgreSQL en Render

## Estado

Propuesta

## Contexto

El sistema necesita:

1. Transacciones ACID para reservar boletos y validar límites de compra en la misma operación.
2. Bloqueos de fila (`SELECT ... FOR UPDATE`) para evitar carreras cuando dos personas compran el mismo número.
3. Registro de auditoría de solo inserción que no pueda alterarse.
4. Migraciones versionadas que se revisen en cada PR.

Opciones evaluadas:

| Opción | Ventajas | Desventajas |
|--------|----------|-------------|
| PostgreSQL | ACID completo, bloqueos de fila, JSONB para datos flexibles, extensiones (pgcrypto), amplia documentación | Sin distribución automática; Render lo ofrece pero los datos no están en Chile |
| SQLite | Simple, embebido, sin servidor | Sin bloqueos de fila concurrentes; no escala a múltiples instancias de la API |
| MySQL/MariaDB | Familiar, buen rendimiento | Render no lo ofrece nativamente; menos tipos y extensiones que Postgres |

## Decisión

PostgreSQL 16 en Render Managed Databases.

## Justificación

1. **Límites de compra atómicos:** `SELECT ... FOR UPDATE` en la tabla de boletos dentro de la transacción que reserva el número. Si el conteo excede el límite, la transacción aborta.
2. **Auditoría inmutable:** tabla de auditoría con trigger `BEFORE UPDATE OR DELETE` que lanza excepción. Ni el superadministrador puede modificar un registro.
3. **SQLx en Rust:** las consultas se verifican contra el esquema real en compilación, eliminando errores de SQL en runtime.
4. **Render nativo:** el Blueprint (`render.yaml`) conecta la API a la base con `fromDatabase`, sin credenciales manuales.

## Consecuencias

- Los datos se almacenan fuera de Chile (Render no tiene región en Latinoamérica). La política de privacidad debe declarar la transferencia internacional.
- El plan gratuito de Render Postgres tiene 1 GB de almacenamiento y se borra tras 90 días de inactividad. Producción necesita al menos el plan Starter.
- Las migraciones se gestionan con `sqlx migrate` y se versionan en `crates/api/migrations/`.

## Preguntas abiertas

(Ninguna)

## Criterios de aceptación

- `docker compose up` levanta Postgres 16 accesible en `localhost:5432`.
- Las migraciones corren sin error con `sqlx migrate run`.
- Existe un trigger que impide UPDATE y DELETE en la tabla de auditoría.

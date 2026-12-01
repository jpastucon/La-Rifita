---
name: ADR-0008 Documentación de la API
tipo: adr
estado: en-revision
autor: claude-code
para: humano
fecha: 2026-12-01
---

# ADR-0008: Documentación de la API con OpenAPI y Swagger UI

## Estado

Propuesto

## Contexto

La API REST de La Rifita necesita documentación precisa y actualizada para:
- Que el portal web (Next.js) y la futura app Android consuman los endpoints correctamente.
- Que el agente Claude Design conozca los contratos disponibles al diseñar pantallas.
- Que terceros (organizaciones patrocinadoras, auditores) puedan verificar el comportamiento del sistema.
- Que CI detecte cambios incompatibles en la API antes de hacer merge.

## Decisión

1. **Generación desde código con utoipa**: cada handler de Axum se anota con `#[utoipa::path(...)]` y cada struct de request/response con `#[derive(ToSchema)]`. La especificación OpenAPI 3.1 se genera en tiempo de compilación, eliminando la divergencia entre código y documentación.

2. **Swagger UI en `/docs`**: en desarrollo y staging, el endpoint `/docs` sirve Swagger UI con la especificación generada. Esto permite probar endpoints directamente desde el navegador.

3. **Restricción en producción**: en producción, Swagger UI se sirve en modo solo lectura (sin "Try it out") para endpoints administrativos. Los endpoints públicos (listado de rifas, detalle, estado del sorteo) permanecen interactivos.

4. **Exportación del esquema**: el endpoint `GET /api/openapi.json` devuelve la especificación completa en JSON. CI la extrae y la compara contra la versión anterior para detectar cambios incompatibles (breaking changes).

5. **Generación de clientes**: a partir del `openapi.json` exportado, se generan:
   - Tipos TypeScript para el portal Next.js (con `openapi-typescript`).
   - Cliente Kotlin para la app Android (con `openapi-generator`), en versión 2.

6. **Validación en CI**: un paso de GitHub Actions ejecuta `cargo test` que incluye un test de snapshot del esquema OpenAPI. Si el esquema cambia, el test falla y el desarrollador debe actualizar el snapshot explícitamente con `cargo test -- --update-snapshots`.

## Dependencias Rust

```toml
[dependencies]
utoipa = { version = "5", features = ["axum_extras"] }
utoipa-swagger-ui = { version = "9", features = ["axum"] }
```

## Ejemplo de uso

```rust
#[utoipa::path(
    get,
    path = "/api/v1/rifas/{id}",
    params(("id" = Uuid, Path, description = "ID de la rifa")),
    responses(
        (status = 200, description = "Detalle de la rifa", body = RifaDetail),
        (status = 404, description = "Rifa no encontrada")
    ),
    tag = "rifas"
)]
async fn get_rifa(Path(id): Path<Uuid>) -> impl IntoResponse {
    // ...
}
```

## Consecuencias

### Positivas

- Documentación siempre sincronizada con el código: si un handler cambia, la especificación cambia automáticamente.
- CI detecta cambios incompatibles en la API antes de merge.
- Los clientes TypeScript y Kotlin se generan desde una fuente de verdad única.
- Swagger UI reduce la fricción para probar la API durante desarrollo.

### Negativas

- Cada handler necesita anotaciones `utoipa`, lo que añade verbosidad al código Rust.
- La generación de clientes requiere un paso adicional en CI.

### Riesgos

- Si se olvida anotar un handler, no aparece en la documentación. Mitigación: un test de CI verifica que todos los endpoints registrados en el router tienen entrada en la especificación OpenAPI.

## Alternativas consideradas

| Alternativa | Razón de descarte |
|-------------|-------------------|
| Escribir OpenAPI manualmente (YAML) | Se desincroniza del código con el primer cambio |
| Generar desde tests (e.g., aide) | Menos maduro en el ecosistema Axum, cobertura parcial |
| GraphQL en vez de REST | Mayor complejidad para el MVP, menos familiar para el equipo |
| Redoc en vez de Swagger UI | Swagger UI permite "Try it out" interactivo |

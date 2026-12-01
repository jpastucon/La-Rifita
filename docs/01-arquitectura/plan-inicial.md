---
name: plan-inicial
description: Estructura del proyecto, decisiones de arquitectura y hitos del MVP. Leer antes de empezar cualquier tarea.
tipo: spec
estado: en-revision
autor: claude-code
para: humano
fecha: 2026-12-01
relacionado: [[propuesta]]
---

# Plan inicial

La Rifita es una plataforma open source de rifas solidarias con sorteo verificable. Este plan propone la estructura técnica, las decisiones de arquitectura (ADR) y los hitos para el MVP.

## Decisiones de arquitectura (ADR)

Cada ADR se documenta en `docs/01-arquitectura/adr/` con el formato estándar.

| ADR | Decisión | Justificación resumida |
|-----|----------|----------------------|
| ADR-0001 | Stack: Rust con Axum y SQLx | Rendimiento, seguridad de memoria, SQL verificado en compilación. El motor del sorteo se escribe una vez y corre en servidor, navegador y Android |
| ADR-0002 | Base de datos: PostgreSQL en Render | Transacciones ACID para límites de compra, bloqueos de fila, migraciones versionadas |
| ADR-0003 | Tiempo real: SSE con Redis como broker | Vercel no mantiene conexiones largas; el tiempo real va directo a Render. Redis reparte eventos entre instancias |
| ADR-0004 | Portal web: Next.js en Vercel | Renderizado en servidor para SEO, integración con Git para despliegue, rewrites para proxy a la API |
| ADR-0005 | Motor de sorteo: WASM y UniFFI | Una sola implementación en Rust; compilada a WASM para el verificador web y a Kotlin vía UniFFI para Android |
| ADR-0006 | Sin custodia de fondos | La plataforma solo registra pagos directos al beneficiario. La billetera queda como módulo apagado por defecto |
| ADR-0007 | Convenciones de código e idioma | Código en inglés, documentación en español de Chile, Conventional Commits en inglés |
| ADR-0008 | Documentación de la API: OpenAPI + Swagger UI | Especificación generada desde código con utoipa, Swagger UI en `/docs`, validación de cambios incompatibles en CI |

## Hitos del MVP

El MVP cubre las modalidades A, B y C, el portal web, la API, el sorteo verificable y el panel básico del superadministrador. Estimación: 8 a 10 semanas.

### Hito 1: Cimientos (semanas 1-2)

- [x] Estructura del repositorio, CLAUDE.md, AGENTS.md, README, LICENSE, CODEOWNERS
- [x] Plan inicial con ADR e hitos (este documento)
- [x] ADR individuales escritos (ADR-0001 a ADR-0007)
- [ ] Desarrollo local: `compose.yaml`, Dockerfiles multietapa con caché de Rust
- [ ] CI/CD: GitHub Actions (formato, clippy, pruebas, cargo-audit, cargo-deny)
- [ ] Versionamiento: Conventional Commits, release-please configurado
- [ ] `render.yaml` (Blueprint) y documentación de infraestructura
- [ ] Reglas de protección de rama `main`

### Hito 2: Dominio y sorteo (semanas 3-4)

- [ ] `crates/sorteo`: protocolo completo (SHA-256, drand, muestreo por rechazo, suplentes)
- [ ] Vectores de prueba publicados en `docs/01-arquitectura/vectores-sorteo.md`
- [ ] Compilación a WASM del verificador
- [ ] `crates/dominio`: modalidades, estados de la rifa, límites, permisos `recurso:acción:alcance`
- [ ] Prueba que verifica que modalidad C no lee datos de donaciones

### Hito 3: API base (semanas 5-6)

- [ ] Endpoints: listado con paginación por cursor, filtros, ficha
- [ ] Reservas con expiración (15 min configurable), confirmación de pago
- [ ] Inscripción gratuita (modalidad C)
- [ ] Sellado de lista, sorteo, actas
- [ ] Perfil, avatar, sesiones
- [ ] OpenAPI 3.1 generado con utoipa, Swagger UI en `/docs`
- [ ] Validación del contrato en CI
- [ ] Health check: `/health` en API y worker

### Hito 4: Autenticación y seguridad (semana 7)

- [ ] Correo y contraseña: Argon2id, verificación por enlace, bloqueo tras intentos fallidos
- [ ] Google OpenID Connect con PKCE (solo openid, email, profile)
- [ ] Vinculación de cuenta existente con confirmación
- [ ] TOTP: activación, códigos de respaldo, secretos cifrados
- [ ] Segundo factor obligatorio para admin/moderador/organización
- [ ] Verificación reforzada para acciones sensibles
- [ ] Sesiones visibles y revocables
- [ ] Documentación de la pantalla de consentimiento de Google

### Hito 5: Portal web (semanas 8-9)

- [ ] Next.js: listado con scroll, filtros, paginación por cursor
- [ ] Ficha de rifa con talonario visual, avance de meta, verificación
- [ ] Flujo de compra web con límite por persona
- [ ] Inscripción gratuita (modalidad C) con paridad visual
- [ ] Rewrites de Next.js (`/api/*` → Render)
- [ ] Tiempo real (SSE directo a Render con ticket firmado)
- [ ] Generación de clientes TypeScript desde OpenAPI

### Hito 6: Administración y cierre (semana 10)

- [ ] Panel del superadministrador: usuarios, roles, parámetros, moderación, estadísticas
- [ ] Registro de auditoría de solo inserción
- [ ] Pruebas de integración completas
- [ ] Documentación de despliegue (Render y Vercel)
- [ ] Revisión de seguridad
- [ ] CHANGELOG generado con release-please

## Versiones futuras

| Versión | Contenido |
|---------|-----------|
| v2 | App Android con talonario sin conexión, modalidad D, directorio de patrocinantes, pasarela de pago |
| v3 | Verificador público en WASM, sellado OpenTimestamps, estadísticas avanzadas |
| Condicional | Billetera en pesos (solo con emisor autorizado y opinión legal favorable) |

## Infraestructura

| Servicio | Proveedor | Plan |
|----------|-----------|------|
| API y worker | Render | Free (desarrollo), Starter o Standard (producción) |
| PostgreSQL | Render | Free (desarrollo), Starter (producción) |
| Redis (Key-Value) | Render | Free (desarrollo), Starter (producción) |
| Portal web | Vercel | Hobby (desarrollo), Pro (producción) |
| Contenedores CI | GitHub Actions | Free (público) |
| Imágenes | GHCR | Free (público) |

Render suspende los servicios inactivos en el plan gratuito. Producción necesita al menos el plan Starter.

## Preguntas abiertas

1. ¿La modalidad D se incluye en el MVP o solo en la versión 2? (La propuesta la deja en v2, pero los límites y el aviso de riesgo son parte del dominio.)
2. ¿Se necesita almacenamiento S3 desde el MVP para avatares y fotos de premios, o se usa una solución temporal?
3. ¿Configuramos el piloto de modalidad A con una junta de vecinos antes del MVP o después?

## Criterios de aceptación

- Cada ADR tiene su archivo con estado, contexto, decisión y consecuencias.
- Los hitos tienen tareas con responsable y dependencias claras.
- El humano aprueba el plan antes de crear recursos en la nube.

---
name: ADR-0001-stack
description: Decisión de stack técnico principal. Leer antes de agregar dependencias o herramientas.
tipo: adr
estado: en-revision
autor: claude-code
para: humano
fecha: 2026-12-01
relacionado: [[propuesta]], [[plan-inicial]]
---

# ADR-0001: Stack técnico — Rust con Axum, Next.js en Vercel

## Estado

Propuesta

## Contexto

La Rifita necesita una API que valide reglas de negocio con garantías fuertes (límites de compra en transacciones, sorteo verificable) y un portal web con buen SEO para las fichas públicas. El motor del sorteo debe ejecutarse de forma idéntica en servidor, navegador y Android.

Opciones evaluadas:

| Opción | Ventajas | Desventajas |
|--------|----------|-------------|
| Node.js (Express/Fastify) + Next.js | Un solo lenguaje; ecosistema grande; más devs disponibles | Sin garantías de memoria; el motor de sorteo requiere un binding nativo o duplicación |
| Rust (Axum/Tokio/SQLx) + Next.js | Seguridad de memoria; SQL verificado en compilación; una sola implementación del sorteo (WASM + UniFFI); rendimiento alto con bajo consumo | Curva de aprendizaje; desarrollo más lento; menos bibliotecas para auth/OIDC |
| Go + Next.js | Compilación rápida; buenos HTTP servers; concurrencia simple | No compila a WASM con la misma facilidad; sin UniFFI; el motor de sorteo requiere CGo o duplicación |

## Decisión

Rust con Axum, Tokio y SQLx para la API y el worker. Next.js en Vercel para el portal web. Kotlin con Jetpack Compose para Android (versión 2).

## Justificación

1. **Un motor, tres plataformas:** Rust compila a WASM (verificador web) y genera bindings Kotlin vía UniFFI (Android). La alternativa era mantener tres implementaciones del algoritmo de sorteo.
2. **Transacciones seguras:** SQLx verifica las consultas SQL contra el esquema en compilación. Los límites de compra por persona se validan dentro de una transacción con bloqueo de fila; un error de tipos se detecta antes de desplegar.
3. **Rendimiento predecible:** sin GC, sin picos de latencia. Los planes gratuitos de Render dan recursos limitados; Rust los aprovecha mejor.
4. **Seguridad de memoria:** elimina categorías enteras de vulnerabilidades (buffer overflow, use-after-free) en un sistema que maneja datos personales.

## Consecuencias

- El desarrollo inicial es más lento que con Node.js o Go.
- Menos contribuidores potenciales dominan Rust.
- La auth (Argon2id, OIDC, TOTP) se implementa con crates del ecosistema, sin un framework "todo incluido".
- El portal en Next.js requiere mantener dos runtimes (Rust y Node.js) en el monorepo.

## Preguntas abiertas

(Ninguna)

## Criterios de aceptación

- El workspace de Cargo compila con `cargo build` sin errores.
- El portal arranca con `next dev` y conecta a la API local.
- El motor de sorteo compila a WASM con `wasm-pack build`.

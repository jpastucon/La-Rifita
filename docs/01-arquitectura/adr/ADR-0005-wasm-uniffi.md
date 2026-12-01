---
name: ADR-0005-wasm-uniffi
description: Decisión sobre compilación multiplataforma del motor de sorteo. Leer antes de modificar crates/sorteo.
tipo: adr
estado: en-revision
autor: claude-code
para: humano
fecha: 2026-12-01
relacionado: [[propuesta]], [[ADR-0001-stack]]
---

# ADR-0005: Motor de sorteo — WASM y UniFFI

## Estado

Propuesta

## Contexto

El sorteo verificable es la pieza central de confianza de La Rifita. Cualquier persona debe poder verificar el resultado ejecutando el mismo algoritmo con los mismos datos. Si la implementación del servidor difiere de la del verificador web o Android, una discrepancia no probaría fraude — podría ser un bug.

## Decisión

El motor de sorteo se implementa una sola vez en Rust (`crates/sorteo`) y se compila a:

1. **Binario nativo:** usado por la API y el worker.
2. **WebAssembly (wasm-pack):** verificador en el navegador, embebido en el portal.
3. **Kotlin vía UniFFI:** verificador en la app Android (versión 2).

## Justificación

1. **Una fuente, un resultado:** la fórmula `posición_k = SHA256(semilla || huella || k) mod N` con muestreo por rechazo es idéntica en las tres plataformas. Un vector de prueba que pasa en el servidor debe pasar en WASM y en Kotlin.
2. **Muestreo por rechazo:** elimina el sesgo modular. Si `SHA256(...) >= N * floor(2^256 / N)`, se incrementa un contador y se rehashea. Esto no tiene estado externo: es una función pura.
3. **Vectores de prueba publicados:** `docs/01-arquitectura/vectores-sorteo.md` define entradas y salidas esperadas. CI los ejecuta en las tres plataformas.
4. **UniFFI genera bindings automáticos:** no hay que mantener JNI ni código Kotlin manual para el core del sorteo.

## Consecuencias

- El crate `sorteo` no puede depender de `std::fs`, red ni aleatoriedad del sistema. Es `no_std`-compatible o al menos WASM-compatible.
- CI necesita `wasm-pack test --headless --chrome` para los vectores en WASM.
- La compilación UniFFI se integra en el build de Gradle de la app Android.
- El tamaño del WASM debe mantenerse razonable (< 200 KB comprimido) para el verificador web.

## Preguntas abiertas

(Ninguna)

## Criterios de aceptación

- `cargo test -p sorteo` pasa los vectores de prueba.
- `wasm-pack build crates/sorteo --target web` produce un paquete funcional.
- Los mismos vectores de prueba pasan en WASM (`wasm-pack test`).
- El resultado del sorteo es determinista: mismos datos de entrada → misma lista de ganadores.

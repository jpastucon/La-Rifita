---
name: ADR-0006-no-custodia
description: Decisión de no custodiar fondos en el MVP. Leer antes de implementar cualquier flujo de pago.
tipo: adr
estado: en-revision
autor: claude-code
para: humano
fecha: 2026-12-01
relacionado: [[propuesta]]
---

# ADR-0006: Sin custodia de fondos

## Estado

Propuesta

## Contexto

La propuesta analiza cinco opciones de pago y concluye que custodiar dinero (billetera con saldo, moneda interna o criptomonedas) convierte el portal en algo parecido a una plataforma de apuestas en línea, justo cuando el Congreso chileno discute prohibirlas con cárcel.

Regla no negociable de la propuesta:

> La plataforma no custodia dinero en el MVP: solo registra pagos hechos directo al beneficiario. La billetera existe como módulo detrás de una función activable, apagada por defecto y sin conexión a ningún medio de pago.

## Decisión

1. El MVP solo registra pagos directos al beneficiario, confirmados por quien vende.
2. No hay billetera, saldo, moneda interna ni criptomonedas.
3. La billetera queda diseñada como módulo apagado por defecto (feature flag `WALLET_ENABLED=false`).
4. Blockchain solo se usa para sellar el tiempo de la huella del sorteo (OpenTimestamps), sin mover dinero.

## Justificación

1. **Ley 20.950:** emitir medios de pago con provisión de fondos exige una sociedad anónima de giro exclusivo.
2. **Ley Fintec (21.521):** custodiar e intercambiar criptoactivos requiere registro en la CMF y reporte a la UAF.
3. **Proyecto de ley de apuestas:** una indicación de noviembre de 2026 propone presidio de 541 días a 5 años por explotar plataformas de apuestas en línea con ánimo de lucro.
4. **Simplicidad:** sin custodia no hay comisiones, no hay conciliación contable y no hay obligaciones de un medio de pago.

## Consecuencias

- El flujo de pago requiere confirmación manual por el vendedor o el organizador.
- Los datos de pago del beneficiario (cuenta bancaria) se muestran solo al comprador que reservó, dentro de la ficha.
- La pasarela de pago autorizada (versión 2) debe liquidar directo a la cuenta del beneficiario, sin saldo intermedio en la plataforma.
- La activación futura de la billetera requiere un emisor autorizado y una opinión legal favorable.

## Preguntas abiertas

(Ninguna)

## Criterios de aceptación

- No existe endpoint ni tabla que registre saldo de usuario.
- El feature flag `WALLET_ENABLED` está en `false` por defecto y no hay ruta de código que lo active sin intervención del superadministrador.
- Los datos de la cuenta de pago del beneficiario no se exponen en la API pública del listado ni del portal.

# Brief de diseño — La Rifita

| Campo         | Valor |
|---------------|-------|
| name          | brief-de-diseno |
| description   | Estrategia de marca, públicos, messaging framework, voz, identidad visual y referencias |
| tipo          | brief |
| estado        | en-revision |
| autor         | agente-diseno |
| para          | agente-codigo, organizador-proyecto |
| fecha         | 2026-12-01 |
| relacionado   | docs/00-spec/propuesta.md |

---

## 1. Qué es La Rifita

Una plataforma open source de rifas solidarias sin fines de lucro, con portal web público, apps móviles para organizadores y panel de administración. No es una casa de apuestas, ni una lotería, ni un sitio de sorteos comerciales: es una herramienta de barrio para que una comunidad ayude a uno de los suyos con transparencia y sin intermediarios que se queden con la plata.

El diminutivo es intencional: rifas chicas entre conocidos, no sorteos masivos.

---

## 2. Messaging framework

### Misión
Damos a las comunidades una herramienta gratuita y abierta para organizar rifas solidarias con un sorteo que cualquiera puede verificar, para que ayudar a un vecino sea fácil, transparente y seguro.

### Visión
Un Chile donde organizar una rifa solidaria no requiera confiar a ciegas: donde la lista, el azar y la rendición de cuentas estén a la vista de todos.

### Propuesta de valor
Para comunidades y personas que necesitan ayuda de sus cercanos, La Rifita es una plataforma de rifas solidarias que hace el sorteo verificable y la rendición transparente. A diferencia de las apps de talonario existentes, La Rifita no vende publicidad, no pierde tus datos, no depende de la confianza en el organizador y ofrece un portal público donde cualquiera puede comprobar que el sorteo fue justo.

### Posicionamiento
La Rifita es la herramienta de rifas solidarias para comunidades chilenas que quieren ayudar con transparencia, porque cada sorteo se puede verificar y cada peso se rinde.

### Mensajes clave

| Mensaje | Necesidad del público | Prueba |
|---------|----------------------|--------|
| "El sorteo es verificable: nadie lo controla, cualquiera lo comprueba" | Miedo a que el sorteo sea arreglado | Protocolo con drand, huella SHA-256, acta pública y verificador de código abierto |
| "La plataforma no toca la plata: el pago va directo al beneficiario" | Miedo a que alguien se quede con los fondos | Arquitectura sin custodia de fondos, aviso explícito |
| "Gratuita, sin anuncios, código abierto" | Desconfianza en apps con anuncios y versión Pro | Licencia AGPL-3.0, sin rastreo publicitario |
| "Te guía hacia la modalidad más segura" | No saber si organizar una rifa es legal | Asistente de modalidad con niveles de riesgo y normas |
| "Inscribirse gratis tiene el mismo peso que donar" | Sentir que la inscripción gratuita es de segunda | Mismo botón, mismo tamaño, misma pantalla, prueba automatizada |

### Elevator pitches

**10 segundos:**
La Rifita es una plataforma gratuita para rifas solidarias donde el sorteo se puede verificar y la plata va directo al beneficiario.

**30 segundos:**
Hoy, si alguien necesita ayuda, sus cercanos arman una rifa en WhatsApp con una imagen, una cuenta bancaria y la promesa de que el sorteo será justo. La Rifita reemplaza eso con un portal público, un talonario digital, un sorteo que cualquiera comprueba y una rendición de cuentas visible. Sin anuncios, sin comisiones, código abierto.

**60 segundos:**
Miles de rifas solidarias se organizan cada mes en Chile por WhatsApp e Instagram: una imagen con números, una cuenta bancaria y la confianza de que el organizador hará el sorteo. No hay forma de verificar el resultado, los datos bancarios quedan expuestos en una imagen pública y si se desinstala la app de talonario se pierde todo. La Rifita resuelve eso: un portal web donde la comunidad ve la causa, los premios y el avance; un talonario con sincronización y respaldo; un sorteo que usa un número aleatorio público que nadie controla; y una rendición de cuentas obligatoria. Ofrece cuatro modalidades ordenadas por riesgo legal, guía hacia la más segura y no cobra nada. Es gratuita, sin anuncios y de código abierto.

---

## 3. Públicos

### 3.1 Comprador / participante

**Quién es:** persona que ve una rifa compartida por WhatsApp o redes sociales y quiere ayudar comprando un boleto o inscribiéndose gratis (modalidad C). Puede tener entre 18 y 70 años, usar un celular Android de gama media con datos móviles limitados y no estar familiarizada con plataformas digitales más allá de redes sociales.

**Necesidades:**
- Entender en segundos de qué se trata la rifa, quién la organiza y para quién es.
- Saber cuánto cuesta, cuántos boletos puede comprar y cuándo es el sorteo.
- Comprar o inscribirse en pocos pasos, sin crear una cuenta primero.
- Recibir un comprobante claro.
- Poder verificar que el sorteo fue justo.

**Dolor:** que sea una estafa, que no haya sorteo, que sus datos se expongan.

**Mensaje clave:** "Puedes verificar el sorteo tú mismo."

**Llamada a la acción:** ver la ficha, comprar un boleto, verificar el resultado.

**Dispositivo principal:** celular, en la web móvil. No usa la app nativa.

### 3.2 Organizador — persona natural

**Quién es:** alguien que necesita ayuda (un gasto médico, una emergencia, el colegio de sus hijos) o que organiza una rifa para un vecino en esa situación. Puede ser la primera vez que hace algo así.

**Necesidades:**
- Un asistente que le diga qué modalidad le conviene y qué riesgo tiene.
- Armar la rifa paso a paso sin saber de leyes ni de tecnología.
- Manejar el talonario, marcar pagos y sumar vendedores voluntarios.
- Generar material para compartir (imagen del talonario, afiche con QR).
- Sortear de forma que nadie pueda dudar del resultado.
- Rendir cuentas de lo reunido.

**Dolor:** que lo acusen de estafa, que nadie compre, que el sorteo sea cuestionado, que pierda el talonario.

**Mensaje clave:** "Te guiamos paso a paso y tu sorteo es a prueba de dudas."

**Llamada a la acción:** crear una rifa, completar el asistente de modalidad.

**Dispositivo principal:** celular Android. Usa la app nativa para organizar y la web para ver cómo se ve su rifa en el portal.

### 3.3 Organización patrocinante

**Quién es:** junta de vecinos, club deportivo, centro de padres, organización comunitaria o mutual con personalidad jurídica que puede pedir la autorización de la Ley 20.851.

**Necesidades:**
- Generar la carta de aviso al municipio con los datos correctos.
- Supervisar varias rifas de su comunidad desde un solo lugar.
- Ver reportes de lo reunido y rendido.
- Que su nombre y logo aparezcan como respaldo.

**Dolor:** que una rifa mal hecha le traiga problemas legales a la organización.

**Mensaje clave:** "Todo queda registrado y rendido para tu organización."

**Llamada a la acción:** patrocinar una rifa, ver el panel de la organización.

**Dispositivo principal:** computador de escritorio o tablet para el panel; celular para aprobar sobre la marcha.

### 3.4 Moderador

**Quién es:** voluntario o miembro del equipo que revisa rifas antes de publicarlas y atiende denuncias.

**Necesidades:**
- Cola de rifas pendientes con toda la información para decidir rápido.
- Herramientas para suspender, pedir correcciones y resolver denuncias.
- Ver solo los datos estrictamente necesarios, con registro de cada acción.

**Dolor:** aprobar algo fraudulento, ver datos sensibles sin necesidad.

**Mensaje clave:** "Solo ves lo que necesitas y cada acción queda registrada."

**Llamada a la acción:** revisar la cola, resolver una denuncia.

**Dispositivo principal:** computador de escritorio.

### 3.5 Superadministrador

**Quién es:** quien mantiene la plataforma: configura parámetros, gestiona roles, revisa la auditoría.

**Necesidades:**
- Panel completo con usuarios, roles, parámetros, estadísticas y auditoría.
- Activar o desactivar funciones sin publicar una versión nueva.
- Seguridad reforzada: segundo factor obligatorio, aprobación doble.

**Dolor:** un ataque, una filtración de datos, un abuso de privilegios.

**Mensaje clave:** "Control total con trazabilidad completa."

**Llamada a la acción:** configurar parámetros, revisar auditoría.

**Dispositivo principal:** computador de escritorio.

---

## 4. Objetivos de diseño

1. **Confianza desde el primer vistazo.** La persona que llega por un enlace de WhatsApp debe sentir que esto es serio y transparente, no una estafa ni un casino.
2. **Accesible para todos.** Funciona en celulares de gama media, con datos limitados, para personas que no son expertas en tecnología. WCAG 2.1 AA en todo.
3. **Solidaridad antes que suerte.** El protagonista es la causa y la comunidad, no el premio ni la emoción del azar.
4. **Transparencia verificable.** El sorteo, la rendición de cuentas y la reputación del organizador están siempre visibles y comprobables.
5. **Sin presión para comprar.** Nada de cuentas regresivas urgentes, paquetes con descuento, lenguaje de apuesta ni estética de casino.
6. **Modalidad C honesta.** La inscripción gratuita tiene el mismo peso visual, el mismo tamaño y el mismo número de pasos que donar.
7. **Familiar y cercano.** La plataforma se siente como algo de barrio, no como una corporación de tecnología financiera.

---

## 5. Principios de marca

### Personalidad en cuatro rasgos

| Rasgo | Somos | No somos |
|-------|-------|----------|
| **Cercana** | Un vecino que sabe explicar las cosas. Cálida sin ser infantil. | Una corporación de fintech fría, ni una app con emojis en cada botón. |
| **Solidaria** | Todo gira en torno a ayudar. Los premios son donados, la causa es real. | Un sitio de apuestas que disfraza el juego de solidaridad. |
| **Transparente** | Cada paso es verificable: la lista, el azar, la rendición. No escondemos nada. | Un sistema opaco que dice "confía en nosotros" sin mostrar cómo. |
| **Responsable** | Informamos del riesgo, guiamos hacia lo más seguro, ponemos límites. | Una plataforma que minimiza el riesgo legal o promete que algo es legal cuando no lo es. |

### Espectros de voz

```
Formal ←———●————————————→ Casual
           [interfaz, portal]

Simple ←——●—————————————→ Complejo
          [todo el producto]

Serio ←————————●————————→ Juguetón
               [cálido pero sobrio]

Reservado ←————●————————→ Expresivo
               [se alegra con la causa, no grita]
```

---

## 6. Voz y tono

### Registro
Informal pero respetuoso. Español de Chile, sin chilenismos que excluyan ni anglicismos innecesarios. Tutea cuando habla al usuario ("tu rifa", "tus boletos"), usa "usted" solo en contextos legales o muy formales.

### Voice chart

| Rasgo | Así suena | Así no suena |
|-------|-----------|--------------|
| Cercana | "Te guiamos paso a paso para armar tu rifa." | "Acceda al módulo de configuración del evento." |
| Solidaria | "Los premios los dona la comunidad." | "¡Increíbles premios esperan por ti!" |
| Transparente | "El sorteo usa un número público que nadie controla. Puedes verificarlo." | "Nuestro avanzado algoritmo garantiza resultados imparciales." |
| Responsable | "Esta modalidad no tiene respaldo legal en Chile. Lee el detalle." | "Miles de personas hacen rifas así, no te preocupes." |

### Tono por contexto

| Contexto | Tono | Ejemplo |
|----------|------|---------|
| Portal (explorar rifas) | Informativo, cálido | "Rifa solidaria para la operación de María. 47 de 100 boletos vendidos." |
| Compra de boleto | Claro, directo | "Listo, tu boleto está reservado. Te enviamos el comprobante por correo." |
| Resultado del sorteo | Sobrio, verificable | "El sorteo se realizó con el número público de drand. Puedes verificar el resultado." |
| Aviso de riesgo | Honesto, sin minimizar | "Esta modalidad no tiene respaldo legal en Chile. Lee el detalle antes de continuar." |
| Meta alcanzada | Cálido, sin hipérboles | "La rifa de María ya tiene todos los números vendidos. El sorteo es el viernes." |
| Inscripción gratuita (mod. C) | Igualitario | "Inscríbete gratis para participar en el sorteo. Si quieres, también puedes donar." |
| Error de pago | Calmo, orientado a solución | "No pudimos confirmar tu pago. Revisa los datos e intenta de nuevo." |
| Rifa suspendida | Serio, factual | "Esta rifa fue suspendida por el equipo de moderación mientras se revisa una denuncia." |
| Rendición de cuentas | Transparente | "María rindió cuentas: se reunieron $85.000 y se usaron en la consulta médica." |
| Éxito (sorteo completado) | Breve, celebratorio sin exceso | "Sorteo completado. Los resultados están en el acta." |
| Soporte / ayuda | Empático, orientador | "Si tienes dudas sobre el resultado, puedes verificarlo con el botón de abajo." |

### Sample rewrites

| Antes (genérico) | Después (voz La Rifita) |
|-------------------|------------------------|
| "Su transacción ha sido procesada exitosamente." | "Listo, tu boleto quedó reservado. Te enviamos el comprobante al correo." |
| "Error 500 — Internal Server Error" | "Algo no funcionó de nuestro lado. Estamos trabajando en arreglarlo." |
| "¡Felicitaciones al ganador!" | "El ganador del primer premio es el boleto 042 (Ana M.). Verifica el resultado." |
| "Términos y condiciones aplican." | "Las bases completas están en la ficha de la rifa." |

### Palabras que usamos
rifa, boleto, sorteo, causa, comunidad, barrio, verificar, transparente, donado, solidario, organizador, beneficiario, auspiciador, rendición, acta, huella.

### Palabras que evitamos

| Evitamos | Razón |
|----------|-------|
| apostar, jugar, lotería | Asociación con juegos de azar |
| jackpot, premio mayor, gran premio | Estética de casino |
| ganar ya, oportunidad única, no te lo pierdas | Presión comercial |
| últimos cupos, se acaban | Urgencia artificial |
| oferta, descuento, gratis* (con asterisco) | Lenguaje de venta |
| revolucionario, mejor del mercado | Hipérboles vacías |
| suerte, afortunado, fortuna | Protagonizan el azar, no la causa |

---

## 7. Referencias de las apps analizadas

### Lo que adoptamos

| Referencia | App de origen | Cómo lo usamos |
|-----------|--------------|----------------|
| Talonario visual con filtros y búsqueda | Easy Raffle (B8 play) | Base del talonario del organizador, con estados claros por color |
| Enlace de reserva con aprobación | Easy Raffle (Code Fusion) | Flujo de reserva en la web con aviso al organizador |
| Solo pagados entran al sorteo | Easy Raffle (CDK Tec) | Regla fija en las bases, no configurable después |
| Plantillas para compartir con enlace | Me Rifan | Imagen del talonario y afiche con QR que lleva a la ficha, no una captura suelta |
| QR por boleto y recibo | Raffle (iOS), RifaYa Lite | Comprobante del comprador y verificación de entrega |
| QR para verificar entrega del premio | Raffle Vault | Flujo de reclamo del premio |
| Tarjetas para Stories | Raffle Vault | Tarjeta del resultado para compartir |
| Certificado público con enlace | AppSorteos | Acta del sorteo con URL permanente |
| Exportar datos | Riffle Raffle | CSV y Excel del talonario |
| Resumen financiero con proyección | Raffle (iOS) | Panel del organizador |
| Reporte por vendedor | Rifari | Cuadratura por vendedor voluntario |

### Lo que evitamos

| Anti-referencia | App | Razón |
|----------------|-----|-------|
| Anuncios y versión Pro | Todas las analizadas | La Rifita es gratuita, sin anuncios, código abierto |
| Pérdida de datos al desinstalar | Easy Raffle (B8 play) | Sincronización y respaldo obligatorios |
| Compartir captura en vez de enlace | Easy Raffle (B8 play) | El enlace es verificable; la captura no |
| Elegir después qué boletos sortean | Me Rifan (App Store) | Permite manipulación; queda fijo en las bases |
| Premios en dinero y rifas 50/50 | RafflesNow, 50-50 Draw | Riesgo legal inaceptable en Chile |
| Estética de sorteo comercial masivo | Don Rifa | Exactamente lo que La Rifita no debe parecer |
| Rastreo publicitario | Me Rifan | Sin datos compartidos con terceros |
| Clasificación de contenido de apuestas | Don Rifa | La app no puede ser clasificada así en las tiendas |

---

## 8. Restricciones técnicas y de plataforma

| Restricción | Efecto en el diseño |
|-------------|---------------------|
| Sin dominio propio por ahora | Ninguna pieza depende de una URL definitiva; el portal vive en subdominio de Vercel |
| Móvil primero | El comprador llega desde un celular con datos limitados; imágenes livianas, carga rápida |
| Sin compra en apps nativas | Las tiendas no permiten vender boletos sin licencia de juego; la compra ocurre solo en la web |
| Rifas D no listadas | No aparecen en el portal, ni en buscadores (noindex), ni en el mapa; solo por enlace directo |
| Billetera desactivada | Se diseña la interfaz, pero se muestra como "no disponible" |
| Stack: Next.js + Rust + Kotlin | Los tokens de diseño deben convertirse a CSS/Tailwind y a tema de Jetpack Compose |
| AGPL-3.0 | Tipografías e iconos con licencia compatible (OFL, Apache 2.0) |
| Ley 21.719 (datos personales) | Alias en listas públicas, mínimos datos, derecho de eliminación |
| Sin cripto, sin saldo, sin moneda interna | La interfaz no puede evocar una plataforma financiera |

---

## 9. Visual identity — dirección preliminar

### Paleta emocional (aún no son colores exactos)
- **Primario:** tono cálido y confiable. Ni azul corporativo frío ni rojo de alerta. Territorio de corales, terracota suave o teal cálido.
- **Secundario:** complemento que aporte seriedad sin frialdad. Territorio de índigos suaves o verdes salvia.
- **Neutros:** grises cálidos, nunca grises azulados fríos.
- **Semánticos:** los cuatro estados estándar (éxito, advertencia, error, información) verificados contra WCAG 2.1 AA.
- **De la plataforma:** colores para niveles de riesgo (A a D) y estados de la rifa (12 estados).

### Tipografía (candidatas, todas Google Fonts OFL)
- **Títulos:** Nunito o DM Sans — redondeadas, amigables, buen peso visual sin ser infantiles.
- **Cuerpo e interfaz:** Inter o Source Sans 3 — máxima legibilidad en pantallas pequeñas.
- **Monoespaciada:** JetBrains Mono o IBM Plex Mono — para códigos de rifa (LR-2026-000123) y huellas del sorteo (SHA-256).

### Iconografía
- Estilo outlined, trazo de 1.5 px, esquinas redondeadas (2 px), grilla de 24 px.
- Set: Lucide Icons (licencia ISC) o Phosphor Icons (MIT) como base, con íconos personalizados para elementos propios (boleto, sello de verificación, nivel de riesgo).

### Fotografía
- Personas y barrios reales de Chile; nunca fotos de menores.
- Premios donados (objetos reales, no renders).
- Luz natural, encuadres cercanos, contexto de barrio.
- Si se usa stock: Unsplash o Pexels, con edición de color para mantener la paleta.

### Estilo de ilustración
- Flat con un toque de textura (grano sutil), no totalmente plano ni 3D.
- Colores de la paleta de marca solamente.
- Figuras humanas estilizadas (sin rasgos detallados) para representar comunidad.
- Sin confeti, sin monedas, sin dados, sin tréboles.

### Movimiento
- Microinteracciones sobrias: transiciones de 200-300 ms con ease-out.
- Feedback táctil en botones (escala sutil al presionar).
- Animación del talonario al marcar un boleto como vendido.
- Animación del sello de verificación al comprobar un sorteo.
- Sin animaciones decorativas, sin confeti, sin partículas.

---

## Preguntas abiertas

1. **Nombre definitivo:** la propuesta incluye "Elegir el nombre del proyecto" como tarea pendiente. ¿Está cerrado "La Rifita"?
2. **Fotografía:** ¿se harán sesiones fotográficas o se usará stock? ¿Hay presupuesto?
3. **Internacionalización:** la primera versión es solo en español de Chile. ¿Se prevé adaptar a otros países?
4. **Validación legal:** los textos de riesgo en la interfaz (modalidades C y D) dependen de la revisión con un abogado. ¿Se ha iniciado?

---

## Criterios de aceptación

- [ ] Los cinco públicos descritos con necesidades, dolor, mensaje clave, CTA y dispositivo.
- [ ] Messaging framework completo: misión, visión, propuesta de valor, posicionamiento, mensajes clave con pruebas, y elevator pitches de 10, 30 y 60 segundos.
- [ ] Voice chart con cuatro rasgos y tabla "así suena / así no suena".
- [ ] Tono por contexto con al menos diez situaciones reales.
- [ ] Sample rewrites de texto genérico a voz de marca.
- [ ] Vocabulario permitido y prohibido con razones.
- [ ] Referencias de apps analizadas con lo adoptado y lo evitado.
- [ ] Restricciones técnicas y de plataforma listadas.
- [ ] Dirección visual preliminar para paleta, tipografía, iconografía, fotografía, ilustración y movimiento.
- [ ] Preguntas abiertas identificadas.

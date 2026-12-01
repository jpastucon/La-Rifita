# Brief de diseño — La Rifita

| Campo         | Valor |
|---------------|-------|
| name          | brief-de-diseno |
| description   | Estrategia de marca, públicos, principios, tono de voz y referencias para La Rifita |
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

## 2. Públicos

### 2.1 Comprador / participante

**Quién es:** persona que ve una rifa compartida por WhatsApp o redes sociales y quiere ayudar comprando un boleto o inscribiéndose gratis (modalidad C). Puede tener entre 18 y 70 años, usar un celular Android de gama media con datos móviles limitados y no estar familiarizada con plataformas digitales más allá de redes sociales.

**Qué necesita:**
- Entender en segundos de qué se trata la rifa, quién la organiza y para quién es.
- Saber cuánto cuesta, cuántos boletos puede comprar y cuándo es el sorteo.
- Comprar o inscribirse en pocos pasos, sin crear una cuenta primero.
- Recibir un comprobante claro.
- Poder verificar que el sorteo fue justo.

**Qué le preocupa:** que sea una estafa, que no haya sorteo, que sus datos se expongan.

**Dispositivo principal:** celular, en la web móvil. No usa la app nativa.

### 2.2 Organizador — persona natural

**Quién es:** alguien que necesita ayuda (un gasto médico, una emergencia, el colegio de sus hijos) o que organiza una rifa para un vecino en esa situación. Puede ser la primera vez que hace algo así. Probablemente vio rifas en Instagram o WhatsApp y quiere hacer la suya.

**Qué necesita:**
- Un asistente que le diga qué modalidad le conviene y qué riesgo tiene.
- Armar la rifa paso a paso sin saber de leyes ni de tecnología.
- Manejar el talonario, marcar pagos y sumar vendedores voluntarios.
- Generar material para compartir (imagen del talonario, afiche con QR).
- Sortear de forma que nadie pueda dudar del resultado.
- Rendir cuentas de lo reunido.

**Qué le preocupa:** que lo acusen de estafa, que nadie compre, que el sorteo sea cuestionado, que pierda el talonario.

**Dispositivo principal:** celular Android. Usa la app nativa para organizar y la web para ver cómo se ve su rifa en el portal.

### 2.3 Organización patrocinante

**Quién es:** junta de vecinos, club deportivo, centro de padres, organización comunitaria o mutual que tiene personalidad jurídica y puede pedir la autorización de la Ley 20.851. Patrocina la rifa de un vecino o la organiza directamente.

**Qué necesita:**
- Generar la carta de aviso al municipio con los datos correctos.
- Supervisar varias rifas de su comunidad desde un solo lugar.
- Ver reportes de lo reunido y rendido.
- Que su nombre y logo aparezcan como respaldo.

**Qué le preocupa:** que una rifa mal hecha le traiga problemas legales a la organización, que no se rinda cuentas.

**Dispositivo principal:** computador de escritorio o tablet para el panel; celular para aprobar sobre la marcha.

### 2.4 Moderador

**Quién es:** voluntario o miembro del equipo que revisa las rifas antes de publicarlas y atiende denuncias. Conoce las reglas del sistema.

**Qué necesita:**
- Cola de rifas pendientes con toda la información para decidir rápido.
- Herramientas para suspender, pedir correcciones y resolver denuncias.
- Ver solo los datos estrictamente necesarios, con registro de cada acción.

**Qué le preocupa:** aprobar algo fraudulento, ver datos sensibles sin necesidad.

**Dispositivo principal:** computador de escritorio.

### 2.5 Superadministrador

**Quién es:** quien mantiene la plataforma: configura parámetros, gestiona roles, revisa la auditoría y responde ante incidentes.

**Qué necesita:**
- Panel completo con usuarios, roles, parámetros, estadísticas y auditoría.
- Activar o desactivar funciones (billetera, modalidades) sin publicar una versión nueva.
- Seguridad reforzada: segundo factor obligatorio, aprobación doble para crear otro superadministrador.

**Qué le preocupa:** un ataque, una filtración de datos, un abuso de privilegios.

**Dispositivo principal:** computador de escritorio.

---

## 3. Objetivos de diseño

1. **Confianza desde el primer vistazo.** La persona que llega por un enlace de WhatsApp debe sentir que esto es serio y transparente, no una estafa ni un casino.
2. **Accesible para todos.** Funciona en celulares de gama media, con datos limitados, para personas que no son expertas en tecnología. WCAG 2.1 AA en todo.
3. **Solidaridad antes que suerte.** El protagonista es la causa y la comunidad, no el premio ni la emoción del azar.
4. **Transparencia verificable.** El sorteo, la rendición de cuentas y la reputación del organizador están siempre visibles y comprobables.
5. **Sin presión para comprar.** Nada de cuentas regresivas urgentes, paquetes con descuento, lenguaje de apuesta ni estética de casino.
6. **Modalidad C honesta.** La inscripción gratuita tiene el mismo peso visual, el mismo tamaño y el mismo número de pasos que donar.
7. **Familiar y cercano.** La plataforma se siente como algo de barrio, no como una corporación de tecnología financiera.

---

## 4. Principios de marca

### 4.1 Cercana
La Rifita habla como un vecino que sabe explicar las cosas. No usa jerga legal ni tecnológica. Es cálida sin ser infantil.

### 4.2 Solidaria
Todo gira en torno a ayudar. Los premios son donados, la causa es real, la comunidad se organiza. No hay lucro.

### 4.3 Transparente
Cada paso es verificable: la lista de boletos, el número aleatorio, el resultado, la rendición. La plataforma no esconde nada.

### 4.4 De barrio
Rifas chicas entre conocidos. El diminutivo del nombre marca el tono. No aspira a ser masiva ni global.

### 4.5 Responsable
Informa del riesgo legal, guía hacia la modalidad más segura, pone límites y no presiona. No promete que algo sea legal cuando no lo es.

---

## 5. Tono de voz

### Registro
Informal pero respetuoso. Español de Chile, sin chilenismos que excluyan ni anglicismos innecesarios. Tutea cuando habla al usuario ("tu rifa", "tus boletos"), usa "usted" solo en contextos legales o muy formales.

### Características
- **Claro:** oraciones cortas, verbos activos, sin rodeos.
- **Cálido:** se alegra con la comunidad, agradece al auspiciador, celebra la causa.
- **Honesto:** dice lo que no sabe, avisa del riesgo, no minimiza.
- **Sobrio:** sin exclamaciones excesivas, sin emojis en la interfaz, sin hipérboles.

### Así sí / así no

| Situación | Así sí | Así no |
|-----------|--------|--------|
| Alguien compra un boleto | "Listo, tu boleto está reservado. Te enviamos el comprobante por correo." | "🎉 ¡FELICIDADES! ¡Ya estás participando por increíbles premios!" |
| Resultado del sorteo | "El sorteo se realizó con el número público de drand. Puedes verificar el resultado." | "🍀 ¡La suerte satisfizo! ¡Mira quién es el afortunado ganador!" |
| Aviso de riesgo (modalidad D) | "Esta modalidad no tiene respaldo legal en Chile. Lee el detalle antes de continuar." | "No te preocupes, miles de personas hacen rifas así todos los días." |
| La rifa alcanzó la meta | "La rifa de María ya tiene todos los números vendidos. El sorteo es el viernes." | "🔥 ¡SE AGOTÓ! ¡No te pierdas la próxima!" |
| Inscripción gratuita (mod. C) | "Inscríbete gratis para participar en el sorteo. Si quieres, también puedes donar." | "Participa GRATIS* (*si donas tienes más chances de ganar)" |
| Error de pago | "No pudimos confirmar tu pago. Revisa los datos e intenta de nuevo." | "¡Ups! Algo salió mal 😅 Prueba otra vez" |
| Rifa suspendida | "Esta rifa fue suspendida por el equipo de moderación mientras se revisa una denuncia." | "⚠️ RIFA BLOQUEADA" |
| Rendición de cuentas | "María rindió cuentas: se reunieron $85.000 y se usaron en la consulta médica." | "¡Misión cumplida! 💪 Gracias a todos los héroes que hicieron esto posible" |

### Palabras que usamos
rifa, boleto, sorteo, causa, comunidad, barrio, verificar, transparente, donado, solidario, organizador, beneficiario, auspiciador.

### Palabras que evitamos
apostar, jugar, suerte, lotería, jackpot, premio mayor, ganar ya, oportunidad única, no te lo pierdas, últimos cupos, oferta, descuento, gratis* (con asterisco).

---

## 6. Referencias de las apps analizadas

De la investigación de la propuesta, rescatamos lo que funciona y lo que La Rifita debe evitar.

### Lo que adoptamos (y de dónde)
| Referencia | App | Cómo lo usamos |
|-----------|-----|----------------|
| Talonario visual con filtros y búsqueda | Easy Raffle (B8 play) | Base del talonario del organizador, con estados claros por color |
| Enlace de reserva con aprobación | Easy Raffle (Code Fusion) | Flujo de reserva en la web con aviso al organizador |
| Solo pagados entran al sorteo | Easy Raffle (CDK Tec) | Regla fija en las bases, no configurable después |
| Plantillas para compartir con enlace | Me Rifan | Imagen del talonario y afiche con QR que lleva a la ficha, no una captura suelta |
| QR por boleto y recibo | Raffle (iOS), RifaYa Lite | Comprobante del comprador y verificación de entrega |
| QR para verificar entrega del premio | Raffle Vault | Flujo de reclamo del premio |
| Tarjetas para Stories | Raffle Vault | Tarjeta del resultado para compartir |
| Certificado público con enlace | AppSorteos | Acta del sorteo con URL permanente |
| Exportar datos | Riffle Raffle | CSV y Excel del talonario |

### Lo que evitamos (y por qué)
| Anti-referencia | App | Razón |
|----------------|-----|-------|
| Anuncios y versión Pro de pago | Todas las analizadas | La Rifita es gratuita, sin anuncios, código abierto |
| Pérdida de datos al desinstalar | Easy Raffle (B8 play) | Sincronización y respaldo obligatorios |
| Compartir una captura en vez de un enlace | Easy Raffle (B8 play) | El enlace es verificable; la captura no |
| Elegir después qué boletos entran al sorteo | Me Rifan (App Store) | Permite manipular; queda fijo en las bases |
| Premios en dinero y rifas 50/50 | RafflesNow, 50-50 Draw | Riesgo legal inaceptable en Chile |
| Estética de sorteo comercial masivo | Don Rifa | Exactamente lo que La Rifita no debe parecer |
| Rastreo publicitario | Me Rifan | Sin datos compartidos con terceros |

---

## 7. Restricciones técnicas y de plataforma

- **Sin dominio propio por ahora:** el portal vive en un subdominio de Vercel. Ninguna pieza de marca debe depender de una URL definitiva.
- **Móvil primero:** el comprador llega desde un celular con datos limitados. Las imágenes deben ser livianas.
- **Sin compra en apps nativas:** las tiendas no permiten vender boletos de rifa sin licencia de juego. La compra ocurre solo en la web.
- **Rifas D no listadas:** no aparecen en el portal ni en buscadores.
- **Billetera desactivada:** se diseña la interfaz, pero se muestra como "no disponible".

---

## Preguntas abiertas

1. **Presupuesto para tipografías:** se recomienda usar familias de Google Fonts (licencia OFL). ¿Hay alguna preferencia o restricción adicional?
2. **Fotografía:** la propuesta menciona personas y barrios reales, nunca menores. ¿Se cuenta con banco de imágenes propio o se usarán fotos de stock con restricciones?
3. **Idiomas:** la primera versión es solo en español de Chile. ¿Se prevé internacionalización?
4. **Nombre definitivo:** la propuesta confirma "La Rifita" y el dominio rifita.cl. ¿Está cerrado o hay alternativas en juego?

---

## Criterios de aceptación

- [ ] Los cinco públicos están descritos con necesidades, preocupaciones y dispositivo principal.
- [ ] Los objetivos de diseño cubren confianza, accesibilidad, solidaridad, transparencia, no presión, modalidad C honesta y cercanía.
- [ ] El tono de voz tiene ejemplos concretos de "así sí / así no" para al menos ocho situaciones reales.
- [ ] Las referencias citan las apps analizadas en la propuesta con lo que se adopta y lo que se evita.
- [ ] Las restricciones técnicas y de plataforma están listadas.
- [ ] Las preguntas abiertas están identificadas para decisión del organizador del proyecto.

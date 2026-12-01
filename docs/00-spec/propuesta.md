---
name: propuesta
description: Propuesta completa de La Rifita. Fuente de verdad del proyecto. Leer antes de cualquier decisión.
tipo: spec
estado: aprobado
autor: humano
para: claude-code, claude-design
fecha: 2026-12-01
---

> Última sincronización con el documento fuente (Claude Docs): 2026-12-01.
> Documento fuente: https://claude.ai/artifact/CX2iTnWfTZiUJCLhe2N5yh

# La Rifita: propuesta open source de rifas solidarias para personas naturales

Nov 29, 2026

## Resumen

La Rifita es una plataforma open source, con portal web y app Android, para que una persona natural reciba ayuda de su comunidad mediante rifas solidarias, con premios donados y un sorteo que cualquiera puede verificar.

La ley chilena no reconoce rifas organizadas por personas naturales; por eso la app ofrece cuatro modalidades ordenadas de menor a mayor riesgo y guía al usuario hacia la más segura que le sirva. La rifa directa entre conocidos queda disponible como opción de riesgo informado, con límites que la mantienen pequeña, local y trazable.

El sorteo no depende de la confianza en el organizador: la lista de boletos se sella antes del cierre y el ganador sale de un número aleatorio público que nadie controla.

## Nombre del proyecto

El nombre elegido es **La Rifita**, con el dominio **rifita.cl**, que figura disponible en NIC Chile. El diminutivo transmite lo que el proyecto quiere ser: rifas chicas, de barrio y entre conocidos, no sorteos masivos.

- [ ] Inscribir rifita.cl en NIC Chile cuando se decida el lanzamiento; mientras tanto, el portal y la API usan los subdominios de Vercel y Render
- [ ] Revisar en INAPI que no exista una marca parecida y solicitar el registro de "La Rifita"
- [ ] Reservar el nombre en GitHub, Google Play y redes sociales

En piezas de comunicación conviene acompañar el nombre de una bajada que lo aleje de la idea de apuesta, por ejemplo "rifas solidarias con sorteo verificable".

## Apps y plataformas analizadas

Las cuatro apps resuelven bien el talonario de una persona, pero ninguna verifica el sorteo, ni coordina premios con la comunidad, ni ofrece un portal público. Las quejas que se repiten son publicidad, pérdida de datos y compartir una imagen en vez de un enlace. Eso confirma el espacio para La Rifita.

| App | Descargas y nota | Lo mejor | Debilidades reportadas |
| --- | --- | --- | --- |
| [Easy Raffle, de B8 play](https://play.google.com/store/apps/details?id=br.com.b8.raffle) | Más de 500 mil; 4,8 con unas 10,3 mil reseñas | Talonarios de 50 hasta 200.000 números, hasta 10 premios, notas por número, filtros (libres, vendidos, pagados, no pagados) y búsqueda por nombre, correo o nota; sorteo en la app y uso sin conexión | Sin copias de seguridad: si se desinstala, se pierde todo. Una reseña critica que no notifica al comprador y que comparte una captura en vez de un enlace. Tiene anuncios |
| [Easy Raffle, de CDK Tec](https://play.google.com/store/apps/details?id=com.rifacdklite) | Más de 500 mil; 4,7 con unas 1,18 mil reseñas | Varias rifas a la vez; el sorteo elige solo entre compradores que ya pagaron; sin comisión por números vendidos | Talonarios de 50 a 500 números fijos; anuncios y versión Pro de pago, con un reclamo de que no funciona en la web |
| [Me Rifan](https://play.google.com/store/apps/details?id=dev.luisbytes.merifan) | Más de 100 mil; 4,8 con unas 6,08 mil reseñas | Talonarios ilimitados, imágenes de números disponibles o por cobrar, plantillas para redes sociales, estadísticas y modo oscuro | Requiere internet y tiene muchos anuncios; usuarios piden ajustar la cantidad de números y trabajar entre varios vendedores. Declara compartir identificadores del dispositivo con terceros |
| [Easy Raffle: Draw & Giveaway, de Code Fusion](https://play.google.com/store/apps/details?id=com.code2apps.rifa) | Más de 500 mil; 4,7 con unas 11 mil reseñas | Enlace único para que otros pidan reservas, aprobación o rechazo de cada reserva, avisos de nuevas reservas y tableros de hasta 10.000 números. Aclara que no recibe fondos y que la responsabilidad legal es del organizador | Anuncios; según su ficha, los datos no se pueden eliminar. Un usuario pidió rifas 50/50 |

Qué adopta La Rifita:

- **Talonario flexible:** cualquier cantidad de números dentro del tope de cada modalidad, no tamaños fijos.
- **Varios premios por rifa,** con orden de sorteo definido en las bases.
- **Notas, filtros y búsqueda** en el talonario del organizador, como en B8 play.
- **Enlace de reserva con aprobación** y aviso al organizador, como en Code Fusion, más aviso por correo al comprador.
- **Solo entran al sorteo los boletos pagados y confirmados,** como en CDK Tec; queda escrito en las bases.
- **Imágenes y plantillas para compartir,** con enlace a la ficha en vez de una captura suelta.
- **Varios vendedores** sobre el mismo talonario, que es lo que piden los usuarios de Me Rifan.
- **Aviso claro de que la plataforma no recibe fondos** y de quién responde por cada rifa.

Qué evita La Rifita:

- Sin anuncios ni versión Pro: todas las funciones son gratuitas y el código es abierto.
- Sin pérdida de datos: el talonario sin conexión se sincroniza y respalda.
- Sin rastreo publicitario ni datos compartidos con terceros.
- Derecho a eliminar los datos desde el perfil, como exige la Ley 21.719.
- Sin rifas 50/50 ni premios en dinero, por el riesgo legal ya evaluado.

### Segunda ronda: App Store, web y otros países

La segunda ronda suma 13 apps y plataformas. Aportan funciones que faltaban (suplentes, comprobantes, exportar datos, verificar la entrega del premio) y un vacío mayor: las tiendas de apps no permiten vender boletos de rifa dentro de la app sin licencia de juego.

| App o plataforma | Tipo | Qué aporta | Lección para La Rifita |
| --- | --- | --- | --- |
| [RifaYa Lite](https://apps.apple.com/co/app/rifaya-lite/id6478363977) | Talonario (iOS) | Empieza sin iniciar sesión, varios ganadores, rango libre, recibo para el participante e imagen con foto del premio y forma de pago | Una reseña reclama que no permite un enlace para que la gente reserve sola |
| [My Raffle](https://apps.apple.com/us/app/-/id6749744663) | Talonario (iOS) | 100% sin conexión, de 50 a 10.000 números, sorteo solo entre pagados | Confirma que el sorteo entre pagados es la norma |
| [Raffle – Rifas y Sorteos](https://apps.apple.com/py/app/raffle-rifas-y-sorteos/id6745123601?l=en-GB) | Talonario (iOS) | Estados activa, inactiva y expirada; QR por boleto; resumen financiero con proyección | Útil para el panel del organizador |
| [Riffle Raffle](https://apps.apple.com/us/app/riffle-raffle/id907987985?l=es-MX) | Talonario (iOS) | Exportar e importar en CSV, que los usuarios valoran a falta de respaldo en la nube | Exportar e importar datos es obligatorio |
| [Me Rifan en App Store](https://apps.apple.com/mx/app/me-rifan/id6740309058) | Talonario (iOS) | Planes premium trimestral y anual; permite elegir qué estados de número entran al sorteo | Elegir eso después de vender permite manipular el sorteo: debe quedar fijo en las bases |
| [Raffle Vault](https://apps.apple.com/app/id6759882376) | Eventos (iOS) | QR para reclamar boletos, sección Descubrir con ubicación y mapa, QR único para verificar la entrega del premio, tarjetas para Stories y TikTok, transmisión en vivo | Varias ideas directas para el portal y la entrega |
| [AppSorteos](https://apps.apple.com/app/id6748690739) | Sorteos en redes | Certificado público con enlace al resultado | El acta de La Rifita debe tener un enlace permanente y fácil de compartir |
| [Pick Me](https://apps.apple.com/MX/app/id1523238520) | Selector aleatorio | Elimina ganadores tras cada giro y evita repeticiones | Ya cubierto en el protocolo |
| [Rifari](https://www.trustpilot.com/review/rifari.com) | Plataforma web | Control de ventas por vendedor | Reporte y cuadratura por vendedor |
| Rifa Digital y similares | Plataformas web (Brasil) | Rifas atadas al resultado de la Lotería Federal y pago por PIX directo al organizador | Hay [reclamos de falta de transparencia](https://www.reclameaqui.com.br/rifa-digital/falta-de-transparencia_1N_bW50bs6FQCBk8/) porque la plataforma no controla los pagos: el pago directo necesita reglas de reclamo y reputación del organizador |
| [RafflesNow](https://apps.apple.com/us/app/id1265690772) y [50-50 Draw](https://apps.apple.com/us/app/-/id6748614533) | Rifas 50/50 (iOS) | Premio en dinero: la mitad de lo reunido | Excluido en La Rifita |
| [Don Rifa](https://apps.apple.com/us/app/id1497938169) | Rifas comerciales (iOS) | Premios de alto valor para público masivo; clasificada con contenido de apuestas | El modelo que La Rifita no debe parecer |
| [Chá Rifa](https://apps.apple.com/lc/app/ch%C3%A1-rifa/id6473553842) | Nicho (iOS) | Rifa para baby shower con invitación y sorteo entre pagados | Plantillas por ocasión |

### Requisitos de las tiendas de apps

| Tienda | Regla | Efecto en La Rifita |
| --- | --- | --- |
| [Google Play](https://support.google.com/googleplay/android-developer/answer/9877032) | Prohíbe apps que acepten dinero a cambio de la oportunidad de ganar un premio físico o en dinero, salvo apps de juego con licencia en países permitidos; Chile no figura en la [lista publicada](https://support.google.com/googleplay/android-developer/answer/14555134) | La app Android no vende boletos: es la herramienta del organizador. La compra se hace en la web |
| [App Store](https://developer.apple.com/distribute/app-review) | Pide la autorización correspondiente a las apps que facilitan rifas, y las reglas oficiales deben estar en la app aclarando que Apple no patrocina | Versión iOS después de la Android, sin venta de boletos y con las bases siempre visibles |

### Vacíos de alcance que se cierran

| Tema | Decisión |
| --- | --- |
| Compra de boletos en apps móviles | Solo en el portal web; las apps son para organizar, vender en persona y verificar |
| Qué boletos entran al sorteo | Solo los pagados y confirmados; queda fijo en las bases y no cambia después de abrir la venta |
| Ganadores suplentes | Dos suplentes por premio, sorteados con el mismo protocolo |
| Plazo para reclamar el premio | Fijado en las bases, como exige la Ley 19.496; vencido el plazo, el premio pasa al primer suplente |
| Verificación de la entrega | QR único del ganador que el organizador escanea, más acta con foto |
| Comprobante para el comprador | Recibo con rifa, número, fecha, estado del pago y enlace a la ficha, enviado por correo |
| Respaldo y portabilidad | Exportar e importar el talonario en CSV y Excel; acta en PDF |
| Certificado público del sorteo | Enlace permanente al acta y al verificador, con tarjeta para Stories |
| Transmisión en vivo | Campo opcional con el enlace a la transmisión, visible en la ficha |
| Descubrir por cercanía | Vista de mapa por comuna en el portal, sin ubicación exacta de personas |
| Uso en eventos y afiches | QR de la rifa que lleva a la ficha para reservar |
| Descuentos por paquete de boletos | No se ofrecen: empujan a comprar más y acercan la rifa a un juego comercial |
| Plantillas por ocasión | Beneficio de salud, colegio, club deportivo, baby shower, emergencia |
| Un premio por persona | Opción en las bases para que una persona no gane dos premios |
| Empezar sin cuenta | Se arma un borrador sin registrarse; publicar exige cuenta verificada |
| Reclamos entre comprador y organizador | Canal de reclamo en la ficha, plazo de respuesta y reputación visible del organizador (rifas sorteadas y rendidas) |
| Venta por vendedor | Reporte y cuadratura por vendedor voluntario |

## Caso de estudio: una rifa solidaria real en Instagram

Una rifa publicada en historias de Instagram en noviembre de 2026 muestra en dos imágenes cómo funciona hoy el modelo que La Rifita quiere ordenar. Se anonimiza: no se registran nombres, RUT, cuentas ni el detalle de salud de la persona beneficiaria.

- **Formato:** talonario de 100 números a $1.000, con los vendidos marcados por un emoji; al momento de la captura iban 23 vendidos (unos $23.000 de $100.000 posibles).
- **Causa:** gastos de una atención médica de urgencia de una persona identificada por su nombre.
- **Premios:** diez premios donados por emprendimientos y personas de Concepción, Talcahuano y Santiago: joyería, alimentos (pan de pascua, rollos de canela, dulces), servicios (masaje, consulta veterinaria con vacunas) y un artículo de bebé. Dos se sumaron después de iniciada la venta.
- **Pago:** transferencia a una cuenta personal, con nombre completo, RUT, banco y tipo de cuenta impresos en la imagen.
- **Fecha del sorteo:** "al finalizar la venta de números"; no se informa cómo se sortea.
- **Difusión:** historias destacadas, con diseño hecho por otra cuenta.

| Lo que muestra el caso | Riesgo o vacío | Decisión en La Rifita |
| --- | --- | --- |
| Fecha "al finalizar la venta" | Si no se venden todos, el sorteo puede no ocurrir nunca | Fecha límite obligatoria. Regla en las bases: se sortea al venderse todo o en la fecha límite, lo que ocurra primero |
| Pocas ventas frente a muchos premios (23 números y 10 premios) | Lo reunido puede no justificar el esfuerzo, o los premios superan lo recaudado | Aviso al organizador cuando la proporción de premios por número vendido es alta, y opción de extender la fecha una sola vez, informada a todos |
| Método de sorteo no informado | Nadie puede comprobar el resultado | Sorteo verificable obligatorio, con acta y enlace |
| Datos bancarios y RUT en una imagen pública | Exposición de datos personales y fraude: cualquiera puede copiar la imagen y cambiar la cuenta | Los datos de pago se muestran solo a quien reserva, dentro de la ficha. La imagen para compartir lleva el QR de la ficha, no la cuenta. Se verifica que el titular de la cuenta sea el beneficiario o el organizador |
| Motivo de salud de una persona con nombre | Dato sensible bajo la Ley 21.719; si es menor de 14 años, se requiere el consentimiento de sus padres | Categoría "Salud" sin diagnósticos, consentimiento del beneficiario o de su representante legal, y opción de no mostrar el nombre |
| Premios en distintas ciudades | Quien gana en Santiago no puede canjear un masaje en Talcahuano | Cada premio declara ciudad, forma de entrega (retiro, envío o canje) y si el ganador puede cederlo |
| Servicios y alimentos perecibles | Vencen o requieren coordinación | Campos de vigencia y condiciones de canje; alimentos con fecha de entrega |
| Premios sumados con la venta en curso | Cambiar las condiciones a mitad de camino genera desconfianza | Se pueden agregar premios, pero no quitarlos ni cambiar su orden; los cambios quedan en un historial visible |
| Premios numerados del 1 al 10 | Hay que saber qué premio se sortea primero | Orden de sorteo fijado en las bases y respetado por el protocolo |
| Auspiciadores identificados por su cuenta de Instagram | Es su principal retorno | Perfil del auspiciador con enlace a sus redes y tarjeta de agradecimiento |
| Diseño hecho por otra cuenta y difusión en historias | Varias personas ayudan sin un rol claro | Rol de colaborador de difusión, sin acceso a datos de compradores, y plantillas en formato vertical para historias |
| Historias públicas de Instagram | Una rifa de persona natural difundida así deja de ser "entre conocidos" y entra de lleno en la modalidad D de mayor riesgo | La ficha y el material de una rifa D recomiendan compartir solo en grupos cercanos; la guía inicial ofrece primero buscar una organización patrocinante |

El caso confirma que la necesidad es real y frecuente, y que lo que falta no es un talonario bonito sino reglas claras, un pago seguro y un sorteo comprobable.

## Marco legal chileno

En Chile los juegos de azar son ilícitos salvo que una ley los habilite expresamente, y ninguna ley habilita a una persona natural para organizar una rifa. Ese es el espacio gris: la práctica es masiva y tolerada en escala pequeña, pero no tiene respaldo legal.

| Norma | Qué dispone | Efecto para una persona natural |
| --- | --- | --- |
| [Código Penal](https://www.bcn.cl/leychile/navegar?idNorma=1984), arts. 276 a 279 | Sanciona a autores de loterías no autorizadas (art. 276, multa de 11 a 20 UTM), a quienes administran casas de juego de azar (art. 277) y a los apostadores (art. 278) | Es el riesgo de fondo. La persecución se ha centrado en rifas masivas, no en rifas entre conocidos |
| [Ley 19.995](https://www.bcn.cl/leychile/navegar?idNorma=234426) (casinos) | Solo son lícitos los juegos del catálogo, explotados por operadores con licencia | Confirma que el azar con apuesta es la excepción, no la regla |
| [Ley 10.262 y DS 955 de 1974](https://www.chileatiende.gob.cl/fichas/3760-autorizacion-para-realizar-rifas-sorteos-colectas-publicas) | Autorización de Interior o de la Delegación Presidencial para rifas de mayor escala, con sorteo ante notario | Solo pueden pedirla personas jurídicas de beneficencia, bomberos, mutuales y clubes deportivos. No aplica a personas naturales |
| [Ley 20.851 de 2015](https://www.bcn.cl/leychile/navegar?idNorma=1078862) | Permite bingos, rifas y sorteos de bienes muebles, locales y no habituales, a juntas de vecinos, organizaciones comunitarias, centros de padres, sindicatos y clubes, con aviso escrito al municipio | Quienes organizan o participan no incurren en responsabilidad penal. La rifa puede ser a beneficio de un tercero: aquí cabe la persona natural como beneficiaria |
| [Ley 19.496, art. 36](https://sernac.cl/portal/609/w3-propertyvalue-58796.html) (consumidor) | Quien anuncia concursos o sorteos debe informar premios y plazos y difundir los resultados | Base para exigir bases claras y publicación del resultado en cualquier modalidad |

El portal público y los pagos suman cuatro normas más:

| Norma | Qué dispone | Efecto en el diseño |
| --- | --- | --- |
| [Ley 20.950](https://www.bcn.cl/leychile/navegar?idLey=20950) (medios de pago con provisión de fondos) | Emitir saldo prepagado exige una sociedad de giro exclusivo y permite al titular pedir la devolución del saldo | La billetera queda desactivada hasta contar con un emisor autorizado |
| [Ley 21.521, Ley Fintec](https://www.cmfchile.cl/portal/prensa/625/articles-114902_doc_pdf.pdf) | Regula custodia e intercambio de criptoactivos, con registro en la CMF; esos prestadores reportan a la UAF | No hay entrada ni salida en criptomonedas |
| Proyecto de ley de apuestas en línea (Boletín 14838-03) | En el Senado; una indicación de noviembre de 2026 propone prohibir ofrecer y publicitar plataformas de apuestas en línea, con cárcel si hay lucro | El portal no puede parecer una plataforma de apuestas: sin saldo, sin cripto, sin rifas D listadas |
| [Ley 21.719](https://www.bcn.cl/balance-legislativo/detalle/ficha_LEY_21719_2024-12-13) (datos personales) | Rige desde el 1 de diciembre de 2026 y crea una agencia fiscalizadora | Alias en las listas públicas, mínimos datos, derechos de acceso y eliminación en el perfil |

Dos alertas. Las bases firmadas ante notario no vuelven lícita una rifa: el notario solo certifica firmas, no la legalidad del juego. Y en 2026 se advirtió que hacer rifas sin permiso podría quedar como falta en el proyecto de Registro Único de Vándalos e Incivilidades ([Meganoticias](https://www.meganoticias.cl/nacional/524733-se-debe-pedir-permiso-rifa-sorteo-colecta-requisitos-autorizacion-registro-vandalos-incivilidades-16-06-2026.html)); a esa fecha era un proyecto, no ley.

Esta sección es un análisis de normas públicas, no asesoría legal. Antes del lanzamiento conviene validarla con un abogado o con la Dideco municipal.

Los requisitos pendientes, riesgos y aprobaciones están en Revisión de cumplimiento.

## Modalidades para personas naturales

La app pregunta al inicio si hay una organización dispuesta a patrocinar y recomienda la modalidad de menor riesgo disponible. Las cuatro usan el mismo talonario, premios donados y sorteo verificable.

| Modalidad | Cómo funciona | Riesgo legal | Qué hace la app |
| --- | --- | --- | --- |
| A. Rifa patrocinada | Una junta de vecinos, club o centro de padres organiza formalmente; la persona es la beneficiaria | Bajo: cubierta por la Ley 20.851 | Genera la carta al municipio firmada por la organización y deja constancia del destino de los fondos |
| B. Colecta con agradecimientos | Se dona libremente; los premios donados se entregan como agradecimiento por tramos de aporte, sin azar | Bajo: es una donación, no un juego | Muestra la meta, los aportes y qué recibe cada tramo |
| C. Sorteo con participación gratuita | Cualquiera puede participar gratis; donar es aparte y no da más opciones | Medio: depende de que la participación gratuita sea real y visible | Ofrece un formulario de inscripción gratuita junto al de donación, y ambos entran al sorteo por igual |
| D. Rifa directa entre conocidos | La persona vende números a su círculo cercano | Alto: es el espacio gris, sin respaldo legal | Solo con aviso de riesgo aceptado y con los límites de abajo |

### Modalidad C en detalle: vacíos y cómo cerrarlos

La modalidad C solo se sostiene si participar gratis es tan fácil, visible y efectivo como donar. Si no, una autoridad puede leerla como una rifa pagada disfrazada. Estos son los vacíos y el control que el sistema aplica a cada uno.

| Vacío | Por qué es un problema | Control en el sistema |
| --- | --- | --- |
| Inscripción gratuita escondida o más difícil que donar | Equivale a exigir pago para participar | Mismo botón, mismo tamaño y misma pantalla; la inscripción gratuita aparece primero y con igual número de pasos |
| Donar da más opciones, directa o indirectamente (inscripciones extra, sorteo exclusivo para donantes) | Convierte la donación en compra de boleto | El motor del sorteo no lee el campo de donación; una inscripción por persona. Una prueba automatizada lo verifica en cada versión |
| Inscripciones múltiples, bots o identidades falsas | Distorsiona el sorteo y abre la puerta al fraude | Una inscripción por persona verificada (correo y teléfono con código), captcha y revisión de duplicados por el moderador |
| El ganador debe donar o pagar algo para retirar el premio | Vuelve a ser un pago por participar | Prohibido en las bases generadas; retiro sin costo |
| La inscripción gratuita cierra antes que las donaciones | Da ventaja a quien paga | Una sola fecha de cierre para todo |
| Participación de menores de 18 años | Riesgo legal y reputacional | Declaración de mayoría de edad obligatoria para entrar al sorteo |
| Bases poco claras | La Ley 19.496 exige informar premios y plazos y difundir resultados | Bases con campos obligatorios y publicación automática del resultado |
| Casi nadie se inscribe gratis | Puede leerse como simulación | La ficha pública muestra ambos conteos y el material para compartir destaca la inscripción gratuita |
| Las donaciones pasan por la plataforma | La plataforma pasaría a custodiar fondos de terceros | Las donaciones van directo al beneficiario (ver sección de pagos) |

### Modalidad D en detalle: qué significa "venta por enlace directo"

La regla busca que la rifa siga siendo una rifa entre conocidos y no una oferta a público indeterminado. Lo que la ley y los proyectos de 2026 apuntan a sancionar es ofrecer y publicitar juegos de azar de forma abierta y masiva.

En la práctica significa tres cosas:

- **Enlace directo:** la rifa tiene una dirección web imposible de adivinar. No aparece en el listado del portal, ni en el buscador interno, ni en Google (etiqueta noindex). Solo la ve quien recibe el enlace, por ejemplo por WhatsApp.
- **Venta en persona:** quien vende anota en la app los números vendidos cara a cara, como en un talonario de papel.
- **Sin catálogo ni publicidad pagada:** la plataforma no la destaca, no la recomienda y no permite pagar avisos, publicaciones patrocinadas ni promoción con influencers.

Esto tiene un costo directo para el portal público que pides: las rifas de modalidad D no pueden aparecer en él. El portal lista las modalidades A, B y C; las de D quedan "no listadas". Si se publicaran en el portal, pasarían a ser una oferta pública de un juego de azar hecha por una persona natural, que es el escenario de mayor riesgo. No lo recomiendo.

Límites de la modalidad D, fijos en el código:

- Solo bienes muebles donados; nunca dinero, inmuebles ni vehículos como premio.
- Talonario chico (por ejemplo, hasta 500 números) y valor de boleto bajo, ambos configurables por la comunidad del proyecto.
- Venta solo por enlace directo o en persona, sin catálogo público ni publicidad pagada.
- Rendición pública obligatoria: cuánto se reunió y en qué se gastó.
- Botón para pasar la rifa a modalidad A si aparece una organización patrocinante.

Parámetros adicionales de la modalidad D, que ajusta el superadministrador:

| Parámetro | Valor inicial sugerido | Razón |
| --- | --- | --- |
| Boletos que puede comprar una persona | Lo fija el organizador, con tope global de 10 | Evita que una sola persona concentre la rifa |
| Rifas activas por persona | 1 a la vez, máximo 2 al año | Mantiene el carácter no habitual |
| Duración máxima | 60 días | Evita rifas abiertas indefinidamente |
| Premios | Solo bienes muebles; sin dinero ni tarjetas canjeables por dinero | Aleja la rifa de un juego con premio en efectivo |
| Rendición de cuentas | Obligatoria dentro de 30 días desde el sorteo | Sin rendición no se puede crear otra rifa |
| Aviso de riesgo | Aceptación con fecha y hora registradas | Deja constancia de que la persona fue informada |

La app nunca promete que una modalidad sea legal; muestra el nivel de riesgo y la norma que lo explica.

## Portal público

El portal es la vitrina y el punto de compra: muestra con scroll continuo las rifas de modalidad A, B y C ya aprobadas por moderación, con filtros combinables y una URL que guarda los filtros para compartir la búsqueda. Las rifas de modalidad D no aparecen.

### Estados de una rifa

| Estado | Qué significa | Visible en el portal |
| --- | --- | --- |
| Borrador | El organizador la está armando | No |
| En revisión | Un moderador revisa bases, premios y beneficiario | No |
| Programada | Aprobada, con fecha de inicio futura | Sí, sin venta |
| Vigente | Venta o inscripción abierta | Sí |
| Por cerrar | Quedan menos de 48 horas | Sí, destacada |
| Cerrada y sellada | Venta cerrada y huella publicada; espera la ronda de azar | Sí |
| Sorteada | Ganadores calculados y acta publicada | Sí |
| Premios entregados | Actas de entrega cargadas | Sí |
| Rendida | Rendición de cuentas publicada; ciclo terminado | Sí, en el historial |
| Suspendida | Pausada por moderación tras una denuncia | Sí, con aviso |
| Impugnada | Alguien reportó que el verificador no coincide | Sí, con aviso |
| Cancelada | Se anuló antes del sorteo; se informa cómo se devuelven los aportes | Sí, en el historial |

### Búsqueda y filtros

| Filtro | Valores | Para qué sirve |
| --- | --- | --- |
| Texto libre | Título, causa, beneficiario, organizador, premio | Búsqueda general |
| Identificador | Código de la rifa (por ejemplo LR-2026-000123), número de acta o huella del sorteo | Encontrar una rifa exacta o verificar un sorteo |
| Estado | Los de la tabla anterior, uno o varios | Ver vigentes, sorteadas o el historial |
| Modalidad | A, B o C | Elegir el tipo de participación |
| Ubicación | Región y comuna | Apoyar causas cercanas |
| Causa | Salud, educación, vivienda, emergencia, deporte, otra | Elegir a quién ayudar |
| Categoría de premio | Tecnología, hogar, gastronomía, servicios, experiencias, otro | Buscar por premio |
| Precio del boleto | Rango en pesos; "gratis" para modalidad C | Ajustar al presupuesto |
| Fechas | Rango de cierre o de sorteo | Planificar |
| Avance de la meta | Rango en porcentaje | Empujar las que están cerca de lograrlo |
| Disponibilidad | Solo con números disponibles | Evitar rifas agotadas |
| Organizador o patrocinante | Nombre o perfil | Seguir a una organización |
| Verificación | Solo con acta verificada | Confianza |

Orden: cierran pronto, más recientes, más cerca de la meta, menor precio y más participantes. Quien tiene cuenta puede guardar búsquedas y recibir aviso cuando aparece una rifa que calza.

### Ficha de la rifa

- Premios con fotos, auspiciadores y valor declarado.
- Beneficiario, causa y organización patrocinante, si la hay.
- Talonario visual con los números disponibles, actualizado en tiempo real.
- Avance de la meta, fecha de cierre y fecha del sorteo.
- Bases en PDF, huella de la lista, ronda de azar fijada, acta y botón para verificar.
- Botón para denunciar una rifa sospechosa.

Detalle técnico: el scroll usa paginación por cursor, que se mantiene rápida con miles de rifas, e incluye un botón "Cargar más" como alternativa accesible. Los contadores se actualizan por eventos del servidor, sin recargar la página.

## Pagos, billetera y criptomonedas

Recomiendo no lanzar con billetera propia ni con criptomonedas. Una billetera con saldo recargable y retirable es un medio de pago regulado, y la entrada y salida en cripto es un servicio supervisado por la CMF y la UAF. Juntas convierten el portal en algo muy parecido a una plataforma de apuestas en línea justo cuando el Congreso discute prohibirlas con cárcel. La plataforma parte sin tocar dinero, y la billetera queda diseñada pero desactivada.

| Opción | Cómo funciona | Marco legal | Recomendación |
| --- | --- | --- | --- |
| 1. Pago directo al beneficiario | El comprador reserva números y transfiere a la cuenta del beneficiario o de la organización; quien vende confirma el pago | La plataforma solo registra; no custodia fondos | MVP |
| 2. Pasarela de pago autorizada | Un proveedor de pagos cobra y liquida directo a la cuenta del beneficiario | El proveedor está regulado; la plataforma no toca fondos. Hay que confirmar que sus condiciones permitan rifas | Versión 2, tras revisar contratos |
| 3. Billetera en pesos con recarga y retiro | Cada usuario carga saldo y compra boletos con él | Es un medio de pago con provisión de fondos ([Ley 20.950](https://www.bcn.cl/leychile/navegar?idLey=20950)): exige una sociedad anónima de giro exclusivo y el titular puede pedir en cualquier momento la devolución del saldo | Solo con un emisor autorizado; desactivada por defecto |
| 4. Moneda interna no retirable | Créditos que solo sirven dentro del portal | La ley cubre también "cualquier otro sistema similar", y un saldo sin devolución choca con los derechos del consumidor | No recomendada |
| 5. Ingreso y retiro en criptomonedas | Conversión entre cripto y saldo interno | Custodia e intercambio de criptoactivos están regulados por la [Ley Fintec](https://www.cmfchile.cl/portal/prensa/625/articles-114902_doc_pdf.pdf), con registro en la CMF, y quienes los prestan son sujetos obligados ante la UAF por lavado de activos | No recomendada en Chile |

El contexto pesa. En noviembre de 2026, una indicación en el Senado propuso prohibir explotar, ofrecer y publicitar plataformas de apuestas en línea, con presidio de 541 días a cinco años si hay ánimo de lucro ([Emol](https://www.emol.com/noticias/Economia/2026/11/10/1216682/casinos-online-prohibicion-indicaciones-senado.html)). Un portal público con saldo, moneda interna y cripto sería difícil de distinguir de una de esas plataformas.

Lo que sí puede usar blockchain sin mover dinero: el sellado de tiempo de la huella del sorteo (OpenTimestamps sobre Bitcoin), que ya está en el protocolo.

### Si en el futuro se habilita la billetera

Queda diseñada para activarse solo con un emisor autorizado y una opinión legal favorable:

- Saldo en pesos chilenos, sin moneda propia; la conversión de cripto queda en manos de un exchange registrado, nunca de la plataforma.
- Libro contable de doble entrada, operaciones con clave de idempotencia y conciliación diaria con el emisor.
- Verificación de identidad antes del primer retiro, y retiro solo a una cuenta a nombre del titular.
- Topes de recarga diarios y mensuales y alertas por movimientos atípicos, para la prevención de lavado de activos.

### Límite de boletos por usuario y por rifa

Aplica en todas las modalidades, con o sin billetera:

1. El organizador fija cuántos boletos puede comprar cada persona en su rifa, dentro del tope que el superadministrador define para cada modalidad.
2. El servidor controla el límite dentro de la misma transacción de base de datos que reserva el número; no depende de la pantalla.
3. El límite se cuenta por persona, no por cuenta: correo, teléfono y cuenta de pago verificados cuentan juntos, para evitar cuentas múltiples.
4. Un número reservado sin pago confirmado se libera a los 15 minutos (valor configurable).
5. La ficha muestra "te quedan X boletos en esta rifa".
6. Opcional, como medida de juego responsable: un tope mensual de gasto por persona en todo el portal.

## Sorteo transparente

El ganador queda determinado por dos datos que nadie controla a la vez: la lista de boletos, sellada al cierre, y un número aleatorio público que se conoce después. El organizador no puede cambiar la lista sin que se note, ni conocer el azar antes de sellarla.

&#91;embedded content: protocolo de sorteo verificable · 6 pasos\]

1. **Bases publicadas:** antes de vender se fijan la fecha y hora de cierre, la fecha del sorteo y la ronda exacta del faro público [drand](https://drand.love) que se usará, siempre posterior al cierre. También se fija una ronda de respaldo por si esa falla.
2. **Cierre y huella:** al cerrar, la app ordena la lista (número de boleto y alias) y calcula su huella SHA-256. La huella se publica en la página de la rifa y en el grupo de WhatsApp; desde ese momento no se venden más números.
3. **Semilla pública:** drand es una red de varias instituciones que emite cada pocos segundos un número aleatorio firmado en conjunto; ninguna puede predecirlo ni alterarlo sola. La app descarga la ronda fijada y verifica su firma.
4. **Cálculo:** para el premio k, el ganador es el boleto en la posición que da la fórmula de abajo. Si hay varios premios, un boleto ya ganador se salta y se repite el cálculo con un contador. La app usa muestreo por rechazo para que ningún número tenga más probabilidad que otro.
5. **Acta:** PDF con la lista, la huella, la ronda y su firma, el cálculo y el ganador de cada premio. Se puede transmitir en vivo y sumar dos testigos que firmen.
6. **Verificación:** cualquier persona descarga el acta y corre el verificador de código abierto, en la app o en la página web. Si su resultado no coincide, el sorteo queda impugnado.

```latex
\text{posición}_k = \mathrm{SHA256}(\text{semilla} \,\|\, \text{huella} \,\|\, k) \bmod N
```

N es el total de boletos vendidos. Como refuerzo opcional, la huella puede sellarse en el tiempo con OpenTimestamps, que prueba que existía antes de la ronda.

## Módulos del sistema

Seis módulos cubren el ciclo completo, desde elegir la modalidad hasta rendir cuentas; el de premios comunitarios es el que ninguna app revisada ofrece.

| Módulo | Funciones principales | Inspirado en |
| --- | --- | --- |
| 1. Asistente de modalidad | Preguntas iniciales, nivel de riesgo, bases del sorteo en PDF y carta al municipio (modalidad A) | Ley 20.851 y guías de bases de concursos |
| 2. Premios comunitarios | Lista de premios necesarios; vecinos y comercios ofrecen premios; estados: solicitado, comprometido, recibido, entregado; carta de solicitud tipo; imagen de agradecimiento a auspiciadores | Guías de GalaBid, Givebutter y Donorbox, que lo resuelven fuera de la app |
| 3. Talonario | Números vendidos, pagados o por cobrar; vendedores voluntarios con cuota; QR por boleto; imagen del talonario para WhatsApp | Me Rifan, Raffle – Rifas y Sorteos |
| 4. Directorio de patrocinantes | Organizaciones dispuestas a patrocinar causas de vecinos, por comuna | Vacío detectado en la investigación |
| 5. Sorteo verificable | Sellado de la lista, semilla pública, cálculo del ganador, acta y verificador independiente | RallyUp (sorteo dentro de la plataforma), Charity Coin (azar público) |
| 6. Rendición de cuentas | Meta visible, total reunido, gastos con respaldo fotográfico, acta de entrega de premios | Rifa Tech (meta visible), Zeffy (cero comisiones) |
| 7. Portal público | Listado con scroll, filtros, búsquedas guardadas y ficha de cada rifa | Catálogos de RallyUp y GalaBid |
| 8. Pagos y límites | Reserva de números, confirmación de pago, límite por usuario y por rifa; billetera desactivada por defecto | RafflesNow (pagos integrados), con la evaluación legal de este documento |
| 9. Administración | Usuarios, roles y permisos, parámetros, moderación, estadísticas y auditoría | Práctica estándar de control de acceso por roles |

En el MVP la plataforma no custodia dinero: registra pagos hechos directo al beneficiario y confirmados por quien vende. Así no hay comisiones ni obligaciones de un medio de pago.

## Roles y permisos

Cinco roles base sobre un sistema de permisos configurable: el superadministrador puede crear roles nuevos combinando permisos, pero nadie, ni él, puede alterar una lista sellada ni el resultado de un sorteo.

| Permiso | Visitante | Usuario | Organización | Moderador | Superadministrador |
| --- | --- | --- | --- | --- | --- |
| Ver portal, fichas y actas | Sí | Sí | Sí | Sí | Sí |
| Verificar un sorteo | Sí | Sí | Sí | Sí | Sí |
| Comprar boletos o inscribirse gratis | No | Sí | Sí | No en rifas que moderó | No |
| Crear y gestionar rifas | No | Propias | De su organización | No | No; solo suspender |
| Ofrecer premios a una rifa | No | Sí | Sí | No | No |
| Patrocinar rifas (modalidad A) | No | No | Sí | No | No |
| Ver datos de compradores | No | De sus rifas, solo para entregar premios | De sus rifas | Solo al resolver una denuncia, con registro | Solo con registro de auditoría |
| Denunciar una rifa | No | Sí | Sí | Sí | Sí |
| Aprobar, rechazar o suspender rifas | No | No | No | Sí | Sí |
| Gestionar usuarios | No | No | Miembros de su organización | Bloqueo temporal | Sí |
| Gestionar roles y permisos | No | No | No | No | Sí |
| Parámetros del sistema y funciones activables | No | No | No | No | Sí |
| Estadísticas | No | De sus rifas | De su organización | De moderación | De todo el sistema |
| Registro de auditoría | No | No | No | Sus propias acciones | Completo |

### Superadministrador

- **Usuarios:** buscar, verificar, bloquear, reactivar y cambiar de rol.
- **Roles y permisos:** crear roles, asignarles permisos y ver quién tiene cada uno.
- **Parámetros:** topes por modalidad, tiempo de reserva de números, duración máxima, modalidades habilitadas y funciones activables, como la billetera.
- **Estadísticas:** rifas por estado, monto declarado reunido, usuarios activos, denuncias, tiempo de moderación y sorteos verificados.
- **Auditoría e integraciones:** registro completo de acciones, y configuración de drand, correo, SMS y pasarela de pago.
- **Seguridad:** segundo factor de autenticación obligatorio; otorgar el rol de superadministrador exige la aprobación de un segundo superadministrador.

### Usuario

- **Mis rifas:** crear, editar borradores, talonario, vendedores voluntarios, premios, sellado, sorteo y rendición de cuentas.
- **Mis boletos:** compras, inscripciones gratuitas, reservas pendientes de pago, comprobantes y resultados.
- **Billetera:** saldo y movimientos, visible solo si la función está activa.
- **Perfil:** nombre, alias público, avatar (recorte y moderación de la imagen), comuna, verificación de correo y teléfono, y notificaciones.
- **Privacidad y seguridad:** qué se muestra en público, descarga y eliminación de mis datos, segundo factor y sesiones abiertas.

La privacidad se diseña según la [Ley 21.719](https://www.bcn.cl/balance-legislativo/detalle/ficha_LEY_21719_2024-12-13), que entra en vigencia el 1 de diciembre de 2026; el Senado aprobó en octubre postergarla a octubre de 2027, pero ese cambio aún no es ley.

Técnicamente, cada permiso tiene la forma recurso:acción:alcance (por ejemplo, rifa:editar:propia). Cada acción administrativa queda en un registro de auditoría que no se puede modificar.

## Autenticación y documentación de la API

Se puede entrar con correo y contraseña o con la cuenta de Google. El segundo factor es obligatorio para quienes administran o representan organizaciones, y se pide como verificación reforzada en las acciones sensibles del resto. La API se documenta con OpenAPI y Swagger desde el mismo código, para que la documentación no quede desactualizada.

### Inicio de sesión

| Método | Cómo funciona | Cuidados |
| --- | --- | --- |
| Correo y contraseña | Verificación del correo con enlace; contraseñas guardadas con Argon2id | Bloqueo temporal tras varios intentos fallidos y aviso por correo |
| Google | OpenID Connect con PKCE; pide solo openid, email y profile. En Android usa Credential Manager | Si el correo de Google coincide con una cuenta existente, se vinculan solo después de que la persona lo confirme desde esa cuenta |
| Apple (al publicar en iOS) | Se suma cuando exista la app de iOS | App Store exige ofrecer una alternativa con resguardos de privacidad cuando la app usa inicio de sesión de terceros |

Entrar con Google no reemplaza la verificación del teléfono, que sigue siendo necesaria para contar el límite de boletos por persona.

### Segundo factor de autenticación

| Quién | Regla |
| --- | --- |
| Superadministrador y moderador | Obligatorio; sin él no se entra al panel |
| Representante de organización | Obligatorio para patrocinar rifas y generar la carta al municipio |
| Usuario que organiza rifas | Recomendado; se exige al sellar la lista, sortear, cambiar los datos de pago del beneficiario o eliminar la cuenta |
| Usuario que compra | Voluntario |

- **Método principal:** app autenticadora con códigos temporales (TOTP), como Google Authenticator o Microsoft Authenticator.
- **Códigos de respaldo:** diez códigos de un solo uso entregados al activar el segundo factor.
- **Llaves de acceso (passkeys):** en la versión 2.
- **Sin SMS como segundo factor:** es vulnerable al robo del número; el teléfono solo se usa para verificar identidad.
- **Seguridad:** secretos cifrados en la base de datos; aviso por correo al activar o desactivar el segundo factor y al entrar desde un dispositivo nuevo; sesiones abiertas visibles y revocables en el perfil.
- **Recuperación:** con un código de respaldo o, si se perdieron todos, revisión manual del superadministrador con verificación de identidad, registrada en auditoría.

### Documentación de la API con Swagger

- Especificación OpenAPI 3.1 generada desde el código Rust con utoipa: cada endpoint, esquema y error se describe junto a su implementación.
- Swagger UI publicado en /docs de la API en Render. En producción, la consola de pruebas queda desactivada para los endpoints de administración.
- Archivo docs/02-api/openapi.yaml versionado en el repositorio; la integración continua valida la especificación y falla si el contrato cambia sin subir la versión de la API (/v1, /v2).
- Esquemas de seguridad documentados: cookie de sesión para la web, token para las apps móviles y qué endpoints exigen segundo factor.
- Clientes generados desde la especificación: TypeScript para el portal y Kotlin para Android.
- Opcional: publicar la especificación en SwaggerHub como portal público, útil para auditar o integrarse.

## Arquitectura técnica y licencia

El stack que propones calza bien, con una regla: Vercel sirve solo el portal y todo lo que decide (permisos, límites de compra, sellado y sorteo) vive en la API en Rust sobre Render. La razón más fuerte para elegir Rust es que el algoritmo del sorteo se escribe una sola vez y corre igual en el servidor, en el navegador y en Android.

&#91;embedded content: arquitectura en producción · Render y Vercel\]

Las páginas del portal pasan por Vercel; el tiempo real, la app Android y las tareas programadas hablan directo con Render.

| Pieza | Herramienta | Evaluación |
| --- | --- | --- |
| API | Rust con Axum, Tokio y SQLx | Rápida, segura en memoria y con SQL verificado al compilar. Costo: desarrollo más lento y menos programadores disponibles |
| Motor del sorteo | Biblioteca Rust propia, compilada a WebAssembly para la web y a Kotlin con UniFFI para Android | Una sola implementación: el verificador da el mismo resultado en todas partes |
| Base de datos | Render Postgres | Transacciones y bloqueos de fila para hacer cumplir los límites de compra sin carreras |
| Tiempo real y colas | Eventos del servidor o WebSocket desde la API, con Render Key Value para repartir eventos entre instancias | Vercel no mantiene conexiones abiertas largas; por eso el tiempo real va a Render |
| Tareas programadas | Worker en Rust y Cron Jobs de Render | Cierre de rifas, descarga de la ronda drand, liberación de reservas y avisos |
| Portal web | Next.js en Vercel | Renderizado en servidor para buscadores y fichas rápidas; las rifas D llevan noindex |
| App Android | Kotlin y Jetpack Compose sobre la misma API | Es la herramienta del organizador: talonario sin conexión para ventas en persona y verificador del sorteo. No vende boletos dentro de la app, por las políticas de Google Play y App Store. Para acotar el MVP se puede partir con la web instalable y sumar la app después |
| Contenedores | Docker multietapa para API y worker; docker compose para desarrollo local | Mismo entorno en local, en CI y en Render |
| Código y CI | GitHub: monorepo, Actions (formato, clippy, pruebas, cargo-audit, cargo-deny), imágenes en GHCR, Dependabot | Calidad y licencias revisadas en cada cambio |
| Versionamiento | Conventional Commits y release-please | Versiones semánticas y CHANGELOG generados solos |
| Infraestructura como código | Blueprint render.yaml y proyecto de Vercel ligado al repositorio | La infraestructura queda versionada junto al código |
| Imágenes | Almacenamiento compatible con S3 | Avatares y fotos de premios fuera de la base de datos |

Tres cuidados. Los planes gratuitos de Render suspenden los servicios inactivos, así que producción necesita un plan pagado. Ni Render ni Vercel guardan los datos en Chile: hay que elegir la región más cercana y declarar la transferencia internacional de datos en la política de privacidad. Y la licencia AGPL-3.0 se mantiene: obliga a publicar el código de cualquier versión que se ofrezca como servicio.

La estructura del repositorio y los prompts para los agentes de código y de diseño están en Prompts para agentes.

## Hoja de ruta, riesgos y próximos pasos

Con el portal web el MVP pasa a 8 a 10 semanas; la app Android y la modalidad D llegan en la segunda etapa, y la billetera solo si se cumplen sus condiciones legales.

1. **MVP (8 a 10 semanas):** API en Rust, portal en Next.js, modalidades A, B y C, talonario, premios comunitarios, sorteo verificable, pagos directos al beneficiario, límites por usuario, roles base, inicio de sesión con Google, segundo factor, documentación de la API en Swagger y panel básico del superadministrador.
2. **Versión 2:** app Android con talonario sin conexión, modalidad D no listada, directorio de patrocinantes y pasarela de pago autorizada, tras revisar sus condiciones.
3. **Versión 3:** verificador público en WebAssembly, sellado de tiempo de la huella y estadísticas avanzadas.
4. **Condicional:** billetera en pesos, solo con un emisor autorizado y una opinión legal favorable.

| Riesgo | Mitigación |
| --- | --- |
| El portal se lea como plataforma de apuestas en línea | Sin saldo ni cripto, rifas D fuera del listado, moderación previa, sin publicidad pagada |
| Sanción por rifa directa (modalidad D) | Aviso de riesgo aceptado, límites fijos en el código, guía hacia las modalidades A y B |
| Modalidad C vista como rifa pagada disfrazada | Controles de la sección de modalidades, con prueba automatizada de que donar no da más opciones |
| Uso para rifas masivas con fines de lucro | Sin premios en dinero, inmuebles ni vehículos; tope de boletos; rendición pública obligatoria |
| Cuentas múltiples para saltarse el límite de compra | Límite por persona verificada, no por cuenta |
| Abuso de privilegios administrativos | Segundo factor, aprobación doble para superadministradores y auditoría inmutable |
| Cambios legales en curso | Modalidades y funciones activables por parámetro, sin publicar una versión nueva |
| Caída de drand el día del sorteo | Ronda de respaldo fijada en las bases |
| Exposición de datos de compradores | Alias en la lista pública; datos personales solo para quien los necesita, con registro |

Próximos pasos:

- [ ] Elegir el nombre del proyecto
- [ ] Validar el análisis legal con un abogado, en especial modalidades C y D, portal y pagos
- [ ] Conseguir una junta de vecinos piloto para probar la modalidad A
- [ ] Crear el repositorio con licencia AGPL-3.0 y la estructura de carpetas de la pestaña Prompts
- [ ] Lanzar los agentes de código y de diseño con los prompts de esa pestaña

## Fuentes

- [Ley 20.851, BCN](https://www.bcn.cl/leychile/navegar?idNorma=1078862) y [Ley Fácil: bingos solidarios](https://www.bcn.cl/portal/leyfacil/recurso/bingos-solidarios)
- [ChileAtiende: autorización de rifas, sorteos y colectas](https://www.chileatiende.gob.cl/fichas/3760-autorizacion-para-realizar-rifas-sorteos-colectas-publicas)
- [BioBioChile: la letra chica de las rifas de casas](https://www.biobiochile.cl/noticias/nacional/chile/2021/08/12/la-letra-chica-detras-del-boom-de-rifas-de-casas-y-terrenos-practica-conveniente-o-sorteo-ilicito.shtml)
- [ECIJA: escenario legal de las apuestas en Chile](https://www.ecija.com/actualidad-insights/el-escenario-legal-de-las-apuestas-en-linea-en-chile-riesgos-vacios-normativos-y-proyecto-de-ley/)
- [Meganoticias: permisos para rifas, junio 2026](https://www.meganoticias.cl/nacional/524733-se-debe-pedir-permiso-rifa-sorteo-colecta-requisitos-autorizacion-registro-vandalos-incivilidades-16-06-2026.html)
- [SERNAC: Ley 19.496 sobre concursos y sorteos](https://sernac.cl/portal/609/w3-propertyvalue-58796.html)
- [Ley 20.950, BCN](https://www.bcn.cl/leychile/navegar?idLey=20950) y [Carey: resumen de la Ley 20.950](https://www.carey.cl/api/archivo/ley-20-950-autoriza-la-emision-y-operacion-de-medios-de-pago-con-provision-de-fondos-por-entidades-no-bancarias?lang=es)
- [CMF: Ley Fintec y activos virtuales](https://www.cmfchile.cl/portal/prensa/625/articles-114902_doc_pdf.pdf)
- [Emol: indicaciones sobre apuestas en línea, noviembre 2026](https://www.emol.com/noticias/Economia/2026/11/10/1216682/casinos-online-prohibicion-indicaciones-senado.html)
- [BCN: Ley 21.719](https://www.bcn.cl/balance-legislativo/detalle/ficha_LEY_21719_2024-12-13) y [Garrigues: proyecto de postergación](https://www.garrigues.com/es_ES/noticia/chile-redefine-marco-privacidad-ciberseguridad-nuevas-reglas-cumplimiento-cambios.md)
- [RallyUp: plataformas de rifas para organizaciones](https://rallyup.com/blog/online-raffle-platforms/) y [Zeffy](https://www.zeffy.com/blog/online-raffle-app-websites)

---

## Anexo: Estructura del repositorio y prompts para agentes

Dos agentes trabajan sobre el mismo repositorio y se coordinan solo por archivos Markdown en `docs/04-coordinacion/`: Claude Code mantiene código, infraestructura, documentación y versiones; Claude Design define la estructura UI/UX. La propuesta de arriba es la fuente de verdad.

### Estructura del repositorio

```
la-rifita/
├── CLAUDE.md                    reglas para Claude Code
├── AGENTS.md                    protocolo común entre agentes
├── README.md
├── docs/
│   ├── 00-spec/propuesta.md     copia de la propuesta (fuente de verdad)
│   ├── 01-arquitectura/
│   │   ├── adr/                 ADR-0001-stack.md, ADR-0002-sorteo.md, ...
│   │   └── infraestructura.md
│   ├── 02-api/openapi.yaml
│   ├── 03-diseno/
│   │   ├── brief.md
│   │   ├── marca/               logo, íconos, paleta, tipografía, manual
│   │   ├── maquetas/            grilla y plantillas por dispositivo
│   │   ├── mapa-del-sitio.md
│   │   ├── flujos/              un archivo por flujo
│   │   ├── pantallas/           un archivo por pantalla
│   │   ├── componentes.md
│   │   └── tokens.json
│   ├── 04-coordinacion/
│   │   ├── TABLERO.md           estado de cada entrega entre agentes
│   │   ├── decisiones-pendientes.md
│   │   ├── diseno-a-codigo/     AAAA-MM-DD-tema.md
│   │   └── codigo-a-diseno/     AAAA-MM-DD-tema.md
│   └── 05-cambios/CHANGELOG.md
├── crates/
│   ├── dominio/                 reglas de modalidades, límites y permisos
│   ├── sorteo/                  algoritmo verificable (WASM y UniFFI)
│   ├── api/                     Axum
│   └── worker/                  tareas programadas
├── apps/
│   ├── web/                     Next.js para Vercel
│   └── android/                 Kotlin y Compose (versión 2)
├── infra/
│   ├── docker/                  Dockerfiles multietapa
│   ├── compose.yaml             desarrollo local
│   └── render.yaml              Blueprint de Render
└── .github/workflows/
```

### Formato común de los archivos de coordinación

Todo archivo en `docs/` empieza con un encabezado YAML (`name`, `description`, `tipo`, `estado`, `autor`, `para`, `fecha`, `relacionado`) y cierra con "Preguntas abiertas" y "Criterios de aceptación". Un agente nunca edita un archivo de entrega del otro: responde con un archivo nuevo que lo enlaza y actualiza su fila en TABLERO.md.

Los prompts completos de ambos agentes están en el documento fuente (Claude Docs, pestaña "Prompts para agentes").

---

## Anexo: Revisión de cumplimiento

**Resultado: proceder con condiciones.** El diseño ya cubre pagos, cripto, límites de compra, roles y sorteo. Faltan cuatro definiciones antes de programar: quién opera legalmente la plataforma, si la Ley 20.851 admite venta en línea, una opinión legal sobre las modalidades C y D, y el cumplimiento de la Ley 21.719, que rige desde el 1 de diciembre de 2026.

Esta revisión apoya el trabajo legal, pero no es asesoría legal. Debe validarla un abogado habilitado en Chile.

### Normas aplicables

| Norma | Cómo aplica | Qué exige |
|-------|------------|-----------|
| Código Penal, arts. 276 a 279, y Ley 19.995 | Las rifas fuera de una habilitación legal pueden ser juego de azar no autorizado | Mantener cada rifa dentro de una excepción legal o con riesgo informado |
| [Ley 20.851](https://www.bcn.cl/leychile/navegar?idNorma=1078862) | Excepción para rifas benéficas de organizaciones sin fines de lucro (modalidad A) | Organización habilitada, bienes muebles, ámbito local, actividad no habitual, aviso escrito al municipio |
| Ley 19.496 (consumidor) | Bases de cada sorteo | Informar premios y plazos y difundir los resultados |
| [Ley 21.719](https://www.bcn.cl/leychile/navegar?idLey=21719) (datos personales) | Cuentas, compradores, organizadores, avatares | Base de licitud, información al titular, derechos, seguridad, aviso de vulneraciones, reglas de transferencia internacional |
| Ley 20.950 y Ley 21.521 (Fintec) | Billetera y criptomonedas | No aplican mientras la plataforma no custodie fondos ni criptoactivos |
| Proyecto de ley de apuestas en línea | Riesgo de que el portal se asimile a una plataforma de apuestas | Seguir su tramitación antes del lanzamiento |
| Ley 20.500 y Código Civil, Título XXXIII del Libro I | Forma legal del operador | Constituir una asociación o fundación sin fines de lucro |

### Requisitos y estado

| # | Requisito | Estado | Acción |
|---|-----------|--------|--------|
| 1 | Persona jurídica que opere el portal | Pendiente | Constituir una asociación o fundación sin fines de lucro |
| 2 | Venta en línea en la modalidad A | Por definir | Pedir opinión legal sobre la Ley 20.851 |
| 3 | Opinión legal sobre la modalidad C | Pendiente | Confirmar que un sorteo gratuito con donación separada queda fuera del juego de azar |
| 4 | Opinión legal sobre la modalidad D | Pendiente | Lanzar sin la modalidad D y activarla solo con una opinión favorable |
| 5 | Sin custodia de dinero ni de criptoactivos | Cumplido | Mantener la billetera apagada |
| 6 | Bases con premios, plazos y resultados | Cumplido | Redactar la plantilla de bases con un abogado |
| 7 | Consentimiento e información al titular de los datos | Pendiente | Política de privacidad en dos capas, consentimiento separado por finalidad |
| 8 | Registro de actividades de tratamiento | Pendiente | Documentar qué datos se tratan, para qué y por cuánto tiempo |
| 9 | Transferencia internacional de datos | Pendiente | Firmar DPA con Render y Vercel e informarlo en la política de privacidad |
| 10 | Aviso de vulneraciones de seguridad | Pendiente | Protocolo para avisar a la Agencia en 72 horas |
| 11 | Delegado de protección de datos | Por definir | Voluntario; se recomienda nombrar uno |
| 12 | Participación solo de mayores de 18 años | Cumplido | Declaración obligatoria |
| 13 | Términos de uso y moderación | Pendiente | Reglas de publicación, denuncia y retiro |
| 14 | Tratamiento tributario | Por definir | Revisar con un contador |
| 15 | Marca y dominio | Pendiente | Subdominios de Vercel y Render por ahora; inscribir rifita.cl al lanzar |
| 16 | Políticas de Google Play y App Store | Cumplido | Apps sin venta de boletos |
| 17 | Inicio de sesión con Google y segundo factor | Pendiente | Configurar pantalla de consentimiento de Google |

### Riesgos

| Riesgo | Gravedad | Mitigación |
|--------|----------|------------|
| Rifa directa (D) tratada como lotería no autorizada | Alta | No incluirla en el lanzamiento; activarla solo con opinión legal |
| Venta en línea fuera de la excepción de la Ley 20.851 | Alta | Opinión legal previa; venta restringida a la comuna mientras tanto |
| Portal asimilado a plataforma de apuestas | Alta | Sin saldo, sin cripto, sin rifas D listadas, sin publicidad pagada |
| Modalidad C vista como rifa pagada disfrazada | Media | Paridad entre inscripción gratuita y donación, prueba automatizada |
| Infracción gravísima de la Ley 21.719 (hasta 20.000 UTM) | Media | Programa de cumplimiento y acuerdos con proveedores |
| Fraude de organizadores | Media | Moderación previa, verificación de identidad, actas de entrega |
| Sin persona jurídica | Media | Constituir la organización antes de abrir el portal |

### Acciones recomendadas

1. Constituir la asociación o fundación operadora.
2. Pedir opinión legal sobre venta en línea bajo la Ley 20.851, modalidad C y modalidad D.
3. Preparar política de privacidad, registro de actividades, protocolo de vulneraciones y acuerdos con Render y Vercel.
4. Redactar los términos de uso y la plantilla de bases con el abogado.
5. Hacer un piloto de modalidad A con una junta de vecinos y la Dideco de esa comuna.

### Fuentes de la revisión de cumplimiento

- [Ley 20.851, BCN](https://www.bcn.cl/leychile/navegar?idNorma=1078862)
- [Ley 21.719, BCN](https://www.bcn.cl/leychile/navegar?idLey=21719)
- [Globalsuite: resumen de la Ley 21.719](https://www.globalsuitesolutions.com/es/claves-proyecto-ley-organica-proteccion-de-datos-personales-chile/)
- [KPMG: guía de consentimiento](https://assets.kpmg.com/content/dam/kpmg/cl/pdf/2025/10/kpmg-guia-practica-consentimiento.pdf)
- [Diario Constitucional: regulación de apuestas en línea](https://diarioconstitucional.cl/wp-content/uploads/2023/08/14838-03-2.pdf)

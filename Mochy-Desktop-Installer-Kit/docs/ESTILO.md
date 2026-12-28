# Mochy Desktop — estilo visual y animación

## Referencia invariable
Abrir `demo-aprobada.html` y ver `references/Mochy-Desktop-Instalador-Multilingue.mp4`. El nuevo frontend conserva su identidad: no rediseñar desde cero salvo decisión expresa de Tobías.

### Diseño
- Ventana de referencia: 960 × 560 px, barra superior discreta 37 px, personaje a la izquierda (~40.6%); pantalla y navegación a la derecha.
- Fondo #0B0C0F, barra #161815, campos #16171A, bordes #333438, texto #E7E8E9, texto secundario #A8AAAD, CTA #DEDFDE, éxito verde apagado #25302A.
- Inter para texto latino; Noto Sans CJK KR para coreano, con fallback del sistema. Los subtítulos y mensajes deben ocupar el espacio que necesiten; no recortar ni reducir de forma excesiva. Los subconjuntos WOFF contienen caracteres de los catálogos actuales; si se amplían, regenerarlos o usar fuentes completas que ya incluya la app.
- Encabezado de unos 32 px, controles de ~52 px, botones principales de ~45 px, bordes simples y redondeados.
- No usar banderas, gradientes brillantes, decoraciones nuevas ni expresiones exageradas. Mantener proporciones, ropa, cabello, posición del teléfono y trazos originales.
- Escalado según el sistema objetivo: verificar 100%, 125%, 150%, 200%; no forzar un texto diminuto. El diseño web modular tiene un comportamiento responsivo orientativo.

## Activos del personaje
| Clip | Cuándo | Comportamiento |
|---|---|---|
| assets/mascot/greet-loop.mp4 | idioma/bienvenida | movimiento suave del brazo derecho, sonrisa discreta, parpadeo, bucle |
| assets/mascot/setup-loop.mp4 | ubicación/configuración | leve inclinación de cabeza y postura relajada, bucle |
| assets/mascot/progress-loop.mp4 | instalación real de duración variable | mirada atenta, parpadeo, respiración y brazo discretos, bucle |
| assets/mascot/finish.mp4 | únicamente éxito confirmado | sonrisa natural, pequeña elevación del brazo, celebración, reproducir una vez y conservar último fotograma |
| assets/mascot/progress.mp4 | referencia original de la etapa | clip no extendido |
| assets/poster.png | fallback y movimiento reducido | imagen neutral |

Los clips proceden de la animación aprobada, son MP4 recortados a la región izquierda (390 × 522), con el fondo oscuro ya compuesto; no son sprites transparentes ni un rig vectorial. Los bucles de bienvenida, configuración y progreso se obtuvieron de la secuencia original con retorno suave; en el host pueden refinarse si hay assets por capas. Las transiciones entre estados deben ser breves (~180ms) y no bloquear la operación real.

El confeti en la región izquierda ya forma parte del clip final. El frontend agrega el confeti de la región derecha por separado. Para un modo de movimiento reducido completo, mostrar poster neutro y omitir canvas, reproducciones y animaciones innecesarias. No confeti en error o cancelación.

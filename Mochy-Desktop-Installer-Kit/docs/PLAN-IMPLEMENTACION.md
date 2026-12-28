# Plan de implementación — siguiente sesión

## Punto de partida
No hay instalador real implementado. Antes de elegir herramientas, abrir y revisar el repositorio de Mochy Desktop. Mantener los cambios separados en una rama/revisión para poder comparar y revertir.

## Orden sugerido
1. **Inventario:** framework y lenguaje, sistema objetivo (Windows parece el inicial por el ejemplo anterior, confirmar), arquitectura, rutas de build, versión, sistema de distribución/actualización y licencias. Revisar assets y preferencias existentes.
2. **i18n de app:** conectar los cinco locales; inventariar textos reales de la app, ajustes, errores, accesibilidad y otros diálogos. Definir el almacenamiento duradero del idioma, lectura previa al render y fallback. Mantener existentes al actualizar. Importar `locales/*.json` como base del instalador, no como supuesto catálogo completo de app.
3. **UI del instalador:** portar index/CSS/UI o convertir a componentes del framework real. Reusar los clips o, si hay rig original, reproducir movimientos con las mismas proporciones. Verificar idioma, retención de inputs, navegación y tipografía.
4. **Motor nativo de instalación:** utilizar el packaging apropiado del proyecto. Definir paquete reproducible, destino por usuario/sistema, requerimientos de permisos, acceso directo opcional, registro de desinstalación y política de actualización/rollback. Exponer contrato mínimo, validado en host, sin operaciones genéricas de shell.
5. **Conectar ambos:** consumir progreso/eventos reales. Entregar elección inicial de idioma al almacén de la app. Garantizar 100% y éxito únicamente tras commit confirmado. Conectar abrir/cerrar/cancelar.
6. **Pruebas:** probar en máquina/VM limpia del objetivo, luego actualización desde una versión anterior, rollback y fallo de conexión. Revisar los cinco idiomas y fuentes. No distribuir binarios aún sin validación del empaquetado y firma según corresponda.

## Criterios de aceptación
- [ ] El instalador abre en inglés aunque el SO esté en es/fr/ko.
- [ ] El desplegable contiene cinco opciones nativas con códigos correctos.
- [ ] Cambiar de idioma traduce inmediatamente toda la UI de instalación, incluida barra de título, etapas, progreso y errores.
- [ ] No hay textos truncados, controles que se montan, caracteres ausentes ni problemas a distintos DPI/escala.
- [ ] El idioma seleccionado llega al primer inicio de Mochy Desktop, antes del primer render.
- [ ] Se puede cambiar en Ajustes, persiste tras cerrar y reiniciar, y no se pierde al actualizar. Los ajustes antiguos se respetan.
- [ ] No hay operaciones reales en demo; el host ausente falla sin falso éxito.
- [ ] Progreso se basa en el motor real, no en temporizadores. Indeterminado si no hay medición fiable.
- [ ] No hay una instalación concurrente accidental; un segundo clic no duplica el trabajo.
- [ ] Cancelar confirma reversión; si no es posible, se informa. Cierre durante una etapa crítica es seguro.
- [ ] Error/cancelación nunca reproducen confeti; éxito únicamente tras confirmación.
- [ ] Abrir Mochy inicia el ejecutable correcto; acceso directo y desinstalación funcionan según plataforma.
- [ ] Animación suave durante cada estado e instalación larga, sin deformaciones nuevas. Ajuste de movimiento reducido soportado.
- [ ] Paquete real verificado en VM/sistema objetivo, actualización y permisos de usuario revisados.

## Pruebas incluidas y no incluidas
Este kit ejecutó 20 pruebas unitarias del contrato, locales y máquina de estados con adaptadores ficticios y una prueba de navegación por UI con DOM simulado (21/21). Los clips de referencia se renderizaron y examinaron previamente. La UI modular nueva y el empaquetador real todavía requieren pruebas de integración, navegador/webview, layout y funcionamiento nativo. No se ha creado ni firmado un instalador ejecutable de producción.

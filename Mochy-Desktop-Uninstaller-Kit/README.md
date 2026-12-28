# Mochy Desktop — Kit del desinstalador
**Complemento del kit anterior del instalador.** No reemplaza ni modifica el repositorio ni el ZIP del instalador. Esta entrega contiene una demo segura, interfaz modular, traducciones, lógica del proceso y referencia de integración nativa.

## Abrir y probar
- `demo.html`: prototipo interactivo autocontenido; ábrelo en un navegador. No borra nada. La demo inicia en español para representar una preferencia ya guardada en Ajustes; no hay selector. Prueba el flujo normal o la doble confirmación de datos.
- `references/Mochy-Desktop-Desinstalador-Animado.mp4`: demostración del diseño y su funcionamiento, 19 s.
- Para trabajar con el código modular, desde la carpeta del kit:
  ```sh
  python -m http.server 8766 --bind 127.0.0.1
  ```
  Abre http://127.0.0.1:8766/ (demo local). Para simular otras preferencias guardadas, solo en demo: `?locale=en`, `?locale=pt-BR`, `?locale=fr`, `?locale=ko` o `?locale=es-419`; también `?scenario=error` o `?scenario=reboot`.
- `node --test tests/*.test.mjs` ejecuta las pruebas. No necesita instalar paquetes npm.
- Si cambias la UI o los diccionarios, sincroniza los JSON y `src/messages.mjs`, regenera los subconjuntos de fuentes si aparecen caracteres nuevos y ejecuta `python build-demo.py`.

## Decisiones de diseño
- Misma mascota, composición 960 × 560 de referencia, paleta oscura, Inter y fuente coreana del instalador anterior.
- Tres etapas (Opciones, Eliminación, Finalizar). Sin selector de idioma. Al abrir, captura la última preferencia guardada en Ajustes de Mochy; inglés de respaldo solo si falta o no es compatible. El idioma permanece fijo durante toda la desinstalación, incluso si se purgan los datos.
- Desinstalación normal quita el programa y sus accesos directos, pero conserva los datos personales de Mochy para una futura instalación.
- La opción de borrar preferencias, listas guardadas, historial y caché propia está **desmarcada por defecto**. Requiere confirmación adicional. Nunca autoriza borrar archivos de música, descargas musicales, carpetas externas ni archivos personales.
- Cancelación únicamente mientras la operación aún no ha comenzado a eliminar archivos. Una vez iniciada, impedir cierre/cancelación accidental y esperar resultado real.
- Despedida moderada: sonrisa y agradecimiento; no confeti, encuesta obligatoria ni botón que impulse a reinstalar. Estado separado para reinicio requerido y error.

## Componentes
| Ruta | Función |
|---|---|
| index.html, styles.css, src/ui.mjs | UI modular con marca, animaciones e idiomas |
| src/session.mjs | Máquina de estados y autorización explícita de borrado opcional |
| src/adapter-host.mjs | Interfaz prevista con host nativo, sin comandos ni rutas arbitrarias |
| src/adapter-demo.mjs | Simulación, nunca toca archivos |
| src/removal-policy.mjs | Planificador puro: selección segura de registros relativos de un manifiesto |
| native-reference/ | Propuesta equivalente en Rust; sin acceso al sistema; ejecutar cargo test en una máquina con Rust |
| locales/ y src/messages.mjs | Cinco idiomas incluidos, claves sincronizadas |
| assets/ | Animaciones independientes, poster, icono, fuentes locales y licencias |
| tests/ | Pruebas de máquina de estados, política y flujo |
| docs/CONTRATO-HOST.md | Contrato para conectar a instalación/desinstalación real |
| docs/INTEGRACION.md | Relevo y plan para implementar junto con el kit anterior |
| docs/VALIDACION.md | Alcance y limitaciones de las pruebas |

## Antes de integrar
El repo vinculado **SeaTobias3434/Mochy-Desktop-upstream** usa Rust nativo (wgpu/winit), no Electron. Sus archivos README y native/Cargo.toml fueron revisados como referencia de arquitectura. No se modificó el repo, por elección del usuario. Hay que verificar el estado de tu proyecto de trabajo, el empaquetador y el manifiesto del instalador real, incluyendo la plataforma y el identificador del producto. El kit no contiene un ejecutable desinstalador ni un motor que borre archivos de la máquina.

En el host real cargar `index.html?mode=host` e inyectar `globalThis.mochyUninstallerBridge` según el contrato. Si no existe, falla de forma segura; jamás simula el éxito. El build distribuido debe excluir el adaptador demo.

La demo y el video son una simulación. La interfaz modular todavía requiere validación gráfica en el navegador/webview y el motor requiere pruebas en VM/sistema objetivo. Los catálogos son del desinstalador, no de la app entera.

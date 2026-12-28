# Mochy Desktop — Kit del instalador
**Estado:** preparado para integrar con el repositorio de Mochy Desktop. Aún no es un instalador ejecutable.

## Empezar aquí
1. Extrae este ZIP en una carpeta de trabajo independiente.
2. Abre `demo-aprobada.html` en un navegador. Es la maqueta interactiva anterior que Tobías confirmó que funciona; es autocontenida y no instala nada.
3. Para trabajar con el código organizado, abre una terminal en esta carpeta y ejecuta:
   ```sh
   python -m http.server 8765 --bind 127.0.0.1
   ```
   En Windows también suele estar disponible `py -m http.server 8765 --bind 127.0.0.1`. Visita `http://127.0.0.1:8765/`. La interfaz modular usa módulos ES y archivos locales; no se recomienda abrir index.html mediante file://.
4. Ejecuta las pruebas de lógica con Node.js 18 o posterior:
   ```sh
   node --test tests/*.test.mjs
   ```
   No hay dependencias npm obligatorias. El módulo demo no modifica archivos ni llama a servicios externos.

## Contenido
| Recurso | Para qué sirve |
|---|---|
| `demo-aprobada.html` | Demo anterior, autocontenida; referencia visual validada por el usuario. |
| `index.html`, `styles.css`, `src/ui.mjs` | UI modular (vanilla HTML/CSS/JS), adaptable a cualquier tecnología de escritorio. |
| `src/session.mjs` | Máquina de estados: inicio, idioma, configuración, progreso, éxito, cancelación y error. |
| `src/adapter-demo.mjs` | Simulación local explícita, sin instalación. |
| `src/adapter-host.mjs` | Adaptador para conectar con un proceso nativo real; falla de forma segura si no hay puente. |
| `src/locale.mjs` | Resolución y persistencia de preferencias de idioma independientes de la tecnología. |
| `locales/*.json`, `src/messages.mjs` | Catálogo completo de mensajes del instalador, en cinco idiomas. Se incluye la exportación JS de los JSON; deben mantenerse sincronizados. |
| `assets/mascot/` | Clips del personaje sin texto ni interfaz de instalación. Incluyen parpadeos, respiración y brazo derecho. Bucle para espera real. |
| `assets/fonts/` | Subconjuntos locales Inter/Noto Sans CJK KR y licencias. |
| `references/` | MP4 demostrativo multilingüe, cinco variantes y animación fuente del brazo derecho. |
| `tests/` | 20 pruebas unitarias de lógica y una prueba de navegación de UI con DOM simulado. |
| `docs/CONTRATO-HOST.md` | Especificación de la conexión entre UI y motor nativo. |
| `docs/PLAN-IMPLEMENTACION.md` | Orden de integración y criterios de aceptación para mañana. |
| `docs/ESTILO.md` | Dirección visual, assets y reglas de movimiento. |
| `docs/RELEVO-MANANA.md` | Mensaje listo para iniciar la próxima sesión con el proyecto. |

## Decisiones aprobadas
- Nombre: Mochy Desktop.
- Inglés predeterminado incluso si el SO está en otro idioma en una nueva ejecución del instalador.
- Opciones en su propio idioma: English (`en`), Português (Brasil) (`pt-BR`), Français (`fr`), 한국어 (`ko`), Español (Latinoamérica) (`es-419`).
- El cambio en la primera pantalla traduce todos los textos visibles del instalador.
- Una instalación nueva entrega su idioma al primer inicio de la app. Ajustes permite modificarlo sin reinstalar. Una actualización no sobrescribe una preferencia previa.
- La mascota no se regenera; la UI mantiene la estética oscura/monocromática de la versión refinada. Sus movimientos son leves; confeti solo cuando el motor confirma éxito.

## Qué está pendiente
- No se recibió el repositorio ni se conoce el framework/packager. La implementación nativa, el binario y la firma no se han generado.
- La interfaz modular es una base de integración, no reemplaza la app de música. El modo demo contiene un ejemplo de Ajustes, no la pantalla real.
- Hay que conectar el puente nativo, implementar el motor de instalación/uninstall/update y migrar el almacenamiento de idioma al sistema de ajustes existente de Mochy Desktop.
- Los mensajes del instalador están traducidos. Falta inventariar y traducir la UI completa de la aplicación. Revisar traducciones finales con hablantes y verificar el diseño en el sistema objetivo.
- 21 pruebas automatizadas pasadas (20 unitarias y 1 smoke test de UI con DOM simulado). La demo anterior fue probada por Tobías; la interfaz modular nueva requiere prueba visual en el navegador/webview y en sistemas reales.
- La ruta C:\Program Files\Mochy es un ejemplo de la demo. El host real define una ruta y alcance apropiados, sin asumir que el instalador deba ejecutarse con permisos de administrador.

## Separación entre demo y producción
`index.html` sin puente abre el modo demo. Para integración nativa, cargar `index.html?mode=host` y proporcionar `globalThis.mochyInstallerBridge` antes de ejecutar el módulo. Si el puente falta o no cumple el contrato, la UI presenta un error; **no simula una instalación exitosa**. La compilación distribuida debería incluir solo el adaptador nativo y bloquear el modo demo. No publicar ni presentar esta carpeta como instalador real.

Lee primero [CONTRATO-HOST](docs/CONTRATO-HOST.md) y [PLAN-IMPLEMENTACION](docs/PLAN-IMPLEMENTACION.md).

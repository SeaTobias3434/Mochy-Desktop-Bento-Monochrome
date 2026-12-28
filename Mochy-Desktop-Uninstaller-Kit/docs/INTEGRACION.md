# Integración junto al instalador anterior

## Revisión del contexto
- Repositorio visible de referencia: https://github.com/SeaTobias3434/Mochy-Desktop-upstream (README y native/Cargo.toml). Rust nativo, wgpu, winit; según README, descargas Windows/macOS/Linux de diferentes tipos. No se ha supuesto que el ZIP de diseño anterior ya esté implementado en ese repositorio.
- Prioridad sugerida: Windows (el instalador diseñado antes mostraba C:\Program Files), confirmar. En Linux usar mecanismos de paquete/gestor apropiados y en macOS el mecanismo del bundle/paquete; no implementar un borrador universal que ignore al gestor del sistema.
- El instalador debe crear registros/manifest de archivos propios (programa, accesos, identificación de producto y modo de instalación), y registrar un mecanismo de desinstalación apropiado para el SO. Sin eso, no realizar eliminación heurística de archivos.

## Orden de trabajo
1. Abrir el proyecto activo y el kit del instalador anterior. Identificar la implementación real del empaquetado, app-id, preferencias, rutas y proceso. Revisar propiedad y separación de caché/metadatos vs. descargas musicales.
2. Portar el diseño del desinstalador a la tecnología elegida para el instalador. Mantener paleta, proporciones y assets. La base modular HTML sirve de referencia; no requiere introducir un webview en la app Rust si el proyecto usa UI nativa. Los clips del personaje son recortes de video con fondo oscuro compuesto, no sprites transparentes.
3. Diseñar el mecanismo nativo de desinstalación como parte del mismo empaquetador. Integrar `src/session.mjs` o su equivalente nativo, conectando eventos reales. El planificador `src/removal-policy.mjs` está probado; `native-reference` es una traducción pura orientativa, sin ninguna eliminación física, aún no compilada en este entorno.
4. Instrumentar pruebas en una instalación aislada, con archivos propios controlados, música simulada, archivo ajeno dentro de la carpeta, enlaces/reparse points, permisos insuficientes, aplicación abierta, distintas cuentas, acceso denegado y archivos bloqueados.
5. Verificar que una reinstalación recupera preferencias/listas si no se eligió eliminarlas. Si se elige eliminar datos, la confirmación separada y el resultado real respetan la decisión; audio y archivos externos deben permanecer.
6. Probar los cinco idiomas, DPI, teclado, contraste, reducción de movimiento, y ausencia de falsas indicaciones de éxito/reinicio.

## Estética
Ventana de referencia 960×560, mismos tonos del instalador: #0B0C0F fondo, #161815 barra, #16171A campos, #333438 bordes, #E7E8E9 texto. Botón destructivo en rosa grisáceo #DFD0D0 sin saturación excesiva. Tres etapas, caja discreta que explica los archivos protegidos. La despedida no usa confeti ni celebra que alguien se vaya; la mascota sonríe con calidez. No se generan ni cambian sus proporciones. Movimiento reducido: poster y no autoplay.

## Texto para continuar en el proyecto
> Implementa el desinstalador de Mochy Desktop junto al kit del instalador adjunto anteriormente. Revisa primero el repositorio y el empaquetador real. Respeta la UI y animaciones de ambos kits, los cinco idiomas, el idioma guardado en Ajustes (capturado al abrir, sin selector propio) con fallback al inglés y la selección explícita de borrado de datos. Conserva música, archivos personales y preferencias por defecto. Registra el mecanismo correcto de desinstalación y usa un manifiesto de archivos propios: jamás borres carpetas de usuario de forma genérica. Une progreso/cancelación al host real, comprueba la retirada en una máquina aislada, usa un estado separado para reinicio requerido y devuelve un informe de pruebas. No distribuir binarios sin validación del motor real.

## Criterios de aceptación
- [ ] Se abre desde el mecanismo registrado del instalador y utiliza identificador/ubicación correctos.
- [ ] El idioma hereda la última preferencia guardada en Ajustes, sin selector; fallback al inglés si la preferencia falta o no es compatible. Permanece fijo tras eliminar datos.
- [ ] No hay borrado por defecto de datos de aplicación; requiere confirmación adicional.
- [ ] Nunca se borra música personal o descargada, archivos desconocidos ni datos de otro usuario.
- [ ] Progreso real; no 100% antes de confirmar. Cancelable solo durante preparación sin cambios.
- [ ] Errores y reinicio requerido no se presentan como éxito.
- [ ] El desinstalador no depende de la app instalada para seguir funcionando después de quitarla.
- [ ] Reinstalación conserva biblioteca/ajustes si se mantuvieron.
- [ ] Layout y animaciones correctos en los cinco idiomas y escalados típicos; sin confeti.

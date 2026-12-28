# Validación del kit
- 27/27 pruebas automatizadas pasadas: 26 de máquina de estados, locales, adaptadores y política de selección de archivos; 1 smoke test del HTML autocontenido con DOM simulado, comprobando que no exista selector y que cada ejecución herede el idioma.
- Se regeneró el video y se inspeccionó el flujo de opciones, la confirmación opcional de borrado, el retorno sin purgar, el progreso y la despedida. La comparativa de los cinco idiomas corresponde a renders de diseño, no a capturas del webview real.
- Se comprobaron la decodificación de los clips y el MP4.
- La demostración y las pruebas no ejecutan ningún motor destructivo ni borran archivos.
- La referencia de Rust es una propuesta pura sin E/S; contiene tests propios, pero Rust/cargo no estaban disponibles para compilarla en este entorno. Ejecutar cargo test en native-reference cuando se integre.
- La maqueta HTML se validó sintácticamente y con DOM simulado; queda comprobarla visualmente en el navegador/webview objetivo, el layout y las fuentes en DPI reales.
- Falta implementar/validar el motor nativo, registro de instalación, empaquetado y comportamiento real en Windows/macOS/Linux según el proyecto. El repo no fue modificado.

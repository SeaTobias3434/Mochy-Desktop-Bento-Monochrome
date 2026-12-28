# Contrato de integración con Mochy Desktop

## Límite de responsabilidades
El frontend no escribe archivos, no ejecuta comandos de terminal, no eleva privilegios, no descarga paquetes y no decide si la instalación ha concluido. El host nativo es responsable del motor de instalación y del estado real. Este contrato es deliberadamente independiente de Electron, Tauri, .NET, Qt, NSIS, WiX, Inno u otros; no se ha elegido ninguna tecnología sin ver el repositorio.

## Objeto del puente
Exponer el siguiente objeto antes de cargar `index.html?mode=host`. Es una **interfaz propuesta**, no una API del framework ya existente.

```ts
type Locale = 'en' | 'pt-BR' | 'fr' | 'ko' | 'es-419';
type Phase = 'prepare' | 'copy' | 'configure' | 'finalize';
type Request = {
  operationId: string;
  locale: Locale;
  installDir: string;
  desktopShortcut: boolean;
};
type Progress = {
  operationId: string;
  phase: Phase;
  percent: number | null; // null = indeterminado, no inventar porcentajes
  cancellable: boolean;
};
type Result =
  | { status:'success'; localeApplied:Locale; existingPreferencePreserved:boolean }
  | { status:'cancelled'; rolledBack:true }
  | { status:'failed'; code:'installError'|'rollbackFailed' };
interface MochyInstallerBridge {
  getDefaults(): Promise<{ installDir:string; desktopShortcut:boolean }>;
  onProgress(handler:(event:Progress)=>void): ()=>void; // suscripción síncrona + disposer
  startInstall(request:Request): Promise<Result>;
  cancelInstall(operationId:string): Promise<void>; // confirma solicitud, NO cancelación exitosa
  launchApp(): Promise<void>;
  closeInstaller(): Promise<void>;
}
```

El host valida de nuevo cada entrada, junto con el origen del paquete, los permisos y su integridad. El operationId correlaciona eventos, no concede permisos.

### Secuencia de instalación
1. `getDefaults` obtiene ruta real, alcance y defaults. Inglés no depende del locale del SO.
2. La UI permite elegir idioma, ruta y acceso directo. Al pulsar Instalar emite una sola solicitud.
3. El host prepara el paquete, verifica el destino y comienza la operación. Emite eventos de progreso reales. Usar fases significativas y `null` cuando no se pueda medir trabajo total.
4. Durante etapa crítica de commit debe emitir `cancellable:false`. El botón cancelar y cerrar quedarán inactivos.
5. Ante solicitud de cancelar, el motor cancela de forma ordenada, revierte cambios parciales cuando corresponda y solo devuelve `cancelled/rolledBack:true` tras confirmar que no quedaron cambios inconsistentes. Si falla la reversión, devuelve `failed/rollbackFailed` (no reintentar a ciegas).
6. El motor devuelve éxito únicamente cuando la operación está confirmada, incluidos los accesos seleccionados, registros requeridos, archivos y entrega de idioma. La UI reserva 100% y confeti para ese resultado.
7. Abrir Mochy solo es posible tras éxito. El host abre el binario instalado y comunica cualquier fallo. No enviar un comando arbitrario desde la UI.

### Cancelación y cierre
Una solicitud puede llegar tarde, tras entrar en commit. La resolución final del motor manda; si completó correctamente, mostrar éxito, no una cancelación inventada. Si la solicitud de cancelación falla, mostrar el mensaje de error y esperar el resultado real. Mantener operación única, correlación de eventos y no cerrar la ventana nativa accidentalmente mientras se escribe. El host debe interceptar también Alt+F4, barra de título nativa y cierre del proceso.

## Handoff de idioma entre instalador y app
Usar un campo de configuración estable (por ejemplo `locale`). La ubicación exacta debe ser la ya utilizada por la aplicación, no inventarse una segunda base de datos.

- **Instalación nueva:** el host deja un seed de idioma en el flujo inicial de configuración (p. ej. `initialLocale: "ko"`). Se debe aplicar antes de montar la primera pantalla, para evitar un destello en inglés.
- **Primer inicio del usuario real:** inicializar con `initializeAppLocale({readPreference, writePreference, readInstallerSeed, applyLocale})` de `src/locale.mjs`, adaptándolo al almacén existente. No escribir las preferencias personales usando el perfil de un administrador elevado en lugar del usuario final.
- **Actualización/reinstalación con preferencia válida previa:** conservar la preferencia del usuario. El seed no la sobrescribe aunque el instalador esté en otro idioma. Un valor desconocido de una versión futura se mantiene almacenado; usar fallback en ejecución sin destruirlo.
- **Ajustes:** `changeAppLocale(value,{writePreference,applyLocale})` sirve de referencia. Integrar el catálogo completo de la aplicación y unificada la preferencia. Luego de guardar, re-renderizar toda la interfaz (mensajes, menús, accesibilidad, formato regional si corresponde). Si falla guardar o aplicar, informar/revertir oportunamente según el almacenamiento real.
- La UI modular de demo muestra un ejemplo de Ajustes; no es una traducción completa del reproductor. En host real `launchApp()` abre la app existente.

## Mensajes técnicos
El catálogo contiene mensajes amigables en los cinco idiomas. Los errores nativos se mapean a códigos permitidos, sin mostrar trazas, nombres internos ni información sensible. Guardar diagnósticos técnicos según política de logs de la app. Si hay un error de conexión con el motor nativo, no sustituirlo con la simulación.

## Integración en la tecnología real
Primero inspeccionar manifiestos, scripts de build, target OS, distribución actual, autoactualizador, almacén de ajustes y permisos. Elegir / reutilizar el empaquetador compatible. Adaptar este contrato al IPC/puente nativo que ofrezca esa tecnología, con métodos permitidos explícitamente; no exponer acceso general a filesystem, shell, red o ejecución. Validar los parámetros también en el host. El ZIP no incluye binarios del motor ni dependencias preseleccionadas.

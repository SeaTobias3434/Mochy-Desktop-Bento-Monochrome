# Contrato de desinstalación nativa
El host es la autoridad sobre instalación registrada, propiedad de archivos y estado real. La UI no recibe ni acepta rutas de eliminación, no ejecuta shell ni elimina archivos. **No utilizar un rm -rf, rmdir recursivo ni borrado completo del directorio de datos personales.**

## Interfaz propuesta
```ts
type Locale = "en" | "pt-BR" | "fr" | "ko" | "es-419";
type Phase = "prepare" | "removeFiles" | "removeShortcuts" | "finalize";
type Request = {operationId:string; locale:Locale; removeAppData:boolean};
type Context = {installed:boolean; locale?:Locale; canPurge:boolean; appRunning:boolean};
type Progress = {operationId:string; phase:Phase; percent:number|null; cancellable:boolean; removalStarted?:boolean};
type Result =
  | {status:"success"; musicPreserved:true; dataOutcome:"kept"|"removed"}
  | {status:"rebootRequired"; musicPreserved:true; dataOutcome:"kept"|"removed"}
  | {status:"cancelled"; unchanged:true}
  | {status:"failed"; code:"error"|"running"|"dataIncomplete"; musicPreserved?:boolean; dataOutcome?:"kept"|"removed"|"partial"};
interface MochyUninstallerBridge {
  getContext(): Promise<Context>;
  onProgress(handler:(event:Progress)=>void): ()=>void;
  startUninstall(request:Request): Promise<Result>;
  cancelUninstall(operationId:string): Promise<void>;
  closeUninstaller(): Promise<void>;
}
```

## Registro y propiedad
El instalador debe crear el registro de producto, alcance por usuario/sistema, versión, ubicación fija y un manifiesto de archivos propios validado por el empaquetador. El desinstalador obtiene todo del registro fiable, **no del DOM, CLI arbitraria ni entorno manipulable**. Debe confirmar producto/identidad correcta y raíz; rechazar instalación no registrada, rutas raíz, entradas inseguras, enlaces simbólicos, junctions/reparse points y archivos cuyo propietario no se pueda comprobar. No atravesar enlaces ni borrar carpetas de usuario; validar la contención y seguridad de rutas de nuevo justo antes de cada operación. Proteger el motor frente a carreras y a cambios entre validación y uso. El planificador puro de este kit no sustituye esas comprobaciones nativas.

La lista de eliminación se construye con entradas de archivo exactas:
- `install`: archivos del paquete, ejecutables, recursos y uninstaller registrados.
- `shortcut`: accesos directos propios registrados, no toda la carpeta de Escritorio/Inicio. Resolver cada identificador a la ubicación oficial de ese usuario.
- `appData`: solo archivos concretos de preferencias, metadatos de biblioteca y caché no musical, identificados y verificados por el host. Nunca archivos musicales, audios descargados, medios externos, carpetas compartidas o entradas desconocidas.
- Eliminar directorios del programa solo si están vacíos, pertenecen al manifiesto y se comprueba de nuevo la ruta; no limpiar recursivamente. Si hay archivos desconocidos, dejarlos y comunicarlo.

**canPurge=false** si no se puede separar con seguridad datos de aplicación de los archivos musicales. La confirmación de la opción no amplía la autorización a archivos ajenos. En el host, confirmar el contexto y que el usuario está autorizado a purgar los datos de su propio perfil; no borres datos de otros usuarios. Si algún grupo no se pudo eliminar, devolver un fallo/resultado parcial, no éxito.

## Operación y cancelación
1. Comprobar que Mochy no está ejecutándose (incluyendo tray/servicios de integración que pertenezcan al producto). Si está abierto, pedir que se cierre de manera normal, sin matar procesos ajenos ni perder sesiones.
2. Prevalidar derechos, manifiesto, archivo/carpeta, alcance y posibilidad de eliminar. Mostrar preparación indeterminada si no es medible. Cancelar solo si no se empezó a eliminar ni hubo otros cambios persistentes.
3. Emitir `removalStarted:true,cancellable:false` antes de la primera operación irreversible. La UI bloquea cancelación y cierre. El host también debe bloquear Alt+F4 o cierre prematuro y manejar fallos.
4. Quitar archivos propios/accesos registrados. Si el ejecutable desinstalador está dentro de la instalación, ejecutar desde contexto temporal seguro o servirse del mecanismo de self-uninstall del empaquetador. No dejar residuos arbitrarios.
5. Limpiar la inscripción de producto cuando corresponda, verificar resultado de operaciones y no anunciar éxito anticipadamente. `100%` solo tras la resolución de éxito; si queda retirada pendiente por archivos bloqueados, informar `rebootRequired` (sin reinicio automático).
6. La cancelación antes de eliminar devuelve `cancelled, unchanged:true`; si llega demasiado tarde debe informar resultado real. Fallos parciales no vuelven a la pantalla de opciones con falso rollback.

## Datos y locale
Leer la última preferencia persistente de Ajustes de Mochy antes de iniciar la desinstalación y devolverla por getContext(). Capturarla una sola vez en memoria para toda esa ejecución, incluso si se elimina su archivo de preferencias. Si no hay preferencia soportada, usar inglés. No mostrar selector de idioma ni cambiar el idioma desde el desinstalador. El idioma solo se modifica en Ajustes de la aplicación antes de abrirlo; tampoco se escribe una nueva preferencia desde esta UI. Por defecto no borrar ninguna preferencia, metadato, historial ni caché. El host solo acepta `removeAppData:true` desde el flujo específico de confirmación y valida consentimiento en el contexto nativo. Los archivos de audio y bibliotecas externas se preservan independientemente de la opción.

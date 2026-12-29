<div align="center">
  <img src="../../../src/assets/app-icon.png" width="96" height="96" alt="Icono de Beluga, una ballena blanca">
  <h1>Beluga</h1>
  <p><strong>El autocompletado de un IDE en tu terminal habitual de Mac.</strong></p>
  <p>Escribe unas letras para buscar comandos, elegir ramas o completar rutas. Pulsa Tab para insertar la sugerencia y sigue editando a tu ritmo.</p>
  <p>
    <a href="https://github.com/SSBun/Beluga/actions/workflows/ci.yml"><img src="https://github.com/SSBun/Beluga/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
    <a href="https://github.com/SSBun/Beluga/releases/latest"><img src="https://img.shields.io/github/v/release/SSBun/Beluga" alt="GitHub Release"></a>
    <a href="https://github.com/SSBun/Beluga/releases/latest"><img src="https://img.shields.io/badge/platform-macOS-silver" alt="macOS"></a>
    <a href="../../../LICENSE.MIT"><img src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-green" alt="MIT / Apache-2.0"></a>
  </p>
  <p><a href="https://github.com/SSBun/Beluga/releases/latest"><strong>Descargar para macOS</strong></a> · <a href="#primeros-pasos">Primeros pasos</a> · <a href="#autocompletado-remoto">SSH</a> · <a href="#autocompletado-personalizado">Extensiones</a> · <a href="#cómo-contribuir">Guía de contribución</a></p>
  <p><a href="../../../README.md">English</a> · <a href="../zh-CN/README.md">简体中文</a> · <a href="../zh-TW/README.md">繁體中文</a> · <a href="../ja/README.md">日本語</a> · <a href="../ko/README.md">한국어</a> · <a href="../de/README.md">Deutsch</a> · <a href="../fr/README.md">Français</a> · <a href="README.md"><strong>Español</strong></a> · <a href="../pt-BR/README.md">Português (Brasil)</a> · <a href="../ru/README.md">Русский</a></p>
  <p><small>La aplicación y los README están disponibles en diez idiomas. Las guías detalladas están actualmente en chino simplificado.</small></p>
  <p><a href="https://raw.githubusercontent.com/SSBun/Beluga/main/docs/images/beluga-npm.mp4"><img src="../../images/beluga-npm.webp" width="896" alt="Beluga sugiere comandos de npm y muestra ejemplos de npm init y npm ci"></a></p>
  <p><a href="https://raw.githubusercontent.com/SSBun/Beluga/main/docs/images/beluga-npm.mp4">Ver la demostración del autocompletado de npm (11 segundos, 1080p)</a></p>
</div>

[Instalación](#primeros-pasos) · [Historial y fragmentos](#retoma-el-trabajo-donde-lo-dejaste) · [SSH](#autocompletado-remoto) · [Extensiones](#autocompletado-personalizado) · [Sincronización](#sincronización-entre-varios-mac) · [Estadísticas](#estadísticas-de-uso) · [Privacidad](#privacidad-permisos-y-actualizaciones) · [Solución de problemas](#comprueba-la-conexión-con-el-terminal)

## Encuentra un comando aunque solo recuerdes cómo empieza

Beluga es una aplicación que se instala en la barra de menús de macOS. Abre Zsh en **Terminal.app, iTerm2, Ghostty, Kaku o Rex** para ver sugerencias junto al cursor. Puedes seguir usando tu indicador de comandos, tus colores y la distribución habitual del terminal.

| ¿Qué quieres hacer? | Prueba lo siguiente |
| --- | --- |
| Buscar una opción que no recuerdas del todo | Escribe `git status --` y lee la descripción de cada opción al seleccionarla. |
| Volver a una rama | Escribe `git switch ` y elige una de las ramas locales del repositorio actual. |
| Ejecutar un script del proyecto | Escribe `pnpm run ` para ver los scripts del archivo `package.json` del proyecto. |
| Acceder a un directorio con muchos niveles | Escribe `cd `, selecciona cada directorio y pulsa Tab para completar la ruta paso a paso. |
| Recuperar un comando de la semana pasada | Pulsa `Ctrl+R` y filtra por proyecto, fecha o resultado de la ejecución. |
| Añadir autocompletado a una herramienta de tu equipo | Edita las reglas en «Extensiones» o importa un archivo JSON. |

> Esta guía describe el código fuente actual. Consulta [Releases](https://github.com/SSBun/Beluga/releases) para saber qué incluye cada descarga. La versión [v1.1.1](https://github.com/SSBun/Beluga/releases/tag/v1.1.1) usa el modo experimental ZLE si no hay un modo guardado. Puedes volver a PTY en los ajustes de integración del terminal. La versión [v1.1.0](https://github.com/SSBun/Beluga/releases/tag/v1.1.0) añade compatibilidad con Kaku y la opción Tab／Enter para confirmar autocompletados, además de historial inteligente, extensiones personalizadas, autocompletado experimental por SSH y sincronización entre dispositivos.

## Primeros pasos

En el menú Apple, abre «Acerca de este Mac» para identificar el chip. En la sección «Assets» de la [última versión](https://github.com/SSBun/Beluga/releases/latest), elige el ZIP correspondiente.

| Tu Mac | Sufijo del archivo |
| --- | --- |
| Chip de Apple (serie M) | `_aarch64.zip` |
| Procesador Intel | `_x86_64.zip` |

> **Antes de instalar**
>
> Esta versión lleva una firma ad hoc y aún no cuenta con la notarización de Apple. La primera vez que abras Beluga, macOS podría pedirte que autorices la aplicación manualmente en «Privacidad y seguridad». Al instalar la integración del terminal, Beluga hace una copia de seguridad de `~/.zshenv` si ya existe y después añade un bloque de configuración de inicio que gestiona la propia aplicación. El shell predeterminado se mantiene intacto.

1. Descomprime el ZIP, arrastra `Beluga.app` a «Aplicaciones» y abre la aplicación.
2. En «Integración de terminales», busca tu terminal y haz clic en «Instalar soporte».
3. Desde «Permisos», abre los ajustes de accesibilidad de macOS y autoriza la copia de Beluga que estás usando. Vuelve a «General» y comprueba que «Autocompletado» esté activado.
4. Abre una pestaña nueva de Zsh y escribe `git sta`. Selecciona `status` y pulsa Tab. Si en la línea de comandos aparece `git status`, ya puedes empezar.

<details>
<summary>¿No aparecen sugerencias o quieres desinstalar la integración del terminal?</summary>

Comprueba primero que Beluga esté en ejecución y que estés usando Zsh en un terminal compatible en la ventana actual. Si el panel desaparece tras una actualización, comprueba que la aplicación autorizada en «Accesibilidad» sea la que tienes instalada ahora.

Si instalaste la herramienta de línea de comandos desde «Integración de terminales», abre una pestaña nueva y ejecuta `beluga doctor` para comprobar el servicio, los scripts de inicio y los permisos. Cuando desinstalas la integración del último terminal, Beluga elimina el bloque de configuración que gestiona. Si has editado a mano los archivos de inicio, consulta antes las [instrucciones de recuperación](../../终端集成.md).

</details>

## Consulta la ayuda en la línea de comandos

Selecciona un comando para ver cómo se usa junto a la lista de sugerencias. Puedes activar o desactivar esta función en «General → Documentación de comandos». Si no conoces un parámetro, lee primero el extracto del manual local de `man`. Después, copia un comando de los [ejemplos de tldr-pages](../../内置命令示例.md) y adáptalo a tus necesidades. La documentación disponible depende del comando y de los manuales instalados en tu Mac.

La aplicación incluye ejemplos y las [especificaciones de autocompletado de Fig](../../内置补全规格.md) más habituales. Puedes consultar este contenido sin conexión desde el primer uso. Las sugerencias dinámicas pueden recurrir a herramientas locales que se conectan a la red.

### Sugerencias adaptadas a cada proyecto

Al escribir `git `, Beluga puede mostrar primero los comandos que ya has usado en el directorio actual. Si escribes `git add `, también verás sugerencias de archivos del directorio de trabajo. Al cambiar de proyecto, el panel de comandos consulta los archivos `package.json` y los archivos de bloqueo cercanos para mostrar los scripts de npm, pnpm o Yarn que correspondan.

En «General» puedes elegir entre Classic y Modern y cambiar en cualquier momento entre los diez idiomas de la interfaz. Si por un rato prefieres trabajar sin sugerencias, desactiva el autocompletado desde la barra de menús.

## Retoma el trabajo donde lo dejaste

### Historial inteligente y predicción del siguiente comando

¿Solo recuerdas que la semana pasada ejecutaste un comando de compilación y funcionó? Pulsa `Ctrl+R`, limita la búsqueda al «Proyecto actual» y selecciona «Últimos 7 días» y «Correcto». Pulsa `Ctrl+F` para añadir el comando seleccionado a favoritos o `Ctrl+T` para convertirlo en un fragmento.

Si sueles ejecutar `git commit` después de `git add`, Beluga puede predecir el siguiente paso a partir del historial local, el proyecto y el resultado del comando anterior. Al aceptar una predicción, Beluga solo inserta el comando. Puedes restablecer las predicciones por separado y conservar el historial de comandos.

### Panel de comandos y atajos de teclado

| Atajo predeterminado | Función en una sesión local de Zsh |
| --- | --- |
| `Ctrl+G` | Abre el panel de comandos para buscar en el historial, los favoritos, las predicciones, los scripts del proyecto, los fragmentos y las herramientas de línea de comandos registradas. |
| `F2` | Cambia la fuente de las sugerencias en el panel de comandos. |
| `Enter` / `Esc` | `Enter` inserta la opción seleccionada en el panel. `Esc` cierra el panel y restaura el texto y la posición original del cursor. |
| `Ctrl+R` | Abre la búsqueda en el historial. |
| `Ctrl+X` y luego `n` | Acepta la predicción del siguiente comando. |

En «Atajos de teclado» puedes grabar, desactivar o restablecer las combinaciones para abrir el panel, buscar en el historial y aceptar predicciones. Los cambios surten efecto al abrir una sesión nueva del terminal. Los atajos personalizados que ya tengas en Zsh tienen prioridad.

### Guarda comandos largos como fragmentos editables

En «Fragmentos de comandos», crea un fragmento con `glog` como palabra de activación y usa la siguiente línea como plantilla.

```text
git log --author="${1:nombre}" --since="${2:1 week ago}" --oneline${0}
```

Escribe `glog` en el terminal y acepta el fragmento para editar directamente el nombre del autor. Pulsa Tab para pasar al intervalo de tiempo y Mayús+Tab para volver atrás. `${0}` indica la posición final del cursor. Puedes importar y exportar fragmentos en formato JSON y limitar su uso a un proyecto y sus subdirectorios.

## Autocompletado remoto

Instala la herramienta de línea de comandos `beluga` desde «Integración de terminales» y abre una pestaña nueva. En «Autocompletado SSH», comprueba que el panel esté activado y conéctate a un equipo Linux de confianza.

```sh
beluga ssh user@host
```

Escribe `docker lo` y elige `logs` entre las sugerencias. Si quieres ver todos los contenedores, escribe `docker container ls --al` para consultar qué hace `--all`.

| `docker lo` | `docker container ls --al` |
| :---: | :---: |
| ![El autocompletado remoto sugiere load, login, logout y logs](../../images/docker.png) | ![El panel remoto muestra que --all permite listar todos los contenedores](../../images/nested2.png) |

**Función experimental**

Los comandos y las opciones proceden de las especificaciones incluidas en Beluga. Zsh busca los archivos y directorios en el equipo remoto. Las sugerencias estáticas pueden aparecer aunque la herramienta correspondiente no esté instalada en ese equipo. Por ahora solo se admite un nivel de conexión y el equipo remoto debe permitir el reenvío de sockets Unix por SSH. No hace falta un servicio permanente y `ssh` sigue funcionando como siempre. [Consulta los requisitos de conexión y el alcance de los permisos](../../终端集成.md#ssh-远程补全原型).

En una sesión remota, usa `Ctrl+N` y `Ctrl+P` para recorrer las sugerencias, Tab para insertar la selección y `Ctrl+G` para cerrar el panel. Los atajos que ya tengas en Zsh pueden afectar a estas combinaciones. Desactivar el autocompletado por SSH solo afecta a las conexiones nuevas.

## Autocompletado personalizado

### Define reglas con el editor visual o en JSON

Supongamos que tu equipo usa `mycli deploy --env` para elegir el entorno de despliegue. Guarda la siguiente regla en un archivo JSON. En «Extensiones», impórtala, revísala y actívala. Al escribir `mycli deploy --env pr`, verás `production` entre las sugerencias.

```json
{
  "name": "mycli",
  "subcommands": [{
    "name": "deploy",
    "options": [{
      "name": "--env",
      "suggestions": ["development", "staging", "production"]
    }]
  }]
}
```

Las reglas importadas están desactivadas de forma predeterminada. No pueden ejecutar scripts arbitrarios y necesitan un permiso aparte para listar el contenido de los directorios. También puedes partir de los [ejemplos de reglas de la comunidad](../../../extensions/README.md).

### Aprovecha las descripciones de parámetros de tus herramientas

- **Consulta la ayuda local.** En «Extensiones → Ayuda de programas de confianza», introduce la ruta absoluta del programa. Cuando solicitas la lectura o actualización de la ayuda, Beluga ejecuta el programa con `--help` y los permisos del usuario actual. Durante el autocompletado utiliza los resultados guardados. Añade solo programas de confianza.
- **Prepara un borrador de las reglas con IA.** Haz clic en el signo de interrogación de la página de extensiones y copia las instrucciones para generar reglas. Elimina los datos sensibles del texto de ayuda antes de compartirlo con el asistente que elijas. Después, revisa e importa el JSON generado. Beluga no envía estos datos automáticamente.
- **Usa las reglas por SSH.** De forma predeterminada, las reglas personalizadas no se comparten. Para que esta conexión pueda consultar las sugerencias estáticas globales de `mycli`, activa primero la regla global y ejecuta `beluga ssh --extension mycli user@host`. Las reglas del proyecto y los permisos de acceso a directorios locales quedan fuera de la conexión.

<p align="center"><img src="../../images/custom.png" width="360" alt="En una sesión SSH, Beluga sugiere production para el parámetro de entorno de mycli."></p>

## Sincronización entre varios Mac

En «Sincronización», selecciona una carpeta gestionada por tu servicio de almacenamiento en la nube. Crea el directorio de sincronización en el primer Mac y únete a él desde el segundo. El formato predeterminado está cifrado. Guarda la clave de recuperación por separado en un gestor de contraseñas. La aplicación de almacenamiento en la nube que ya usas se encarga de transferir los archivos.

- Puedes sincronizar el idioma de la interfaz, el estilo de autocompletado, la opción de mostrar la documentación y los atajos de teclado. Los fragmentos y las extensiones globales se seleccionan por separado.
- Puedes sincronizar de inmediato o configurar Beluga para que compruebe el directorio cada 30 segundos. Si surge un conflicto, elige la versión que quieras conservar.
- El historial de comandos, los ámbitos de proyecto y los permisos de las herramientas de línea de comandos de confianza se quedan en tu Mac. Usa JSON sin cifrar solo en directorios privados de confianza. Quien tenga permiso de lectura podrá ver el contenido y quien tenga permiso de escritura podrá modificarlo.

La sincronización está desactivada de forma predeterminada. La transferencia a través de la nube entre dos equipos Mac físicos aún no se ha verificado por completo. Haz una copia de seguridad antes del primer uso. [Consulta la guía de sincronización](../../多设备同步.md).

## Estadísticas de uso

¿Qué aceptaste más a menudo la semana pasada, comandos del historial o sugerencias de rutas? En «Estadísticas de uso», elige los últimos 7 días, los últimos 30 días o todo el periodo para ver cuántas sugerencias aceptaste, cuántos caracteres te ahorraste, cuántos días usaste Beluga y cómo se distribuyen las sugerencias por fuente. El cálculo del tiempo ahorrado supone una velocidad de escritura de 4 caracteres por segundo.

<p align="center"><img src="../../images/usage.png" width="580" alt="Evolución del uso del autocompletado por fecha y porcentaje de cada fuente"><br><sub>Pantalla de estadísticas de uso con datos de ejemplo.</sub></p>

## Privacidad, permisos y actualizaciones

| Tema | Cómo lo gestiona Beluga |
| --- | --- |
| Accesibilidad | Identifica el terminal activo y muestra el panel cerca del cursor. Si faltan permisos o no está claro qué ventana tiene el foco, las sugerencias y la inserción pueden verse limitadas. |
| Historial inteligente | Si activas el registro, los comandos ejecutados y los directorios de trabajo se guardan en tu Mac. Puedes ajustar el plazo de conservación, desactivar la ordenación basada en el historial o borrar los registros. Desactivar el registro no elimina automáticamente los datos anteriores. |
| Modo privado | Pausa el registro de comandos, las recomendaciones basadas en el historial y las estadísticas de uso. También oculta el historial existente. Al salir del modo privado manualmente o reiniciar la aplicación, se recuperan los ajustes anteriores. Zsh puede seguir registrando comandos por su cuenta. |
| Estadísticas de uso | Están activadas de forma predeterminada. Beluga solo guarda en tu Mac los totales de usos y caracteres por fecha y fuente, sin almacenar comandos ni rutas. Puedes pausar o borrar las estadísticas por separado. |
| Acceso a la red | Las herramientas que generan sugerencias dinámicas, SSH, la búsqueda de actualizaciones y el servicio de almacenamiento en la nube elegido pueden acceder a la red. La versión anterior v0.3.0 también se conecta para obtener las especificaciones de autocompletado que falten. |

Las actualizaciones automáticas están desactivadas de forma predeterminada. Si las activas, Beluga busca, descarga y verifica las actualizaciones en segundo plano y las instala cuando sales de la aplicación de la forma habitual. La próxima vez que abras Beluga manualmente, ya tendrás la nueva versión. También puedes buscar actualizaciones desde la barra de menús o en «Acerca de». [Más información sobre las actualizaciones automáticas](../../自动更新.md).

## Comprueba la conexión con el terminal

Al reiniciar Beluga, los procesos auxiliares de los terminales locales que admiten la reconexión intentan restablecerla. En «Desarrollador» puedes consultar las sesiones, los directorios de trabajo y el estado de ejecución. Si actualizas el programa auxiliar o la integración con el shell, abre una pestaña nueva. Las pestañas existentes no pasan a usar el nuevo programa automáticamente.

| Comando | Función |
| --- | --- |
| `beluga status` | Comprueba si el servicio local está disponible. |
| `beluga doctor` | Comprueba el programa auxiliar del terminal, la configuración de inicio y los permisos de accesibilidad. |
| `beluga doctor --fix` | Hace una copia de seguridad de los scripts generados que reconoce e intenta corregir las rutas antiguas de la aplicación. |

## Cómo contribuir

Para tu primera contribución, puedes crear una regla para una herramienta de línea de comandos que conozcas bien. Incluye un ejemplo de lo que escribes, las sugerencias esperadas y la versión de la herramienta para que otras personas puedan reproducir el caso. Si tienes problemas con el autocompletado, indica las versiones de macOS, del terminal y de Beluga en [GitHub Issues](https://github.com/SSBun/Beluga/issues). Antes de adjuntar capturas o registros, elimina los datos de cuentas, las claves, las rutas privadas y el historial de comandos.

### Ejecución desde el código fuente

Necesitas Node.js 22, pnpm 9.11.0, Rust 1.91 o posterior y las herramientas de línea de comandos de Xcode. La primera instalación de las dependencias requiere conexión a Internet.

```sh
git clone https://github.com/SSBun/Beluga.git
cd Beluga
pnpm install --frozen-lockfile
pnpm build
cargo build -p beluga --bin beluga-term
pnpm tauri dev
```

`pnpm dev` solo inicia el frontend. Para generar un paquete de la aplicación que puedas depurar en tu Mac, ejecuta `pnpm build:app`. Antes de enviar tus cambios, ejecuta `pnpm check` para comprobar los recursos de idioma y el código TypeScript.

[Índice de la documentación](../../README.md) · [Integración de terminales](../../终端集成.md) · [Actualizaciones automáticas](../../自动更新.md) · [Arquitectura y verificación](../../功能与验证.md)

## Agradecimientos y licencias

El motor de autocompletado de Beluga se basa en [Amazon Q Developer CLI v1.6.0](https://github.com/aws/amazon-q-developer-cli/tree/6d13844d6546a5c29e7e121450af1130eb189e7f). Agradecemos el trabajo de las comunidades de [Fig](https://github.com/withfig/autocomplete), [Alacritty](https://github.com/alacritty/alacritty), [Tauri](https://github.com/tauri-apps/tauri) y [tldr-pages](https://github.com/tldr-pages/tldr).

El código del proyecto se distribuye bajo la licencia [MIT](../../../LICENSE.MIT) o [Apache-2.0](../../../LICENSE.APACHE). Los componentes y recursos de terceros se rigen por [sus respectivas licencias](../../../public/licenses/). Los ejemplos de tldr-pages se distribuyen bajo [CC BY 4.0](../../../public/licenses/tldr.md). Las licencias del código no conceden derechos adicionales de redistribución ni de marca sobre la ilustración de la ballena blanca.

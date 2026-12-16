<div align="center">
  <img src="../../../src/assets/app-icon.png" width="112" height="112" alt="Beluga">
  <h1>Beluga</h1>
  <p><strong>Autocompletado contextual del terminal para macOS.</strong></p>
  <p>Consulta sugerencias de comandos, opciones, rutas e historial en un panel separado al usar zsh local.</p>
  <p>
    <a href="https://github.com/SSBun/Beluga/actions/workflows/ci.yml"><img src="https://github.com/SSBun/Beluga/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
    <a href="https://github.com/SSBun/Beluga/releases/latest"><img src="https://img.shields.io/github/v/release/SSBun/Beluga" alt="GitHub Release"></a>
    <a href="https://github.com/SSBun/Beluga/releases/latest"><img src="https://img.shields.io/badge/platform-macOS-silver" alt="macOS"></a>
    <a href="../../../LICENSE.MIT"><img src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-green" alt="MIT / Apache-2.0"></a>
  </p>
  <p><strong><a href="https://github.com/SSBun/Beluga/releases/latest">Descargar</a></strong> · <a href="../../终端集成.md">Guía del terminal</a> · <a href="https://github.com/SSBun/Beluga/issues">Informar de un problema</a></p>
  <p><a href="../../../README.md">English</a> · <a href="../zh-CN/README.md">简体中文</a> · <a href="../zh-TW/README.md">繁體中文</a> · <a href="../ja/README.md">日本語</a> · <a href="../ko/README.md">한국어</a> · <a href="../de/README.md">Deutsch</a> · <a href="../fr/README.md">Français</a> · <a href="README.md"><strong>Español</strong></a> · <a href="../pt-BR/README.md">Português (Brasil)</a> · <a href="../ru/README.md">Русский</a></p>
  <p><small>La aplicación y los README están disponibles en diez idiomas. Las guías detalladas están actualmente en chino simplificado.</small></p>
</div>

<p align="center">
  <img src="../../images/settings-general.png" width="1000" alt="Ajustes de Beluga 0.2.5: selección de idioma y controles de autocompletado">
</p>

*Ajustes reales de 0.2.5, capturados el 2026-12-10. Esta imagen no valida la inserción en el terminal ni una actualización A → B.*

## Descarga y primer uso

La [última versión](https://github.com/SSBun/Beluga/releases/latest), **0.3.0**, compilación macOS **8**, ofrece ZIP para `aarch64` (Apple Silicon) y `x86_64` (Intel). Extrae el ZIP y copia `Beluga.app` en Applications.

**Firma ad-hoc; sin notarización de Apple.** No hace falta un certificado de desarrollador Apple de pago. En el primer inicio, puede ser necesario permitir la aplicación en Ajustes del Sistema → Privacidad y seguridad. Tras una actualización, quizá debas volver a conceder Accesibilidad. La versión 0.2.0 no tiene clave ni endpoint de actualización: instala manualmente una versión nueva una vez.

1. Abre Beluga e instala el soporte de tu terminal desde las integraciones de terminales.
2. En la página de permisos, abre Accesibilidad de macOS y autoriza personalmente la aplicación actual. Usa Mostrar en Finder para localizarla si queda una entrada antigua.
3. Activa el autocompletado en General. Abre una pestaña o ventana nueva de zsh local e introduce un comando. Los shells existentes no se reconectan automáticamente.

La instalación crea una copia de seguridad de `~/.zshenv`, añade al principio un bloque administrado por Beluga y escribe scripts de inicio en el directorio de datos. No cambia el shell predeterminado. Al eliminar la última integración solo se retira ese bloque. La [guía del terminal](../../../docs/终端集成.md) explica la recuperación y la protección de ediciones manuales.

## Funciones

Encuentra los comandos que necesitas y escribe menos.

- **Descubre qué escribir a continuación**. Ve sugerencias de comandos y opciones mientras escribes.
- **Entiende antes de elegir**. Lee descripciones breves de comandos y opciones en el panel de sugerencias.
- **Evita escribir rutas enteras**. Elige los archivos y carpetas que coincidan en la lista de sugerencias.
- **Sigue con tu terminal habitual**. Usa zsh local en Terminal.app, iTerm2, Ghostty o Rex.
- **Ajústalo a tu gusto**. Elige Classic o Modern y uno de los diez idiomas de interfaz. Activa o desactiva el autocompletado desde la barra de menús.

[Descarga Beluga](https://github.com/SSBun/Beluga/releases/latest) y pruébalo en tu próxima sesión de terminal.

## Actualizaciones y comandos habituales

La búsqueda de actualizaciones en la barra de menús o Acerca de abre Tauri Updater. Las notas son texto sin formato. Las descargas permiten ver el progreso, cancelar y reintentar; tras verificar la firma, solo se instala al elegir reiniciar y actualizar. La búsqueda automática se realiza de forma predeterminada unos 30 segundos después del inicio y cada 24 horas, y se puede desactivar. No abre una ventana si no hay actualización o falla en segundo plano. Los errores de red o del manifiesto se notifican sin afirmar falsamente que la versión está al día.

El [manifiesto fijo](https://github.com/SSBun/Beluga/releases/latest/download/latest.json) y la clave pública guardada verifican el archivo y la versión firmada. Esta firma es independiente de la notarización de Apple. Reiniciar interrumpe el autocompletado; después abre una nueva sesión del terminal. Consulta [actualizaciones y publicaciones](../../../docs/自动更新.md).

Instala el comando `beluga` desde las integraciones y abre una nueva sesión zsh:

```sh
beluga status
beluga doctor
beluga doctor --fix
```

`status` comprueba el servicio local; `doctor`, el helper, el inicio del shell y Accesibilidad. `doctor --fix` respalda los scripts reconocidos como generados por la aplicación antes de reparar rutas antiguas; los demás problemas necesitan intervención manual. El comando se instala en `~/.local/bin/beluga` y ese directorio se añade al `PATH` de zsh. Devuelve 0 si todo va bien y 1 si hay un problema. La salida está en inglés; la redirección o `NO_COLOR` desactiva los colores.

| Datos locales | Ruta |
| --- | --- |
| Ajustes | `~/Library/Application Support/Beluga/settings.json` |
| Estado de ejecución | `~/Library/Application Support/Beluga/state.json` |
| Historial de comandos de la aplicación | `~/Library/Application Support/Beluga/history.sqlite` |
| Especificaciones de autocompletado | Incluidas en Beluga y actualizadas con la aplicación |

El identificador del bundle es `com.ssbun.beluga`; el helper del terminal es `beluga-term`.

## Alcance y verificación

Los ajustes y el historial de sesiones se guardan localmente. Las [especificaciones de Fig](../../../public/licenses/fig-autocomplete.txt) se cargan sin conexión desde el primer uso. Las sugerencias dinámicas pueden ejecutar herramientas locales que acceden a la red. Usa solo especificaciones personalizadas de confianza.

Beluga está en desarrollo activo. La integración nativa cubre macOS, zsh local y los cuatro terminales indicados. La versión mínima de macOS no se ha verificado de forma independiente. Rex solo cubre sesiones de la máquina que ejecuta Beluga. SSH, tmux, screen, otros shells, Linux y Windows quedan fuera de esta vía nativa. El chat de IA, el inicio de sesión de AWS, la telemetría y la antigua extensión InputMethodKit no se han migrado a esta aplicación.

La falta de permisos, el foco ambiguo, un comando en ejecución o una posición no disponible pueden limitar las sugerencias y la inserción. Estar instalado o conectado no demuestra que se hayan validado la posición, selección e inserción en todos los terminales.

La [CI de 0.2.5](https://github.com/SSBun/Beluga/actions/runs/48502918542) y la [publicación automática](https://github.com/SSBun/Beluga/actions/runs/48502926904) pasaron en ambas arquitecturas en su primer intento. Se comprobaron archivos públicos, sumas de verificación, firmas de actualización, versiones y arquitecturas de los bundles. También se abrió realmente la ventana de ajustes de 0.2.5 para la captura. La interacción completa de candidatos, instalación y reinicio A → B, conservación de ajustes y continuidad de Accesibilidad siguen sin verificarse. Estos cambios documentales no ejecutan pruebas unitarias ni la suite del proyecto. Consulta [evidencias funcionales](../../../docs/功能与验证.md), [verificación de terminales](../../../docs/终端集成.md) y [límites de publicación](../../../docs/自动更新.md).

## Compilación y contribución

Se necesitan macOS, Node.js 22, pnpm `9.11.0`, Rust `1.91` o posterior, Xcode Command Line Tools y red. Las compilaciones normales usan los iconos guardados; regenerarlos también requiere Xcode `actool` y el [procedimiento de marca](../../../assets/branding/README.md).

Desde la raíz del repositorio:

```sh
pnpm install --frozen-lockfile
pnpm build
cargo build -p beluga --bin beluga-term
pnpm tauri dev
```

`pnpm build` compila las dependencias del workspace y el frontend. Compila `beluga-term` antes del desarrollo nativo. `pnpm dev` solo inicia el frontend. Para empaquetar una aplicación debug local:

```sh
pnpm build:app
open target/debug/bundle/macos/Beluga.app
```

El helper se incluye en `Contents/Resources/bin/`. La firma local es ad-hoc por defecto; `BELUGA_SIGNING_IDENTITY` permite elegir un certificado personal existente, pero no notariza ni publica. `pnpm check` comprueba TypeScript; `pnpm build` no sustituye una compilación nativa ni la validación de interacciones. Los pushes de código ejecutan CI; las etiquetas nuevas publican tras comprobar versión y CHANGELOG.

Informa de problemas reproducibles en [GitHub Issues](https://github.com/SSBun/Beluga/issues), con versiones de la aplicación, macOS y terminal, estado de firma y permisos, pasos y resultados esperados y reales. Elimina rutas privadas, cuentas, claves e historial. Conserva los avisos de copyright originales al contribuir.

## Documentación y licencias

- [Índice documental](../../../docs/README.md): configuración, diagnóstico y desarrollo.
- [Integraciones de terminales](../../../docs/终端集成.md): conexión, recuperación y verificación.
- [Funciones y arquitectura](../../../docs/功能与验证.md): alcance y evidencias.
- [Actualizaciones](../../../docs/自动更新.md), [CHANGELOG](../../../CHANGELOG.md), [origen de la marca](../../../assets/branding/README.md).

El motor procede de [Amazon Q Developer CLI v1.6.0, commit 6d13844](https://github.com/aws/amazon-q-developer-cli/tree/6d13844d6546a5c29e7e121450af1130eb189e7f). Se conservan [MIT](../../../LICENSE.MIT), [Apache-2.0](../../../LICENSE.APACHE) y los avisos originales; cada componente sigue sus condiciones. `alacritty_terminal` conserva Apache-2.0. Beluga no usa la marca AWS. El dibujo de ballena aportado por el usuario no incluye una concesión independiente de redistribución o marca; las licencias del código no otorgan derechos adicionales sobre la marca. La [portada social](../../../assets/branding/social-preview.png) dispone de [SVG editable](../../../assets/branding/social-preview.svg).

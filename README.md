<p align="center">
  <img src="brand/brasa.svg" width="112" alt="Logo de Brasa">
</p>

<h1 align="center">Brasa</h1>

<p align="center">
  <b>La terminal cálida para Windows: rápida, gratis, sin cuenta y hecha para programar con tus agentes de IA.</b><br>
  Hecha por <a href="https://sifg.net">SifG22</a> · <a href="https://github.com/SifG22">github.com/SifG22</a>
</p>

<p align="center">
  <a href="https://github.com/SifG22-Team/brasa/releases/latest"><img src="https://img.shields.io/github/v/release/SifG22-Team/brasa?label=versi%C3%B3n&color=f97316&style=flat-square" alt="Última versión"></a>
  <img src="https://img.shields.io/badge/Windows%20%7C%20Linux-x64%20%7C%20ARM64-27272a?style=flat-square" alt="Windows y Linux x64 y ARM64">
  <a href="LICENSE-AGPL"><img src="https://img.shields.io/badge/licencia-AGPL--3.0%20%2F%20MIT-27272a?style=flat-square" alt="Licencia AGPL-3.0 / MIT"></a>
  <img src="https://img.shields.io/badge/telemetr%C3%ADa-0%25-16a34a?style=flat-square" alt="Cero telemetría">
</p>

<p align="center">
  <a href="https://github.com/SifG22-Team/brasa/releases/latest"><b>⬇ Descargar para Windows</b></a> ·
  <a href="#agentes-de-ia">Agentes de IA</a> ·
  <a href="#panel-agent-usage">Agent Usage</a> ·
  <a href="#funciones">Funciones</a> ·
  <a href="#atajos">Atajos</a> ·
  <a href="#preguntas-frecuentes">Preguntas</a> ·
  <a href="NOVEDADES.md">Novedades</a> ·
  <a href="#licencia-y-créditos">Licencia</a>
</p>

<p align="center">
  <img src="brand/capturas/terminal-blocks.png" width="900" alt="Brasa 0.5.0 con el rediseño oscuro, pestañas arriba, barra lateral de sesiones y bloques de comandos">
</p>

## Qué es Brasa

Brasa es una terminal moderna para Windows pensada para el día a día programando con IA. Cada
comando aparece como un **bloque** separado con su carpeta, su rama de git y su duración, dentro de
una interfaz limpia y sobria donde conviven tu terminal, tus agentes de IA y el preview de tu web.

- **100 % gratis, sin cuenta y sin telemetría.** Sin inicio de sesión, planes de pago, nube ni
  recogida de datos. Todo ocurre en tu PC, incluso sin conexión a internet.
- **Multi-agente de serie.** Lanza y supervisa **Claude Code**, **Codex**, **Antigravity (`agy`)**,
  **Grok Build (`grok`)**, **Gemini CLI**, **opencode** e **IA local (Ollama)** desde una sola
  ventana, en pestañas o en columnas lado a lado.
- **Rediseño sobrio (v0.5.0).** Fondo negro puro, pestañas planas arriba, barra lateral fija con
  buscador y filtros (*All / Waiting / Working*), y menús contextuales con iconos de color según la
  acción.
- **Panel Agent usage.** Consulta cuánto consumen tus agentes de IA (tokens, tareas, modelos, horas
  de trabajo y límites semanales de Claude Code y Codex) leído directamente desde tu ordenador.
- **Preview de tu web y Brasa Code.** Arranca y previsualiza proyectos web (Astro, Vite, Next.js…)
  dentro de la propia terminal, y abre archivos o carpetas directamente en
  [Brasa Code](https://github.com/SifG22/brasa-code).
- **15 temas propios y fondos a medida.** Los mismos 15 temas que en Brasa Code, más fondos con tu
  propia imagen recortable y guardable como diseños.
- **Hecha para Windows.** Nativa para **x64** y **ARM64 (Snapdragon)**, compatible con PowerShell,
  Git Bash y WSL, con instalador universal, restauración de pestañas y actualizaciones automáticas.

## Descarga e instalación

1. Descarga **[Brasa-Setup.exe](https://github.com/SifG22-Team/brasa/releases/latest/download/Brasa-Setup.exe)**.
   Sirve para cualquier PC con Windows: detecta automáticamente tu procesador (Intel/AMD o
   Snapdragon/ARM) y descarga siempre la última versión.
2. Ábrelo. Se instala solo para tu usuario, sin pedir permisos de administrador.
3. Busca **Brasa** en el menú Inicio.

Si prefieres el instalador completo sin descarga online, en
[Releases](https://github.com/SifG22-Team/brasa/releases/latest) están `Brasa-Setup-x64.exe` (Intel o
AMD) y `Brasa-Setup-arm64.exe` (Snapdragon / ARM).

Brasa descarga las actualizaciones en segundo plano y te pregunta antes de instalarlas (como Brasa
Code). Para ver todos los cambios de cada versión, consulta [NOVEDADES.md](NOVEDADES.md).

## Agentes de IA

### New session: elige agente, modelo y lanza varios a la vez

Desde **New session** en la barra lateral eliges la carpeta del proyecto, el agente (**Claude Code**,
**Codex**, **Antigravity** o **Grok Build**), el modelo, el nivel de esfuerzo y el modo de permisos.
Con **Side by side** puedes arrancar varios agentes a la vez con el mismo prompt para comparar
resultados en paralelo.

<p align="center">
  <img src="brand/capturas/new-session.png" width="880" alt="Pantalla New session de Brasa con selector de agente, modelo, esfuerzo y modo Side by side">
</p>

### Agentes al lado, en la misma pestaña

El botón de panel dividido de la barra superior te deja abrir **Claude Code**, **Codex**,
**Antigravity**, **Grok Build**, un terminal o una nueva sesión en una columna al lado de lo que ya
tienes abierto. Cada pestaña de agente muestra su logo a color y la carpeta, y la barra lateral
detecta el estado en vivo (*Working* / *Waiting* / terminado), incluyendo el progreso de Claude Code
y Antigravity (`agy`).

<p align="center">
  <img src="brand/capturas/side-by-side-menu.png" width="880" alt="Menú Open beside, in this tab para abrir Claude Code, Codex, Antigravity, Grok Build o Terminal al lado">
</p>

## Panel Agent usage

Pulsa el icono de **Brasita** en la barra superior (o busca *Agent Usage* en la paleta de comandos)
para ver toda la actividad de tus agentes de IA:

- **Límites del plan:** cuánto te queda esta semana en **Claude Code** y **Codex**, cuándo se
  reinician y la previsión al ritmo actual.
- **Tokens, tareas y tiempo:** tokens de entrada (con caché), tokens de salida, tareas, prompts y
  horas activas, ordenados por uso y con nombres legibles para todos los modelos.
- **100 % local y personalizable:** los datos se leen de tu propio PC (también detecta si los usas
  en Brasa, Brasa Code u otras apps) y con **Customize** puedes ocultar los agentes que no quieras
  ver.

<p align="center">
  <img src="brand/capturas/agent-usage.png" width="880" alt="Panel Agent usage de Brasa mostrando límites semanales de Claude Code y Codex, tokens y actividad">
</p>

## Funciones

### Bloques de comandos, menús con iconos de color y Fix with Claude

Cada comando y su salida forman un bloque independiente. Los comandos que fallan se marcan en rojo,
y encima del cuadro de entrada ves siempre la carpeta actual, la rama de git y los cambios
pendientes.

Haz clic derecho sobre cualquier bloque para abrir el menú contextual con iconos de color:

- **Fix with Claude** (o **Ask Claude** si el comando no falló): abre Claude Code en esa carpeta con
  el comando y su salida ya adjuntos para explicarte y arreglar el error.
- **Explain with Local AI** (o **Ask Local AI**): abre una pestaña con [Ollama](https://ollama.com)
  en tu propio PC, gratis, sin cuenta y sin internet. Si tienes varios modelos elige uno para código;
  si no tienes ninguno, usa `qwen2.5-coder:3b`.
- **Copiar, filtrar, buscar y dividir paneles** desde el mismo menú.

<p align="center">
  <img src="brand/capturas/context-menu.png" width="880" alt="Menú contextual con iconos de color sobre un bloque con error, mostrando Fix with Claude y Explain with Local AI">
</p>

### Preview de tu web, panel de código y Brasa Code

- **Preview integrado:** en proyectos de Astro, Vite, Next.js y similares, el botón *Preview* de la
  barra superior arranca el servidor de desarrollo en un panel inferior y muestra la web en vivo a
  la derecha, dentro de Brasa, con recarga rápida y opción de abrir en ventana aparte.
- **Panel de código para cambios grandes:** muestra archivos con hasta 25.000 líneas añadidas o
  20.000 borradas desplegados, con carga progresiva y expansión de líneas ocultas de 100 en 100.
- **Integración con [Brasa Code](https://www.sifg.net/productos/brasa):** si lo tienes instalado,
  las rutas que abres desde la terminal (como un error de compilación) se abren en Brasa Code en la
  línea exacta, y el botón de la barra superior abre ahí la carpeta actual.

### 15 temas propios y fondos con tu imagen

Brasa incluye los 15 temas de Brasa Code: **Brasa Dark** y **Light**, **Ash**, **Midnight**,
**Coal**, **Forest**, **Plum**, **Sand**, **Mist**, **Ocean**, **Aurora**, **Neon**, **Glacier**,
**Sakura** y **Matcha**.

Además, en **Settings → Appearance → Background** puedes elegir cualquier imagen de tu PC,
recortarla arrastrando el marco, ajustar su intensidad y guardar varios diseños asociados a su tema
para cambiar entre ellos con un clic.

<p align="center">
  <img src="brand/capturas/themes.png" width="880" alt="Selector de temas propios de Brasa mostrando Brasa Dark, Brasa Light y Brasa Ash">
</p>

## Ejemplos rápidos

### Crear una web con Astro y verla en Preview

```powershell
npm create astro@latest mi-web -- --template minimal --install --yes
cd mi-web
npm run dev        # o pulsa el botón Preview de la barra superior
npm run build      # genera la web en dist/
```

Con la web creada, pulsa **Ctrl+Shift+H** (o abre **New session**) y pídele a tu agente, por
ejemplo:

> Añade una página /blog con tres artículos de ejemplo en Markdown y un menú arriba.

Si `npm run build` falla, clic derecho en el bloque rojo → **Fix with Claude** o **Explain with
Local AI**.

### Otros proyectos web

```powershell
npm create vite@latest mi-app -- --template react-ts   # React + Vite
npx create-next-app@latest mi-next                      # Next.js
npx sv create mi-svelte                                 # SvelteKit
```

### Python

```powershell
python -m venv .venv
.venv\Scripts\Activate.ps1
pip install fastapi uvicorn
uvicorn main:app --reload
```

### Git sin salir de la terminal

```powershell
git status
git switch -c nueva-funcion
git commit -am "Primera versión"
```

La rama actual y el número de cambios se muestran siempre en la barra de entrada y en el panel de
código.

## Atajos

| Acción | Atajo |
| --- | --- |
| Abrir Claude Code en la carpeta actual | `Ctrl+Shift+H` |
| Paleta de comandos (temas, Agent Usage, Brasa Code, IA local…) | `Ctrl+Shift+P` |
| Abrir Ajustes | `Ctrl+,` |
| Nueva pestaña | `Ctrl+Shift+T` |
| Dividir el panel a la derecha / abajo | `Ctrl+Shift+D` / `Ctrl+Shift+E` |
| Buscar dentro de un bloque | `Ctrl+Shift+F` |
| Limpiar bloques | `Ctrl+Shift+K` |
| Copiar / pegar | `Ctrl+Shift+C` / `Ctrl+Shift+V` |

Todos los atajos se pueden personalizar en **Settings → Terminal → Keyboard shortcuts**.

## Preguntas frecuentes

**¿Necesito una cuenta o internet?**
No. Brasa no tiene cuentas, no tiene nube y la telemetría está apagada del todo. Por su cuenta solo
usa internet para comprobar actualizaciones en este repositorio y, si tienes GitHub CLI (`gh`) con
sesión iniciada en una carpeta con Git, para consultar tus pull requests. También se conectan a
internet los agentes en la nube que tú decidas usar (como Claude Code o Codex) y la IA local con
Ollama la primera vez para descargar el modelo; después funciona sin conexión.

**¿Cuánto cuesta?**
Nada. Brasa es 100 % gratis y software libre. Cada agente en la nube (Claude Code, Codex,
Antigravity, Grok Build…) usa tu propia cuenta o clave si decides instalarlo.

**¿Funciona en Linux o macOS?**
Sí: desde la v0.6.4 hay paquetes oficiales para **Windows** (`Brasa-Setup.exe`, x64 y ARM64) y
**Linux** (`.deb` y `.tar.gz`, x64 y ARM64) en
[Releases](https://github.com/SifG22-Team/brasa/releases/latest). El código fuente también compila
en macOS.

**¿Se pierden las pestañas si reinicio Windows?**
No. Desde la v0.4.0 Brasa guarda tu sesión al apagarse o reiniciarse Windows para restaurar tus
pestañas al volver a abrirlo.

**¿Dónde guarda sus datos?**
En `%APPDATA%\sifg\Brasa` y `%LOCALAPPDATA%\sifg\Brasa`.

## Compilar desde el código

```bash
cargo run --bin brasa
```

En Windows ARM64 también hacen falta `protoc` y `clang-cl` (LLVM): define
`CC_aarch64_pc_windows_msvc` con la ruta a `clang-cl.exe`. El instalador se genera con:

```powershell
powershell -File script\brasa\empaquetar.ps1 -Arch x64 -Instalador
```

(requiere Inno Setup 6). La guía técnica completa está en [AGENTS.md](AGENTS.md).

## Licencia y créditos

Brasa es un fork independiente y de código abierto basado en **Warp** (desarrollado originalmente
por **Denver Technologies, Inc.**), creado y mantenido por [SifG22](https://sifg.net). Brasa no
está afiliado ni respaldado por Warp ni por Denver Technologies, Inc.

Los avisos de copyright originales y los de las modificaciones de Brasa se conservan en
[LICENSE-AGPL](LICENSE-AGPL) y [LICENSE-MIT](LICENSE-MIT):

- El framework de interfaz (crates `brasaui_core` y `brasaui`) se distribuye bajo licencia
  [MIT](LICENSE-MIT).
- El resto del código fuente y la aplicación completa se distribuyen bajo licencia
  [GNU AGPL v3.0](LICENSE-AGPL) (`AGPL-3.0-only`).

Las modificaciones y añadidos de Brasa son `© 2026 SifG22` y se publican bajo las mismas licencias.
De acuerdo con la AGPL v3, el código fuente completo correspondiente de Brasa está siempre disponible
en este repositorio. Las marcas, nombres comerciales e identidad visual propios (**Brasa**,
**Brasita** y **SifG22**, incluidos los archivos en `brand/`) son propiedad de SifG22 y no se ceden
derechos de marca bajo la licencia de software (AGPL v3, sección 7(e)).

Brasa también se apoya en numerosos proyectos libres, entre ellos
[Warp](https://github.com/warpdotdev/Warp), [Alacritty](https://github.com/alacritty/alacritty),
[Tokio](https://github.com/tokio-rs/tokio), [Hyper](https://github.com/hyperium/hyper),
[FontKit](https://github.com/servo/font-kit) y [NuShell](https://github.com/nushell/nushell).

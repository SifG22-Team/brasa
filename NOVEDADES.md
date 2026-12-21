# Novedades de Brasa

## 0.6.4

- **Lanzamiento oficial en Linux (x64 y ARM64)**: nuevos paquetes `.deb` (Debian, Ubuntu, Mint, Pop!_OS…) y `.tar.gz` portables para cualquier distribución Linux en GitHub Releases.
- **Menú de bloques sin opciones de cuenta**: eliminadas **Share… / Share block…** y **Share session…** del clic derecho de bloques, ya que pedían crear una cuenta inexistente.
- **What's new arreglado y limpieza de ajustes**: **What's new** en el menú abre ahora la página de versiones en GitHub, y se ha retirado el ajuste obsoleto *Show changelog toast after updates* de Ajustes.
- **Conflicto de Ctrl+Mayús+B resuelto**: `Ctrl+Mayús+B` queda asignado en exclusiva a mostrar y ocultar la barra lateral, incluso cuando hay un bloque seleccionado.
- **Enlaces unificados en `SifG22-Team/brasa`**: actualizados todos los enlaces internos y del README (incluido el enlace a `SifG22/brasa-code` y las consultas de pull requests con GitHub CLI).

## 0.6.3

- **Un único aviso de actualización nativo dentro de Brasa**: eliminado el diálogo duplicado y borroso de Windows; ahora las actualizaciones llegan en un solo modal integrado con tu tema, tu color de acento, Brasita y las notas completas con scroll (sin cortarse a mitad de frase).
- **Buscar e instalar actualizaciones manualmente**: nuevo botón *Check for updates* (e *Install & restart* cuando está lista) en *Settings → About*, en el menú de Brasa arriba a la derecha, en la paleta de comandos y como pastilla *Update* en la barra superior.

## 0.6.2

- **Fondos con imagen y transparencia en New session, Agent usage y Preview**: eliminados los fondos negros opacos que tapaban tu imagen de fondo y la transparencia de la ventana en *New session*, *Agent usage* y *Preview*.
- **Iconos correctos en la barra lateral**: *New session*, *Agent usage* y *Preview* muestran ahora su propio icono en la barra lateral izquierda en lugar del icono genérico de archivo.
- **Colores de acento en temas personalizados**: el resaltado suave de *Agent usage* y el punto del chip *Theme* respetan ahora el acento real de cualquier tema activo (incluidos los temas en memoria).

## 0.6.1

- **Brasita recolorable arreglada**: eliminada la marca BOM de los SVG de Brasita para que se muestre siempre en su nuevo color (azul, cian, verde, morado, rosa, rojo o dorado) en *Ajustes*, *Agent usage* y la barra superior.
- **Brasita a color en la barra superior**: nuevo ajuste *Colored Brasita in toolbar* en *Settings → Appearance → Accent color* para ver a Brasita a todo color con tu acento elegido en la barra superior (o dejarla monocroma si prefieres).
- **Chip "Theme" corregido**: el punto del chip *Theme* muestra siempre el acento real del tema activo aunque tengas otro color seleccionado.
- **Actualizaciones directas desde SifG22-Team**: el actualizador y los instaladores apuntan directamente a `SifG22-Team/brasa`.

## 0.6.0

- **Color de acento y Brasita a tu gusto**: en *Settings → Appearance → Accent color* puedes cambiar el color de acento de Brasa (Theme, Brasa, Blue, Cyan, Green, Purple, Pink, Red y Gold) y recolorear al instante toda la interfaz, el panel *Agent usage* y la mascota Brasita.
- **Contraste corregido en menús contextuales**: al pasar el ratón sobre una opción del menú (como *Close tab*), el icono adopta el mismo color de contraste que el texto para verse siempre con claridad sobre cualquier acento.
- **Sin pantallas de inicio de sesión ni opciones de cuenta**: desaparece la pestaña *Agent conversations* que pedía iniciar sesión, el aviso de sesión caducada y las entradas de cuenta/nube en la paleta de comandos.

## 0.5.0

- **Rediseño más sobrio**: un único fondo negro, una sola familia de grises, pestañas planas arriba y líneas finas bien unidas, sin colores de acento en los bordes de la interfaz.
- **Menús con iconos de color**: todos los menús contextuales llevan icono, con un color según la acción (crear, copiar, renombrar, compartir, cerrar...).
- **Cambios grandes en el panel de código**: los archivos con hasta 25.000 líneas añadidas o 20.000 borradas se muestran desplegados, con el aviso *Loading file...* mientras cargan, y las líneas ocultas se despliegan de 100 en 100.
- **Brasa Drive oculto**: ya no aparece en el panel de herramientas, la paleta de comandos, la búsqueda ni los ajustes.

## 0.4.2

- **Aviso de sesión en Claude Code sin salirse de la tarjeta**: el mensaje cuando caduca la sesión de Claude Code ahora hace salto de línea dentro de su tarjeta en *Agent usage* sin invadir la tarjeta de Codex.
- **Agentes ordenados por uso**: la lista de agentes en *Agent usage* se ordena por tokens consumidos (de mayor a menor), así que los agentes con más uso aparecen primero.
- **Nombres legibles para todos los modelos**: los modelos de Google, OpenAI, xAI y el resto se muestran con espacios y mayúsculas (por ejemplo, `Gemini 4 Neon`, `GPT 6.2 Astra`, `Grok Code Fast 1`) en lugar del identificador con guiones.

## 0.4.1

- **Modelos de Google agrupados en Agent usage**: los distintos niveles de razonamiento de un mismo modelo (`gemini-4-neon-high`, `gemini-4-neon-medium`, etc.) se agrupan ahora como un único modelo (`gemini-4-neon`).
- **Estado de Antigravity (`agy`) en la barra lateral**: al ejecutar `agy` en el terminal, Brasa detecta su progreso (OSC 9;4) y muestra igual que en Claude Code si está trabajando, en espera o terminado, incluyendo los filtros *Working* y *Waiting*.
- **Ancho fijo del panel lateral en Windows**: el ancho que eliges para la barra lateral izquierda ya no se resetea ni se mueve al cambiar de aplicación, minimizar o cambiar de escritorio virtual en Windows.

## 0.4.0

- **Preview de tu web**: en un proyecto de Astro, Vite, Next y similares, el botón *Preview* de la barra superior arranca el servidor de desarrollo en un panel debajo y, cuando responde, muestra la página en un panel a la derecha, dentro de Brasa. Desde su cabecera puedes recargarla o abrirla en una ventana aparte.
- **Agentes al lado, en la misma pestaña**: el botón nuevo de la barra superior abre Claude Code, Codex, Antigravity, Grok Build, un terminal o New session en una columna al lado de lo que tienes. En New session, *Side by side* arranca varios agentes a la vez con el mismo prompt.
- **Fondos con tu imagen**: en *Settings > Appearance > Background* eliges cualquier imagen, la recortas arrastrando el marco y ajustando su tamaño, y la guardas como diseño. Puedes tener varios diseños, cada uno con su intensidad y el tema con el que lo hiciste, y cambiar entre ellos con un clic. Brasa lo recuerda al volver a abrirlo.
- **Ajustes rediseñados**: barra lateral con iconos y grupos, y cada sección en su propia tarjeta.
- Brasa recuerda el ancho del panel lateral al cambiar de pestaña y al volver a abrirlo.
- Si Windows se apaga o reinicia con Brasa abierto, Brasa ya no pierde las pestañas que tenías.

## 0.3.0

- **New session con agentes**: elige carpeta, agente (Claude, Codex, Antigravity o Grok), modelo, esfuerzo y acceso total, y escribe qué construir.
- Las pestañas de agentes llevan su logo a color y el nombre de la carpeta.
- **Pestañas arriba** sin perder el panel lateral, desde los ajustes del panel o la paleta.
- El consumo del panel lateral empieza cerrado y recuerda cómo lo dejas.
- **Actualizaciones como Brasa Code**: se descargan solas y luego Brasa pregunta si instalar.
- Arreglado el menú de New session que se cortaba abajo, y Antigravity lleva su logo en Agent usage.

## 0.2.2

- **Agent usage más claro**: los agentes, modelos y sitios con muy poco uso ponen *<1%* en vez de *0%*, y Google lleva la estrella de Gemini.
- El título de *Where they run* ya no se monta con su explicación, que ahora va debajo.
- Grok Build cuenta el tiempo que trabaja desde que le escribes, no solo cuándo termina.
- "1 task" y "1 prompt" en singular, y los modelos que solo usan los subagentes ya no ponen "0 tasks".

## 0.2.1

- **Antigravity y Grok Build en Agent usage**: el panel cuenta también los tokens, tareas, modelos y tiempo de la CLI de Antigravity (`agy`) y de Grok Build (`grok`), y si los usas dentro de Brasa.
- **Oculta los agentes que no quieras ver**: el botón *Customize* del panel deja elegir qué agentes aparecen. Los ocultos desaparecen de todos los números, gráficas y tarjetas de límites, y Brasa lo recuerda (`agents.usage.hidden_agents` en los ajustes).

## 0.2.0

- **Panel Agent usage**: el botón de Brasita de la barra superior (o *Agent Usage* en la paleta de comandos) muestra cuántos tokens gastan tus agentes de IA (Claude Code, Codex, Gemini CLI, opencode y la IA local), cuándo trabajan, con qué modelos y dónde: en Brasa, en Brasa Code o en otras apps. Todo se lee de tu PC.
- **Límites del plan**: cuánto te queda esta semana de Codex y, si lo activas, de Claude, con la previsión de cómo acabarás la semana a tu ritmo. Para Claude, Brasa pregunta a Anthropic con tu sesión de Claude Code, igual que `/usage`.
- **Telemetría apagada del todo**: Brasa ya no registra ni prepara ningún dato de uso ni de fallos.
- **Menos trabajo en segundo plano**: fuera el buscador de actualizaciones heredado, que consultaba cada 10 minutos un servidor que no existe, y otras tareas que dependían de servidores que Brasa no tiene. Brasa se sigue actualizando con su propio sistema.
- **Scroll más suave en Windows**: cada paso de la rueda del ratón desplaza la mitad en los ajustes, las listas y los paneles.

## 0.1.1

- **Actualizaciones sin errores**: al actualizar desde Brasa, el instalador cierra Brasa, se instala y lo vuelve a abrir solo. Antes podía fallar porque Brasa seguía abierto.
- Al terminar de instalar, Windows refresca los iconos, así que el escritorio ya no se queda con el logo antiguo.

## 0.1.0

- **Logo nuevo**: Brasita, la mascota de Brasa Code, hace de cursor junto al `>` del prompt.
- **Instalador universal**: `Brasa-Setup.exe` elige solo la versión de tu PC (x64 o ARM64) y descarga siempre la última.
- **IA local**: clic derecho en un bloque → *Explain with Local AI*. Ollama te explica el error en tu PC, sin cuenta ni internet. También se puede abrir un chat con la IA local desde la paleta de comandos.
- **Conexión con Brasa Code**: si lo tienes instalado, los archivos que abres desde la terminal se abren en Brasa Code en la línea exacta, y un botón de la barra superior abre ahí la carpeta actual. Si no lo tienes, el botón te lleva a descargarlo.
- **13 temas nuevos**, los mismos que en Brasa Code: Ash, Midnight, Coal, Forest, Plum, Sand, Mist, Ocean, Aurora, Neon, Glacier, Sakura y Matcha.
- El instalador ya no muestra la página de licencia (la licencia sigue en la carpeta del programa), y los datos del programa y del instalador ya solo nombran a SifG22.
- Ctrl+Enter vuelve a enviar la instrucción a Claude Code (y a otros agentes de terminal) aunque no tengas activada la opción de enviar con Ctrl+Enter.
- Brasa ya es independiente: sin servidores, enlaces ni nombres heredados. Todas las dependencias externas están ahora dentro del propio repositorio.
- Como los nombres internos han cambiado, Brasa empieza con la configuración por defecto.

## 0.0.4

Limpieza de enlaces y opciones heredadas: /feedback abre las incidencias de Brasa y desaparecen la comunidad de Slack, la documentación externa, el registro, los planes y las invitaciones.

## 0.0.3

Corrección de errores y mejoras en los textos de la interfaz.

## 0.0.2

Correcciones en la publicación de versiones.

## 0.0.1

Primera versión de Brasa: sin cuenta ni conexión a servidores, temas Brasa Dark y Brasa Light, botón y atajo (Ctrl+Mayús+H) para abrir Claude Code en la carpeta actual, "Fix with Claude" en los comandos que fallan y actualizaciones automáticas.

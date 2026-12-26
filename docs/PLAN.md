# Plan de Crawlroad

Escrito el 23-12-2026. Lo mantiene la sesión de control; las sesiones de
programación y de diseño lo leen, no lo cambian.

## 1. Qué es y para quién

Un rastreador SEO de código abierto: recorre una web como lo haría un
buscador y dice qué hay que arreglar.

Está pensado para quien hace SEO técnico a diario y hoy paga una licencia
o se apaña con herramientas a medias: consultores, agencias con muchas
webs de clientes y desarrolladores que quieren vigilar el SEO en cada
despliegue.

## 2. Dónde estamos

Versión 0.1.0 en desarrollo, con el código en
https://github.com/IvanChesa/crawlroad. Todavía no hay ninguna versión
publicada para descargar.

- Línea de comandos: rastrea, obedece el robots.txt, lee sitemaps, anota
  redirecciones salto a salto.
- 38 comprobaciones en tres niveles (errores, avisos, notas).
- Resumen en pantalla y, con `--output`, informe HTML, CSV y JSON.
- `--fail-on` para integración continua.
- Todo lo que se lee, en inglés o en español (`--lang es`).
- 83 pruebas; CI en Linux, Windows y macOS.

Lo que no hace está en la tabla de la sección 6.

Estado a 26-12-2026:

- **Fase 2, fusionada** (pull request 1). La CI compila los cinco
  ejecutables y los prueba ya empaquetados. Falta lo que pide el «sí» de
  Iván: la primera etiqueta (`v0.1.0`), que estrena el paso que crea la
  versión en GitHub, y publicar en crates.io. Los pasos están en
  `docs/RELEASING.md`.
- **Bloque 1.1, fusionado** (pull request 2): la maqueta aceptada por
  Iván, con la tipografía Barlow incrustada (90,7 KB por informe).
- **Bloque 1.2, fusionado** (pull request 3): las 38 explicaciones en
  inglés y `crawlroad explain`.
- **Bucles de redirección, arreglado** (pull request 4): los que no tenían
  una redirección de entrada no salían como `redirect-loop`.
- **Nombre de marca: Crawlroad**, elegido por Iván el 23-12-2026.
  **Bloque 1.5, fusionado** (pull request 6) el 26-12-2026, y el
  repositorio de GitHub renombrado: la dirección antigua redirige.
- **Bloque 1.3, fusionado** (pull request 5): `--output` escribe
  `report.html`, y `crawl.json` lleva la hora de inicio, los ajustes, el
  comando y los datos de cada hallazgo.
- **Bloque 1.4, fusionado** (pull request 7) el 26-12-2026: el informe, el
  resumen y las explicaciones en español. Con él termina la fase 1. Sin
  probar todavía: lector de pantalla real, Firefox y Safari.
- **Siguiente:** publicar la 0.1.0, que espera el «sí» de Iván. Después, el
  bloque 3.0, que va solo.

## 3. El terreno

Datos de GitHub y crates.io del 23-12-2026.

| Herramienta | Qué es | Dato |
|---|---|---|
| Screaming Frog SEO Spider | El estándar del sector. De pago, cerrado, de escritorio. Versión gratuita limitada a 500 URL. | Su web rechaza las lecturas automáticas; lo que se dice aquí de ella es conocimiento general, sin comprobar hoy. |
| LibreCrawl | Alternativa abierta en Python, con interfaz web local. | 1184 estrellas, activo. |
| SiteOne Crawler | Rastreador y analizador en Rust (reescrito desde PHP). Línea de comandos, informe HTML, puerta de calidad para CI, copia sin conexión, conversión a Markdown. Orientado a desarrollo y operaciones. | 1061 estrellas. |
| SEOnaut | Auditor SEO abierto en Go, como aplicación web con servidor y base de datos. | 897 estrellas. |
| `site-audit`, `sitecheck` | Dos auditores de línea de comandos en Rust, de noviembre de 2026. | Menos de 100 descargas cada uno. |

Lo que esto significa: **«un rastreador en Rust con informe HTML» ya
existe** (SiteOne). Repetirlo no aporta nada. Tampoco tiene sentido
competir en número de funciones con Screaming Frog desde el primer día.

## 4. La apuesta

Ser la herramienta abierta **para el trabajo de una agencia SEO**, que es
justo lo que las alternativas abiertas cubren peor:

1. **Profundidad SEO, no generalista.** Indexabilidad, canonicals,
   hreflang, datos estructurados, enlazado interno. SiteOne mira también
   seguridad, rendimiento y accesibilidad; aquí se hace una cosa y bien.
2. **Comparar rastreos.** Qué ha cambiado desde la semana pasada: qué se
   rompió, qué se arregló. Es lo que una agencia necesita con cada
   cliente y lo que menos resuelven las herramientas abiertas.
3. **Informes que se pueden entregar.** Un informe bien diseñado, con la
   explicación de cada problema y cómo arreglarlo, que un cliente entiende.
4. **Inglés y español.** Explicaciones e informes en los dos idiomas.
   Ninguna alternativa abierta lo ofrece en español.
5. **Un solo ejecutable.** Sin Python, sin Java, sin servidor ni base de
   datos que instalar. También la interfaz gráfica.

Lo que **no** va a ser:

- Una copia de Screaming Frog. Mismas necesidades, diseño y código propios.
- Una herramienta para saltarse bloqueos: nada de CAPTCHA, huellas falsas
  ni rotación de IP.
- Un servicio en la nube con cuentas.
- Un auditor de todo (seguridad, accesibilidad, rendimiento a fondo).

## 5. Principios

- **Se ejecuta en el PC de quien lo usa.** El rastreo, los datos y los
  informes se quedan en su equipo: sin servidor nuestro, sin cuentas y sin
  telemetría. La interfaz de la fase 5 también corre en local. Solo se
  conecta a la web que se rastrea y, en la fase 7, a Google si el usuario
  lo activa con su propia clave. Decidido por Iván el 23-12-2026.
- **Educado por defecto.** Obedece el robots.txt, se identifica, no
  satura servidores.
- **Lo que se ve es lo que hay.** Cada dato del informe se puede comprobar
  a mano; nada de puntuaciones mágicas.
- **Cada problema dice qué hacer.** Una regla sin explicación ni arreglo
  no está terminada.
- **Formatos estables.** Códigos de regla, columnas de los CSV y códigos
  de salida son una interfaz pública: se cambian avisando.
- **Diseño con idea propia.** Nada de plantilla genérica.
- **Compila sin compilador de C.** Dependencias en Rust puro siempre que
  se pueda.

## 6. Fases

| Fase | Versión | Qué aporta | Sesiones | Depende de |
|---|---|---|---|---|
| 0. Núcleo | 0.1 | Rastreo, 38 comprobaciones, CSV y JSON | hecha | — |
| 1. Informe | 0.2 | Informe HTML entregable, explicaciones, español | 1 de diseño, 3 de programación | 0 |
| 2. Instalable | 0.2.x | Ejecutables descargables, crates.io, informe de ejemplo en línea | hecha, salvo etiquetar, crates.io y el informe de ejemplo | 0 (en paralelo con la 1) |
| 3. Profundidad SEO | 0.3 | hreflang, datos estructurados, recursos, enlazado, duplicados, modos de rastreo | 8 de programación | 1 |
| 4. Comparar | 0.4 | Guardar rastreos y ver qué ha cambiado | 2 de programación, 1 de diseño | 3.0 |
| 5. Interfaz | 0.5 | Aplicación local en el navegador, dentro del ejecutable | 2 de diseño, 4 de programación | 4 |
| 6. JavaScript | 0.6 | Rastrear webs que se pintan con JavaScript | 2 de programación | 3.0 |
| 7. Datos de Google | 0.7 | PageSpeed, Search Console | 2 de programación | 3.0 |
| 8. Webs grandes | 0.8 | Un millón de URL sin agotar la memoria | 2 de programación | 4 |
| 1.0 | 1.0 | Formatos congelados y documentación completa | 1 | todas |

Las fases 6, 7 y 8 no dependen entre sí: el orden se decide al llegar,
según lo que pida quien lo use.

### Fase 1. Informe (0.2)

Objetivo: que `--output` deje un `report.html` que se pueda enviar a un
cliente tal cual.

- **1.1 Diseño.** Maqueta con datos reales (el rastreo de ivanchesa.com y
  una web de prueba con problemas). Iván elige antes de programar.
  Punto de partida ya trabajado en la sesión de control:
  - Pieza central: un «mapa de profundidad» de la web. Una celda por URL,
    en filas según los clics desde el inicio; las páginas sanas quedan en
    segundo plano y los problemas destacan.
  - Debajo: qué arreglar (por gravedad), todas las URL (tabla con
    búsqueda, filtros y orden) y cómo se hizo el rastreo.
  - Colores ya comprobados con el validador de la skill `dataviz` sobre
    fondo claro `#f2f4f3`: azul `#257de0` (sana), ámbar `#f2a600`
    (redirección) y rojo `#dc3c3d` (rota) pasan todas las pruebas, con la
    condición de que el ámbar lleve forma o etiqueta además del color. Un
    verde azulado `#1f6f66` para las sanas **no** vale: se confunde con el
    rojo en protanopía. El modo oscuro está sin validar.
  - Un solo archivo, sin recursos externos, que funcione sin conexión.

  Entregado el 23-12-2026 en `design/report/` (pull request 2): el informe
  como libro de ruta de rally, con el mapa de profundidad como pieza
  central. Su `README.md` recoge las decisiones, la revisión de
  accesibilidad y qué parte de `mockup.html` es informe y cuál es ayuda
  para revisarlo. Aceptado por Iván el 23-12-2026, con estas decisiones:
  la tipografía se incrusta (familia de licencia abierta, elegida en la
  maqueta), el mapa conserva su segunda lectura («qué hay que arreglar») y
  las páginas sanas van en azul sólido, no en segundo plano.
- **1.2 Explicaciones.** Para cada regla: qué significa, por qué importa
  y cómo se arregla. Viven en el código como datos; las usa el informe y
  un comando `crawlroad explain <regla>`.
- **1.3 Programación del informe.** Según la maqueta elegida. Debe ir
  fluido con 10 000 URL. Lo que la maqueta dejó a la vista y este bloque
  tiene que resolver:
  - `crawl.json` no guarda la hora de inicio, los ajustes ni el comando, y
    el informe los muestra. Añadirlos es ampliar un formato público: se
    anota en `CHANGELOG.md`. La fase 4 también los necesita.
  - El `detail` de cada hallazgo es una frase en inglés con URL dentro.
    Hay que darle estructura para enlazar las URL sin adivinarlas y para
    que el bloque 1.4 lo diga en español.
  - `design/` no debe entrar en el paquete de crates.io: añadirlo a
    `exclude` en `Cargo.toml`.
  - `http-page` salta en todas las páginas de una web en `localhost`.
    Decidido: la regla se calla en `localhost`, `*.localhost`,
    `127.0.0.0/8` y `::1`, donde no usar HTTPS es lo normal.
  - Las fuentes viajan dentro del programa: su licencia (OFL) tiene que ir
    en el paquete y en los archivos de cada versión, y el campo `license`
    de `Cargo.toml` tiene que decirlo.
  - Los textos de una web rastreada son datos ajenos: ninguno puede
    ejecutar código ni romper el informe.
  - El informe se entrega a clientes: el comando y los ajustes que muestra
    no pueden llevar contraseñas ni rutas del equipo de quien lo genera.
- **1.4 Español.** `--lang es`: explicaciones e informe en español. Lo que
  los bloques anteriores dejaron a la vista:
  - Cambia de idioma lo que se lee: `report.html`, el resumen en pantalla y
    `explain`. Los CSV, `crawl.json`, `--help` y los errores siguen en
    inglés, porque los datos son una interfaz pública.
  - Los títulos de las reglas solo están en inglés, en `RULES`. El español
    va con las explicaciones, en su tabla por idioma, y una prueba
    comprueba que no falta ninguno.
  - Las frases de cada hallazgo salen de `src/detail.rs`, no de traducir la
    frase inglesa.
  - En la ficha de una URL, los pasos de una redirección salen alineados a
    la derecha, y una URL a la que solo se llega por redirección dice
    «Linked from 0 pages». Se arreglan aquí.
  - `docs/report.png` vuelve a la web de prueba: la captura de
    ivanchesa.com, sin errores ni avisos, enseña poco.
- **1.5 Nombre nuevo: Crawlroad.** Va antes que el 1.4 y con ninguna otra
  sesión en marcha, porque toca casi todos los archivos. Comando y paquete
  `crawlroad`, biblioteca, User-Agent, informe, ejecutables, CI, los dos
  README y el resto de la documentación. Donde se presenta el programa se
  conserva «SEO crawler» como descripción, para que se encuentre. El
  repositorio de GitHub lo renombra la sesión de control al fusionar. Los
  códigos de regla y las columnas de los CSV no cambian.

Hecho cuando: el informe de una web real con problemas se entiende sin
abrir los CSV, funciona con teclado, en móvil y en modo oscuro, y pasa
una revisión de accesibilidad.

### Fase 2. Instalable (0.2.x)

Objetivo: que alguien sin Rust lo pueda usar en dos minutos.

- Ejecutables para Windows, macOS y Linux en GitHub Releases, generados
  por la CI al poner una etiqueta de versión.
- Publicación en crates.io (`cargo install crawlroad`). La cuenta y el
  token son de Iván.
- `CHANGELOG.md`, guía para contribuir y plantillas de incidencias.
- Un informe de ejemplo publicado en GitHub Pages, enlazado desde el
  README.

Hecho cuando: en un Windows limpio se descarga, se ejecuta y saca un
informe sin instalar nada más.

### Fase 3. Profundidad SEO (0.3)

Objetivo: cubrir lo que un SEO técnico espera encontrar.

- **3.0 Preparar el código para crecer.** Una regla por archivo o por
  familia, para que varias sesiones no choquen. Archivo de configuración
  (`crawlroad.toml`): umbrales, reglas activadas, exclusiones. Va
  primero y sola.
- **3.1 hreflang.** Códigos válidos, enlaces de vuelta, `x-default`,
  coherencia con el canonical; también en sitemaps y cabeceras.
- **3.2 Datos estructurados.** Leer JSON-LD, detectar tipos, propiedades
  obligatorias de los tipos habituales.
- **3.3 Recursos y cabeceras.** CSS, scripts y fuentes rotos; peso de
  imágenes; compresión y caché; HSTS. El canonical enviado en la cabecera
  HTTP, que `missing-canonical` no ve hoy.
- **3.4 Enlazado interno.** Texto de los enlaces, páginas con pocos
  enlaces entrantes, puntuación de enlace interno, paginación.
- **3.5 Contenido.** Casi duplicados, contenido escaso, errores 404 que
  responden 200. Que `missing-h1` tenga en cuenta el `alt` de una imagen
  dentro del `<h1>`.
- **3.6 URL y redirecciones.** Mayúsculas, parámetros, barras finales
  incoherentes, `meta refresh`. Que `internal-redirect-link` no salte en
  las URL de un bucle: su explicación dice que los enlaces funcionan.
- **3.7 Modos de rastreo.** Lista de URL, solo sitemap, extracción a
  medida (selectores CSS y expresiones regulares), cabeceras y cookies
  propias, generar un `sitemap.xml`.

De 3.1 a 3.7 pueden ir en paralelo una vez hecha la 3.0.

Hecho cuando: cada regla nueva tiene prueba, explicación en los dos
idiomas y sale en el informe.

### Fase 4. Comparar (0.4)

Objetivo: responder «¿qué ha cambiado?».

- **4.1 Guardar.** Formato de rastreo guardado, con versión y estable.
  Almacenamiento en Rust puro.
- **4.2 Comparar.** `crawlroad diff anterior actual`: problemas nuevos
  y resueltos, cambios de estado, título, canonical e indexabilidad.
  `--baseline` para que la CI falle solo con problemas nuevos.
- **4.3 Diseño del informe de cambios.**

Hecho cuando: dos rastreos de la misma web con una semana de diferencia
dan un informe de cambios que se puede enviar.

### Fase 5. Interfaz (0.5)

Objetivo: usarlo sin terminal. `crawlroad ui` abre la aplicación en el
navegador; todo sigue siendo un solo ejecutable.

- **5.1 Diseño.** Identidad y pantallas: nuevo rastreo, progreso en
  directo, problemas, tabla de URL, ficha de una URL, comparación,
  historial.
- **5.2 Servidor local.** API y progreso en directo. Solo escucha en el
  propio equipo.
- **5.3 Aplicación.** Recomendación: Angular, porque Iván lo domina y
  podrá mantenerlo. Se compila en la CI y se incrusta en el ejecutable.
- **5.4 Empaquetado y pruebas de extremo a extremo.**

Hecho cuando: alguien que no usa la terminal lanza un rastreo, lo ve
avanzar, encuentra los problemas y exporta el informe.

### Fase 6. JavaScript (0.6)

Rastreo opcional con un Chrome ya instalado en el equipo. Comparación
entre el HTML que envía el servidor y el que queda tras ejecutar los
scripts.

### Fase 7. Datos de Google (0.7)

PageSpeed y datos reales de usuarios por URL; Search Console (clics,
impresiones, URL que Google conoce y el rastreo no encuentra, y al
revés). Las claves las pone quien lo usa y nunca se guardan en el
repositorio.

### Fase 8. Webs grandes (0.8)

Cola y resultados en disco, reanudar un rastreo interrumpido, memoria
acotada. Mediciones publicadas y reproducibles.

### Correspondencia con Screaming Frog

De conocimiento general, sin comprobar hoy en su web.

| Función | Aquí |
|---|---|
| Enlaces rotos, redirecciones, títulos, descripciones, canonicals, robots, sitemaps | hecho (0.1) |
| Informes y exportaciones | 0.1 (CSV, JSON); fase 1 (HTML) |
| hreflang, datos estructurados, casi duplicados | fase 3 |
| Extracción y búsqueda a medida, modo lista, generar sitemap | fase 3 |
| Comparar rastreos | fase 4 |
| Interfaz gráfica y visualizaciones | fases 1 y 5 |
| Renderizado con JavaScript | fase 6 |
| PageSpeed, Search Console, Analytics | fase 7 |
| Rastreos muy grandes guardados en disco | fase 8 |
| Ortografía, análisis de registros del servidor, programación de rastreos | fuera del plan por ahora |

## 7. Cómo se trabaja

- **Sesión de control** (la que escribe este plan): estrategia, encargos,
  revisión y coordinación. No programa ni diseña.
- **Una sesión nueva por bloque.** El encargo solo nombra el bloque
  («fase 3, bloque 3.1»); las reglas están en `CLAUDE.md` y el alcance,
  aquí.
- **Modelos.** Programación y diseño: Opus 5.6. Revisión: esfuerzo medio.
  Fable solo si Iván lo pide para un bloque.
- **Ramas.** Cada bloque en su rama (`fase-3-hreflang`) y con su pull
  request. Nadie escribe en `main` directamente.
- **Revisión.** La sesión de control lee el cambio, comprueba la CI y lo
  prueba contra la web local de pruebas y contra ivanchesa.com antes de
  proponer la fusión.
- **Publicar pide el «sí» de Iván**: fusionar en `main`, etiquetar una
  versión, publicar en crates.io.
- **Diseño.** Primero maqueta, Iván elige, después se programa. Con las
  skills de diseño, accesibilidad y visualización de datos; el informe de
  cada sesión dice cuáles usó.
- **Pruebas contra webs reales.** Solo las propias. Nunca rastreos
  pesados contra webs de terceros.

## 8. Riesgos y decisiones abiertas

- **Competencia.** SiteOne ya ocupa «Rust + informe HTML». Si la fase 4
  (comparar) y el español no resultan ser un motivo real para elegir
  esta herramienta, hay que replantear la apuesta antes de la fase 5,
  que es la más cara.
- **Tamaño.** Son unas 30 sesiones. Las fases 1 a 4 ya dan una
  herramienta completa y distinta; de la 5 en adelante se decide con
  datos de uso.
- **Angular para la interfaz.** Añade Node a la compilación. La
  alternativa es una interfaz más ligera sin framework. Se decide al
  empezar la fase 5.
- **Este archivo es público** al estar en el repositorio. No contiene
  nada personal.
- **Nombre.** `crawlroad` estaba libre el 23-12-2026 en crates.io, npm,
  GitHub, `.com` y `.dev`; no se reserva hasta publicar (fase 2). No se ha
  consultado el registro de marcas (EUIPO, OEPM).

## 9. Cómo saber si va bien

- Fase 1: Iván usaría el informe con un cliente real.
- Fase 2: instalaciones desde Releases y crates.io; primeras incidencias
  de gente de fuera.
- Fase 4: el informe de cambios se usa cada semana en al menos una web.
- En general: estrellas e incidencias de terceros como señal, no como
  objetivo.

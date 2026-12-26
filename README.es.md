# Crawlroad

Crawlroad es un rastreador SEO para la línea de comandos, escrito en Rust.

Le das la dirección de una web y recorre todos sus enlaces internos, como
haría un buscador, y te dice qué está roto: enlaces muertos, cadenas de
redirecciones, títulos que faltan o se repiten, páginas que están en el
sitemap y no deberían, páginas que deberían estar y no están.

[Read it in English](README.md).

```
$ crawlroad https://example.com --lang es

Crawlroad 0.1.0  https://example.com/

  URL rastreadas      312 en 9,4 s
  Páginas HTML        287 (251 indexables)
  Redirecciones (3xx) 14
  Errores 4xx         3
  Errores 5xx         0
  Sin respuesta       0
  Bloqueadas (robots) 2
  robots.txt          200
  Sitemap             1 archivo, 260 URL

ERRORES
     3  URL interna que responde con un error 4xx o 5xx  broken-page
        https://example.com/old-offer  responde 404; enlazada desde 12 páginas, por ejemplo https://example.com/
        …
AVISOS
     4  Cadena de redirecciones (dos o más saltos)  redirect-chain
        http://example.com/blog  2 saltos: http://example.com/blog -> https://example.com/blog -> https://example.com/blog/
        …

7 errores, 31 avisos, 58 notas
```

## Instalación

### Descargarlo

Cada versión publicada lleva sus ejecutables en la
[página de versiones](https://github.com/IvanChesa/crawlroad/releases) (Releases).
No hace falta instalar nada más. Si esa página todavía está vacía, es que aún no
se ha publicado ninguna versión: usa [`cargo install`](#con-cargo).

| Sistema | Archivo |
|---------|---------|
| Windows (x64) | `crawlroad-windows-x64.zip` |
| macOS con Apple Silicon (M1 o posterior) | `crawlroad-macos-arm64.tar.gz` |
| macOS con Intel | `crawlroad-macos-x64.tar.gz` |
| Linux (x64) | `crawlroad-linux-x64.tar.gz` |
| Linux (arm64) | `crawlroad-linux-arm64.tar.gz` |

**Windows.** Descarga el zip y elige «Extraer todo». Abre una terminal en la
carpeta extraída (botón derecho, «Abrir en Terminal») y ejecuta:

```powershell
.\crawlroad.exe https://example.com
```

El programa no está firmado, así que Windows puede mostrar un aviso la primera
vez. Para usarlo desde cualquier carpeta, añade la suya al `PATH`.

**macOS y Linux.** En una terminal, con el archivo de tu sistema:

```sh
curl -LO https://github.com/IvanChesa/crawlroad/releases/latest/download/crawlroad-macos-arm64.tar.gz
tar -xzf crawlroad-macos-arm64.tar.gz
./crawlroad-macos-arm64/crawlroad https://example.com
```

Para usarlo desde cualquier carpeta, mueve `crawlroad` a una que esté en el
`PATH`, como `/usr/local/bin`. El programa no lleva la firma de Apple: si lo
descargas con el navegador en vez de con `curl`, macOS lo bloquea hasta que
ejecutes `xattr -d com.apple.quarantine` sobre el `crawlroad` extraído.

En Linux el programa usa los certificados raíz del sistema. Un escritorio o un
servidor los tiene; en un contenedor mínimo puede hacer falta instalar el
paquete `ca-certificates`.

**Comprobar la descarga** (opcional). Cada versión lleva un archivo
`SHA256SUMS`. La suma de tu archivo tiene que ser la que aparece ahí:

```sh
Get-FileHash crawlroad-windows-x64.zip            # Windows (PowerShell)
shasum -a 256 crawlroad-macos-arm64.tar.gz        # macOS
sha256sum crawlroad-linux-x64.tar.gz              # Linux
```

### Con cargo

Hace falta [Rust](https://rustup.rs) 1.88 o posterior y, en macOS y Linux, un
compilador de C. Esto instala el código actual de este repositorio:

```sh
cargo install --locked --git https://github.com/IvanChesa/crawlroad
```

Cuando el [paquete `crawlroad`](https://crates.io/crates/crawlroad) esté en
crates.io, esto instala la última versión publicada:

```sh
cargo install --locked crawlroad
```

O desde una copia de este repositorio:

```sh
cargo install --locked --path .
```

## Uso

```sh
# Rastrear una web y ver el resumen en español
crawlroad https://example.com --lang es

# Guardarlo todo: un informe para leer y los datos en CSV y JSON
crawlroad https://example.com --lang es --output informe

# Comprobar también los enlaces externos
crawlroad https://example.com --check-external

# Con cuidado en un servidor lento: 2 peticiones a la vez, cada 500 ms
crawlroad https://example.com --concurrency 2 --delay 500

# Solo el blog
crawlroad https://example.com/blog/ --include '/blog/'

# En integración continua: que falle si hay errores
crawlroad https://staging.example.com --fail-on error

# ¿Qué significa esta regla y cómo se arregla?
crawlroad explain broken-page --lang es
```

`crawlroad --help` muestra todas las opciones.

El programa habla en inglés si no le dices otra cosa. Con `--lang es` salen en
español el resumen, el informe y `crawlroad explain`. Los datos (`crawl.json` y
los CSV), `--help` y los mensajes de error están siempre en inglés, así los
scripts funcionan igual con cualquier idioma.

### Qué se guarda con `--output`

| Archivo      | Una fila por | Contenido |
|--------------|--------------|-----------|
| `report.html`| (rastreo)    | el informe: una página para leer y para entregar |
| `pages.csv`  | URL          | estado, destino de la redirección, clics desde el inicio, tiempo de respuesta, si es indexable y por qué no, título, descripción, h1, canonical, directivas de robots, número de palabras, enlaces que entran y salen… |
| `links.csv`  | enlace       | origen, destino, texto del enlace, nofollow, estado del destino |
| `issues.csv` | hallazgo     | gravedad, regla, URL, detalle |
| `crawl.json` | (rastreo)    | los datos de los tres CSV en un solo archivo, con los ajustes del rastreo |

### El informe

`report.html` es un solo archivo. Ábrelo en un navegador o envíaselo a quien
tenga que arreglar la web: funciona sin conexión, no carga nada de la red y se
imprime bien.

![Parte de arriba de un informe: la web rastreada, un resumen en una frase, cuántos errores, avisos y notas hay y las primeras filas del mapa de profundidad](docs/report.es.png)

Tiene cuatro partes:

- **Mapa de profundidad**: una marca por URL, en filas según los
  clics que hay desde la página de inicio. Las marcas muestran qué respondió cada URL
  o qué hay que arreglar en ella.
- **Qué arreglar**: las reglas que encontraron algo, primero los
  errores. Cada una dice qué significa, por qué importa, cómo se arregla y en
  qué URL está.
- **Todas las URL**: una tabla para buscar, filtrar y ordenar.
  Cualquier URL, aquí o en el mapa, abre una ficha con todo lo que se sabe de
  ella: sus hallazgos, sus textos, el camino desde el inicio y las páginas que
  la enlazan.
- **El rastreo**: cuándo y cómo se hizo, qué quedó
  fuera, los límites de las reglas y un comando que lo repite.

El informe contiene las direcciones y los textos de la web, así que trátalo
como a la propia web si es privada. No contiene el usuario ni la contraseña de
una URL de inicio como `https://usuario:clave@example.com`, ni rutas de tu
ordenador.

### Qué significa una regla

Cada hallazgo lleva el código de su regla, como `redirect-chain`.
`crawlroad explain <REGLA>` dice qué significa, por qué importa y cómo se
arregla, sin rastrear nada:

```
$ crawlroad explain redirect-chain --lang es

Cadena de redirecciones (dos o más saltos)
aviso  redirect-chain

Qué significa
  Esta URL redirige a otra que también redirige: hacen falta dos o más saltos
  para llegar al final. Cada cadena aparece una sola vez, en su primera URL.

Por qué importa
  Cada salto retrasa la carga de la página, y los buscadores pueden abandonar
  las cadenas muy largas.

Cómo se arregla
  Redirige la primera URL directamente a la final y haz lo mismo con las
  intermedias. Después, actualiza los enlaces que siguen usando las
  direcciones antiguas.
```

`crawlroad explain`, sin regla, las muestra todas. Con un código que no
existe sugiere los más parecidos y termina con el código de salida 2.

## Qué comprueba

**Errores**: algo roto para las personas o para los buscadores.

| Regla | Significado |
|-------|-------------|
| `broken-page` | Una URL interna responde con un error 4xx o 5xx |
| `fetch-error` | Una URL interna no se ha podido pedir (tiempo agotado, DNS, TLS…) |
| `redirect-loop` | Redirección que no termina nunca |
| `missing-title` | Página sin `<title>` |
| `canonical-broken` | El canonical apunta a una URL que no es una página 200 |
| `noindex-in-sitemap` | El sitemap incluye una página noindex |
| `sitemap-non-200` | El sitemap incluye una URL que redirige o falla |
| `mixed-content` | Página HTTPS que carga recursos por HTTP |

**Avisos**: probablemente perjudican.

| Regla | Significado |
|-------|-------------|
| `redirect-chain` | Cadena de dos o más redirecciones |
| `internal-redirect-link` | Enlaces internos que apuntan a una URL que redirige |
| `broken-external-link` | El destino de un enlace externo da error (con `--check-external`) |
| `duplicate-title`, `duplicate-description`, `duplicate-content` | Lo comparten varias páginas indexables |
| `multiple-titles`, `multiple-descriptions`, `multiple-canonicals` | La etiqueta aparece más de una vez |
| `missing-description`, `missing-h1` | La página no tiene |
| `orphan-page` | Está en el sitemap, pero ninguna página la enlaza |
| `http-page` | Página servida por HTTP sin cifrar (no cuenta las webs de tu propio ordenador) |
| `image-missing-alt` | Imágenes sin atributo `alt` |
| `missing-lang`, `missing-viewport` | Falta `lang` en `<html>`; falta la etiqueta viewport |

**Notas**: conviene saberlo; a menudo es intencionado.

`title-too-long` (más de 60 caracteres), `title-too-short` (menos de 20),
`description-too-long` (más de 160), `description-too-short` (menos de 70),
`multiple-h1`, `missing-canonical`, `canonicalised`, `noindex`,
`blocked-by-robots`, `not-in-sitemap`, `slow-response` (más de 2 s),
`deep-page` (a más de 4 clics del inicio), `no-sitemap`, `no-robots-txt`.

## Cómo se comporta

- **Obedece el robots.txt**, también el `Crawl-delay`, con el nombre de
  agente `crawlroad`. Una URL prohibida se anota y no se pide nunca.
  `--ignore-robots` lo desactiva; úsalo en tus propias webs.
- **Se identifica** como `crawlroad/<versión>` con un enlace a este
  repositorio. Se cambia con `--user-agent`.
- **`example.com` y `www.example.com` son la misma web.** Los demás
  subdominios cuentan como externos salvo con `--include-subdomains`.
- **Las redirecciones no se siguen a escondidas.** Cada salto es una fila,
  así las cadenas y los bucles se ven tal como son.
- **Los sitemaps** se buscan en el robots.txt o en `/sitemap.xml`. Lee
  índices de sitemaps y archivos comprimidos con gzip. Las URL que
  aparecen ahí y que ninguna página enlaza se piden al final y se marcan
  como huérfanas.
- **Los clics desde el inicio** son el camino más corto; seguir una
  redirección no cuenta como clic.
- **No ejecuta JavaScript.** Ve el HTML que envía el servidor, que es lo
  primero que hay que revisar. Lo que solo existe después de ejecutar los
  scripts no lo ve.

## Lo que todavía no hace

- Ejecutar JavaScript
- Validar hreflang (enlaces de vuelta, códigos de idioma)
- Comprobar las URL de CSS, scripts y fuentes
- Validar datos estructurados
- Comparar dos rastreos

## Desarrollo

```sh
cargo test          # pruebas unitarias y un rastreo completo de una web local de prueba
cargo clippy --all-targets -- -D warnings
cargo fmt
```

El código tiene tres etapas, un módulo cada una: `crawler` anota lo que
hay, `checks` decide qué está mal y `report` lo muestra y lo guarda. Una
comprobación nueva es una fila en `RULES`, unas líneas en
`checks::analyze` y su explicación en `src/explanations/`. El informe HTML
está en `src/report/`: `html.rs` une los archivos de `assets/`.

## Licencia

[MIT](LICENSE), salvo la tipografía que lleva dentro el informe HTML: Barlow y
Barlow Condensed, de Jeremy Tribby, con la
[SIL Open Font License 1.1](src/report/assets/fonts/OFL.txt). Tus informes son
tuyos: ninguna de las dos licencias pone condiciones a lo que hagas con ellos.

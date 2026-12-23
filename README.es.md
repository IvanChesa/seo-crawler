# seo-crawler

Un rastreador SEO para la línea de comandos, escrito en Rust.

Le das la dirección de una web y recorre todos sus enlaces internos, como
haría un buscador, y te dice qué está roto: enlaces muertos, cadenas de
redirecciones, títulos que faltan o se repiten, páginas que están en el
sitemap y no deberían, páginas que deberían estar y no están.

[Read it in English](README.md).

## Instalación

### Descargarlo

Cada versión publicada lleva sus ejecutables en la
[página de versiones](https://github.com/IvanChesa/seo-crawler/releases) (Releases).
No hace falta instalar nada más. Si esa página todavía está vacía, es que aún no
se ha publicado ninguna versión: usa [`cargo install`](#con-cargo).

| Sistema | Archivo |
|---------|---------|
| Windows (x64) | `seo-crawler-windows-x64.zip` |
| macOS con Apple Silicon (M1 o posterior) | `seo-crawler-macos-arm64.tar.gz` |
| macOS con Intel | `seo-crawler-macos-x64.tar.gz` |
| Linux (x64) | `seo-crawler-linux-x64.tar.gz` |
| Linux (arm64) | `seo-crawler-linux-arm64.tar.gz` |

**Windows.** Descarga el zip y elige «Extraer todo». Abre una terminal en la
carpeta extraída (botón derecho, «Abrir en Terminal») y ejecuta:

```powershell
.\seo-crawler.exe https://example.com
```

El programa no está firmado, así que Windows puede mostrar un aviso la primera
vez. Para usarlo desde cualquier carpeta, añade la suya al `PATH`.

**macOS y Linux.** En una terminal, con el archivo de tu sistema:

```sh
curl -LO https://github.com/IvanChesa/seo-crawler/releases/latest/download/seo-crawler-macos-arm64.tar.gz
tar -xzf seo-crawler-macos-arm64.tar.gz
./seo-crawler-macos-arm64/seo-crawler https://example.com
```

Para usarlo desde cualquier carpeta, mueve `seo-crawler` a una que esté en el
`PATH`, como `/usr/local/bin`. El programa no lleva la firma de Apple: si lo
descargas con el navegador en vez de con `curl`, macOS lo bloquea hasta que
ejecutes `xattr -d com.apple.quarantine` sobre el `seo-crawler` extraído.

En Linux el programa usa los certificados raíz del sistema. Un escritorio o un
servidor los tiene; en un contenedor mínimo puede hacer falta instalar el
paquete `ca-certificates`.

**Comprobar la descarga** (opcional). Cada versión lleva un archivo
`SHA256SUMS`. La suma de tu archivo tiene que ser la que aparece ahí:

```sh
Get-FileHash seo-crawler-windows-x64.zip            # Windows (PowerShell)
shasum -a 256 seo-crawler-macos-arm64.tar.gz        # macOS
sha256sum seo-crawler-linux-x64.tar.gz              # Linux
```

### Con cargo

Hace falta [Rust](https://rustup.rs) 1.88 o posterior y, en macOS y Linux, un
compilador de C. Esto instala el código actual de este repositorio:

```sh
cargo install --locked --git https://github.com/IvanChesa/seo-crawler
```

Cuando el [paquete `seo-crawler`](https://crates.io/crates/seo-crawler) esté en
crates.io, esto instala la última versión publicada:

```sh
cargo install --locked seo-crawler
```

O desde una copia de este repositorio:

```sh
cargo install --locked --path .
```

## Uso

```sh
# Rastrear una web y ver el resumen
seo-crawler https://example.com

# Guardarlo todo: un informe para leer y los datos en CSV y JSON
seo-crawler https://example.com --output informe

# Comprobar también los enlaces externos
seo-crawler https://example.com --check-external

# Con cuidado en un servidor lento: 2 peticiones a la vez, cada 500 ms
seo-crawler https://example.com --concurrency 2 --delay 500

# Solo el blog
seo-crawler https://example.com/blog/ --include '/blog/'

# En integración continua: que falle si hay errores
seo-crawler https://staging.example.com --fail-on error

# ¿Qué significa esta regla y cómo se arregla?
seo-crawler explain broken-page
```

`seo-crawler --help` muestra todas las opciones. La salida del programa está
en inglés.

### Qué se guarda con `--output`

| Archivo      | Una fila por | Contenido |
|--------------|--------------|-----------|
| `report.html`| (rastreo)    | el informe: una página para leer y para entregar |
| `pages.csv`  | URL          | estado, destino de la redirección, clics desde el inicio, tiempo de respuesta, si es indexable y por qué no, título, descripción, h1, canonical, directivas de robots, número de palabras, enlaces que entran y salen… |
| `links.csv`  | enlace       | origen, destino, texto del enlace, nofollow, estado del destino |
| `issues.csv` | problema     | gravedad, regla, URL, detalle |
| `crawl.json` | (rastreo)    | los datos de los tres CSV en un solo archivo, con los ajustes del rastreo |

### El informe

`report.html` es un solo archivo. Ábrelo en un navegador o envíaselo a quien
tenga que arreglar la web: funciona sin conexión, no carga nada de la red y se
imprime bien.

![Parte de arriba de un informe: la web rastreada, un resumen en una frase, cuántos errores, avisos y notas hay y las primeras filas del mapa de profundidad](docs/report.png)

Tiene cuatro partes:

- **Depth map** (mapa de profundidad): una marca por URL, en filas según los
  clics que hay desde la página de inicio. Las marcas muestran qué respondió cada URL
  o qué hay que arreglar en ella.
- **What to fix** (qué arreglar): las reglas que encontraron algo, primero los
  errores. Cada una dice qué significa, por qué importa, cómo se arregla y en
  qué URL está.
- **All URLs** (todas las URL): una tabla para buscar, filtrar y ordenar.
  Cualquier URL, aquí o en el mapa, abre una ficha con todo lo que se sabe de
  ella: sus problemas, sus textos, el camino desde el inicio y las páginas que
  la enlazan.
- **About this crawl** (sobre este rastreo): cuándo y cómo se hizo, qué quedó
  fuera, los límites de las reglas y un comando que lo repite.

El informe contiene las direcciones y los textos de la web, así que trátalo
como a la propia web si es privada. No contiene el usuario ni la contraseña de
una URL de inicio como `https://usuario:clave@example.com`, ni rutas de tu
ordenador. De momento está en inglés.

### Qué significa una regla

Cada problema lleva el código de su regla, como `redirect-chain`.
`seo-crawler explain <REGLA>` dice qué significa, por qué importa y cómo se
arregla, sin rastrear nada (de momento, en inglés):

```
$ seo-crawler explain redirect-chain

Redirect chain (two or more hops)
warning  redirect-chain

What it means
  This URL redirects to another one that also redirects: it takes two or more
  redirects to get to the end. Each chain is reported once, on its first URL.

Why it matters
  Every redirect adds a wait before the page appears, and search engines may
  give up on very long chains.

How to fix it
  Redirect the first URL straight to the final one, and do the same with the
  ones in between. Then update the links that still use the old addresses.
```

`seo-crawler explain`, sin regla, las muestra todas. Con un código que no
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
  agente `seo-crawler`. Una URL prohibida se anota y no se pide nunca.
  `--ignore-robots` lo desactiva; úsalo en tus propias webs.
- **Se identifica** como `seo-crawler/<versión>` con un enlace a este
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

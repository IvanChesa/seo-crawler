# seo-crawler: reglas para las sesiones

Rastreador SEO de línea de comandos en Rust, de código abierto (MIT).
El plan por fases está en `docs/PLAN.md`. Léelo antes de empezar.

## Tu encargo

- Haces **un bloque** del plan, el que nombre el encargo. Su alcance y su
  «hecho cuando» están en `docs/PLAN.md`.
- Lo que veas fuera del bloque no lo arreglas: lo anotas en la
  descripción del pull request.
- `docs/PLAN.md` y este archivo los cambia la sesión de control, no tú.

## Idioma

- Código, comentarios, mensajes del programa, commits, pull requests y
  `README.md`: en inglés.
- `README.es.md` se actualiza a la vez que `README.md`.
- Con Iván, en español.

## Antes de dar algo por terminado

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Y una prueba real: `cargo run --release -- https://ivanchesa.com`.
Es la única web real contra la que se prueba; para todo lo demás está la
web local de `tests/crawl.rs`. Di en el informe qué has comprobado y qué
no.

## Git

- Una rama por bloque (`fase-3-hreflang`) y un pull request. Nunca
  directamente en `main`.
- No fusionas, no etiquetas versiones y no publicas en crates.io: eso
  pide el «sí» de Iván y lo coordina la sesión de control.

## Arquitectura

Tres etapas, cada una en su módulo:

- `crawler` anota lo que hay (`model::Page`, `model::Edge`). No juzga.
- `checks` decide qué está mal. Una regla nueva es una fila en `RULES`,
  su lógica, su prueba y su explicación en `src/explanations/`.
- `report` lo muestra y lo guarda.

Son interfaz pública y no se cambian sin anotarlo: los códigos de regla
(`broken-page`…), las columnas de los CSV, la estructura de `crawl.json`
y los códigos de salida (0, 1 con `--fail-on`, 2 si el programa falla).

## Dependencias

- El equipo de Iván no tiene compilador de C. No añadas nada que compile
  C: `ring`, `aws-lc-rs`, `openssl`, `zstd`, SQLite incluido en la
  dependencia, etc. Si no hay alternativa en Rust puro, para y pregunta.
- TLS: `native-tls` en Windows y `rustls` en el resto. Está así en
  `Cargo.toml` a propósito.
- Licencias compatibles con MIT.
- Si `cargo` no aparece en la terminal:
  `export PATH="$USERPROFILE/.cargo/bin:$PATH"`.

## Lo que este proyecto no hace

- No sale del PC de quien lo usa: ni servidor propio, ni cuentas, ni
  telemetría, ni enviar resultados a ningún sitio. Solo se conecta a la
  web que se rastrea y a servicios que el usuario active con su clave.
- No copia código, interfaz ni textos de Screaming Frog ni de ninguna
  otra herramienta. Mismas necesidades, solución propia.
- No se salta bloqueos: nada de resolver CAPTCHA, falsear huellas del
  navegador ni rotar direcciones IP.
- Obedece el robots.txt por defecto y se identifica en el User-Agent.

## Diseño

- Usa las skills de diseño, accesibilidad y visualización de datos, y di
  en tu informe cuáles has usado.
- Parte de una idea concreta ligada al contenido. Nada de plantilla
  genérica (fondo blanco, azul, Inter, tarjetas iguales).
- Primero maqueta; Iván elige; después se programa.
- El informe HTML es un solo archivo sin recursos externos: tiene que
  abrirse sin conexión.
- Teclado, móvil, modo oscuro y movimiento reducido son parte de
  «terminado».

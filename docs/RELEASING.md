# Publicar una versión

Ejemplo con la 0.2.0. Lo que hace la CI está en
`.github/workflows/release.yml`.

| Paso | Quién |
|---|---|
| 1. Preparar la versión en un pull request | una sesión de trabajo |
| 2. Fusionar | la sesión de control, con el «sí» de Iván |
| 3. Poner la etiqueta | Iván, o la sesión de control con su «sí» |
| 4. Compilar y crear la versión en GitHub | la CI, sola |
| 5. Comprobarla | Iván o la sesión de control |
| 6. Publicar en crates.io | Iván: la cuenta y el token son suyos |

## 1. Preparar la versión

En una rama, con un pull request:

1. `Cargo.toml`: `version = "0.2.0"`.
2. `cargo check`, para que `Cargo.lock` recoja el número nuevo.
3. `CHANGELOG.md`: lo que hay en «Unreleased» pasa a una sección
   `## [0.2.0] - AAAA-MM-DD`. Esa sección será el texto de la versión en
   GitHub. Al final del archivo, su enlace:
   `[0.2.0]: https://github.com/IvanChesa/seo-crawler/releases/tag/v0.2.0`.
4. `cargo publish --dry-run` termina sin errores.

Como cambia `Cargo.toml`, la CI del pull request compila también los cinco
ejecutables, sin crear ninguna versión. Quedan en la ejecución del flujo
«Release», en el artefacto `release-files`.

**La primera vez** no hay ninguna etiqueta y `Cargo.toml` ya dice 0.1.0. Se
puede etiquetar como `v0.1.0` sin cambiar el número: basta con pasar lo de
«Unreleased» a la sección 0.1.0 y poner la fecha del día.

## 2. Fusionar

Con la CI en verde y el «sí» de Iván.

## 3. Poner la etiqueta

Con la CI de `main` en verde:

```sh
git switch main
git pull
git tag -a v0.2.0 -m "v0.2.0"
git push origin v0.2.0
```

La etiqueta es `v` más el número exacto de `Cargo.toml`. Si no coinciden, la
CI se para antes de compilar.

Una etiqueta con guion (`v0.2.0-rc.1`, con `version = "0.2.0-rc.1"`) crea una
versión preliminar, que no sale como la última.

## 4. Lo que hace la CI

1. Comprueba que la etiqueta, `Cargo.toml` y `CHANGELOG.md` dicen lo mismo y
   que el paquete de crates.io se compila.
2. Compila para Windows (x64), macOS (Intel y Apple Silicon) y Linux (x64 y
   arm64).
3. Empaqueta cada ejecutable con `README.md`, `LICENSE` y `OFL.txt` (la
   licencia de la tipografía del informe), y prueba lo empaquetado: arranca,
   dice la versión correcta y lee una página de https://ivanchesa.com.
4. Calcula las sumas y las guarda en `SHA256SUMS`.
5. Crea la versión en GitHub Releases, ya pública, con los seis archivos.

Si algo falla antes del paso 5, no se crea nada.

## 5. Comprobarla

En https://github.com/IvanChesa/seo-crawler/releases: están los seis archivos
y el texto es el del `CHANGELOG.md`. Descargar el de Windows y ejecutar
`.\seo-crawler.exe --version`.

## 6. Publicar en crates.io

Al final, porque **no se puede deshacer**: una versión publicada se puede
retirar (`cargo yank`), pero no borrar ni volver a subir con el mismo número.

Solo la primera vez: entrar en https://crates.io con la cuenta de GitHub,
confirmar el correo y crear un token en
https://crates.io/settings/tokens con los permisos `publish-new` y
`publish-update`. Después, `cargo login` y pegar el token cuando lo pida. El
token no se escribe en ningún archivo del repositorio ni en un chat.

Desde el código de la etiqueta y sin cambios pendientes:

```sh
git switch --detach v0.2.0
cargo publish --dry-run
cargo publish
git switch main
```

## Si algo sale mal

- **Falló la CI por algo pasajero** (la red, un servidor): en la ejecución,
  «Re-run failed jobs».
- **Hay que cambiar código y la versión no llegó a crearse**: se borra la
  etiqueta (`git push origin --delete v0.2.0` y `git tag -d v0.2.0`), se
  arregla en un pull request y se vuelve a etiquetar.
- **La versión ya es pública y está mal**: no se reemplaza. Se arregla y se
  publica la siguiente (0.2.1). Si está en crates.io,
  `cargo yank --version 0.2.0`.

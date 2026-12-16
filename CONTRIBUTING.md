# Contribuir a KuroMusic Desktop

¡Gracias por querer mejorar KuroMusic Desktop! Es un reproductor nativo para Windows, Linux y macOS escrito en Rust con `wgpu`, y nace del proyecto [KuroMusic para Android](https://github.com/KiritoAPT2/KuroMusic).

## Antes de empezar

- Las funciones grandes, refactors importantes o rediseños de interfaz conviene hablarlos antes en un issue.
- Las correcciones de bugs, mejoras de documentación y cambios pequeños pueden ir directamente en una Pull Request.
- Para vulnerabilidades de seguridad, sigue [SECURITY.md](SECURITY.md) y no abras un issue público.
- Al participar aceptas el [Código de Conducta](CODE_OF_CONDUCT.md).

## Flujo de trabajo

1. Haz un fork del repositorio y crea una rama descriptiva (`fix/...`, `feat/...`, `docs/...`).
2. Mantén cada Pull Request centrada en un solo cambio y evita mezclar reformateos masivos.
3. Compila y ejecuta las pruebas en local antes de abrir la PR.
4. Explica en la PR qué cambia, por qué y en qué sistemas lo probaste.

## Entorno de desarrollo

Requisitos:

- Rust estable ([rustup.rs](https://rustup.rs))
- Unos 10 GB libres para dependencias y artefactos de Cargo
- **Linux:** cabeceras de ALSA, fontconfig, Wayland/X11 y Vulkan (ver README)
- **Windows:** Visual Studio Build Tools con *Desktop development with C++*
- **macOS:** Xcode Command Line Tools
- **Opcional (login de YouTube Music en Linux):** `libwebkit2gtk-4.1-dev` y `libgtk-3-dev`

Compilar y ejecutar:

```bash
cd native
cargo run --release
```

Pruebas:

```bash
cd native
cargo check
cargo test --lib
```

Para el ayudante de inicio de sesión:

```bash
cargo build --release --manifest-path login/Cargo.toml
```

## Estilo y calidad

- Sigue el estilo del código existente y comenta el *por qué* cuando la lógica no sea obvia.
- Los mensajes de commit van en inglés, con prefijo (`feat`, `fix`, `docs`, `chore`...). Si quieres añadir detalle en español, usa una línea `ES:` en el cuerpo.
- Añade pruebas cuando toques lógica no trivial y evita dependencias nuevas que no sean imprescindibles.
- No subas claves, tokens, contraseñas, artefactos de compilación ni datos personales.

## Licencia

KuroMusic Desktop se distribuye bajo **GNU General Public License v3.0 (GPL-3.0)**. Al contribuir aceptas que tus aportes se publiquen bajo la misma licencia. Conserva los avisos de copyright, la licencia y los créditos de terceros (`THIRD_PARTY.md`).

Gracias por hacer KuroMusic Desktop un poco mejor. 🖤

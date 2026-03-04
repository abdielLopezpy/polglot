<p align="center">
  <img src="assets/logo.png" alt="Polglot" width="400">
</p>

<p align="center">
  <strong>Intelligent Markdown reader with Spanish &amp; English detection</strong><br>
  Ultralight LSP plugin for VSCode and Zed, built in Rust.
</p>

<p align="center">
  <a href="#instalación--installation">Install</a> &middot;
  <a href="#features--características">Features</a> &middot;
  <a href="#configuration--configuración">Config</a> &middot;
  <a href="#contributing--contribuir">Contribute</a>
</p>

---

# English

## What is Polglot?

Polglot is a library and language server (LSP) that enriches your Markdown writing experience. It automatically detects whether your document is written in **Spanish or English** and provides language-adapted features: word count, reading time, section navigation, and text-to-speech.

Built in **Rust**, the plugin is extremely fast and lightweight — you can keep it running all day with no noticeable impact on your machine.

## Features

### Automatic language detection
The plugin analyzes your document text and determines if it's written in Spanish or English without any configuration needed. Works from the very first lines.

### Document statistics
The editor status bar shows in real time: word count, section count, detected language, and estimated reading time (based on ~200 words per minute).

### Section navigation
The editor's symbol panel displays your document index organized by headings, just like a book's table of contents. Jump to any section with a single click.

### Read aloud
Click the **Play** button in the status bar or editor toolbar to have the document read aloud using your system's text-to-speech engine. The voice automatically matches the detected language — Spanish or English.

### Exceptional performance
- LSP server starts in under 50ms
- Memory usage under 15MB even with large documents
- No visible CPU impact during normal writing

## Compatibility

| Editor | Support | Installation |
|--------|---------|-------------|
| Visual Studio Code | Full | VSCode Marketplace |
| Zed | Full | Zed Extensions |
| Neovim / Vim | Coming soon | via `nvim-lspconfig` |
| Emacs | Coming soon | via `lsp-mode` |

The LSP server (`polglot-lsp`) is a standalone binary that any LSP-compatible editor can use directly.

## Installation

### VSCode
Search for `polglot` in the VSCode Marketplace and install the extension. The LSP server is downloaded automatically on first activation.

### Zed
Open the command palette in Zed, go to **Extensions**, search for `polglot` and install. Zed will download the native binary for your platform.

### Manual (any LSP editor)
Download the `polglot-lsp` binary for your operating system from the [Releases](https://github.com/polglot/polglot/releases) page and configure your editor to use it as the LSP server for `.md` files.

## Configuration

The plugin works without any configuration, but you can adjust it in your editor settings:

| Setting | Description | Default |
|---------|-------------|---------|
| `polglot.languageOverride` | Force a language (`"es"`, `"en"`, or `"auto"`) | `"auto"` |
| `polglot.showReadingTime` | Show reading time in the status bar | `true` |
| `polglot.wordsPerMinute` | Custom reading speed | `200` |
| `polglot.enableSpellcheck` | Enable/disable spell checking | `true` |
| `polglot.serverPath` | Path to the `polglot-lsp` binary | auto-detected |

## Use as a standalone library

Add it to your `Cargo.toml`:

```toml
[dependencies]
polglot-core = "0.1"
```

```rust
use polglot_core::{analyze, AnalysisConfig};

let source = std::fs::read_to_string("README.md").unwrap();
let doc = analyze(&source, &AnalysisConfig::default());

println!("Language: {:?}", doc.language);
println!("Words: {}", doc.word_count);
println!("Reading time: {:.1} min", doc.reading_time_minutes);
```

## Build from source

```bash
# Build the workspace (core + LSP)
cargo build --release

# Run tests
cargo test

# The LSP binary will be at:
# target/release/polglot-lsp       (Linux/macOS)
# target/release/polglot-lsp.exe   (Windows)
```

For the VSCode extension:

```bash
cd editors/vscode
npm install
npm run compile
```

## Publishing

### VSCode Marketplace

1. Create a publisher at [marketplace.visualstudio.com/manage](https://marketplace.visualstudio.com/manage)
2. Create a Personal Access Token (PAT) at [dev.azure.com](https://dev.azure.com) with **Marketplace > Manage** scope
3. Add the PAT as a GitHub secret named `VSCE_PAT`
4. Create a release tag:

```bash
git tag v0.1.0
git push origin v0.1.0
```

The GitHub Action [publish-vscode.yml](.github/workflows/publish-vscode.yml) will automatically package and publish to the VSCode Marketplace.

### Zed Extensions

1. Fork [github.com/zed-industries/extensions](https://github.com/zed-industries/extensions)
2. Add your extension entry to `extensions.toml`:

```toml
[polglot]
repository = "https://github.com/polglot/polglot"
subdir = "editors/zed"
version = "0.1.0"
```

3. Open a Pull Request and wait for approval from the Zed team.

The GitHub Action [publish-zed.yml](.github/workflows/publish-zed.yml) builds the WASM artifact on every release.

### GitHub Releases (LSP binaries)

The [release.yml](.github/workflows/release.yml) workflow automatically builds `polglot-lsp` for 4 platforms when you push a version tag:

| Platform | Artifact |
|----------|----------|
| Linux x64 | `polglot-lsp-x86_64-unknown-linux-gnu.tar.gz` |
| macOS x64 | `polglot-lsp-x86_64-apple-darwin.tar.gz` |
| macOS ARM | `polglot-lsp-aarch64-apple-darwin.tar.gz` |
| Windows x64 | `polglot-lsp-x86_64-pc-windows-msvc.zip` |

---

# Español

## ¿Qué es Polglot?

Polglot es una librería y servidor de lenguaje (LSP) que enriquece tu experiencia escribiendo Markdown. Detecta automáticamente si tu documento está en **español o inglés** y te ofrece funcionalidades adaptadas a cada idioma: conteo de palabras, tiempo estimado de lectura, navegación por secciones, y lectura en voz alta.

Al estar construido en **Rust**, el plugin es extremadamente rápido y consume muy poca memoria — puedes tenerlo activo todo el día sin notar ningún impacto en tu máquina.

## Características

### Detección automática de idioma
El plugin analiza el texto de tu documento y determina si está escrito en español o inglés sin que tengas que configurar nada. Funciona desde las primeras líneas.

### Estadísticas del documento
En la barra de estado de tu editor verás en tiempo real: número de palabras, número de secciones, idioma detectado, y tiempo estimado de lectura (basado en ~200 palabras por minuto).

### Navegación por secciones
El panel de símbolos del editor muestra el índice de tu documento organizado por encabezados, igual que un índice de libro. Puedes saltar a cualquier sección con un clic.

### Lectura en voz alta
Haz clic en el botón **Play** en la barra de estado o en la barra del editor para que el documento se lea en voz alta usando el motor de texto a voz de tu sistema. La voz se ajusta automáticamente al idioma detectado — español o inglés.

### Rendimiento excepcional
- Inicio del servidor LSP en menos de 50ms
- Uso de memoria inferior a 15MB incluso con documentos grandes
- Sin impacto visible en la CPU durante la escritura normal

## Compatibilidad

| Editor | Soporte | Método de instalación |
|--------|---------|----------------------|
| Visual Studio Code | Completo | Marketplace de VSCode |
| Zed | Completo | Zed Extensions |
| Neovim / Vim | Próximamente | via `nvim-lspconfig` |
| Emacs | Próximamente | via `lsp-mode` |

El servidor LSP (`polglot-lsp`) es un binario independiente que cualquier editor compatible con LSP puede usar directamente.

## Instalación

### VSCode
Busca `polglot` en el Marketplace de VSCode e instala la extensión. El servidor LSP se descarga automáticamente en la primera activación.

### Zed
Abre la paleta de comandos en Zed, ve a **Extensions**, busca `polglot` e instala. Zed descargará el binario nativo para tu plataforma.

### Manual (cualquier editor LSP)
Descarga el binario `polglot-lsp` para tu sistema operativo desde la página de [Releases](https://github.com/polglot/polglot/releases) y configura tu editor para usarlo como servidor LSP para archivos `.md`.

## Configuración

El plugin funciona sin configuración, pero puedes ajustarlo en la configuración de tu editor:

| Ajuste | Descripción | Por defecto |
|--------|-------------|-------------|
| `polglot.languageOverride` | Forzar un idioma (`"es"`, `"en"`, o `"auto"`) | `"auto"` |
| `polglot.showReadingTime` | Mostrar tiempo de lectura en la barra de estado | `true` |
| `polglot.wordsPerMinute` | Velocidad de lectura personalizada | `200` |
| `polglot.enableSpellcheck` | Activar o desactivar el corrector ortográfico | `true` |
| `polglot.serverPath` | Ruta al binario `polglot-lsp` | auto-detectado |

## Uso como librería independiente

Agrégalo a tu `Cargo.toml`:

```toml
[dependencies]
polglot-core = "0.1"
```

```rust
use polglot_core::{analyze, AnalysisConfig};

let source = std::fs::read_to_string("README.md").unwrap();
let doc = analyze(&source, &AnalysisConfig::default());

println!("Idioma: {:?}", doc.language);
println!("Palabras: {}", doc.word_count);
println!("Tiempo de lectura: {:.1} min", doc.reading_time_minutes);
```

## Compilar desde el código fuente

```bash
# Compilar el workspace (core + LSP)
cargo build --release

# Ejecutar los tests
cargo test

# El binario del LSP estará en:
# target/release/polglot-lsp       (Linux/macOS)
# target/release/polglot-lsp.exe   (Windows)
```

Para la extensión de VSCode:

```bash
cd editors/vscode
npm install
npm run compile
```

---

## How it works internally

The project is divided into three parts that work together:

**`core`** is the library core. It contains the Markdown parser and language detector. It has no editor dependencies — pure Rust code that can be used independently in any project.

**`lsp`** is the language server. It receives notifications from the editor (file opened, text changed, cursor moved), calls the core to analyze the document, and returns information to the editor in standard LSP format. A single binary serves both VSCode and Zed.

**`editors`** contains the adapters for each editor. The VSCode adapter is a tiny TypeScript extension that only knows where the LSP binary is and how to start it. The Zed adapter is even simpler: a Rust extension of just a few lines that does the same thing.

---

## Roadmap

**v0.1 — MVP**
- Basic Markdown parser with heading, list, and paragraph support
- Spanish / English language detection
- Real-time statistics (words, sections, reading time)
- Section navigation in VSCode and Zed
- Read aloud with automatic language detection

**v0.2**
- Integrated spell checking by language (offline)
- Multilingual document support by section
- Keyboard shortcuts for section navigation

**v0.3**
- HTML export with correct language metadata
- YAML frontmatter support (detect language from `lang:` field)
- Neovim plugin

**v1.0**
- Support for more languages (Portuguese, French, German)
- Stable `core` library API
- Complete documentation in Spanish and English

---

## Contributing

Contributions are welcome. To get started:

1. Fork the repository
2. Create a branch for your change: `git checkout -b feature/your-change`
3. Make sure tests pass: `cargo test`
4. Open a Pull Request describing what you changed and why

Found a bug or have an idea? Open an Issue. Issues are accepted in **Spanish or English**.

---

## License

MIT — free for personal and commercial use. See the `LICENSE` file for details.

---

## Credits

Built with:
- [Rust](https://www.rust-lang.org/) — main language
- [lsp-server](https://crates.io/crates/lsp-server) — LSP protocol implementation
- [lsp-types](https://crates.io/crates/lsp-types) — LSP protocol types
- [vscode-languageclient](https://www.npmjs.com/package/vscode-languageclient) — LSP client for VSCode
- [zed-extension-api](https://crates.io/crates/zed-extension-api) — Zed extensions API

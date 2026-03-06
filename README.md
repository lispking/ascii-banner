# ASCII Banner

A command-line tool for generating ASCII art text banners with Unicode block elements.

## Features

- Generate ASCII art from text input
- Supports A-Z, 0-9, and common symbols
- Optional decorative border
- Unicode block elements for bold, stylish output

## Installation

```bash
cd ascii-banner
cargo build --release
```

The binary will be available at `target/release/ascii-banner`.

## Usage

```bash
# With border (default)
ascii-banner "HELLO"

# Without border
ascii-banner "HELLO" --no-box

# Show help
ascii-banner --help
```

## Examples

```bash
$ ascii-banner "RUST"
╔══════════════════════════════════════════════╗
║                                              ║
║  ██████╗    ██╗   ██╗  ███████╗   ████████╗  ║
║  ██╔══██╗   ██║   ██║  ██╔════╝   ╚══██╔══╝  ║
║  ██████╔╝   ██║   ██║  ██████╗       ██║     ║
║  ██╔══██╗   ██║   ██║  ╚════██╗      ██║     ║
║  ██║  ██║   ╚██████╔╝  ███████║      ██║     ║
║  ╚═╝  ╚═╝    ╚═════╝   ╚══════╝      ╚═╝     ║
║                                              ║
╚══════════════════════════════════════════════╝

$ ascii-banner "2024" --no-box
 ██████╗   ██████╗   ██████╗   ██████╗
╚═════██╗ ██╔═████╗ ╚═════██╗ ██╔════╝
  █████╔╝ ██║██╔██║   █████╔╝ ██████╗
 ██╔═══╝  ████╔╝██║  ██╔═══╝  ██╔══██╗
███████╗  ╚██████╔╝ ███████╗  ╚█████╔╝
╚══════╝   ╚═════╝  ╚══════╝   ╚════╝
```

## Supported Characters

- **Letters**: A-Z (case insensitive)
- **Digits**: 0-9
- **Symbols**: `! ? . - _ : @ # $ % & * + = / \ ( ) [ ] { } < > , ' " | ;`

## Project Structure

```
ascii-banner/
├── Cargo.toml
└── src/
    ├── main.rs    # CLI entry point
    ├── banner.rs  # Banner generation logic
    └── font.rs    # Font character mappings
```

## License

Apache License 2.0. See [`LICENSE`](LICENSE).

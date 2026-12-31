# Noiris

**Noiris** is a lightweight, native Rust application that transforms images into clean, aspect-ratio-corrected ASCII art—rendered directly to high-resolution PNG or JPEG.

Built with a GPU-accelerated `egui` interface and a headless CLI, Noiris goes beyond raw character dumps with Gaussian smoothing, auto-contrast normalization, Floyd-Steinberg dithering, and full RGB color support. Drag in a photo, dial in your density and smoothing live, or run it straight from the terminal.

Noiris converts images into rendered ASCII-art images. It includes a desktop GUI for live previews and a command-line interface for automated conversions.

## Features

- Interactive desktop interface with drag-and-drop image loading
- Live controls for width, font size, smoothing, dithering, and color
- Detailed 70-character and retro 10-character ASCII ramps
- PNG and JPEG output
- Custom TTF/OTF font support
- CLI mode for headless image conversion

## Requirements

- Rust and Cargo
- A graphics environment for the desktop GUI
- Linux GUI dependencies may be required by `eframe` and `rfd`

## Build

```bash
cargo build --release
```

The release executable is created at:

```text
target/release/noiris
```

## Run the GUI

Launch the application without an input image:

```bash
cargo run
```

Or open the built executable directly:

```bash
./target/release/noiris
```

Open or drag an image into the window, adjust the controls, and use **Save Noiris Image...** to export it.

## Run the CLI

The binary name shown by the CLI help is `noiris`.

```bash
cargo run -- image.jpg
```

The output is saved beside the source image with an `_noiris` suffix. For example, `photo.jpg` becomes `photo_noiris.jpg`.

Specify another output file:

```bash
cargo run -- image.png --output result.png
```

### CLI options

```text
-w, --cols <COLS>          Number of characters across the image [default: 180]
-f, --font-size <SIZE>     Rendered font size in pixels [default: 12.0]
-s, --smooth <SIGMA>       Gaussian smoothing sigma [default: 0.8]
    --no-dither            Disable Floyd-Steinberg dithering
    --simple               Use the 10-character retro ramp
-c, --color                Colorize characters using source colors
-i, --invert               Use light mode (black text on white)
-q, --quality <QUALITY>    JPEG quality from 1 to 100 [default: 95]
    --font <PATH>          Use a custom TTF/OTF font
-o, --output <PATH>        Choose the output path
-h, --help                 Print help
-V, --version              Print version
-help                      Alias for help
```

### Example

```bash
cargo run -- photo.png --cols 240 --font-size 14 --smooth 1.0 --color --output art.png
```

## Supported images

Input decoding is handled by the `image` crate. The GUI file picker suggests PNG, JPEG, WebP, BMP, and GIF. JPEG inputs produce JPEG output by default; other inputs produce PNG output unless an explicit `.jpg` or `.jpeg` output path is supplied.

## Fonts

A `mono.ttf` font is embedded in the application for the default rendering style. A custom font can be selected with `--font /path/to/font.ttf` in CLI mode.

## Build packages

### Linux

```bash
bash packaging/linux/build.sh
```

This creates a portable `.tar.gz` archive and, on Debian or Ubuntu, a `.deb` package in `dist/`.

For Arch Linux or CachyOS, use `packaging/linux/PKGBUILD` as a starting point for a local package build:

```bash
makepkg -si
```

### Windows

Run in PowerShell:

```powershell
pwsh -ExecutionPolicy Bypass -File packaging/windows/build.ps1
```

This always creates a portable `.zip`. If Inno Setup's `iscc.exe` is installed, it also creates a Windows installer in `dist/`.

Release tags create Linux and Windows package artifacts through GitHub Actions.

## License

Noiris is provided under the project's attribution license in [LICENSE](LICENSE). Any public or redistributable project that uses this software must credit the original author by name or link.

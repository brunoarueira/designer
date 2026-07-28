# designer

[![Build Status](https://travis-ci.com/brunoarueira/designer.svg?branch=master)](https://travis-ci.com/brunoarueira/designer)
[![codecov](https://codecov.io/gh/brunoarueira/designer/branch/master/graph/badge.svg)](https://codecov.io/gh/brunoarueira/designer)

Does nice things with images, colors and generate palette colors too based on the brand logo supplied.

It's a cli app made with rust and can be integrated with other apps or whitelabel app, which most of the time the customer supply a brand logo and someone extract colors or a palette colors to customize the app or the web app.

## Features

- List a collor palette on rgb or hex from a brand logo;
- Return the dominant color from a brand logo (on rgb or hex);
- Output the collor palette to a file joined each color with commas.

## Usage

```
designer -h
```

## What problem it solves

When building white-label or custom-branded apps, someone typically has to eyeball a customer's logo and manually pick colors to theme the UI. `designer` automates that: given a brand logo file, it extracts the dominant color and/or a full color palette (in RGB or hex), so integrators can programmatically drive brand theming instead of doing it by hand in a design tool.

## Why I built it

Every new white-label client meant repeating the same manual ritual: open the logo in an image editor, eyedropper the colors, write down the hex codes. A small CLI that does color extraction turns that into a scriptable step in an app-generation or CI pipeline — feed it a logo, get colors out, wire them straight into config.

## Architecture

It's a small, cleanly separated Rust CLI with four modules:

- **`main.rs`** — wires up `clap` argument parsing (`--brand-logo`, `--palette`, `--dominant-color`, `--format`, `--output`) and hands off to the CLI layer.
- **`cli::command_line_option`** (`CommandLineOption`) — orchestrates the two operations (palette / dominant color), formats output via `converter`, and writes either to stdout or a `.txt` file (colors joined by commas).
- **`decoder::image`** (`Image`) — wraps the `image` crate (decoding) and `color-thief` (palette extraction/quantization) behind a small API: `palette()`, `dominant_color()`, `file_basename()`.
- **`converter`** — pure functions converting a `color_thief::Color` into RGB floats and a hex string.

Data flow is linear and one-directional: `main` → `Image` (decode + extract) → `CommandLineOption` (decide what/how) → `converter` (format) → writer (stdout or file). No shared mutable state, no async — just straightforward composition, which keeps it easy to test (there's a dedicated test suite exercising CLI behavior end-to-end via `handle()` with a captured writer).

## Why Rust

- **Single static binary** — easy to hand to other teams/apps to shell out to or embed in a pipeline, no runtime to install.
- **Performance for image decoding/quantization** — `color-thief` and `image` doing pixel-level work benefit from a compiled, no-GC language, especially when processing logos in batch or CI.
- **`clap`'s ergonomics** — declarative arg parsing with validation (`value_parser(["rgb","hex"])`, `conflicts_with`) for very little code.
- **A uniform error type** — `anyhow::Error` keeps error handling simple across `main` without hand-rolling one.

## What I learned

- `color-thief`'s `get_palette` only handles `Rgb8`/`Rgba8` — the color-type match falls back to `unreachable!()` for anything else, so some image formats (e.g. grayscale or indexed/paletted PNGs) will panic instead of failing gracefully. A good reminder of the gap between "works for my test images" and general-purpose robustness.
- The hex conversion in `converter.rs` was hand-rolled (manual nibble-to-hex-digit mapping) instead of using `format!("{:02X}", ...)` — something I'd reach for the standard formatting machinery for next time.
- Designing output-writing around a generic `impl Write` parameter (`handle(&self, writer: impl Write)`) made it possible for the test suite to assert on stdout content without touching the terminal — a small pattern that paid off.

## Future improvements

Tracked to-dos:

- Apply the new brand logo's palette onto a screen template as a live preview — useful for reviewing how a brand looks on-screen before custom-building the app ([#14](https://github.com/brunoarueira/designer/issues/14)).
- Generate a new JSON file from a template (same color keys, substituted colors) to automate inserting brand colors into an app/web app's theme config ([#25](https://github.com/brunoarueira/designer/issues/25)).
- Improve handling of poor-quality brand logos, since a low-quality supplied logo currently degrades the final result ([#26](https://github.com/brunoarueira/designer/issues/26)).

Other ideas surfaced while reading the code:

- Handle more image color types instead of panicking on unsupported ones (`unreachable!()` in `decoder::image::find_color`) ([#27](https://github.com/brunoarueira/designer/issues/27)).
- Replace the manual hex nibble mapping in `converter.rs` with `format!("{:02X}{:02X}{:02X}", r, g, b)` ([#28](https://github.com/brunoarueira/designer/issues/28)).
- Add a `--palette-size` flag — the palette count and quality (`10, 10`) are currently hardcoded in `decoder::image` ([#29](https://github.com/brunoarueira/designer/issues/29)).
- Support reading the logo from stdin or a URL, not just a local file path, for pipeline use without writing temp files ([#30](https://github.com/brunoarueira/designer/issues/30)).

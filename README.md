# Oblique

A Python notebook app for GNOME, written in Rust with GTK 4 and libadwaita.

![Oblique running a notebook with a few cells](docs/screenshot.png)

> **Early development.** Oblique can't open notebooks yet, so don't rely on it for important work.

## What works

- Python cells that share variables, with syntax highlighting
- Adding, moving and deleting cells
- Saving as `.ipynb`, the format Jupyter uses

## Building

You need Rust 1.92 or newer, Python 3, GTK 4.12+, libadwaita 1.9+ and
GtkSourceView 5.

On Arch Linux:

```bash
sudo pacman -S --needed base-devel rust python gtk4 libadwaita gtksourceview5
```

Then:

```bash
git clone https://github.com/doubledecimal/oblique.git
cd oblique
cargo run --release
```

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).

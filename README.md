# pass-gen

A simple command-line password generator written in Rust.

Generate random passwords with configurable length and character sets.

## Features

- Cryptographically secure random number generation.
- Configurable password length.
- Optional symbols, uppercase letters, and lowercase letters.
- Numbers are always included.
- Short and long command-line options.

## Installation

### Arch Linux

Once published on the AUR: (not yet)
```bash
yay -S pass-gen
```

Manual installation:

```bash
git clone https://aur.archlinux.org/pass-gen.git
cd pass-gen
makepkg -si
```

### From source

Requirements:
- Rust
- Cargo

```bash
git clone https://github.com/emte3nkaa/passgen.git
cd passgen
cargo build --release
mv ./target/release/pass-gen .
```

The executable will be located at:

```text
.
```

## Usage

```bash
pass-gen [OPTIONS]
```

### Options

| Option | Description |
|---|---|
| `-L`, `--length` | Set password length (default: 12) |
| `-s`, `--symbols` | Disable symbols |
| `-u`, `--uppercase` | Disable uppercase letters |
| `-l`, `--lowercase` | Disable lowercase letters |
| `-h`, `--help` | Display help information |

**Note:** Symbols, uppercase letters, and lowercase letters are enabled by default. Supplying their respective flags disables them.

Numbers are always included.

### Examples

Generate a default password:

```bash
pass-gen
```

Generate a 20-character password:

```bash
pass-gen -L 20
```

Generate a password without symbols:

```bash
pass-gen -s
```

Generate a password using only numbers and lowercase letters:

```bash
pass-gen -su
```

Generate a password without uppercase letters or symbols:

```bash
pass-gen -su
```

## Dependencies

- [clap](https://crates.io/crates/clap) — command-line argument parsing.
- [rand](https://crates.io/crates/rand) — random number generation.

## License

This project is licensed under the GNU General Public License v3.0 or later. See [LICENSE](LICENSE) for details.
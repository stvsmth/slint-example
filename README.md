# icapmon

ICAP Monitor built with [Slint](https://slint.dev/), a declarative UI toolkit for Rust that
compiles to native code on Windows, macOS, and Linux. Slint provides a custom markup language
(`.slint`) for defining UIs alongside Rust application logic, with no Electron or web runtime
overhead.

## Building

```sh
cargo build --release
```

## Cross-compiling for Windows x86_64 (from Linux)

Install the Rust target and MinGW toolchain:

```sh
rustup target add x86_64-pc-windows-gnu
```

**Debian/Ubuntu:**

```sh
sudo apt install gcc-mingw-w64-x86-64
```

**Fedora:**

```sh
sudo dnf install mingw64-gcc
```

Then build:

```sh
cargo build --release --target x86_64-pc-windows-gnu
```

The resulting `.exe` will be in `target/x86_64-pc-windows-gnu/release/`.

> **Note:** If the default OpenGL renderer causes issues under MinGW, you can switch to the software renderer by updating `Cargo.toml`:
>
> ```toml
> slint = { version = "1.15.1", default-features = false, features = ["backend-winit", "renderer-software", "compat-1-2"] }
> ```

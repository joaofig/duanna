# duanna
Rust-base AI Agent


## Prerequisites

A Rust toolchain (stable, installed via [rustup](https://rustup.rs/)).

The build links against system libraries, so a C toolchain and a few
development packages are required.

### Linux (Debian/Ubuntu)

```bash
sudo apt-get install -y build-essential pkg-config \
  libfontconfig1-dev \
  libxcb1-dev libxkbcommon-dev libxkbcommon-x11-dev
```

- `pkg-config` and `libfontconfig1-dev` — font discovery for
  `yeslogic-fontconfig-sys` (pulled in by GPUI/Zed font crates).
- `libxcb1-dev`, `libxkbcommon-dev`, `libxkbcommon-x11-dev` — X11/XKB libraries
  linked by GPUI's Linux backend.

On other distributions, install the equivalents (`fontconfig`, `xcb`,
`xkbcommon` development packages) plus `pkg-config`.

## Development

`cargo run` starts the app and `cargo test` runs the tests. In RustRover, the
shared run configurations in `.run/` appear automatically.

The UI uses [GPUI](https://gpui.rs/) with
[gpui-component](https://crates.io/crates/gpui-component), structured as MVVM:

- `src/models`: plain data
- `src/view_models`: state and commands, as observable GPUI entities
- `src/views`: rendering and input handling

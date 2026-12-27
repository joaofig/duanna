# duanna
Rust-base AI Agent


## Development

`cargo run` starts the app and `cargo test` runs the tests. In RustRover, the
shared run configurations in `.run/` appear automatically.

The UI uses [GPUI](https://gpui.rs/) with
[gpui-component](https://crates.io/crates/gpui-component), structured as MVVM:

- `src/models`: plain data
- `src/view_models`: state and commands, as observable GPUI entities
- `src/views`: rendering and input handling

# Houseplant weather

Type a houseplant name, or tap one of the example names, and get a playful mood forecast, told like a weather report. An animated face shows today's mood — sunny, cloudy, drizzly, or stormy — along with a short forecast and the next few days. The same name always gives the same forecast. The last plant name stays in this browser, and opening the page again shows that name and its forecast. Once that forecast is showing, Water it gives the plant a drink and makes today one step brighter. A sunny plant stays sunny. It is a joke, not plant-care advice.

The page is `index.html` at the repository root. Serve this directory with any static file server, or publish it with GitHub Pages from the root. No build step is required to open the page.

## Tests

```bash
cargo test
```

## Rebuild the forecast

The forecast logic is written in Rust and compiled to WebAssembly. The page loads the compiled files in `pkg/`.

You need Rust, the `wasm32-unknown-unknown` target, and `wasm-bindgen-cli` 0.2.100, the same version as the `wasm-bindgen` crate in `Cargo.toml`.

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.100 --locked
cargo test
cargo build --release --target wasm32-unknown-unknown
wasm-bindgen --target web --out-dir pkg target/wasm32-unknown-unknown/release/houseplant_weather.wasm
```

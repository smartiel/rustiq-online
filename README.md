# Rustiq Online

Browser-based quantum-circuit synthesis powered by [`rustiq-core`](https://github.com/smartiel/rustiq-core) compiled to WebAssembly.

All synthesis runs client-side — no server, no telemetry.

## Routines exposed

| Routine | Input | Output |
|---|---|---|
| Clifford (isometry) | Tableau (N stabilizers + N destabilizers) | Clifford circuit |
| Graph state | Adjacency matrix | Clifford circuit |
| Stabilizer state | Stabilizer generators | Clifford circuit |
| Codiagonalization (greedy / subsetwise) | Pairwise-commuting Paulis | Clifford circuit |
| Pauli network | Pauli rotation sequence | Clifford skeleton |

## Repository layout

```
rustiq-wasm/   Rust crate — wasm-bindgen wrapper around rustiq-core
web/           Vite + Svelte + TypeScript frontend
```

## Local development

Prerequisites: Rust (with `wasm32-unknown-unknown` target), `wasm-pack`, Node ≥ 18.

```sh
# 1. Build the wasm bundle (regenerates web/src/wasm/)
cd rustiq-wasm
wasm-pack build --target web --out-dir ../web/src/wasm

# 2. Run the frontend
cd ../web
npm install
npm run dev          # dev server with hot reload
# or
npm run build        # production build into web/dist/
```

`web/package.json` also has `npm run build:wasm` which runs the wasm-pack step from inside the web/ directory.

## Tests

```sh
cargo test -p rustiq-wasm
```

Covers the parser plus 5 native integration tests round-tripping each routine through the wrapper and (for Pauli networks) verifying with `check_circuit`.

## Deployment

Pushing to `main` triggers `.github/workflows/deploy.yml`, which:
1. Installs Rust + `wasm-pack` + Node 22.
2. Runs `wasm-pack build` to produce `web/src/wasm/`.
3. Sets `BASE_PATH=/<repo-name>/` and runs `npm run build`.
4. Uploads `web/dist/` as a GitHub Pages artifact and deploys.

To enable: in your GitHub repository settings → Pages → Source, choose **GitHub Actions**.

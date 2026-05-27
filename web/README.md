# Rustiq Online (web)

Vite + Svelte + TypeScript front-end for the
[`rustiq-core`](../rustiq-core) quantum circuit synthesis library.

The Rust code is compiled to WebAssembly via the sibling `rustiq-wasm` crate
and consumed entirely client-side — there is no backend.

## Status

The WASM module is being built in parallel. Until it lands, `src/lib/rustiq.ts`
ships a deterministic mock with the **same TypeScript signatures** the real
module will expose (see `src/lib/rustiq.real.ts` for the swap-in plan).

## Develop

```bash
npm install
npm run dev          # http://localhost:5173
```

## Build

```bash
npm run build        # produces dist/
npm run preview      # serves dist/
```

## Rebuild the WASM bundle

```bash
npm run build:wasm   # = (cd ../rustiq-wasm && wasm-pack build --target web --out-dir ../web/src/wasm)
```

After it succeeds, replace `src/lib/rustiq.ts` with the contents of
`src/lib/rustiq.real.ts` (uncomment its body). No UI code needs to change —
the function signatures and the `CircuitJSON` shape are identical.

import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";

// https://vite.dev/config/
export default defineConfig({
  // CI sets BASE_PATH to "/<repo>/" for project Pages; default "/" works for
  // local dev and user/org Pages.
  base: process.env.BASE_PATH ?? "/",
  plugins: [svelte()],
  // wasm-pack --target web emits an ES module that fetches its .wasm sibling.
  // Vite handles .wasm as an asset by default; ensure it isn't pre-bundled.
  optimizeDeps: {
    exclude: ["./src/wasm/rustiq_wasm.js"],
  },
  assetsInclude: ["**/*.wasm"],
});

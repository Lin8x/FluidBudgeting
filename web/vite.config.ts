import { defineConfig, type Plugin } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { readFileSync, readdirSync } from "node:fs";

// The one place the version lives: [workspace.package] in the root Cargo.toml.
const version = /\[workspace\.package\][^[]*?version\s*=\s*"([^"]+)"/.exec(readFileSync(new URL("../Cargo.toml", import.meta.url), "utf8"))![1];

/** Emits sw.js with the list of built files to precache, so the app works offline. */
function serviceWorker(): Plugin {
  return {
    name: "fb-service-worker",
    apply: "build",
    generateBundle(_, bundle) {
      const files = Object.keys(bundle).filter((f) => !f.endsWith(".map"));
      // Pictures in public/ that the app shows, so they work offline too.
      for (const d of ["art/avatars", "art/empty", "icons/app"]) files.push(...readdirSync(new URL(`./public/${d}`, import.meta.url)).map((f) => `${d}/${f}`));
      files.push("icons/favicon.svg", "icons/icon-192.png");
      const src = readFileSync(new URL("./src/sw.js", import.meta.url), "utf8")
        .replace("__VERSION__", version)
        .replace("__FILES__", JSON.stringify(["./", ...files.map((f) => "./" + f)]));
      this.emitFile({ type: "asset", fileName: "sw.js", source: src });
    },
  };
}

export default defineConfig({
  base: "./",
  plugins: [svelte(), serviceWorker()],
  define: { __APP_VERSION__: JSON.stringify(version) },
  clearScreen: false,
  server: { port: 5173, strictPort: true },
  build: { target: "es2022", sourcemap: false, assetsInlineLimit: 0, chunkSizeWarningLimit: 900 },
  test: { environment: "node" },
} as any);

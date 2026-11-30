// Builds the Rust core to WebAssembly and generates the JS bindings.
import { execSync } from "node:child_process";
import { existsSync } from "node:fs";
import { fileURLToPath } from "node:url";
const root = fileURLToPath(new URL("../..", import.meta.url));
const out = fileURLToPath(new URL("../src/wasm/pkg", import.meta.url));
const run = (c) => execSync(c, { stdio: "inherit", cwd: root });
run("cargo build -p fluidbudgeting-wasm --target wasm32-unknown-unknown --release");
run(`wasm-bindgen --target web --out-dir "${out}" target/wasm32-unknown-unknown/release/fluidbudgeting_wasm.wasm`);
try {
  run(`wasm-opt -Oz --enable-bulk-memory --enable-nontrapping-float-to-int -o "${out}/fluidbudgeting_wasm_bg.wasm" "${out}/fluidbudgeting_wasm_bg.wasm"`);
} catch {
  if (!existsSync(out)) throw new Error("wasm build failed");
  console.warn("wasm-opt not found; skipping size optimization");
}

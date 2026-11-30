// Loads the shared Rust core (WebAssembly) and persists its encrypted vault.
import init, { FluidCore } from "../wasm/pkg/fluidbudgeting_wasm.js";
import { storage } from "./platform";

let core: FluidCore | undefined;
let saving = Promise.resolve();

function nodeId(): number {
  // A random per-device id (53 bits, safe as a JS number), kept outside the vault.
  let id = Number(localStorage.getItem("fb.node"));
  if (!id) {
    const b = crypto.getRandomValues(new Uint32Array(2));
    id = (b[0] & 0x1fffff) * 2 ** 32 + b[1];
    localStorage.setItem("fb.node", String(id));
  }
  return id;
}

export async function boot(): Promise<void> {
  await init();
  const [vault, guard] = await Promise.all([storage.loadVault(), storage.loadText("guard.json")]);
  core = new FluidCore(vault, guard, nodeId());
}

export interface Status {
  has_vault: boolean;
  unlocked: boolean;
  wait_ms: number;
  fails: number;
  version: string;
}

export function status(): Status {
  return JSON.parse(core!.status(Date.now()));
}

async function persist(): Promise<void> {
  const c = core!;
  saving = saving.then(async () => {
    const v = c.takeVault();
    if (v) await storage.saveVault(v.length ? v : undefined);
    await storage.saveText("guard.json", c.guard());
  });
  return saving;
}

export async function create(pass: string, sample: boolean): Promise<void> {
  core!.create(pass, Date.now(), sample);
  await persist();
}

export async function unlock(pass: string): Promise<void> {
  try {
    core!.unlock(pass, Date.now());
  } finally {
    await persist();
  }
}

export async function unlockWithToken(token: string): Promise<void> {
  core!.unlockWithToken(token, Date.now());
  await persist();
}

export function lock(): void {
  core?.lock();
}

export async function erase(): Promise<void> {
  core!.erase();
  await persist();
  localStorage.removeItem("fb.bio");
}

const WRITES = new Set(["put", "patch", "delete", "move_vendor", "set_txn_category", "import", "resolve", "simplefin_apply", "snaptrade_apply", "price_apply", "backup_restore", "snapshot"]);
let writeHook: (() => void) | undefined;
/** Called after every change, so sync can push it soon. */
export function onWrite(f: () => void): void {
  writeHook = f;
}

/** Run a core command. Writes are saved to disk right away (encrypted). */
export async function call<T = any>(cmd: string, args: Record<string, unknown> = {}): Promise<T> {
  const out = JSON.parse(core!.call(JSON.stringify({ cmd, ...args }), Date.now()));
  if (out && typeof out === "object" && "error" in out && Object.keys(out).length === 1) throw new Error(out.error);
  await persist();
  if (WRITES.has(cmd)) writeHook?.();
  return out as T;
}

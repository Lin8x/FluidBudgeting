import "./app.css";
import { mount } from "svelte";
import App from "./App.svelte";
import { installValidation } from "./lib/validation";
import { restoreIcon } from "./lib/appicon";
import { setTheme, toast, ui } from "./lib/state.svelte";

setTheme(ui.theme);
restoreIcon();
// A button whose action fails should say so instead of doing nothing.
addEventListener("unhandledrejection", (e) => {
  const m = e.reason?.message ?? String(e.reason ?? "");
  if (m && e.reason?.name !== "NotAllowedError" && e.reason?.name !== "AbortError") toast(m, "error");
});
installValidation();
mount(App, { target: document.getElementById("app")! });

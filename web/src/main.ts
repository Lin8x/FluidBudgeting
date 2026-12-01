import "./app.css";
import { mount } from "svelte";
import App from "./App.svelte";
import { installValidation } from "./lib/validation";
import { setTheme, ui } from "./lib/state.svelte";

setTheme(ui.theme);
installValidation();
mount(App, { target: document.getElementById("app")! });

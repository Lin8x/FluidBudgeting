import "./app.css";
import { mount } from "svelte";
import App from "./App.svelte";
import { setTheme, ui } from "./lib/state.svelte";

setTheme(ui.theme);
mount(App, { target: document.getElementById("app")! });

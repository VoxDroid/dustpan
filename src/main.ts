import { mount } from "svelte";
import App from "./App.svelte";
import { connect } from "./lib/engine";

const target = document.getElementById("app");
if (!target) throw new Error("index.html has no #app");
mount(App, { target, props: { engine: await connect() } });

import "primeicons/primeicons.css";
import { createApp } from "vue";
import App from "./App.vue";
import { oneClickPerPlace } from "./clicks";
import "./fonts";
import { hearBack } from "./phone";
import { startPrefs } from "./prefs";
import { copyPlain, keepOnLine } from "./text";
import { tellCutTexts } from "./cutText";
import "./style.css";

startPrefs();
createApp(App).mount("#app");
oneClickPerPlace();
hearBack();
// every text drawn on its line, and copied as stored (src/text.ts); the body, as everything the app draws is in it
keepOnLine(document.body);
tellCutTexts();
document.addEventListener("copy", copyPlain);

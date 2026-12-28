<script setup lang="ts">
// «للتواصل مع المطوّر»: the address, which a click opens in the mail program (app/src-tauri/src/main.rs). It is text too, to
// select and copy on a computer without one: WebKit begins no selection in a link with an `href`, so it has none, and the end
// of a selection in it is no click.
import { DEVELOPER, openOutside } from "../outside";

function write(): void {
  if (window.getSelection()?.isCollapsed !== false) openOutside(`mailto:${DEVELOPER}`);
}
</script>

<template>
  <p>
    للتواصل مع المطوّر:
    <a
      role="link"
      tabindex="0"
      dir="ltr"
      title="كتابة رسالة في برنامج البريد"
      @click="write"
      @keydown.enter="openOutside(`mailto:${DEVELOPER}`)"
    >{{ DEVELOPER }}</a>
  </p>
</template>

<style scoped>
a {
  display: inline-block;
  cursor: pointer;
}
</style>

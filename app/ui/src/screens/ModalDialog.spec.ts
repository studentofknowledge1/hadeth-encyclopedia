import { mount } from "@vue/test-utils";
import { nextTick } from "vue";
import { describe, expect, it } from "vitest";
import ModalDialog from "./ModalDialog.vue";

describe("ModalDialog", () => {
  it("opens as a modal with its content when visible, and builds no content while closed", async () => {
    const w = mount(ModalDialog, {
      props: { visible: false, header: "عن الكتاب", "onUpdate:visible": () => undefined },
      slots: { default: "<p class='body'>المؤلف</p>" },
      attachTo: document.body,
    });
    expect(w.find(".body").exists()).toBe(false);
    await w.setProps({ visible: true });
    await nextTick();
    expect((w.element as HTMLDialogElement).open).toBe(true);
    expect(w.find("h3").text()).toBe("عن الكتاب");
    expect(w.find(".body").exists()).toBe(true);
    w.unmount();
  });

  it("says it is closed when closed by its button or by the platform (Escape)", async () => {
    const w = mount(ModalDialog, { props: { visible: true, header: "تعليق جديد" }, attachTo: document.body });
    await nextTick();
    await w.find("button[aria-label='إغلاق']").trigger("click");
    expect(w.emitted("update:visible")?.[0]).toEqual([false]);
    // as v-model does: the parent takes the value, and opens it again
    await w.setProps({ visible: false });
    await w.setProps({ visible: true });
    await nextTick();
    expect((w.element as HTMLDialogElement).open).toBe(true);
    (w.element as HTMLDialogElement).dispatchEvent(new Event("close"));
    expect(w.emitted("update:visible")?.[1]).toEqual([false]);
    w.unmount();
  });
});

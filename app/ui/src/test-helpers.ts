import { flushPromises, mount, type VueWrapper } from "@vue/test-utils";
import type { Component } from "vue";
import { ApiError } from "./api";
import { NO_VERDICT, type Verdict } from "./grade";

/** Mounts a screen and lets its first loading finish. */
export async function mountScreen(component: Component, props: Record<string, unknown> = {}) {
  const wrapper = mount(component, { props });
  await flushPromises();
  return wrapper;
}

export const byId = (id: string): string => `[data-robotframework-id="${id}"]`;

/** The `/v1` answer for a record that is not there (api.ts's orNull reads it as null). */
export const notFound = (): Promise<never> => Promise.reject(new ApiError(404, "not_found", "not found"));

/** `/v1/narrators/grades`: every narrator asked has a record, without a grade. */
export const gradesOf = ({ ids }: { ids: string }): { id: number; grade: Verdict }[] => ids.split(",").map((id) => ({ id: Number(id), grade: NO_VERDICT }));

/** The options of a list (OptionPicker.vue), as they are named. */
export const optionsOf = (w: VueWrapper, id: string): string[] => w.findAll(byId(`${id}-option`)).map((o) => o.text());

/** Picks an option of a list (OptionPicker.vue) by its name. */
export async function choose(w: VueWrapper, id: string, name: string): Promise<void> {
  await w.findAll(byId(`${id}-option`)).find((o) => o.text() === name)?.trigger("click");
}

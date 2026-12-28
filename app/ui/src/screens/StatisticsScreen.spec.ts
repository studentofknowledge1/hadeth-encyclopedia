import { beforeEach, describe, expect, it, vi } from "vitest";
import { byId, mountScreen } from "../test-helpers";
import StatisticsScreen from "./StatisticsScreen.vue";

const get = vi.fn();
vi.mock("../api", async (original) => ({ ...(await original<typeof import("../api")>()), get: (...a: unknown[]) => get(...a) }));

describe("StatisticsScreen", () => {
  beforeEach(() => {
    get.mockReset().mockImplementation((path: string) =>
      Promise.resolve(
        path === "/v1/narrators/totals"
          ? { names: 30087, reporting: 3 }
          : [
              { id: 1, title: "صحيح البخاري", narrators_count: 2000 },
              { id: 2, title: "صحيح مسلم", narrators_count: 1500 },
            ],
      ),
    );
  });

  it("shows the totals", async () => {
    const w = await mountScreen(StatisticsScreen);
    expect(w.find(byId("statistics-narrators")).attributes("data-value")).toBe("30087");
    expect(w.find(byId("statistics-reporting")).text()).toBe("3");
    expect(w.find(byId("statistics-books")).text()).toBe("2");
  });

  it("lists the books with their narrator counts", async () => {
    const w = await mountScreen(StatisticsScreen);
    expect(w.text()).toContain("صحيح البخاري");
  });

  it("asks for the counts per book and the totals, not the lists", async () => {
    await mountScreen(StatisticsScreen);
    expect(get).toHaveBeenCalledWith("/v1/books/narrator-counts");
    expect(get).toHaveBeenCalledWith("/v1/narrators/totals");
    expect(get).toHaveBeenCalledTimes(2);
  });
});

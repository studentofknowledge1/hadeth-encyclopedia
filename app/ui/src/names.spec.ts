import { beforeEach, describe, expect, it, vi } from "vitest";
import { forgetNames, narratorNames } from "./names";

const get = vi.fn();
vi.mock("./api", () => ({ get: (...a: unknown[]) => get(...a) }));

const answer = (ids: string) => Promise.resolve(ids.split(",").map((id) => ({ id: Number(id), name: Number(id) === 404 ? null : "راو " + id })));

describe("narratorNames", () => {
  beforeEach(() => {
    get.mockReset();
    forgetNames();
    get.mockImplementation((_path: string, { ids }: { ids: string }) => answer(ids));
  });

  it("asks each id once, in batches, and keeps the names", async () => {
    const ids = Array.from({ length: 2500 }, (_, i) => i + 1);
    const names = await narratorNames([...ids, 1, 2]);
    expect(names.get(2500)).toBe("راو 2500");
    expect(get).toHaveBeenCalledTimes(3);
    expect(get.mock.calls.every(([p, { ids }]) => p === "/v1/narrators/names" && String(ids).split(",").length <= 1000)).toBe(true);
    await narratorNames([1, 2, 3]);
    expect(get).toHaveBeenCalledTimes(3);
  });

  it("waits for a name already asked instead of asking again", async () => {
    const [a, b] = await Promise.all([narratorNames([7, 8]), narratorNames([8, 9])]);
    expect(a.get(8)).toBe("راو 8");
    expect(b.get(9)).toBe("راو 9");
    expect(get.mock.calls.map(([, { ids }]) => ids)).toEqual(["7,8", "9"]);
  });

  it("gives an empty name to an id that has none, and asks again after a failure", async () => {
    expect((await narratorNames([404, 405])).get(404)).toBe("");
    get.mockRejectedValueOnce(new Error("busy"));
    await expect(narratorNames([500])).rejects.toThrow("busy");
    expect((await narratorNames([500])).get(500)).toBe("راو 500");
  });
});

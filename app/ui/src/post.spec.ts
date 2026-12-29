import { describe, expect, it, vi } from "vitest";

const invoke = vi.fn();
vi.mock("@tauri-apps/api/core", () => ({
  isTauri: () => true,
  convertFileSrc: (_: string, scheme: string) => `http://${scheme}.localhost/`,
  invoke: (...a: unknown[]) => invoke(...a),
}));

/** api.ts as it is in the web view of this system. */
async function on(userAgent: string): Promise<typeof import("./api")> {
  vi.resetModules();
  vi.stubGlobal("navigator", { userAgent });
  return import("./api");
}

describe("a POST's body", () => {
  it("goes by the program's command on Android, whose web view drops it from a request", async () => {
    const api = await on("Mozilla/5.0 (Linux; Android 17; K)");
    invoke.mockResolvedValueOnce([201, '{"id":7}']);
    await expect(api.post("/v1/setup/start", {})).resolves.toEqual({ id: 7 });
    expect(invoke).toHaveBeenCalledWith("post", { path: "/v1/setup/start", body: "{}" });

    invoke.mockResolvedValueOnce([409, '{"error":"name_taken","message":"taken"}']);
    await expect(api.saveFile("a b.json", "x")).rejects.toMatchObject({ status: 409, code: "name_taken" });
    expect(invoke).toHaveBeenLastCalledWith("post", { path: "/window/save?name=a+b.json", body: "x" });

    invoke.mockRejectedValueOnce("no command");
    await expect(api.post("/v1/setup/start", {})).rejects.toMatchObject({ code: "unreachable", message: "no command" });
  });

  it("goes by the scheme elsewhere", async () => {
    const api = await on("Mozilla/5.0 (X11; Linux x86_64)");
    const fetch = vi.fn().mockResolvedValue(new Response("{}"));
    vi.stubGlobal("fetch", fetch);
    invoke.mockClear();
    await api.post("/v1/setup/start", {});
    expect(fetch).toHaveBeenCalledOnce();
    expect(invoke).not.toHaveBeenCalled();
  });
});

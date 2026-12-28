import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { ApiError, get, messageOf, orNull, post, setBase, url, whenDamaged } from "./api";

const tauri = { on: false };
vi.mock("@tauri-apps/api/core", () => ({
  isTauri: () => tauri.on,
  convertFileSrc: (path: string, scheme: string) => `${scheme}://localhost/${path}`,
}));

const fetchMock = vi.fn();
const answer = (status: number, body: unknown): Response => new Response(JSON.stringify(body), { status, headers: { "Content-Type": "application/json" } });

describe("the /v1 client", () => {
  beforeEach(() => {
    fetchMock.mockReset();
    vi.stubGlobal("fetch", fetchMock);
    setBase(undefined);
    tauri.on = false;
  });
  afterEach(() => vi.unstubAllGlobals());

  it("calls the talib scheme in the app and the page's own origin in a browser", () => {
    expect(url("/v1/status")).toBe("/v1/status");
    setBase(undefined);
    tauri.on = true;
    expect(url("/v1/status")).toBe("talib://localhost/v1/status");
  });

  it("fills the path parameters and sends the others as the query, leaving out the unset ones", async () => {
    setBase("http://x");
    fetchMock.mockResolvedValueOnce(answer(200, []));
    await get("/v1/books/{book}/nodes/{node}/children", { book: 7, node: 0 });
    expect(fetchMock.mock.calls[0]?.[0]).toBe("http://x/v1/books/7/nodes/0/children");
    fetchMock.mockResolvedValueOnce(answer(200, { rows: [] }));
    await get("/v1/views/{name}", { name: "A B", p1: undefined, limit: 500 });
    expect(fetchMock.mock.calls[1]?.[0]).toBe("http://x/v1/views/A%20B?limit=500");
    fetchMock.mockResolvedValueOnce(answer(200, []));
    await get("/v1/narrators/names", { ids: "1,2" });
    expect(fetchMock.mock.calls[2]?.[0]).toBe("http://x/v1/narrators/names?ids=1%2C2");
  });

  it("posts its body as JSON and reads the answer", async () => {
    setBase("");
    fetchMock.mockResolvedValueOnce(answer(201, { id: 5 }));
    expect(await post("/v1/user/categories", { parent: null, name: "ب" })).toEqual({ id: 5 });
    const [target, init] = fetchMock.mock.calls[0] as [string, RequestInit];
    expect(target).toBe("/v1/user/categories");
    expect(init.method).toBe("POST");
    expect(new Headers(init.headers).get("Content-Type")).toBe("application/json");
    expect(JSON.parse(String(init.body))).toEqual({ parent: null, name: "ب" });
  });

  it("rejects with the API's {error, message}, the status, or unreachable when nothing answers", async () => {
    setBase("");
    fetchMock.mockResolvedValueOnce(answer(409, { error: "conflict", message: "port 28462 is taken" }));
    const e = await post("/v1/settings", { loopback: { enabled: true, port: 28462 } }).catch((x: unknown) => x);
    expect(e).toBeInstanceOf(ApiError);
    expect(e).toMatchObject({ status: 409, code: "conflict", message: "port 28462 is taken" });
    fetchMock.mockResolvedValueOnce(new Response("not json", { status: 502, statusText: "Bad Gateway" }));
    await expect(get("/v1/status")).rejects.toMatchObject({ status: 502, code: "http", message: "Bad Gateway" });
    fetchMock.mockRejectedValueOnce(new TypeError("Failed to fetch"));
    await expect(get("/v1/status")).rejects.toMatchObject({ status: 0, code: "unreachable", message: "Failed to fetch" });
  });

  it("tells the store when a call finds the content damaged, and still rejects with the error", async () => {
    setBase("");
    const told = vi.fn();
    whenDamaged(told);
    fetchMock.mockResolvedValueOnce(answer(503, { error: "damaged", message: "database disk image is malformed" }));
    const e = await get("/v1/books/{id}", { id: 2 }).catch((x: unknown) => x);
    expect(e).toMatchObject({ status: 503, code: "damaged" });
    expect(messageOf(e)).toBe("البيانات تالفة، جارٍ إعادة تجهيزها. (database disk image is malformed)");
    expect(told).toHaveBeenCalledTimes(1);
    fetchMock.mockResolvedValueOnce(answer(500, { error: "content", message: "no such table" }));
    await get("/v1/books/{id}", { id: 2 }).catch(() => undefined);
    expect(told).toHaveBeenCalledTimes(1);
    whenDamaged(undefined);
  });

  it("reads a 404 not_found as null with orNull, and lets the other errors through", async () => {
    setBase("");
    fetchMock.mockResolvedValueOnce(answer(404, { error: "not_found", message: "no node 9" }));
    expect(await orNull(get("/v1/nodes/{id}", { id: 9 }))).toBeNull();
    fetchMock.mockResolvedValueOnce(answer(200, { id: 2 }));
    expect(await orNull(get("/v1/books/{id}", { id: 2 }))).toEqual({ id: 2 });
    fetchMock.mockResolvedValueOnce(answer(503, { error: "no_content", message: "none" }));
    await expect(orNull(get("/v1/nodes/{id}", { id: 9 }))).rejects.toMatchObject({ code: "no_content" });
    fetchMock.mockResolvedValueOnce(answer(404, { error: "http", message: "no route" }));
    await expect(orNull(get("/v1/nodes/{id}", { id: 9 }))).rejects.toMatchObject({ status: 404 });
  });

  it("gives a person's words for the known codes, the server's message after them, and other errors as they are", () => {
    expect(messageOf(new ApiError(503, "no_search", "index opening"))).toBe("فهرس البحث غير جاهز بعد، وهو يُجهَّز في الخلفية. أعد المحاولة بعد لحظات. (index opening)");
    expect(messageOf(new ApiError(418, "teapot", "short and stout"))).toBe("short and stout");
    // user.db not open (503), or open and a write of it failed (500): not the same words
    expect(messageOf(new ApiError(503, "user", "no user.db is open"))).toBe("تعذّر فتح بياناتك الشخصية (التعليقات والمجالات). (no user.db is open)");
    expect(messageOf(new ApiError(500, "user", "user database: attempt to write a readonly database"))).toBe(
      "تعذّر حفظ بياناتك الشخصية (التعليقات والمجالات) أو قراءتها. (user database: attempt to write a readonly database)",
    );
    expect(messageOf(new Error("boom"))).toBe("boom");
    expect(messageOf("plain")).toBe("plain");
  });
});

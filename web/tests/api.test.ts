import { afterAll, afterEach, beforeAll, describe, expect, mock, test } from "bun:test";

const visited: string[] = [];
mock.module("@inertiajs/react", () => ({
    router: { visit: (path: string) => visited.push(path) },
}));
const { ApiError, apiJson, errorText } = await import("../resources/js/api");

const realFetch = globalThis.fetch;

function answer(reply: () => Promise<Response>): void {
    globalThis.fetch = reply as unknown as typeof fetch;
}

async function failure(): Promise<InstanceType<typeof ApiError>> {
    const error = await apiJson("/api/v1/x").then(
        () => null,
        (reason: unknown) => reason
    );
    expect(error).toBeInstanceOf(ApiError);
    return error as InstanceType<typeof ApiError>;
}

// `apiFetch` reads the CSRF cookie. Not left behind: Inertia sets itself up wherever it sees one.
beforeAll(() => {
    globalThis.document = { cookie: "" } as Document;
});
afterAll(() => {
    Reflect.deleteProperty(globalThis, "document");
});
afterEach(() => {
    globalThis.fetch = realFetch;
});

describe("replies of the server", () => {
    test("a good reply is returned", async () => {
        answer(async () => Response.json({ moved: 3 }));
        expect(await apiJson<{ moved: number }>("/api/v1/x")).toEqual({ moved: 3 });
    });

    test("a server that does not answer is a network error", async () => {
        answer(async () => {
            throw new TypeError("Failed to fetch");
        });
        const error = await failure();
        expect(error.kind).toBe("network");
        expect(errorText("pt", error)).toStartWith("O DoClip não respondeu");
    });

    test("a page instead of data is an unreadable reply", async () => {
        answer(async () => new Response("<h1>Bad gateway</h1>", { status: 502 }));
        expect((await failure()).kind).toBe("reply");
    });

    test("a refusal keeps the server's reason", async () => {
        answer(async () => Response.json({ error: "Name already used." }, { status: 422 }));
        const error = await failure();
        expect(error.kind).toBe("refused");
        expect(errorText("en", error)).toBe("Name already used.");
    });

    test("a lost session goes to the login page without a message", async () => {
        answer(async () => Response.json({ error: "Authentication required." }, { status: 401 }));
        expect(errorText("en", await failure())).toBeNull();
        expect(visited).toEqual(["/login"]);
    });
});

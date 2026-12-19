import "@testing-library/jest-dom";

// Recent Node versions define a `localStorage` global that is unusable without a storage file
// and hides the one of the DOM test environment. Tests get an in-memory replacement instead.
if (typeof globalThis.localStorage?.getItem !== "function") {
    const entries = new Map<string, string>();
    const memoryStorage = {
        get length() {
            return entries.size;
        },
        clear: () => entries.clear(),
        getItem: (key: string) => entries.get(key) ?? null,
        key: (index: number) => Array.from(entries.keys())[index] ?? null,
        removeItem: (key: string) => {
            entries.delete(key);
        },
        setItem: (key: string, value: string) => {
            entries.set(key, String(value));
        },
    };
    Object.defineProperty(globalThis, "localStorage", { value: memoryStorage, configurable: true });
}

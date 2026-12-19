import { describe, expect, it } from "vitest";

import { runBatch } from "./batch";

describe("runBatch", () => {
    it("runs items in order and reports progress after each one", async () => {
        const started: number[] = [];
        const progress: number[] = [];
        const outcome = await runBatch(
            [1, 2, 3],
            async (item) => {
                started.push(item);
                return item * 10;
            },
            (done) => progress.push(done),
        );
        expect(started).toEqual([1, 2, 3]);
        expect(progress).toEqual([1, 2, 3]);
        expect(outcome.succeeded.map((entry) => entry.value)).toEqual([10, 20, 30]);
        expect(outcome.failed).toEqual([]);
    });

    it("keeps going after a failure and remembers which item failed", async () => {
        const outcome = await runBatch(
            ["a", "b", "c"],
            async (item) => {
                if (item === "b") {
                    throw new Error("broken");
                }
                return item.toUpperCase();
            },
            () => {},
        );
        expect(outcome.succeeded.map((entry) => entry.value)).toEqual(["A", "C"]);
        expect(outcome.failed.map((entry) => entry.item)).toEqual(["b"]);
        expect(String(outcome.failed[0].error)).toContain("broken");
    });

    it("does not start the next item before the current one has finished", async () => {
        let running = 0;
        let overlapped = false;
        await runBatch(
            [1, 2, 3],
            async () => {
                running += 1;
                overlapped = overlapped || running > 1;
                await Promise.resolve();
                running -= 1;
            },
            () => {},
        );
        expect(overlapped).toBe(false);
    });
});

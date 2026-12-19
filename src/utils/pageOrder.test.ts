import { describe, expect, it } from "vitest";

import { fileLabel, insertAfter, interleave } from "./pageOrder";

describe("pageOrder", () => {
    it("labels files with letters and continues past Z", () => {
        expect([0, 1, 25, 26, 27, 52].map(fileLabel)).toEqual(["A", "B", "Z", "A1", "B1", "A2"]);
    });

    it("alternates two files of the same length", () => {
        expect(interleave(["f1", "f2", "f3"], ["b1", "b2", "b3"], false)).toEqual(["f1", "b1", "f2", "b2", "f3", "b3"]);
    });

    it("takes the second file back to front for a flipped stack", () => {
        // Fronts scanned as 1, 3, 5; the flipped stack gives the backs as 6, 4, 2.
        expect(interleave(["p1", "p3", "p5"], ["p6", "p4", "p2"], true)).toEqual(["p1", "p2", "p3", "p4", "p5", "p6"]);
    });

    it("appends the rest of the longer file", () => {
        expect(interleave(["f1", "f2", "f3"], ["b1"], false)).toEqual(["f1", "b1", "f2", "f3"]);
        expect(interleave(["f1"], ["b1", "b2"], false)).toEqual(["f1", "b1", "b2"]);
        expect(interleave([], ["b1"], true)).toEqual(["b1"]);
    });

    it("does not change its inputs", () => {
        const second = ["b1", "b2"];
        interleave(["f1"], second, true);
        expect(second).toEqual(["b1", "b2"]);
    });

    it("inserts after the given item, or at the end when it is gone", () => {
        const items = [{ id: "a" }, { id: "b" }];
        expect(insertAfter(items, "a", { id: "x" }).map((item) => item.id)).toEqual(["a", "x", "b"]);
        expect(insertAfter(items, "b", { id: "x" }).map((item) => item.id)).toEqual(["a", "b", "x"]);
        expect(insertAfter(items, "missing", { id: "x" }).map((item) => item.id)).toEqual(["a", "b", "x"]);
    });
});

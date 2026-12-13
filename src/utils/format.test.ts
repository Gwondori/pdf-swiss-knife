import { describe, expect, it } from "vitest";

import { formatBytes, rotateBy, savedPercent } from "./format";

describe("format utils", () => {
    it("formats byte sizes", () => {
        expect(formatBytes(512)).toBe("512 B");
        expect(formatBytes(1536)).toBe("1.5 KB");
        expect(formatBytes(5 * 1024 * 1024)).toBe("5.0 MB");
    });

    it("computes saved percentage", () => {
        expect(savedPercent(200, 50)).toBe(75);
        expect(savedPercent(100, 120)).toBe(0);
        expect(savedPercent(0, 10)).toBe(0);
    });

    it("wraps rotation", () => {
        expect(rotateBy(270, 90)).toBe(0);
        expect(rotateBy(0, -90)).toBe(270);
    });
});

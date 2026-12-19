import { describe, expect, it } from "vitest";

import { anchorCentre, ANCHORS, capHeight, fillTemplate, isPrintableAscii, mmToPoints, rotatedBounds } from "./stampLayout";

// The expected values are the ones asserted in src-tauri/src/pdf/service/stamp.rs.
describe("anchorCentre", () => {
    const page = { width: 200, height: 300 };
    const box = { width: 40, height: 20 };

    it("keeps the margin from the edges the anchor touches", () => {
        expect(anchorCentre(page, box, "bottomLeft", 10)).toEqual({ x: 30, y: 20 });
        expect(anchorCentre(page, box, "topRight", 10)).toEqual({ x: 170, y: 280 });
        expect(anchorCentre(page, box, "topCenter", 0)).toEqual({ x: 100, y: 290 });
        expect(anchorCentre(page, box, "middleLeft", 5)).toEqual({ x: 25, y: 150 });
    });

    it("ignores the margin at the centre", () => {
        expect(anchorCentre(page, box, "center", 10)).toEqual({ x: 100, y: 150 });
    });

    it("lists every anchor once", () => {
        expect(new Set(ANCHORS).size).toBe(9);
    });
});

describe("rotatedBounds", () => {
    it("swaps the sides for a quarter turn", () => {
        const bounds = rotatedBounds({ width: 100, height: 50 }, 90);
        expect(bounds.width).toBeCloseTo(50);
        expect(bounds.height).toBeCloseTo(100);
    });

    it("is the same for both turning directions", () => {
        const size = { width: 100, height: 50 };
        expect(rotatedBounds(size, -30).width).toBeCloseTo(rotatedBounds(size, 30).width);
        expect(rotatedBounds(size, 0)).toEqual(size);
    });
});

describe("page number text", () => {
    it("fills the number and the total", () => {
        expect(fillTemplate("Page {n} of {total}", 3, 12)).toBe("Page 3 of 12");
        expect(fillTemplate("{n}{n}", 4, 9)).toBe("44");
        expect(fillTemplate("fixed", 1, 1)).toBe("fixed");
    });

    it("accepts only characters the font has metrics for", () => {
        expect(isPrintableAscii("- {n} / {total} -")).toBe(true);
        expect(isPrintableAscii("{n}쪽")).toBe(false);
        expect(isPrintableAscii("tab\there")).toBe(false);
    });

    it("converts lengths", () => {
        expect(mmToPoints(25.4)).toBeCloseTo(72);
        expect(capHeight(10)).toBeCloseTo(7.18);
    });
});

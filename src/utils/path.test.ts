import { describe, expect, it } from "vitest";

import { baseName, extension, hasExtension, stem, suggestName } from "./path";

describe("path utils", () => {
    it("handles POSIX and Windows separators", () => {
        expect(baseName("/home/a/b.pdf")).toBe("b.pdf");
        expect(baseName("C:\\Users\\a\\scan.PNG")).toBe("scan.PNG");
    });

    it("extracts stem and lower-case extension", () => {
        expect(stem("/x/report.final.pdf")).toBe("report.final");
        expect(extension("C:\\a\\B.JPG")).toBe("jpg");
        expect(extension("/x/.hidden")).toBe("");
    });

    it("filters by extension and builds suggestions", () => {
        expect(hasExtension("/a/b.jpeg", ["jpg", "jpeg"])).toBe(true);
        expect(hasExtension("/a/b.pdf", ["jpg"])).toBe(false);
        expect(suggestName("/a/book.pdf", "compressed", "pdf")).toBe("book_compressed.pdf");
    });
});

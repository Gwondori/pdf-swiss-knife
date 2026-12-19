import { beforeEach, describe, expect, it, vi } from "vitest";
import type { TFunction } from "i18next";

const { saveMock, directoryMock, uniqueMock } = vi.hoisted(() => ({
    saveMock: vi.fn(),
    directoryMock: vi.fn(),
    uniqueMock: vi.fn(),
}));

vi.mock("./dialogs", () => ({
    PDF_EXTENSIONS: ["pdf"],
    pickSavePath: (...args: unknown[]) => saveMock(...args),
    pickDirectory: (...args: unknown[]) => directoryMock(...args),
}));

vi.mock("./api", () => ({
    pdfApi: { uniqueOutputPath: (...args: unknown[]) => uniqueMock(...args) },
}));

import { pickOutputTarget } from "./outputTarget";

const t = ((key: string) => key) as unknown as TFunction;

describe("pickOutputTarget", () => {
    beforeEach(() => {
        saveMock.mockReset();
        directoryMock.mockReset();
        uniqueMock.mockReset();
    });

    it("asks for a file name when there is one source", async () => {
        saveMock.mockResolvedValue("/out/custom.pdf");
        const resolve = await pickOutputTarget(["/in/report.pdf"], "locked", t);
        expect(saveMock).toHaveBeenCalledWith("report_locked.pdf", "common.pdfFilter", ["pdf"]);
        expect(directoryMock).not.toHaveBeenCalled();
        expect(await resolve?.("/in/report.pdf")).toBe("/out/custom.pdf");
    });

    it("asks for a folder once and names each output after its source", async () => {
        directoryMock.mockResolvedValue("/out");
        uniqueMock.mockImplementation(async (directory: string, name: string, extension: string) => `${directory}/${name}.${extension}`);
        const resolve = await pickOutputTarget(["/a/one.pdf", "C:\\b\\two.pdf"], "compressed", t);
        expect(saveMock).not.toHaveBeenCalled();
        expect(directoryMock).toHaveBeenCalledTimes(1);
        expect(await resolve?.("/a/one.pdf")).toBe("/out/one_compressed.pdf");
        expect(await resolve?.("C:\\b\\two.pdf")).toBe("/out/two_compressed.pdf");
    });

    it("returns null when either dialog is cancelled", async () => {
        saveMock.mockResolvedValue(null);
        expect(await pickOutputTarget(["/in/a.pdf"], "x", t)).toBeNull();
        directoryMock.mockResolvedValue(null);
        expect(await pickOutputTarget(["/in/a.pdf", "/in/b.pdf"], "x", t)).toBeNull();
    });
});

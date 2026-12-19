import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, screen, waitFor } from "@testing-library/react";

import { createFakeBackend, FakeBackend, renderPage } from "./harness";

const mocks = vi.hoisted(() => ({
    backend: null as FakeBackend | null,
    open: vi.fn(),
    save: vi.fn(),
}));

vi.mock("@tauri-apps/api/core", () => ({
    invoke: (command: string, args?: Record<string, unknown>) => mocks.backend!.invoke(command, args),
}));
vi.mock("@tauri-apps/api/webview", () => ({
    getCurrentWebview: () => ({ onDragDropEvent: async () => () => {} }),
}));
vi.mock("@tauri-apps/plugin-dialog", () => ({
    open: (...args: unknown[]) => mocks.open(...args),
    save: (...args: unknown[]) => mocks.save(...args),
}));
vi.mock("@tauri-apps/plugin-opener", () => ({ revealItemInDir: async () => {} }));

import CompressPdf from "../CompressPdf";

const DROP_HINT = "Drop files here or click to choose";

async function addFiles(paths: string[]) {
    mocks.open.mockResolvedValueOnce(paths);
    fireEvent.click(screen.getByText(DROP_HINT));
    await screen.findByText(`${paths.length} file(s)`);
    await waitFor(() => expect(screen.getByRole("button", { name: "Run" })).toBeEnabled());
}

describe("CompressPdf", () => {
    beforeEach(() => {
        mocks.open.mockReset();
        mocks.save.mockReset();
        mocks.backend = createFakeBackend({
            compress_pdf: (args) => {
                const request = args.request as { source: { path: string }; outputPath: string };
                if (request.source.path.includes("broken")) {
                    throw { code: "pdf", message: "bad xref" };
                }
                return { outputPath: request.outputPath, originalSize: 1000, compressedSize: 400 };
            },
        });
    });

    it("asks for a file name when one file is compressed", async () => {
        await renderPage(<CompressPdf />);
        await addFiles(["/in/report.pdf"]);
        mocks.save.mockResolvedValueOnce("/out/small.pdf");
        fireEvent.click(screen.getByRole("button", { name: "Run" }));

        await screen.findByText("1000 B → 400 B (60% smaller)");
        expect(mocks.save.mock.calls[0][0].defaultPath).toBe("report_compressed.pdf");
        const requests = mocks.backend!.calls("compress_pdf").map((args) => args.request);
        expect(requests).toEqual([{ source: { path: "/in/report.pdf", password: undefined }, level: "medium", outputPath: "/out/small.pdf" }]);
    });

    it("compresses several files into one folder and adds up the sizes", async () => {
        await renderPage(<CompressPdf />);
        await addFiles(["/in/a.pdf", "/in/b.pdf"]);
        mocks.open.mockResolvedValueOnce("/out");
        fireEvent.click(screen.getByRole("button", { name: "Run" }));

        await screen.findByText("2.0 KB → 800 B (60% smaller)");
        expect(mocks.save).not.toHaveBeenCalled();
        const outputs = mocks.backend!.calls("compress_pdf").map((args) => (args.request as { outputPath: string }).outputPath);
        expect(outputs).toEqual(["/out/a_compressed.pdf", "/out/b_compressed.pdf"]);
    });

    it("lists the files that failed and still saves the others", async () => {
        await renderPage(<CompressPdf />);
        await addFiles(["/in/broken.pdf", "/in/fine.pdf"]);
        mocks.open.mockResolvedValueOnce("/out");
        fireEvent.click(screen.getByRole("button", { name: "Run" }));

        await screen.findByText("1 file(s) could not be processed");
        expect(screen.getByText(/broken\.pdf: This PDF could not be processed\. \(bad xref\)/)).toBeInTheDocument();
        expect(screen.getByText("1000 B → 400 B (60% smaller)")).toBeInTheDocument();
    });

    it("does nothing when the folder dialog is cancelled", async () => {
        await renderPage(<CompressPdf />);
        await addFiles(["/in/a.pdf", "/in/b.pdf"]);
        mocks.open.mockResolvedValueOnce(null);
        fireEvent.click(screen.getByRole("button", { name: "Run" }));

        await waitFor(() => expect(mocks.open).toHaveBeenCalledTimes(2));
        expect(mocks.backend!.calls("compress_pdf")).toEqual([]);
    });
});

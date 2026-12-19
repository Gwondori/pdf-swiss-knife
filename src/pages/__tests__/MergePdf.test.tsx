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

import MergePdf from "../MergePdf";

const DROP_HINT = "Drop files here or click to choose";

describe("MergePdf", () => {
    beforeEach(() => {
        mocks.open.mockReset();
        mocks.save.mockReset();
        mocks.backend = createFakeBackend({
            get_pdf_info: (args) => {
                const source = args.source as { path: string; password?: string };
                const locked = source.path.includes("locked") && source.password !== "pw";
                return { pageCount: locked ? 0 : 3, encrypted: source.path.includes("locked"), needsPassword: locked, fileSize: 10 };
            },
            merge_pdfs: (args) => ({ outputPaths: [(args.request as { outputPath: string }).outputPath] }),
        });
    });

    it("needs two files before it can run", async () => {
        await renderPage(<MergePdf />);
        mocks.open.mockResolvedValueOnce(["/in/a.pdf"]);
        fireEvent.click(screen.getByText(DROP_HINT));
        await screen.findByText("Add at least two PDFs.");
        expect(screen.getByRole("button", { name: "Run" })).toBeDisabled();
    });

    it("merges the files in the order they were added, with their passwords", async () => {
        await renderPage(<MergePdf />);
        mocks.open.mockResolvedValueOnce(["/in/a.pdf", "/in/locked.pdf"]);
        fireEvent.click(screen.getByText(DROP_HINT));
        const run = screen.getByRole("button", { name: "Run" });

        // The locked file blocks the run until its password is entered.
        const password = await screen.findByPlaceholderText("Password");
        expect(run).toBeDisabled();
        fireEvent.change(password, { target: { value: "pw" } });
        fireEvent.keyDown(password, { key: "Enter" });
        await waitFor(() => expect(run).toBeEnabled());

        mocks.save.mockResolvedValueOnce("/out/merged.pdf");
        fireEvent.click(run);
        await screen.findByText("Saved 1 file(s).");
        expect(mocks.backend!.calls("merge_pdfs")[0].request).toEqual({
            sources: [
                { path: "/in/a.pdf", password: undefined },
                { path: "/in/locked.pdf", password: "pw" },
            ],
            outputPath: "/out/merged.pdf",
        });
    });
});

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

import PageEditor from "../PageEditor";

const DROP_HINT = "Drop files here or click to choose";
const PAGE_TITLE = /^(Page \d+|Blank page)$/;

async function addFiles(paths: string[], expectedCards: number) {
    mocks.open.mockResolvedValueOnce(paths);
    fireEvent.click(screen.getByText(DROP_HINT));
    await waitFor(() => expect(screen.getAllByText(PAGE_TITLE)).toHaveLength(expectedCards));
}

async function runAndGetRequest() {
    mocks.save.mockResolvedValueOnce("/out/result.pdf");
    fireEvent.click(screen.getByRole("button", { name: "Run" }));
    await screen.findByText("Saved 1 file(s).");
    const calls = mocks.backend!.calls("edit_pages");
    return calls[calls.length - 1].request as { sources: { path: string }[]; pages: Record<string, unknown>[]; outputPath: string };
}

const brief = (pages: Record<string, unknown>[]) =>
    pages.map((page) => (page.kind === "blank" ? "blank" : `${page.source}:${page.page}${page.rotation ? `r${page.rotation}` : ""}`));

describe("PageEditor", () => {
    beforeEach(() => {
        mocks.open.mockReset();
        mocks.save.mockReset();
        mocks.backend = createFakeBackend({
            get_pdf_info: (args) => {
                const source = args.source as { path: string };
                return { pageCount: source.path.includes("three") ? 3 : 2, encrypted: false, needsPassword: false, fileSize: 10 };
            },
            edit_pages: (args) => ({ outputPaths: [(args.request as { outputPath: string }).outputPath] }),
        });
    });

    it("edits one file: rotate, delete and add a blank page", async () => {
        await renderPage(<PageEditor />);
        await addFiles(["/in/three.pdf"], 3);
        // One file needs no tag to tell its pages apart.
        expect(screen.queryByText("A")).not.toBeInTheDocument();

        fireEvent.click(screen.getAllByRole("button", { name: "Rotate right" })[0]);
        fireEvent.click(screen.getAllByRole("button", { name: "Insert a blank page after this one" })[0]);
        await waitFor(() => expect(screen.getAllByText(PAGE_TITLE)).toHaveLength(4));
        // Cards are now: page 1, blank, page 2, page 3. Remove page 2.
        fireEvent.click(screen.getAllByRole("button", { name: "Remove" })[3]);
        await waitFor(() => expect(screen.getAllByText(PAGE_TITLE)).toHaveLength(3));

        const request = await runAndGetRequest();
        expect(request.sources).toEqual([{ path: "/in/three.pdf", password: undefined }]);
        expect(brief(request.pages)).toEqual(["0:1r90", "blank", "0:3"]);
        expect(mocks.save.mock.calls[0][0].defaultPath).toBe("three_edited.pdf");
    });

    it("mixes two files and interleaves fronts with reversed backs", async () => {
        await renderPage(<PageEditor />);
        await addFiles(["/in/front.pdf", "/in/back.pdf"], 4);
        expect(screen.getAllByText("A").length).toBeGreaterThan(0);
        expect(screen.getAllByText("B").length).toBeGreaterThan(0);

        fireEvent.click(screen.getByRole("button", { name: "Interleave" }));
        fireEvent.click(await screen.findByText("A1, B last, A2 ... (backs scanned in reverse)"));

        const request = await runAndGetRequest();
        expect(request.sources.map((source) => source.path)).toEqual(["/in/front.pdf", "/in/back.pdf"]);
        expect(brief(request.pages)).toEqual(["0:1", "1:2", "0:2", "1:1"]);
    });

    it("drops the pages of a file that is removed and restores on request", async () => {
        await renderPage(<PageEditor />);
        await addFiles(["/in/front.pdf", "/in/three.pdf"], 5);

        // The first two "Remove" buttons belong to the file rows.
        fireEvent.click(screen.getAllByRole("button", { name: "Remove" })[0]);
        await waitFor(() => expect(screen.getAllByText(PAGE_TITLE)).toHaveLength(3));
        // Interleaving needs exactly two files.
        expect(screen.queryByRole("button", { name: "Interleave" })).not.toBeInTheDocument();

        fireEvent.click(screen.getAllByRole("button", { name: "Remove" })[1]);
        await waitFor(() => expect(screen.getAllByText(PAGE_TITLE)).toHaveLength(2));
        fireEvent.click(screen.getByRole("button", { name: "Restore all" }));
        await waitFor(() => expect(screen.getAllByText(PAGE_TITLE)).toHaveLength(3));

        const request = await runAndGetRequest();
        expect(request.sources.map((source) => source.path)).toEqual(["/in/three.pdf"]);
        expect(brief(request.pages)).toEqual(["0:1", "0:2", "0:3"]);
    });

    it("cannot run with blank pages only", async () => {
        await renderPage(<PageEditor />);
        await addFiles(["/in/front.pdf"], 2);
        fireEvent.click(screen.getAllByRole("button", { name: "Insert a blank page after this one" })[0]);
        await waitFor(() => expect(screen.getAllByText(PAGE_TITLE)).toHaveLength(3));
        // Cards: page 1, blank, page 2. The file row holds the first "Remove" button.
        fireEvent.click(screen.getAllByRole("button", { name: "Remove" })[3]);
        fireEvent.click(screen.getAllByRole("button", { name: "Remove" })[1]);
        await waitFor(() => expect(screen.getAllByText(PAGE_TITLE)).toHaveLength(1));
        expect(screen.getByText("Blank page")).toBeInTheDocument();
        expect(screen.getByRole("button", { name: "Run" })).toBeDisabled();
    });
});

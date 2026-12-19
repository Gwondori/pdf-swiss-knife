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

import SecurityPdf from "../SecurityPdf";

const DROP_HINT = "Drop files here or click to choose";
const saved = (args: Record<string, unknown>) => ({ outputPaths: [(args.request as { outputPath: string }).outputPath] });

async function addFiles(paths: string[]) {
    mocks.open.mockResolvedValueOnce(paths);
    fireEvent.click(screen.getByText(DROP_HINT));
    await screen.findByText(`${paths.length} file(s)`);
}

describe("SecurityPdf", () => {
    beforeEach(() => {
        mocks.open.mockReset();
        mocks.save.mockReset();
        mocks.backend = createFakeBackend({
            get_pdf_info: (args) => {
                const source = args.source as { path: string };
                return { pageCount: 1, encrypted: source.path.includes("locked"), needsPassword: false, fileSize: 10 };
            },
            encrypt_pdf: saved,
            decrypt_pdf: saved,
        });
    });

    it("locks every file with the same password", async () => {
        await renderPage(<SecurityPdf />);
        await addFiles(["/in/a.pdf", "/in/b.pdf"]);
        const run = screen.getByRole("button", { name: "Run" });
        expect(run).toBeDisabled();

        fireEvent.change(screen.getByLabelText(/Open password/), { target: { value: "secret" } });
        await waitFor(() => expect(run).toBeEnabled());
        mocks.open.mockResolvedValueOnce("/out");
        fireEvent.click(run);

        await screen.findByText("Saved 2 file(s).");
        const requests = mocks.backend!.calls("encrypt_pdf").map((args) => args.request as Record<string, unknown>);
        expect(requests.map((request) => request.outputPath)).toEqual(["/out/a_locked.pdf", "/out/b_locked.pdf"]);
        expect(requests.every((request) => request.userPassword === "secret" && request.allowPrint === true)).toBe(true);
    });

    it("refuses to remove a password from a file that has none", async () => {
        await renderPage(<SecurityPdf />);
        fireEvent.click(screen.getByRole("tab", { name: "Remove password" }));
        await addFiles(["/in/locked.pdf", "/in/plain.pdf"]);

        await screen.findByText(/These files have no password.*plain\.pdf/);
        expect(screen.getByRole("button", { name: "Run" })).toBeDisabled();
        expect(mocks.backend!.calls("decrypt_pdf")).toEqual([]);
    });

    it("removes the password of several files", async () => {
        await renderPage(<SecurityPdf />);
        fireEvent.click(screen.getByRole("tab", { name: "Remove password" }));
        await addFiles(["/in/locked1.pdf", "/in/locked2.pdf"]);
        const run = screen.getByRole("button", { name: "Run" });
        await waitFor(() => expect(run).toBeEnabled());
        mocks.open.mockResolvedValueOnce("/out");
        fireEvent.click(run);

        await screen.findByText("Saved 2 file(s).");
        const outputs = mocks.backend!.calls("decrypt_pdf").map((args) => (args.request as { outputPath: string }).outputPath);
        expect(outputs).toEqual(["/out/locked1_unlocked.pdf", "/out/locked2_unlocked.pdf"]);
    });

    it("starts with an empty list after switching tabs", async () => {
        await renderPage(<SecurityPdf />);
        await addFiles(["/in/a.pdf"]);
        fireEvent.click(screen.getByRole("tab", { name: "Remove password" }));
        await waitFor(() => expect(screen.queryByText("1 file(s)")).not.toBeInTheDocument());
    });
});

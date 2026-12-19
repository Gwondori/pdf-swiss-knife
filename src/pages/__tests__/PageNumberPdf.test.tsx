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

import PageNumberPdf from "../PageNumberPdf";

const DROP_HINT = "Drop files here or click to choose";
// 10 mm in points.
const MARGIN = (10 / 25.4) * 72;

async function addFiles(paths: string[]) {
    mocks.open.mockResolvedValueOnce(paths);
    fireEvent.click(screen.getByText(DROP_HINT));
    await screen.findByText(`${paths.length} file(s)`);
    await waitFor(() => expect(runButton()).toBeEnabled());
}

const runButton = () => screen.getByRole("button", { name: "Run" });

// The text the preview draws over the first page.
function previewText(container: HTMLElement) {
    const text = container.querySelector(".stamp-preview svg text");
    return {
        content: text?.textContent ?? null,
        x: Number(text?.getAttribute("x")),
        y: Number(text?.getAttribute("y")),
        align: text?.getAttribute("text-anchor"),
    };
}

describe("PageNumberPdf", () => {
    beforeEach(() => {
        mocks.open.mockReset();
        mocks.save.mockReset();
        mocks.backend = createFakeBackend({
            add_page_numbers: (args) => ({ outputPaths: [(args.request as { outputPath: string }).outputPath] }),
        });
    });

    it("numbers every page at the bottom centre by default", async () => {
        await renderPage(<PageNumberPdf />);
        await addFiles(["/in/report.pdf"]);
        mocks.save.mockResolvedValueOnce("/out/numbered.pdf");
        fireEvent.click(runButton());

        await screen.findByText("Saved 1 file(s).");
        expect(mocks.save.mock.calls[0][0].defaultPath).toBe("report_numbered.pdf");
        expect(mocks.backend!.calls("add_page_numbers").map((args) => args.request)).toEqual([
            {
                source: { path: "/in/report.pdf", password: undefined },
                template: "{n}",
                anchor: "bottomCenter",
                fontSize: 11,
                marginMm: 10,
                startNumber: 1,
                pages: undefined,
                outputPath: "/out/numbered.pdf",
            },
        ]);
    });

    it("previews the number where it will be printed", async () => {
        const { container } = await renderPage(<PageNumberPdf />);
        await addFiles(["/in/report.pdf"]);
        // The fake file has two pages of 200 x 300 points. The baseline sits 10 mm above the edge.
        const centred = previewText(container);
        expect(centred.content).toBe("1");
        expect(centred.align).toBe("middle");
        expect(centred.x).toBe(100);
        expect(centred.y).toBeCloseTo(300 - MARGIN, 3);

        fireEvent.click(screen.getByRole("radio", { name: "1 / 10" }));
        fireEvent.change(screen.getByLabelText("First number"), { target: { value: "5" } });
        fireEvent.click(screen.getByRole("button", { name: "Top right" }));
        const cornered = previewText(container);
        expect(cornered.content).toBe("5 / 6");
        expect(cornered.align).toBe("end");
        expect(cornered.x).toBeCloseTo(200 - MARGIN, 3);
        // Below the top margin by the height of a capital letter of the 11 point font.
        expect(cornered.y).toBeCloseTo(MARGIN + 11 * 0.718, 3);
    });

    it("takes custom text and refuses characters the font cannot print", async () => {
        const { container } = await renderPage(<PageNumberPdf />);
        await addFiles(["/in/report.pdf"]);
        fireEvent.click(screen.getByRole("radio", { name: "- 1 -" }));
        fireEvent.click(screen.getByRole("radio", { name: "Custom" }));
        // Custom text starts from the format chosen before.
        const field = screen.getByLabelText("Number text");
        expect(field).toHaveValue("- {n} -");

        fireEvent.change(field, { target: { value: "{n}쪽" } });
        expect(screen.getByText("Only English letters, digits and common symbols can be printed.")).toBeInTheDocument();
        expect(runButton()).toBeDisabled();
        expect(previewText(container).content).toBeNull();

        fireEvent.change(field, { target: { value: "p. {n}" } });
        expect(previewText(container).content).toBe("p. 1");
        mocks.save.mockResolvedValueOnce("/out/numbered.pdf");
        fireEvent.click(runButton());

        await screen.findByText("Saved 1 file(s).");
        expect(mocks.backend!.calls("add_page_numbers")[0].request).toMatchObject({ template: "p. {n}" });
    });

    it("applies the same settings to every file of a batch", async () => {
        await renderPage(<PageNumberPdf />);
        await addFiles(["/in/a.pdf", "/in/b.pdf"]);
        fireEvent.change(screen.getByLabelText("Pages"), { target: { value: "2-" } });
        fireEvent.change(screen.getByLabelText("Font size (pt)"), { target: { value: "500" } });
        mocks.open.mockResolvedValueOnce("/out");
        fireEvent.click(runButton());

        await screen.findByText("Saved 2 file(s).");
        const requests = mocks.backend!.calls("add_page_numbers").map((args) => args.request as Record<string, unknown>);
        expect(requests.map((request) => request.outputPath)).toEqual(["/out/a_numbered.pdf", "/out/b_numbered.pdf"]);
        // A size beyond the limit is brought back to the largest one the backend accepts.
        expect(requests.every((request) => request.pages === "2-" && request.fontSize === 72)).toBe(true);
    });
});

import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, screen, waitFor } from "@testing-library/react";

import { createFakeBackend, FakeBackend, renderPage } from "./harness";

const mocks = vi.hoisted(() => ({
    backend: null as FakeBackend | null,
    open: vi.fn(),
    save: vi.fn(),
    // Stands for the PNG bytes of a drawn text. Works for any script, unlike btoa.
    payload: (text: string) => encodeURIComponent(text),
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
// The test DOM has no canvas. Text is "drawn" as a 400 x 100 image that carries the text itself.
vi.mock("../../lib/textImage", async (importOriginal) => ({
    ...(await importOriginal<typeof import("../../lib/textImage")>()),
    renderTextImage: (text: string) =>
        text.trim() ? { dataUrl: `data:image/png;base64,${mocks.payload(text.trim())}`, width: 400, height: 100 } : null,
}));

import WatermarkPdf from "../WatermarkPdf";

const DROP_HINT = "Drop files here or click to choose";
// 10 mm in points.
const MARGIN = (10 / 25.4) * 72;

async function addFiles(paths: string[]) {
    mocks.open.mockResolvedValueOnce(paths);
    fireEvent.click(screen.getByText(DROP_HINT));
    await screen.findByText(`${paths.length} file(s)`);
    // The preview appears once the first file has been read.
    await screen.findByRole("img", { name: "Preview" });
}

function typeText(text: string) {
    fireEvent.change(screen.getByLabelText("Watermark text"), { target: { value: text } });
}

const runButton = () => screen.getByRole("button", { name: "Run" });

// The image the preview draws, with the numbers of its transform.
function previewStamp(container: HTMLElement) {
    const image = container.querySelector(".stamp-preview svg image");
    const [x, y, angle] = (image?.getAttribute("transform")?.match(/-?\d+(\.\d+)?/g) ?? []).map(Number);
    return { image, x, y, angle };
}

describe("WatermarkPdf", () => {
    beforeEach(() => {
        mocks.open.mockReset();
        mocks.save.mockReset();
        mocks.backend = createFakeBackend({
            add_watermark: (args) => ({ outputPaths: [(args.request as { outputPath: string }).outputPath] }),
            get_image_thumbnail: (args) => {
                if (String(args.path).includes("broken")) {
                    throw { code: "image", message: "bad header" };
                }
                return "data:image/png;base64,AA==";
            },
        });
    });

    it("sends typed text as an image, with the default placement", async () => {
        await renderPage(<WatermarkPdf />);
        await addFiles(["/in/report.pdf"]);
        expect(runButton()).toBeDisabled();

        typeText("DRAFT");
        await waitFor(() => expect(runButton()).toBeEnabled());
        mocks.save.mockResolvedValueOnce("/out/marked.pdf");
        fireEvent.click(runButton());

        await screen.findByText("Saved 1 file(s).");
        expect(mocks.save.mock.calls[0][0].defaultPath).toBe("report_watermarked.pdf");
        expect(mocks.backend!.calls("add_watermark").map((args) => args.request)).toEqual([
            {
                source: { path: "/in/report.pdf", password: undefined },
                image: { kind: "png", dataBase64: mocks.payload("DRAFT") },
                anchor: "center",
                widthPercent: 60,
                opacityPercent: 25,
                rotationDegrees: 45,
                marginMm: 10,
                pages: undefined,
                outputPath: "/out/marked.pdf",
            },
        ]);
    });

    it("previews the watermark where the saved file will have it", async () => {
        const { container } = await renderPage(<WatermarkPdf />);
        await addFiles(["/in/report.pdf"]);
        expect(previewStamp(container).image).toBeNull();

        typeText("DRAFT");
        // The fake page is 200 x 300 points, so the stamp is 120 x 30 around the middle.
        const centred = previewStamp(container);
        expect(centred.image).toHaveAttribute("href", `data:image/png;base64,${mocks.payload("DRAFT")}`);
        expect(centred.image).toHaveAttribute("width", "120");
        expect(centred.image).toHaveAttribute("height", "30");
        expect(centred.image).toHaveAttribute("opacity", "0.25");
        expect([centred.x, centred.y, centred.angle]).toEqual([100, 150, -45]);

        fireEvent.click(screen.getByRole("button", { name: "Top left" }));
        // Turned by 45 degrees the stamp fills a square with this side, kept 10 mm off the corner.
        const side = (120 + 30) * Math.SQRT1_2;
        const cornered = previewStamp(container);
        expect(cornered.x).toBeCloseTo(MARGIN + side / 2, 3);
        expect(cornered.y).toBeCloseTo(MARGIN + side / 2, 3);
    });

    it("stamps an image file on the selected pages", async () => {
        await renderPage(<WatermarkPdf />);
        await addFiles(["/in/report.pdf"]);
        fireEvent.click(screen.getByRole("radio", { name: "Image" }));
        expect(runButton()).toBeDisabled();

        mocks.open.mockResolvedValueOnce("/img/seal.png");
        fireEvent.click(screen.getByRole("button", { name: "Choose image" }));
        await screen.findByText("seal.png");
        fireEvent.change(screen.getByLabelText("Pages"), { target: { value: " 2- " } });
        fireEvent.click(screen.getByRole("button", { name: "Bottom right" }));
        mocks.save.mockResolvedValueOnce("/out/sealed.pdf");
        fireEvent.click(runButton());

        await screen.findByText("Saved 1 file(s).");
        expect(mocks.backend!.calls("add_watermark")[0].request).toMatchObject({
            image: { kind: "file", path: "/img/seal.png" },
            anchor: "bottomRight",
            pages: "2-",
        });
    });

    it("says so when the chosen image cannot be read", async () => {
        await renderPage(<WatermarkPdf />);
        await addFiles(["/in/report.pdf"]);
        fireEvent.click(screen.getByRole("radio", { name: "Image" }));
        mocks.open.mockResolvedValueOnce("/img/broken.png");
        fireEvent.click(screen.getByRole("button", { name: "Choose image" }));

        await screen.findByText("This image could not be processed. (bad header)");
        expect(runButton()).toBeDisabled();
    });

    it("watermarks several files into one folder", async () => {
        await renderPage(<WatermarkPdf />);
        await addFiles(["/in/a.pdf", "/in/b.pdf"]);
        typeText("대외비");
        mocks.open.mockResolvedValueOnce("/out");
        fireEvent.click(runButton());

        await screen.findByText("Saved 2 file(s).");
        expect(mocks.save).not.toHaveBeenCalled();
        const requests = mocks.backend!.calls("add_watermark").map((args) => args.request as { outputPath: string; image: unknown });
        expect(requests.map((request) => request.outputPath)).toEqual(["/out/a_watermarked.pdf", "/out/b_watermarked.pdf"]);
        expect(requests[1].image).toEqual({ kind: "png", dataBase64: mocks.payload("대외비") });
    });
});

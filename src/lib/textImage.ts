// Draws one line of text into a transparent PNG. Text watermarks are stamped as images, so
// every script the system has a font for works and no font has to be embedded in the PDF.
import { TEXT_IMAGE_FONT_FAMILY, TEXT_IMAGE_FONT_PX, TEXT_IMAGE_MAX_WIDTH } from "./constants";

export interface TextImage {
    dataUrl: string;
    width: number;
    height: number;
}

const PNG_MIME = "image/png";
const DATA_URL_SEPARATOR = ",";
// Empty border around the glyphs, as a share of the font size.
const PADDING_RATIO = 0.1;

function fontOf(size: number, bold: boolean): string {
    return `${bold ? "bold " : ""}${size}px ${TEXT_IMAGE_FONT_FAMILY}`;
}

// Returns null when there is nothing to draw.
export function renderTextImage(text: string, color: string, bold: boolean): TextImage | null {
    const content = text.trim();
    if (!content) {
        return null;
    }
    const canvas = document.createElement("canvas");
    const context = canvas.getContext("2d");
    if (!context) {
        return null;
    }
    context.font = fontOf(TEXT_IMAGE_FONT_PX, bold);
    const naturalWidth = context.measureText(content).width;
    const size = naturalWidth > TEXT_IMAGE_MAX_WIDTH ? (TEXT_IMAGE_FONT_PX * TEXT_IMAGE_MAX_WIDTH) / naturalWidth : TEXT_IMAGE_FONT_PX;
    context.font = fontOf(size, bold);
    const metrics = context.measureText(content);
    const left = Math.ceil(metrics.actualBoundingBoxLeft);
    const inkWidth = left + Math.ceil(metrics.actualBoundingBoxRight);
    const ascent = Math.ceil(metrics.actualBoundingBoxAscent);
    const inkHeight = ascent + Math.ceil(metrics.actualBoundingBoxDescent);
    if (inkWidth <= 0 || inkHeight <= 0) {
        return null;
    }
    const padding = Math.ceil(size * PADDING_RATIO);
    canvas.width = inkWidth + padding * 2;
    canvas.height = inkHeight + padding * 2;
    // Resizing a canvas resets its drawing state.
    context.font = fontOf(size, bold);
    context.fillStyle = color;
    context.textBaseline = "alphabetic";
    context.fillText(content, padding + left, padding + ascent);
    return { dataUrl: canvas.toDataURL(PNG_MIME), width: canvas.width, height: canvas.height };
}

// The base64 part of a data URL.
export function dataUrlPayload(dataUrl: string): string {
    return dataUrl.substring(dataUrl.indexOf(DATA_URL_SEPARATOR) + 1);
}

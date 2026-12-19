// Where a watermark or a page number ends up on a page. Mirrors the placement rules of
// src-tauri/src/pdf/service/stamp.rs, so the preview shows what the saved file will.
// Lengths are in points. The origin is the bottom-left corner of the page as it is displayed.
import type { Anchor } from "../types/dto";

export interface Size {
    width: number;
    height: number;
}

export interface Point {
    x: number;
    y: number;
}

type Align = "start" | "middle" | "end";

const MM_PER_INCH = 25.4;
const POINTS_PER_INCH = 72;
const HALF_TURN_DEGREES = 180;
// Cap height of Helvetica as a share of the font size, from the Adobe font metrics.
const HELVETICA_CAP_HEIGHT = 0.718;
const NUMBER_PLACEHOLDER = "{n}";
const TOTAL_PLACEHOLDER = "{total}";
// Characters the page number font has metrics for.
const PRINTABLE_ASCII = /^[\x20-\x7E]*$/;

// In reading order, as a 3 x 3 grid shows them.
export const ANCHORS: Anchor[] = [
    "topLeft",
    "topCenter",
    "topRight",
    "middleLeft",
    "center",
    "middleRight",
    "bottomLeft",
    "bottomCenter",
    "bottomRight",
];

// `vertical` runs from the bottom of the page to its top.
const ALIGNMENT: Record<Anchor, { horizontal: Align; vertical: Align }> = {
    topLeft: { horizontal: "start", vertical: "end" },
    topCenter: { horizontal: "middle", vertical: "end" },
    topRight: { horizontal: "end", vertical: "end" },
    middleLeft: { horizontal: "start", vertical: "middle" },
    center: { horizontal: "middle", vertical: "middle" },
    middleRight: { horizontal: "end", vertical: "middle" },
    bottomLeft: { horizontal: "start", vertical: "start" },
    bottomCenter: { horizontal: "middle", vertical: "start" },
    bottomRight: { horizontal: "end", vertical: "start" },
};

export function mmToPoints(mm: number): number {
    return (mm / MM_PER_INCH) * POINTS_PER_INCH;
}

export function horizontalAlign(anchor: Anchor): Align {
    return ALIGNMENT[anchor].horizontal;
}

function along(align: Align, pageLength: number, length: number, margin: number): number {
    switch (align) {
        case "start":
            return margin + length / 2;
        case "middle":
            return pageLength / 2;
        case "end":
            return pageLength - margin - length / 2;
    }
}

// Centre of a box placed at `anchor`, `margin` away from the page edges the anchor touches.
export function anchorCentre(page: Size, box: Size, anchor: Anchor, margin: number): Point {
    const { horizontal, vertical } = ALIGNMENT[anchor];
    return { x: along(horizontal, page.width, box.width, margin), y: along(vertical, page.height, box.height, margin) };
}

// Box around a rectangle turned about its centre.
export function rotatedBounds(size: Size, degrees: number): Size {
    const radians = (degrees / HALF_TURN_DEGREES) * Math.PI;
    const sin = Math.abs(Math.sin(radians));
    const cos = Math.abs(Math.cos(radians));
    return { width: size.width * cos + size.height * sin, height: size.width * sin + size.height * cos };
}

export function capHeight(fontSize: number): number {
    return fontSize * HELVETICA_CAP_HEIGHT;
}

export function fillTemplate(template: string, number: number, total: number): string {
    return template.split(NUMBER_PLACEHOLDER).join(String(number)).split(TOTAL_PLACEHOLDER).join(String(total));
}

export function isPrintableAscii(text: string): boolean {
    return PRINTABLE_ASCII.test(text);
}

// Loads info and a first-page thumbnail for PDFs shown as cards.
import { pdfApi } from "./api";
import { THUMBNAIL_WIDTH } from "./constants";
import { newId } from "./ids";
import { logger } from "./logger";
import type { PdfInfo, PdfSource } from "../types/dto";
import type { Size } from "../utils/stampLayout";

export interface PdfItem {
    id: string;
    path: string;
    password?: string;
    info?: PdfInfo;
    thumbnail?: string;
    // Size of the first page as it is displayed, in points.
    pageSize?: Size;
    error?: string;
}

const FIRST_PAGE = 1;

export function createPdfItems(paths: string[]): PdfItem[] {
    return paths.map((path) => ({ id: newId(), path }));
}

export function toSource(item: PdfItem): PdfSource {
    return { path: item.path, password: item.password };
}

// Resolves the item's info and thumbnail. A wrong or missing password leaves needsPassword set.
export async function loadPdfItem(item: PdfItem): Promise<PdfItem> {
    const source = toSource(item);
    const info = await pdfApi.getPdfInfo(source);
    if (info.needsPassword) {
        return { ...item, info, thumbnail: undefined, pageSize: undefined };
    }
    try {
        const [thumbnail] = await pdfApi.getPageThumbnails({ source, pages: [FIRST_PAGE], maxWidth: THUMBNAIL_WIDTH });
        const pageSize = thumbnail && { width: thumbnail.pageWidth, height: thumbnail.pageHeight };
        return { ...item, info, thumbnail: thumbnail?.dataUrl, pageSize };
    } catch (error) {
        logger.warn(`thumbnail failed for ${item.path}`, error);
        return { ...item, info };
    }
}

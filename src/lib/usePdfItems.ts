// A list of PDFs shown as cards: adds files, reads their info and thumbnail, handles unlocking.
import { useCallback, useState } from "react";
import { useTranslation } from "react-i18next";

import { describeError } from "./errors";
import { logger } from "./logger";
import { createPdfItems, loadPdfItem, PdfItem } from "./pdfItems";

export function usePdfItems() {
    const { t } = useTranslation();
    const [items, setItems] = useState<PdfItem[]>([]);

    const replace = useCallback(
        (updated: PdfItem) => setItems((current) => current.map((item) => (item.id === updated.id ? updated : item))),
        [],
    );

    const refresh = useCallback(
        (item: PdfItem) => {
            loadPdfItem(item)
                .then(replace)
                .catch((error) => {
                    logger.error(`reading ${item.path} failed`, error);
                    replace({ ...item, error: describeError(t, error) });
                });
        },
        [replace, t],
    );

    const addFiles = useCallback(
        (paths: string[]) => {
            const added = createPdfItems(paths);
            setItems((current) => [...current, ...added]);
            added.forEach(refresh);
        },
        [refresh],
    );

    const remove = useCallback((id: string) => setItems((current) => current.filter((item) => item.id !== id)), []);
    const unlock = useCallback((item: PdfItem, password: string) => refresh({ ...item, password }), [refresh]);
    const clear = useCallback(() => setItems([]), []);
    // Files that could not be read stay at the end, outside the sortable part.
    const reorder = useCallback(
        (ordered: PdfItem[]) => setItems((current) => [...ordered, ...current.filter((item) => item.error)]),
        [],
    );

    const usable = items.filter((item) => !item.error);
    const failed = items.filter((item) => item.error);
    // Every listed file has been read and, where needed, unlocked.
    const ready = usable.length > 0 && failed.length === 0 && usable.every((item) => item.info && !item.info.needsPassword);

    return { items, usable, failed, ready, addFiles, remove, unlock, clear, reorder };
}

export type PdfItemList = ReturnType<typeof usePdfItems>;

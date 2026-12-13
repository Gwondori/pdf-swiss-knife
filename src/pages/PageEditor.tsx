import { useEffect, useState } from "react";
import { Button, Group, Text } from "@mantine/core";
import { useTranslation } from "react-i18next";

import PdfPicker, { LoadedPdf } from "../components/PdfPicker";
import ResultPanel from "../components/ResultPanel";
import SortableGrid from "../components/SortableGrid";
import ThumbnailCard from "../components/ThumbnailCard";
import ToolPage from "../components/ToolPage";
import { pdfApi } from "../lib/api";
import { THUMBNAIL_BATCH_SIZE, THUMBNAIL_WIDTH } from "../lib/constants";
import { PDF_EXTENSIONS, pickSavePath } from "../lib/dialogs";
import { logger } from "../lib/logger";
import { useTask } from "../lib/useTask";
import { rotateBy, ROTATE_STEP } from "../utils/format";
import { suggestName } from "../utils/path";

interface PageItem {
    id: string;
    page: number;
    rotation: number;
}

function initialPages(pageCount: number): PageItem[] {
    return Array.from({ length: pageCount }, (_, index) => ({ id: String(index + 1), page: index + 1, rotation: 0 }));
}

function PageEditor() {
    const { t } = useTranslation();
    const { busy, run } = useTask();
    const [pdf, setPdf] = useState<LoadedPdf | null>(null);
    const [pages, setPages] = useState<PageItem[]>([]);
    const [thumbnails, setThumbnails] = useState<Record<number, string>>({});
    const [outputs, setOutputs] = useState<string[]>([]);

    useEffect(() => {
        setThumbnails({});
        setPages(pdf ? initialPages(pdf.info.pageCount) : []);
        if (!pdf) {
            return;
        }
        let cancelled = false;
        const loadBatches = async () => {
            for (let start = 1; start <= pdf.info.pageCount && !cancelled; start += THUMBNAIL_BATCH_SIZE) {
                const end = Math.min(start + THUMBNAIL_BATCH_SIZE - 1, pdf.info.pageCount);
                const batch = Array.from({ length: end - start + 1 }, (_, index) => start + index);
                try {
                    const rendered = await pdfApi.getPageThumbnails({ source: pdf.source, pages: batch, maxWidth: THUMBNAIL_WIDTH });
                    if (!cancelled) {
                        setThumbnails((current) => ({
                            ...current,
                            ...Object.fromEntries(rendered.map((thumb) => [thumb.page, thumb.dataUrl])),
                        }));
                    }
                } catch (error) {
                    logger.warn(`page thumbnails ${start}-${end} failed`, error);
                }
            }
        };
        void loadBatches();
        return () => {
            cancelled = true;
        };
    }, [pdf]);

    const rotate = (id: string, delta: number) =>
        setPages((current) => current.map((page) => (page.id === id ? { ...page, rotation: rotateBy(page.rotation, delta) } : page)));

    const handleRun = async () => {
        if (!pdf) {
            return;
        }
        const outputPath = await pickSavePath(
            suggestName(pdf.source.path, t("pages.suffix"), PDF_EXTENSIONS[0]),
            t("common.pdfFilter"),
            PDF_EXTENSIONS,
        );
        if (!outputPath) {
            return;
        }
        const result = await run(
            t("tools.pages.name"),
            () =>
                pdfApi.editPages({
                    source: pdf.source,
                    pages: pages.map(({ page, rotation }) => ({ page, rotation })),
                    outputPath,
                }),
            (value) => t("common.savedFiles", { count: value.outputPaths.length }),
        );
        if (result) {
            setOutputs(result.outputPaths);
        }
    };

    return (
        <ToolPage title={t("tools.pages.name")} description={t("tools.pages.description")}>
            <PdfPicker value={pdf} onChange={setPdf} />
            {pdf && (
                <>
                    <Group justify="space-between">
                        <Text size="sm" c="dimmed">
                            {t("pages.hint")}
                        </Text>
                        <Button variant="subtle" onClick={() => setPages(initialPages(pdf.info.pageCount))}>
                            {t("pages.restore")}
                        </Button>
                    </Group>
                    <SortableGrid
                        items={pages}
                        onReorder={setPages}
                        renderItem={(item, index) => (
                            <ThumbnailCard
                                src={thumbnails[item.page]}
                                title={t("common.page", { page: item.page })}
                                subtitle={`#${index + 1}`}
                                rotation={item.rotation}
                                onRotateLeft={() => rotate(item.id, -ROTATE_STEP)}
                                onRotateRight={() => rotate(item.id, ROTATE_STEP)}
                                onRemove={() => setPages((current) => current.filter((page) => page.id !== item.id))}
                            />
                        )}
                    />
                </>
            )}
            <Group>
                <Button onClick={handleRun} loading={busy} disabled={!pdf || pages.length === 0}>
                    {t("common.run")}
                </Button>
            </Group>
            <ResultPanel paths={outputs} />
        </ToolPage>
    );
}

export default PageEditor;

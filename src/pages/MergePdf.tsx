import { useState } from "react";
import { Alert, Button, Group, Text } from "@mantine/core";
import { useTranslation } from "react-i18next";

import FileDropZone from "../components/FileDropZone";
import PdfItemCard from "../components/PdfItemCard";
import ResultPanel from "../components/ResultPanel";
import SortableGrid from "../components/SortableGrid";
import ToolPage from "../components/ToolPage";
import { pdfApi } from "../lib/api";
import { PDF_EXTENSIONS, pickSavePath } from "../lib/dialogs";
import { describeError } from "../lib/errors";
import { logger } from "../lib/logger";
import { createPdfItems, loadPdfItem, PdfItem } from "../lib/pdfItems";
import { useTask } from "../lib/useTask";

const MIN_MERGE_FILES = 2;

function MergePdf() {
    const { t } = useTranslation();
    const { busy, run } = useTask();
    const [items, setItems] = useState<PdfItem[]>([]);
    const [outputs, setOutputs] = useState<string[]>([]);

    const replaceItem = (updated: PdfItem) =>
        setItems((current) => current.map((item) => (item.id === updated.id ? updated : item)));

    const refresh = (item: PdfItem) => {
        loadPdfItem(item)
            .then(replaceItem)
            .catch((error) => {
                logger.error(`reading ${item.path} failed`, error);
                replaceItem({ ...item, error: describeError(t, error) });
            });
    };

    const addFiles = (paths: string[]) => {
        const added = createPdfItems(paths);
        setItems((current) => [...current, ...added]);
        added.forEach(refresh);
    };

    const ready = items.length >= MIN_MERGE_FILES && items.every((item) => item.info && !item.info.needsPassword);

    const handleRun = async () => {
        const outputPath = await pickSavePath(t("merge.defaultName"), t("common.pdfFilter"), PDF_EXTENSIONS);
        if (!outputPath) {
            return;
        }
        const result = await run(
            t("tools.merge.name"),
            () =>
                pdfApi.mergePdfs({
                    sources: items.map(({ path, password }) => ({ path, password })),
                    outputPath,
                }),
            (value) => t("common.savedFiles", { count: value.outputPaths.length }),
        );
        if (result) {
            setOutputs(result.outputPaths);
        }
    };

    const errors = items.filter((item) => item.error);

    return (
        <ToolPage title={t("tools.merge.name")} description={t("tools.merge.description")}>
            <FileDropZone
                extensions={PDF_EXTENSIONS}
                filterName={t("common.pdfFilter")}
                multiple
                onFiles={addFiles}
                compact={items.length > 0}
            />
            {errors.map((item) => (
                <Alert key={item.id} color="red" withCloseButton onClose={() => setItems((c) => c.filter((i) => i.id !== item.id))}>
                    {item.path}: {item.error}
                </Alert>
            ))}
            {items.length > 0 && (
                <>
                    <Group justify="space-between">
                        <Text size="sm" c="dimmed">
                            {t("common.dragToReorder")}
                        </Text>
                        <Button variant="subtle" color="red" onClick={() => setItems([])}>
                            {t("common.clear")}
                        </Button>
                    </Group>
                    <SortableGrid
                        items={items.filter((item) => !item.error)}
                        onReorder={(ordered) => setItems([...ordered, ...errors])}
                        renderItem={(item) => (
                            <PdfItemCard
                                item={item}
                                onRemove={() => setItems((current) => current.filter((entry) => entry.id !== item.id))}
                                onUnlock={(password) => refresh({ ...item, password })}
                            />
                        )}
                    />
                </>
            )}
            {items.length > 0 && items.length < MIN_MERGE_FILES && <Text c="dimmed">{t("merge.needTwo")}</Text>}
            <Group>
                <Button onClick={handleRun} loading={busy} disabled={!ready}>
                    {t("common.run")}
                </Button>
            </Group>
            <ResultPanel paths={outputs} />
        </ToolPage>
    );
}

export default MergePdf;

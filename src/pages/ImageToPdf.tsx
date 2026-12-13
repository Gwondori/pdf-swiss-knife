import { useState } from "react";
import { Button, Group, NumberInput, Radio, SegmentedControl, Stack, Text } from "@mantine/core";
import { useTranslation } from "react-i18next";

import FileDropZone from "../components/FileDropZone";
import ResultPanel from "../components/ResultPanel";
import SortableGrid from "../components/SortableGrid";
import ThumbnailCard from "../components/ThumbnailCard";
import ToolPage from "../components/ToolPage";
import { pdfApi } from "../lib/api";
import { DEFAULT_A4_MARGIN_MM, MAX_A4_MARGIN_MM, THUMBNAIL_WIDTH } from "../lib/constants";
import { IMAGE_EXTENSIONS, PDF_EXTENSIONS, pickDirectory, pickSavePath } from "../lib/dialogs";
import { newId } from "../lib/ids";
import { logger } from "../lib/logger";
import { useTask } from "../lib/useTask";
import type { ImageToPdfOutput, PageSizeMode } from "../types/dto";
import { rotateBy, ROTATE_STEP } from "../utils/format";
import { baseName } from "../utils/path";

interface ImageItem {
    id: string;
    path: string;
    rotation: number;
    thumbnail?: string;
}

type OutputKind = ImageToPdfOutput["kind"];
type PageSizeKind = PageSizeMode["kind"];

function ImageToPdf() {
    const { t } = useTranslation();
    const { busy, run } = useTask();
    const [items, setItems] = useState<ImageItem[]>([]);
    const [outputKind, setOutputKind] = useState<OutputKind>("merge");
    const [pageSizeKind, setPageSizeKind] = useState<PageSizeKind>("original");
    const [marginMm, setMarginMm] = useState<number>(DEFAULT_A4_MARGIN_MM);
    const [outputs, setOutputs] = useState<string[]>([]);

    const addImages = (paths: string[]) => {
        const added = paths.map((path) => ({ id: newId(), path, rotation: 0 }));
        setItems((current) => [...current, ...added]);
        added.forEach((item) => {
            pdfApi
                .getImageThumbnail(item.path, THUMBNAIL_WIDTH)
                .then((thumbnail) =>
                    setItems((current) => current.map((entry) => (entry.id === item.id ? { ...entry, thumbnail } : entry))),
                )
                .catch((error) => logger.warn(`thumbnail failed for ${item.path}`, error));
        });
    };

    const rotate = (id: string, delta: number) =>
        setItems((current) =>
            current.map((item) => (item.id === id ? { ...item, rotation: rotateBy(item.rotation, delta) } : item)),
        );

    const handleRun = async () => {
        const output = await chooseOutput(outputKind);
        if (!output) {
            return;
        }
        const pageSize: PageSizeMode = pageSizeKind === "a4Fit" ? { kind: "a4Fit", marginMm } : { kind: "original" };
        const result = await run(
            t("tools.imageToPdf.name"),
            () =>
                pdfApi.imagesToPdf({
                    images: items.map(({ path, rotation }) => ({ path, rotation })),
                    pageSize,
                    output,
                }),
            (value) => t("common.savedFiles", { count: value.outputPaths.length }),
        );
        if (result) {
            setOutputs(result.outputPaths);
        }
    };

    const chooseOutput = async (kind: OutputKind): Promise<ImageToPdfOutput | null> => {
        if (kind === "split") {
            const outputDir = await pickDirectory(t("common.chooseFolder"));
            return outputDir ? { kind, outputDir } : null;
        }
        const outputPath = await pickSavePath(t("imageToPdf.defaultName"), t("common.pdfFilter"), PDF_EXTENSIONS);
        return outputPath ? { kind, outputPath } : null;
    };

    return (
        <ToolPage title={t("tools.imageToPdf.name")} description={t("tools.imageToPdf.description")}>
            <FileDropZone
                extensions={IMAGE_EXTENSIONS}
                filterName={t("common.imageFilter")}
                multiple
                onFiles={addImages}
                compact={items.length > 0}
            />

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
                        items={items}
                        onReorder={setItems}
                        renderItem={(item, index) => (
                            <ThumbnailCard
                                src={item.thumbnail}
                                title={baseName(item.path)}
                                subtitle={`#${index + 1}`}
                                rotation={item.rotation}
                                onRotateLeft={() => rotate(item.id, -ROTATE_STEP)}
                                onRotateRight={() => rotate(item.id, ROTATE_STEP)}
                                onRemove={() => setItems((current) => current.filter((entry) => entry.id !== item.id))}
                            />
                        )}
                    />
                </>
            )}

            <Stack gap="sm">
                <Text fw={500}>{t("imageToPdf.output")}</Text>
                <SegmentedControl
                    value={outputKind}
                    onChange={(value) => setOutputKind(value as OutputKind)}
                    data={[
                        { value: "merge", label: t("imageToPdf.merge") },
                        { value: "split", label: t("imageToPdf.split") },
                    ]}
                />
                <Radio.Group
                    label={t("imageToPdf.pageSize")}
                    value={pageSizeKind}
                    onChange={(value) => setPageSizeKind(value as PageSizeKind)}
                >
                    <Group mt="xs">
                        <Radio value="original" label={t("imageToPdf.original")} />
                        <Radio value="a4Fit" label={t("imageToPdf.a4Fit")} />
                    </Group>
                </Radio.Group>
                {pageSizeKind === "a4Fit" && (
                    <NumberInput
                        label={t("imageToPdf.margin")}
                        value={marginMm}
                        onChange={(value) => setMarginMm(Number(value) || 0)}
                        min={0}
                        max={MAX_A4_MARGIN_MM}
                        maw={200}
                    />
                )}
            </Stack>

            <Group>
                <Button onClick={handleRun} loading={busy} disabled={items.length === 0}>
                    {t("common.run")}
                </Button>
            </Group>
            <ResultPanel paths={outputs} />
        </ToolPage>
    );
}

export default ImageToPdf;

import { useState } from "react";
import { Button, Group, NumberInput, SegmentedControl, Stack, Text, TextInput } from "@mantine/core";
import { useTranslation } from "react-i18next";

import FailureList from "../components/FailureList";
import PdfItemList from "../components/PdfItemList";
import ResultPanel from "../components/ResultPanel";
import RunBar from "../components/RunBar";
import ToolPage from "../components/ToolPage";
import { pdfApi } from "../lib/api";
import { DEFAULT_RENDER_DPI, DPI_PRESETS, MAX_RENDER_DPI, MIN_RENDER_DPI } from "../lib/constants";
import { pickDirectory } from "../lib/dialogs";
import { toSource } from "../lib/pdfItems";
import { BatchFailure, useBatchTask } from "../lib/useBatchTask";
import { usePdfItems } from "../lib/usePdfItems";
import type { ImageFormat } from "../types/dto";

const FORMATS: { value: ImageFormat; label: string }[] = [
    { value: "png", label: "PNG" },
    { value: "jpeg", label: "JPEG" },
];

function PdfToImage() {
    const { t } = useTranslation();
    const { busy, progress, run } = useBatchTask();
    const list = usePdfItems();
    const [format, setFormat] = useState<ImageFormat>("png");
    const [dpi, setDpi] = useState<number>(DEFAULT_RENDER_DPI);
    const [pages, setPages] = useState("");
    const [outputs, setOutputs] = useState<string[]>([]);
    const [failures, setFailures] = useState<BatchFailure[]>([]);

    const handleRun = async () => {
        const outputDir = await pickDirectory(t("common.chooseFolder"));
        if (!outputDir) {
            return;
        }
        const result = await run(t("tools.pdfToImage.name"), list.usable, (item) =>
            pdfApi.pdfToImages({ source: toSource(item), dpi, format, pages: pages.trim() || undefined, outputDir }),
        );
        setOutputs(result.values.flatMap((value) => value.outputPaths));
        setFailures(result.failures);
    };

    return (
        <ToolPage title={t("tools.pdfToImage.name")} description={t("tools.pdfToImage.description")}>
            <PdfItemList list={list} />
            <Stack gap="sm">
                <Text fw={500}>{t("pdfToImage.format")}</Text>
                <SegmentedControl value={format} onChange={(value) => setFormat(value as ImageFormat)} data={FORMATS} maw={240} />
                <Group align="flex-end">
                    <NumberInput
                        label={t("pdfToImage.dpi")}
                        value={dpi}
                        onChange={(value) => setDpi(Number(value) || DEFAULT_RENDER_DPI)}
                        min={MIN_RENDER_DPI}
                        max={MAX_RENDER_DPI}
                        maw={160}
                    />
                    {DPI_PRESETS.map((preset) => (
                        <Button key={preset} variant={dpi === preset ? "filled" : "default"} size="xs" onClick={() => setDpi(preset)}>
                            {preset}
                        </Button>
                    ))}
                </Group>
                <TextInput
                    label={t("pdfToImage.pages")}
                    description={t("pdfToImage.pagesHint")}
                    value={pages}
                    onChange={(event) => setPages(event.currentTarget.value)}
                    maw={400}
                />
            </Stack>
            <RunBar onRun={handleRun} busy={busy} disabled={!list.ready} progress={progress} />
            <ResultPanel paths={outputs} />
            <FailureList failures={failures} />
        </ToolPage>
    );
}

export default PdfToImage;

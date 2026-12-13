import { useState } from "react";
import { Button, Group, NumberInput, SegmentedControl, Stack, Text, TextInput } from "@mantine/core";
import { useTranslation } from "react-i18next";

import PdfPicker, { LoadedPdf } from "../components/PdfPicker";
import ResultPanel from "../components/ResultPanel";
import ToolPage from "../components/ToolPage";
import { pdfApi } from "../lib/api";
import { DEFAULT_RENDER_DPI, DPI_PRESETS, MAX_RENDER_DPI, MIN_RENDER_DPI } from "../lib/constants";
import { pickDirectory } from "../lib/dialogs";
import { useTask } from "../lib/useTask";
import type { ImageFormat } from "../types/dto";

const FORMATS: { value: ImageFormat; label: string }[] = [
    { value: "png", label: "PNG" },
    { value: "jpeg", label: "JPEG" },
];

function PdfToImage() {
    const { t } = useTranslation();
    const { busy, run } = useTask();
    const [pdf, setPdf] = useState<LoadedPdf | null>(null);
    const [format, setFormat] = useState<ImageFormat>("png");
    const [dpi, setDpi] = useState<number>(DEFAULT_RENDER_DPI);
    const [pages, setPages] = useState("");
    const [outputs, setOutputs] = useState<string[]>([]);

    const handleRun = async () => {
        if (!pdf) {
            return;
        }
        const outputDir = await pickDirectory(t("common.chooseFolder"));
        if (!outputDir) {
            return;
        }
        const result = await run(
            t("tools.pdfToImage.name"),
            () => pdfApi.pdfToImages({ source: pdf.source, dpi, format, pages: pages.trim() || undefined, outputDir }),
            (value) => t("common.savedFiles", { count: value.outputPaths.length }),
        );
        if (result) {
            setOutputs(result.outputPaths);
        }
    };

    return (
        <ToolPage title={t("tools.pdfToImage.name")} description={t("tools.pdfToImage.description")}>
            <PdfPicker value={pdf} onChange={setPdf} />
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
            <Group>
                <Button onClick={handleRun} loading={busy} disabled={!pdf}>
                    {t("common.run")}
                </Button>
            </Group>
            <ResultPanel paths={outputs} />
        </ToolPage>
    );
}

export default PdfToImage;

import { useState } from "react";
import { Button, Group, Radio, Stack, Text } from "@mantine/core";
import { useTranslation } from "react-i18next";

import PdfPicker, { LoadedPdf } from "../components/PdfPicker";
import ResultPanel from "../components/ResultPanel";
import ToolPage from "../components/ToolPage";
import { pdfApi } from "../lib/api";
import { PDF_EXTENSIONS, pickSavePath } from "../lib/dialogs";
import { useTask } from "../lib/useTask";
import type { CompressLevel, CompressResult } from "../types/dto";
import { formatBytes, savedPercent } from "../utils/format";
import { suggestName } from "../utils/path";

const LEVELS: CompressLevel[] = ["lossless", "low", "medium", "high"];

function CompressPdf() {
    const { t } = useTranslation();
    const { busy, run } = useTask();
    const [pdf, setPdf] = useState<LoadedPdf | null>(null);
    const [level, setLevel] = useState<CompressLevel>("medium");
    const [result, setResult] = useState<CompressResult | null>(null);

    const summary = (value: CompressResult) =>
        t("compress.result", {
            original: formatBytes(value.originalSize),
            compressed: formatBytes(value.compressedSize),
            percent: savedPercent(value.originalSize, value.compressedSize),
        });

    const handleRun = async () => {
        if (!pdf) {
            return;
        }
        const outputPath = await pickSavePath(
            suggestName(pdf.source.path, t("compress.suffix"), PDF_EXTENSIONS[0]),
            t("common.pdfFilter"),
            PDF_EXTENSIONS,
        );
        if (!outputPath) {
            return;
        }
        const value = await run(t("tools.compress.name"), () => pdfApi.compressPdf({ source: pdf.source, level, outputPath }), summary);
        if (value) {
            setResult(value);
        }
    };

    return (
        <ToolPage title={t("tools.compress.name")} description={t("tools.compress.description")}>
            <PdfPicker value={pdf} onChange={setPdf} />
            <Radio.Group label={t("compress.level")} value={level} onChange={(value) => setLevel(value as CompressLevel)}>
                <Stack gap="xs" mt="xs">
                    {LEVELS.map((entry) => (
                        <Radio
                            key={entry}
                            value={entry}
                            label={
                                <div>
                                    <Text size="sm" fw={500}>
                                        {t(`compress.${entry}`)}
                                    </Text>
                                    <Text size="xs" c="dimmed">
                                        {t(`compress.${entry}Hint`)}
                                    </Text>
                                </div>
                            }
                        />
                    ))}
                </Stack>
            </Radio.Group>
            <Group>
                <Button onClick={handleRun} loading={busy} disabled={!pdf}>
                    {t("common.run")}
                </Button>
            </Group>
            {result && <ResultPanel paths={[result.outputPath]} detail={summary(result)} />}
        </ToolPage>
    );
}

export default CompressPdf;

import { useState } from "react";
import { Radio, Stack, Text } from "@mantine/core";
import { useTranslation } from "react-i18next";

import FailureList from "../components/FailureList";
import PdfItemList from "../components/PdfItemList";
import ResultPanel from "../components/ResultPanel";
import RunBar from "../components/RunBar";
import ToolPage from "../components/ToolPage";
import { pdfApi } from "../lib/api";
import { pickOutputTarget } from "../lib/outputTarget";
import { toSource } from "../lib/pdfItems";
import { BatchFailure, useBatchTask } from "../lib/useBatchTask";
import { usePdfItems } from "../lib/usePdfItems";
import type { CompressLevel, CompressResult } from "../types/dto";
import { formatBytes, savedPercent } from "../utils/format";

const LEVELS: CompressLevel[] = ["lossless", "low", "medium", "high"];

function CompressPdf() {
    const { t } = useTranslation();
    const { busy, progress, run } = useBatchTask();
    const list = usePdfItems();
    const [level, setLevel] = useState<CompressLevel>("medium");
    const [results, setResults] = useState<CompressResult[]>([]);
    const [failures, setFailures] = useState<BatchFailure[]>([]);

    // Sizes are added up, so a batch reports what it saved in total.
    const summary = (values: CompressResult[]) => {
        const original = values.reduce((total, value) => total + value.originalSize, 0);
        const compressed = values.reduce((total, value) => total + value.compressedSize, 0);
        return t("compress.result", {
            original: formatBytes(original),
            compressed: formatBytes(compressed),
            percent: savedPercent(original, compressed),
        });
    };

    const handleRun = async () => {
        const resolveOutput = await pickOutputTarget(list.usable.map((item) => item.path), t("compress.suffix"), t);
        if (!resolveOutput) {
            return;
        }
        const result = await run(t("tools.compress.name"), list.usable, async (item) =>
            pdfApi.compressPdf({ source: toSource(item), level, outputPath: await resolveOutput(item.path) }),
        );
        setResults(result.values);
        setFailures(result.failures);
    };

    return (
        <ToolPage title={t("tools.compress.name")} description={t("tools.compress.description")}>
            <PdfItemList list={list} />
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
            <RunBar onRun={handleRun} busy={busy} disabled={!list.ready} progress={progress} />
            {results.length > 0 && <ResultPanel paths={results.map((value) => value.outputPath)} detail={summary(results)} />}
            <FailureList failures={failures} />
        </ToolPage>
    );
}

export default CompressPdf;

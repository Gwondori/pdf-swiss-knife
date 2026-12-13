import { useState } from "react";
import { Button, Group, NumberInput, SegmentedControl, Stack, Text, TextInput } from "@mantine/core";
import { useTranslation } from "react-i18next";

import PdfPicker, { LoadedPdf } from "../components/PdfPicker";
import ResultPanel from "../components/ResultPanel";
import ToolPage from "../components/ToolPage";
import { pdfApi } from "../lib/api";
import { DEFAULT_SPLIT_EVERY } from "../lib/constants";
import { pickDirectory } from "../lib/dialogs";
import { useTask } from "../lib/useTask";
import type { SplitMode } from "../types/dto";

type SplitKind = SplitMode["kind"];

function SplitPdf() {
    const { t } = useTranslation();
    const { busy, run } = useTask();
    const [pdf, setPdf] = useState<LoadedPdf | null>(null);
    const [kind, setKind] = useState<SplitKind>("ranges");
    const [everyN, setEveryN] = useState<number>(DEFAULT_SPLIT_EVERY);
    const [ranges, setRanges] = useState("");
    const [outputs, setOutputs] = useState<string[]>([]);

    const buildMode = (): SplitMode => {
        switch (kind) {
            case "eachPage":
                return { kind };
            case "everyN":
                return { kind, count: everyN };
            case "ranges":
                return { kind, ranges };
        }
    };

    const valid = pdf !== null && (kind !== "ranges" || ranges.trim().length > 0) && (kind !== "everyN" || everyN > 0);

    const handleRun = async () => {
        if (!pdf) {
            return;
        }
        const outputDir = await pickDirectory(t("common.chooseFolder"));
        if (!outputDir) {
            return;
        }
        const result = await run(
            t("tools.split.name"),
            () => pdfApi.splitPdf({ source: pdf.source, mode: buildMode(), outputDir }),
            (value) => t("common.savedFiles", { count: value.outputPaths.length }),
        );
        if (result) {
            setOutputs(result.outputPaths);
        }
    };

    return (
        <ToolPage title={t("tools.split.name")} description={t("tools.split.description")}>
            <PdfPicker value={pdf} onChange={setPdf} />
            <Stack gap="sm">
                <Text fw={500}>{t("split.mode")}</Text>
                <SegmentedControl
                    value={kind}
                    onChange={(value) => setKind(value as SplitKind)}
                    data={[
                        { value: "ranges", label: t("split.ranges") },
                        { value: "everyN", label: t("split.everyN") },
                        { value: "eachPage", label: t("split.eachPage") },
                    ]}
                />
                {kind === "ranges" && (
                    <TextInput
                        label={t("split.rangesLabel")}
                        description={t("split.rangesHint")}
                        value={ranges}
                        onChange={(event) => setRanges(event.currentTarget.value)}
                        maw={400}
                    />
                )}
                {kind === "everyN" && (
                    <NumberInput
                        label={t("split.count")}
                        value={everyN}
                        onChange={(value) => setEveryN(Number(value) || 0)}
                        min={1}
                        max={pdf?.info.pageCount}
                        maw={200}
                    />
                )}
            </Stack>
            <Group>
                <Button onClick={handleRun} loading={busy} disabled={!valid}>
                    {t("common.run")}
                </Button>
            </Group>
            <ResultPanel paths={outputs} />
        </ToolPage>
    );
}

export default SplitPdf;

import { useState } from "react";
import { Button, Group, Text } from "@mantine/core";
import { useTranslation } from "react-i18next";

import PdfItemList from "../components/PdfItemList";
import ResultPanel from "../components/ResultPanel";
import ToolPage from "../components/ToolPage";
import { pdfApi } from "../lib/api";
import { PDF_EXTENSIONS, pickSavePath } from "../lib/dialogs";
import { toSource } from "../lib/pdfItems";
import { usePdfItems } from "../lib/usePdfItems";
import { useTask } from "../lib/useTask";

const MIN_MERGE_FILES = 2;

function MergePdf() {
    const { t } = useTranslation();
    const { busy, run } = useTask();
    const list = usePdfItems();
    const [outputs, setOutputs] = useState<string[]>([]);

    const ready = list.ready && list.usable.length >= MIN_MERGE_FILES;

    const handleRun = async () => {
        const outputPath = await pickSavePath(t("merge.defaultName"), t("common.pdfFilter"), PDF_EXTENSIONS);
        if (!outputPath) {
            return;
        }
        const result = await run(
            t("tools.merge.name"),
            () => pdfApi.mergePdfs({ sources: list.usable.map(toSource), outputPath }),
            (value) => t("common.savedFiles", { count: value.outputPaths.length }),
        );
        if (result) {
            setOutputs(result.outputPaths);
        }
    };

    return (
        <ToolPage title={t("tools.merge.name")} description={t("tools.merge.description")}>
            <PdfItemList list={list} ordered />
            {list.items.length > 0 && list.usable.length < MIN_MERGE_FILES && <Text c="dimmed">{t("merge.needTwo")}</Text>}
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

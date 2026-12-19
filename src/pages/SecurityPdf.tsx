import { useState } from "react";
import { Alert, Checkbox, PasswordInput, Stack, Tabs, Text } from "@mantine/core";
import { useTranslation } from "react-i18next";

import FailureList from "../components/FailureList";
import PdfItemList from "../components/PdfItemList";
import ResultPanel from "../components/ResultPanel";
import RunBar from "../components/RunBar";
import ToolPage from "../components/ToolPage";
import { pdfApi } from "../lib/api";
import { pickOutputTarget } from "../lib/outputTarget";
import { PdfItem, toSource } from "../lib/pdfItems";
import { BatchFailure, useBatchTask } from "../lib/useBatchTask";
import { usePdfItems } from "../lib/usePdfItems";
import type { OperationResult } from "../types/dto";
import { baseName } from "../utils/path";

type SecurityTab = "encrypt" | "decrypt";

function SecurityPdf() {
    const { t } = useTranslation();
    const { busy, progress, run } = useBatchTask();
    const list = usePdfItems();
    const [tab, setTab] = useState<SecurityTab>("encrypt");
    const [userPassword, setUserPassword] = useState("");
    const [ownerPassword, setOwnerPassword] = useState("");
    const [allowPrint, setAllowPrint] = useState(true);
    const [allowCopy, setAllowCopy] = useState(false);
    const [allowModify, setAllowModify] = useState(false);
    const [outputs, setOutputs] = useState<string[]>([]);
    const [failures, setFailures] = useState<BatchFailure[]>([]);

    const changeTab = (value: string | null) => {
        setTab((value as SecurityTab) ?? "encrypt");
        list.clear();
        setOutputs([]);
        setFailures([]);
    };

    const runForEach = async (name: string, suffix: string, task: (item: PdfItem, outputPath: string) => Promise<OperationResult>) => {
        const resolveOutput = await pickOutputTarget(list.usable.map((item) => item.path), suffix, t);
        if (!resolveOutput) {
            return;
        }
        const result = await run(name, list.usable, async (item) => task(item, await resolveOutput(item.path)));
        setOutputs(result.values.flatMap((value) => value.outputPaths));
        setFailures(result.failures);
    };

    const handleEncrypt = () =>
        runForEach(t("security.encryptTab"), t("security.encryptSuffix"), (item, outputPath) =>
            pdfApi.encryptPdf({
                source: toSource(item),
                userPassword,
                ownerPassword: ownerPassword || undefined,
                allowPrint,
                allowCopy,
                allowModify,
                outputPath,
            }),
        );

    const handleDecrypt = () =>
        runForEach(t("security.decryptTab"), t("security.decryptSuffix"), (item, outputPath) =>
            pdfApi.decryptPdf({ source: toSource(item), outputPath }),
        );

    // Removing a password only makes sense for files that have one.
    const notEncrypted = list.usable.filter((item) => item.info && !item.info.needsPassword && !item.info.encrypted);

    return (
        <ToolPage title={t("tools.security.name")} description={t("tools.security.description")}>
            <Tabs value={tab} onChange={changeTab}>
                <Tabs.List>
                    <Tabs.Tab value="encrypt">{t("security.encryptTab")}</Tabs.Tab>
                    <Tabs.Tab value="decrypt">{t("security.decryptTab")}</Tabs.Tab>
                </Tabs.List>
            </Tabs>
            <PdfItemList list={list} />

            {tab === "encrypt" && (
                <Stack gap="md">
                    <PasswordInput
                        label={t("security.userPassword")}
                        value={userPassword}
                        onChange={(event) => setUserPassword(event.currentTarget.value)}
                        maw={400}
                        required
                    />
                    <PasswordInput
                        label={t("security.ownerPassword")}
                        description={t("security.ownerHint")}
                        value={ownerPassword}
                        onChange={(event) => setOwnerPassword(event.currentTarget.value)}
                        maw={400}
                    />
                    <Stack gap="xs">
                        <Checkbox
                            label={t("security.allowPrint")}
                            checked={allowPrint}
                            onChange={(event) => setAllowPrint(event.currentTarget.checked)}
                        />
                        <Checkbox
                            label={t("security.allowCopy")}
                            checked={allowCopy}
                            onChange={(event) => setAllowCopy(event.currentTarget.checked)}
                        />
                        <Checkbox
                            label={t("security.allowModify")}
                            checked={allowModify}
                            onChange={(event) => setAllowModify(event.currentTarget.checked)}
                        />
                    </Stack>
                    <RunBar onRun={handleEncrypt} busy={busy} disabled={!list.ready || userPassword.length === 0} progress={progress} />
                </Stack>
            )}

            {tab === "decrypt" && (
                <Stack gap="md">
                    {notEncrypted.length > 0 && (
                        <Alert color="yellow">
                            <Text size="sm">
                                {t("security.notEncrypted", { names: notEncrypted.map((item) => baseName(item.path)).join(", ") })}
                            </Text>
                        </Alert>
                    )}
                    <RunBar onRun={handleDecrypt} busy={busy} disabled={!list.ready || notEncrypted.length > 0} progress={progress} />
                </Stack>
            )}

            <ResultPanel paths={outputs} />
            <FailureList failures={failures} />
        </ToolPage>
    );
}

export default SecurityPdf;

import { useState } from "react";
import { Alert, Button, Checkbox, Group, PasswordInput, Stack, Tabs, Text } from "@mantine/core";
import { useTranslation } from "react-i18next";

import PdfPicker, { LoadedPdf } from "../components/PdfPicker";
import ResultPanel from "../components/ResultPanel";
import ToolPage from "../components/ToolPage";
import { pdfApi } from "../lib/api";
import { PDF_EXTENSIONS, pickSavePath } from "../lib/dialogs";
import { useTask } from "../lib/useTask";
import { suggestName } from "../utils/path";

type SecurityTab = "encrypt" | "decrypt";

function SecurityPdf() {
    const { t } = useTranslation();
    const { busy, run } = useTask();
    const [tab, setTab] = useState<SecurityTab>("encrypt");
    const [pdf, setPdf] = useState<LoadedPdf | null>(null);
    const [userPassword, setUserPassword] = useState("");
    const [ownerPassword, setOwnerPassword] = useState("");
    const [allowPrint, setAllowPrint] = useState(true);
    const [allowCopy, setAllowCopy] = useState(false);
    const [allowModify, setAllowModify] = useState(false);
    const [outputs, setOutputs] = useState<string[]>([]);

    const changeTab = (value: string | null) => {
        setTab((value as SecurityTab) ?? "encrypt");
        setPdf(null);
        setOutputs([]);
    };

    const saveAs = (suffix: string) =>
        pickSavePath(suggestName(pdf?.source.path ?? "", suffix, PDF_EXTENSIONS[0]), t("common.pdfFilter"), PDF_EXTENSIONS);

    const handleEncrypt = async () => {
        if (!pdf) {
            return;
        }
        const outputPath = await saveAs(t("security.encryptSuffix"));
        if (!outputPath) {
            return;
        }
        const result = await run(
            t("security.encryptTab"),
            () =>
                pdfApi.encryptPdf({
                    source: pdf.source,
                    userPassword,
                    ownerPassword: ownerPassword || undefined,
                    allowPrint,
                    allowCopy,
                    allowModify,
                    outputPath,
                }),
            (value) => t("common.savedFiles", { count: value.outputPaths.length }),
        );
        if (result) {
            setOutputs(result.outputPaths);
        }
    };

    const handleDecrypt = async () => {
        if (!pdf) {
            return;
        }
        const outputPath = await saveAs(t("security.decryptSuffix"));
        if (!outputPath) {
            return;
        }
        const result = await run(
            t("security.decryptTab"),
            () => pdfApi.decryptPdf({ source: pdf.source, outputPath }),
            (value) => t("common.savedFiles", { count: value.outputPaths.length }),
        );
        if (result) {
            setOutputs(result.outputPaths);
        }
    };

    return (
        <ToolPage title={t("tools.security.name")} description={t("tools.security.description")}>
            <Tabs value={tab} onChange={changeTab}>
                <Tabs.List>
                    <Tabs.Tab value="encrypt">{t("security.encryptTab")}</Tabs.Tab>
                    <Tabs.Tab value="decrypt">{t("security.decryptTab")}</Tabs.Tab>
                </Tabs.List>

                <Tabs.Panel value="encrypt" pt="md">
                    <Stack gap="md">
                        <PdfPicker value={pdf} onChange={setPdf} />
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
                        <Group>
                            <Button onClick={handleEncrypt} loading={busy} disabled={!pdf || userPassword.length === 0}>
                                {t("common.run")}
                            </Button>
                        </Group>
                    </Stack>
                </Tabs.Panel>

                <Tabs.Panel value="decrypt" pt="md">
                    <Stack gap="md">
                        <PdfPicker value={pdf} onChange={setPdf} />
                        {pdf && !pdf.info.encrypted && (
                            <Alert color="yellow">
                                <Text size="sm">{t("security.notEncrypted")}</Text>
                            </Alert>
                        )}
                        <Group>
                            <Button onClick={handleDecrypt} loading={busy} disabled={!pdf || !pdf.info.encrypted}>
                                {t("common.run")}
                            </Button>
                        </Group>
                    </Stack>
                </Tabs.Panel>
            </Tabs>
            <ResultPanel paths={outputs} />
        </ToolPage>
    );
}

export default SecurityPdf;

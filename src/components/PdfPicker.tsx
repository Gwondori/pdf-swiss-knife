// Picks one PDF, reads its info and asks for the password when the file needs one.
import { useState } from "react";
import { Alert, Button, Group, Paper, PasswordInput, Text } from "@mantine/core";
import { IconFileTypePdf, IconLock } from "@tabler/icons-react";
import { useTranslation } from "react-i18next";

import FileDropZone from "./FileDropZone";
import { pdfApi } from "../lib/api";
import { PDF_EXTENSIONS } from "../lib/dialogs";
import { describeError } from "../lib/errors";
import { logger } from "../lib/logger";
import type { PdfInfo, PdfSource } from "../types/dto";
import { baseName } from "../utils/path";
import { formatBytes } from "../utils/format";

export interface LoadedPdf {
    source: PdfSource;
    info: PdfInfo;
}

interface PdfPickerProps {
    value: LoadedPdf | null;
    onChange: (value: LoadedPdf | null) => void;
}

const ICON_SIZE = 28;

function PdfPicker({ value, onChange }: PdfPickerProps) {
    const { t } = useTranslation();
    const [pending, setPending] = useState<{ path: string; info: PdfInfo } | null>(null);
    const [password, setPassword] = useState("");
    const [error, setError] = useState<string | null>(null);

    const load = async (source: PdfSource) => {
        setError(null);
        try {
            const info = await pdfApi.getPdfInfo(source);
            if (info.needsPassword) {
                if (source.password) {
                    setError(t("errors.invalidPassword"));
                }
                setPending({ path: source.path, info });
                return;
            }
            setPending(null);
            setPassword("");
            onChange({ source, info });
        } catch (caught) {
            logger.error("reading PDF info failed", caught);
            setError(describeError(t, caught));
        }
    };

    if (pending) {
        return (
            <Paper withBorder p="md" radius="md">
                <Group gap="xs" mb="sm">
                    <IconLock size={18} />
                    <Text fw={500}>{baseName(pending.path)}</Text>
                </Group>
                <Text size="sm" c="dimmed" mb="xs">
                    {t("common.lockedFile")}
                </Text>
                <Group align="flex-end">
                    <PasswordInput
                        label={t("common.password")}
                        value={password}
                        onChange={(event) => setPassword(event.currentTarget.value)}
                        onKeyDown={(event) => event.key === "Enter" && load({ path: pending.path, password })}
                        error={error}
                        style={{ flex: 1 }}
                        autoFocus
                    />
                    <Button onClick={() => load({ path: pending.path, password })}>{t("common.unlock")}</Button>
                    <Button variant="default" onClick={() => setPending(null)}>
                        {t("common.changeFile")}
                    </Button>
                </Group>
            </Paper>
        );
    }

    if (!value) {
        return (
            <>
                <FileDropZone
                    extensions={PDF_EXTENSIONS}
                    filterName={t("common.pdfFilter")}
                    multiple={false}
                    onFiles={(paths) => load({ path: paths[0] })}
                />
                {error && (
                    <Alert color="red" mt="sm">
                        {error}
                    </Alert>
                )}
            </>
        );
    }

    return (
        <Paper withBorder p="md" radius="md">
            <Group justify="space-between" wrap="nowrap">
                <Group gap="sm" wrap="nowrap" style={{ minWidth: 0 }}>
                    <IconFileTypePdf size={ICON_SIZE} stroke={1.5} />
                    <div style={{ minWidth: 0 }}>
                        <Text fw={500} truncate="end">
                            {baseName(value.source.path)}
                        </Text>
                        <Text size="sm" c="dimmed">
                            {value.info.needsPassword ? t("common.lockedFile") : t("common.pages", { count: value.info.pageCount })}
                            {" · "}
                            {formatBytes(value.info.fileSize)}
                        </Text>
                    </div>
                </Group>
                <Button variant="default" onClick={() => onChange(null)}>
                    {t("common.changeFile")}
                </Button>
            </Group>
        </Paper>
    );
}

export default PdfPicker;

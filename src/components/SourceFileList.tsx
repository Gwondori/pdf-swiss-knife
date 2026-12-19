// The files feeding the page editor, one row each, with the tag that marks their pages.
import { ActionIcon, Badge, Group, Paper, Stack, Text, Tooltip } from "@mantine/core";
import { IconX } from "@tabler/icons-react";
import { useTranslation } from "react-i18next";

import UnlockField from "./UnlockField";
import type { PdfItem } from "../lib/pdfItems";
import { baseName } from "../utils/path";

export interface FileTag {
    label: string;
    color: string;
}

interface SourceFileListProps {
    files: PdfItem[];
    tagOf: (fileId: string) => FileTag | undefined;
    onRemove: (fileId: string) => void;
    onUnlock: (file: PdfItem, password: string) => void;
}

const UNLOCK_WIDTH = 220;

function SourceFileList({ files, tagOf, onRemove, onUnlock }: SourceFileListProps) {
    const { t } = useTranslation();

    return (
        <Stack gap={6}>
            {files.map((file) => {
                const tag = tagOf(file.id);
                const locked = file.info?.needsPassword ?? false;
                return (
                    <Paper key={file.id} withBorder radius="md" px="sm" py={6}>
                        <Group justify="space-between" wrap="nowrap">
                            <Group gap="sm" wrap="nowrap" style={{ minWidth: 0 }}>
                                {tag && (
                                    <Badge color={tag.color} variant="filled" radius="sm">
                                        {tag.label}
                                    </Badge>
                                )}
                                <Text size="sm" fw={500} truncate="end" title={file.path}>
                                    {baseName(file.path)}
                                </Text>
                                <Text size="sm" c="dimmed" style={{ whiteSpace: "nowrap" }}>
                                    {locked ? t("common.lockedFile") : file.info ? t("common.pages", { count: file.info.pageCount }) : ""}
                                </Text>
                            </Group>
                            <Group gap="xs" wrap="nowrap">
                                {locked && (
                                    <div style={{ width: UNLOCK_WIDTH }}>
                                        <UnlockField rejected={Boolean(file.password)} onUnlock={(password) => onUnlock(file, password)} />
                                    </div>
                                )}
                                <Tooltip label={t("common.remove")}>
                                    <ActionIcon variant="subtle" color="red" onClick={() => onRemove(file.id)} aria-label={t("common.remove")}>
                                        <IconX size={16} />
                                    </ActionIcon>
                                </Tooltip>
                            </Group>
                        </Group>
                    </Paper>
                );
            })}
        </Stack>
    );
}

export default SourceFileList;

import { Group, Paper, Stack, Text } from "@mantine/core";
import { IconUpload } from "@tabler/icons-react";
import { useTranslation } from "react-i18next";

import { pickFiles } from "../lib/dialogs";
import { useFileDrop } from "../lib/useFileDrop";

interface FileDropZoneProps {
    extensions: string[];
    filterName: string;
    multiple: boolean;
    onFiles: (paths: string[]) => void;
    compact?: boolean;
}

const ICON_SIZE = 32;
const COMPACT_ICON_SIZE = 20;

function FileDropZone({ extensions, filterName, multiple, onFiles, compact = false }: FileDropZoneProps) {
    const { t } = useTranslation();
    const hovering = useFileDrop(extensions, (paths) => onFiles(multiple ? paths : paths.slice(0, 1)));

    const handleClick = async () => {
        const paths = await pickFiles(extensions, filterName, multiple);
        if (paths.length > 0) {
            onFiles(paths);
        }
    };

    return (
        <Paper
            withBorder
            p={compact ? "sm" : "xl"}
            radius="md"
            onClick={handleClick}
            className={`drop-zone${hovering ? " drop-zone--active" : ""}`}
        >
            <Group justify="center" gap="sm">
                <IconUpload size={compact ? COMPACT_ICON_SIZE : ICON_SIZE} stroke={1.5} />
                <Stack gap={0} align="center">
                    <Text fw={500}>{t("common.dropHint")}</Text>
                    {!compact && (
                        <Text size="sm" c="dimmed">
                            {extensions.map((ext) => `.${ext}`).join("  ")}
                        </Text>
                    )}
                </Stack>
            </Group>
        </Paper>
    );
}

export default FileDropZone;

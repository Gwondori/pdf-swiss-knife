import { Alert, Button, Group, Text } from "@mantine/core";
import { IconCircleCheck, IconFolderOpen } from "@tabler/icons-react";
import { useTranslation } from "react-i18next";

import { useRevealInFolder } from "../lib/useResultActions";

interface ResultPanelProps {
    paths: string[];
    detail?: string;
}

function ResultPanel({ paths, detail }: ResultPanelProps) {
    const { t } = useTranslation();
    const reveal = useRevealInFolder();
    if (paths.length === 0) {
        return null;
    }
    return (
        <Alert color="teal" icon={<IconCircleCheck />} title={t("common.done")}>
            <Group justify="space-between">
                <div>
                    <Text size="sm">{t("common.savedFiles", { count: paths.length })}</Text>
                    {detail && <Text size="sm">{detail}</Text>}
                </div>
                <Button variant="light" leftSection={<IconFolderOpen size={16} />} onClick={() => reveal(paths[0])}>
                    {t("common.showInFolder")}
                </Button>
            </Group>
        </Alert>
    );
}

export default ResultPanel;

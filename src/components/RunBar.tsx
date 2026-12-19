// Run button, with a progress bar while several files are processed.
import { Button, Group, Progress, Text } from "@mantine/core";
import { useTranslation } from "react-i18next";

import type { BatchProgress } from "../lib/useBatchTask";

interface RunBarProps {
    onRun: () => void;
    busy: boolean;
    disabled: boolean;
    progress?: BatchProgress | null;
}

const PROGRESS_WIDTH = 200;
const PERCENT = 100;

function RunBar({ onRun, busy, disabled, progress }: RunBarProps) {
    const { t } = useTranslation();

    return (
        <Group>
            <Button onClick={onRun} loading={busy} disabled={disabled}>
                {t("common.run")}
            </Button>
            {progress && progress.total > 1 && (
                <>
                    <Progress value={(progress.done / progress.total) * PERCENT} w={PROGRESS_WIDTH} />
                    <Text size="sm" c="dimmed">
                        {t("common.progress", { done: progress.done, total: progress.total })}
                    </Text>
                </>
            )}
        </Group>
    );
}

export default RunBar;

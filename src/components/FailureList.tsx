// Files a batch run could not process, each with its reason.
import { Alert, Stack, Text } from "@mantine/core";
import { IconAlertTriangle } from "@tabler/icons-react";
import { useTranslation } from "react-i18next";

import type { BatchFailure } from "../lib/useBatchTask";
import { baseName } from "../utils/path";

interface FailureListProps {
    failures: BatchFailure[];
}

function FailureList({ failures }: FailureListProps) {
    const { t } = useTranslation();
    if (failures.length === 0) {
        return null;
    }
    return (
        <Alert color="red" icon={<IconAlertTriangle />} title={t("common.failedFiles", { count: failures.length })}>
            <Stack gap={4}>
                {failures.map((failure, index) => (
                    <Text key={`${index}:${failure.path}`} size="sm">
                        {baseName(failure.path)}: {failure.message}
                    </Text>
                ))}
            </Stack>
        </Alert>
    );
}

export default FailureList;

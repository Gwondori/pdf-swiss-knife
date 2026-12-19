// Runs a backend task for each file with a progress counter and one closing notification.
import { useCallback, useState } from "react";
import { useTranslation } from "react-i18next";
import { notifications } from "@mantine/notifications";

import { runBatch } from "./batch";
import { describeError } from "./errors";
import { logger } from "./logger";

export interface BatchProgress {
    done: number;
    total: number;
}

export interface BatchFailure {
    path: string;
    message: string;
}

export interface BatchResult<T> {
    values: T[];
    failures: BatchFailure[];
}

export function useBatchTask() {
    const { t } = useTranslation();
    const [progress, setProgress] = useState<BatchProgress | null>(null);

    const run = useCallback(
        async <I extends { path: string }, T>(name: string, items: I[], task: (item: I) => Promise<T>): Promise<BatchResult<T>> => {
            const total = items.length;
            setProgress({ done: 0, total });
            try {
                const outcome = await runBatch(items, task, (done) => setProgress({ done, total }));
                const failures = outcome.failed.map(({ item, error }) => {
                    logger.error(`${name} failed for ${item.path}`, error);
                    return { path: item.path, message: describeError(t, error) };
                });
                const done = outcome.succeeded.length;
                logger.info(`${name} finished: ${done} done, ${failures.length} failed`);
                if (failures.length === 0) {
                    notifications.show({ color: "teal", title: t("common.done"), message: t("common.batchDone", { count: done }) });
                } else {
                    notifications.show({
                        color: done > 0 ? "orange" : "red",
                        title: name,
                        message: t("common.batchPartial", { done, failed: failures.length }),
                        autoClose: false,
                    });
                }
                return { values: outcome.succeeded.map((entry) => entry.value), failures };
            } finally {
                setProgress(null);
            }
        },
        [t],
    );

    return { busy: progress !== null, progress, run };
}

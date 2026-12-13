// Runs a backend task with a busy flag and success/error notifications.
import { useCallback, useState } from "react";
import { useTranslation } from "react-i18next";
import { notifications } from "@mantine/notifications";

import { describeError } from "./errors";
import { logger } from "./logger";

export function useTask() {
    const { t } = useTranslation();
    const [busy, setBusy] = useState(false);

    const run = useCallback(
        async <T>(name: string, task: () => Promise<T>, successMessage: (result: T) => string): Promise<T | null> => {
            setBusy(true);
            try {
                const result = await task();
                logger.info(`${name} finished`);
                notifications.show({ color: "teal", title: t("common.done"), message: successMessage(result) });
                return result;
            } catch (error) {
                logger.error(`${name} failed`, error);
                notifications.show({ color: "red", title: name, message: describeError(t, error), autoClose: false });
                return null;
            } finally {
                setBusy(false);
            }
        },
        [t],
    );

    return { busy, run };
}

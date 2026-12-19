// Password box shown next to a locked file.
import { useState } from "react";
import { ActionIcon, Group, PasswordInput } from "@mantine/core";
import { IconLockOpen } from "@tabler/icons-react";
import { useTranslation } from "react-i18next";

interface UnlockFieldProps {
    // A password was tried before and did not open the file.
    rejected: boolean;
    onUnlock: (password: string) => void;
}

// Keeps typing and clicking from starting a drag on a surrounding sortable cell.
const stopDrag = (event: React.PointerEvent) => event.stopPropagation();

function UnlockField({ rejected, onUnlock }: UnlockFieldProps) {
    const { t } = useTranslation();
    const [password, setPassword] = useState("");

    return (
        <Group gap={4} wrap="nowrap" onPointerDown={stopDrag}>
            <PasswordInput
                size="xs"
                placeholder={t("common.password")}
                value={password}
                error={rejected ? t("errors.invalidPassword") : undefined}
                onChange={(event) => setPassword(event.currentTarget.value)}
                onKeyDown={(event) => event.key === "Enter" && onUnlock(password)}
                style={{ flex: 1 }}
            />
            <ActionIcon variant="light" onClick={() => onUnlock(password)} aria-label={t("common.unlock")}>
                <IconLockOpen size={16} />
            </ActionIcon>
        </Group>
    );
}

export default UnlockField;

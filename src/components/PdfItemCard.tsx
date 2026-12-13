import { useState } from "react";
import { ActionIcon, Group, PasswordInput } from "@mantine/core";
import { IconLockOpen } from "@tabler/icons-react";
import { useTranslation } from "react-i18next";

import ThumbnailCard from "./ThumbnailCard";
import type { PdfItem } from "../lib/pdfItems";
import { baseName } from "../utils/path";

interface PdfItemCardProps {
    item: PdfItem;
    onRemove: () => void;
    onUnlock: (password: string) => void;
}

const stopDrag = (event: React.PointerEvent) => event.stopPropagation();

function PdfItemCard({ item, onRemove, onUnlock }: PdfItemCardProps) {
    const { t } = useTranslation();
    const [password, setPassword] = useState("");
    const locked = item.info?.needsPassword ?? false;
    const subtitle = locked ? t("common.lockedFile") : item.info ? t("common.pages", { count: item.info.pageCount }) : "";

    return (
        <div>
            <ThumbnailCard src={item.thumbnail} title={baseName(item.path)} subtitle={subtitle} onRemove={onRemove} />
            {locked && (
                <Group gap={4} mt={4} wrap="nowrap" onPointerDown={stopDrag}>
                    <PasswordInput
                        size="xs"
                        placeholder={t("common.password")}
                        value={password}
                        error={item.password ? t("errors.invalidPassword") : undefined}
                        onChange={(event) => setPassword(event.currentTarget.value)}
                        onKeyDown={(event) => event.key === "Enter" && onUnlock(password)}
                        style={{ flex: 1 }}
                    />
                    <ActionIcon variant="light" onClick={() => onUnlock(password)} aria-label={t("common.unlock")}>
                        <IconLockOpen size={16} />
                    </ActionIcon>
                </Group>
            )}
        </div>
    );
}

export default PdfItemCard;

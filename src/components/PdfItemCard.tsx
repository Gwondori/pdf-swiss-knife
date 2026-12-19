import { Box } from "@mantine/core";
import { useTranslation } from "react-i18next";

import ThumbnailCard from "./ThumbnailCard";
import UnlockField from "./UnlockField";
import type { PdfItem } from "../lib/pdfItems";
import { baseName } from "../utils/path";

interface PdfItemCardProps {
    item: PdfItem;
    onRemove: () => void;
    onUnlock: (password: string) => void;
}

function PdfItemCard({ item, onRemove, onUnlock }: PdfItemCardProps) {
    const { t } = useTranslation();
    const locked = item.info?.needsPassword ?? false;
    const subtitle = locked ? t("common.lockedFile") : item.info ? t("common.pages", { count: item.info.pageCount }) : "";

    return (
        <div>
            <ThumbnailCard src={item.thumbnail} title={baseName(item.path)} subtitle={subtitle} onRemove={onRemove} />
            {locked && (
                <Box mt={4}>
                    <UnlockField rejected={Boolean(item.password)} onUnlock={onUnlock} />
                </Box>
            )}
        </div>
    );
}

export default PdfItemCard;

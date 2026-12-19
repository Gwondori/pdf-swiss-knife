// First page of a file with a watermark or a page number drawn over it.
import { ReactNode } from "react";
import { Box, Stack, Text } from "@mantine/core";
import { useTranslation } from "react-i18next";

import { STAMP_PREVIEW_WIDTH } from "../lib/constants";
import type { PdfItem } from "../lib/pdfItems";
import { baseName } from "../utils/path";
import type { Size } from "../utils/stampLayout";

interface StampPreviewProps {
    item?: PdfItem;
    // Draws into an SVG that covers the page. Its units are points and, as in every SVG, its
    // origin is the top-left corner.
    children: (page: Size) => ReactNode;
}

function StampPreview({ item, children }: StampPreviewProps) {
    const { t } = useTranslation();
    if (!item?.thumbnail || !item.pageSize) {
        return null;
    }
    const { width, height } = item.pageSize;

    return (
        <Stack gap={4}>
            <Text size="sm" fw={500}>
                {t("stamp.preview")}
            </Text>
            <Box className="stamp-preview" w={STAMP_PREVIEW_WIDTH} style={{ aspectRatio: `${width} / ${height}` }}>
                <img src={item.thumbnail} alt="" draggable={false} />
                <svg viewBox={`0 0 ${width} ${height}`} role="img" aria-label={t("stamp.preview")}>
                    {children(item.pageSize)}
                </svg>
            </Box>
            <Text size="xs" c="dimmed">
                {t("stamp.previewHint", { name: baseName(item.path) })}
            </Text>
        </Stack>
    );
}

export default StampPreview;

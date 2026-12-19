// Drop zone plus the cards of the PDFs added so far.
import { Alert, Button, Group, Text } from "@mantine/core";
import { useTranslation } from "react-i18next";

import FileDropZone from "./FileDropZone";
import PdfItemCard from "./PdfItemCard";
import SortableGrid from "./SortableGrid";
import { PDF_EXTENSIONS } from "../lib/dialogs";
import type { PdfItemList as PdfItemListState } from "../lib/usePdfItems";

interface PdfItemListProps {
    list: PdfItemListState;
    // The order of the files changes the result, so the drag hint is shown.
    ordered?: boolean;
}

function PdfItemList({ list, ordered = false }: PdfItemListProps) {
    const { t } = useTranslation();

    return (
        <>
            <FileDropZone
                extensions={PDF_EXTENSIONS}
                filterName={t("common.pdfFilter")}
                multiple
                onFiles={list.addFiles}
                compact={list.items.length > 0}
            />
            {list.failed.map((item) => (
                <Alert key={item.id} color="red" withCloseButton onClose={() => list.remove(item.id)}>
                    {item.path}: {item.error}
                </Alert>
            ))}
            {list.items.length > 0 && (
                <>
                    <Group justify="space-between">
                        <Text size="sm" c="dimmed">
                            {ordered ? t("common.dragToReorder") : t("common.fileCount", { count: list.usable.length })}
                        </Text>
                        <Button variant="subtle" color="red" onClick={list.clear}>
                            {t("common.clear")}
                        </Button>
                    </Group>
                    <SortableGrid
                        items={list.usable}
                        onReorder={list.reorder}
                        renderItem={(item) => (
                            <PdfItemCard
                                item={item}
                                onRemove={() => list.remove(item.id)}
                                onUnlock={(password) => list.unlock(item, password)}
                            />
                        )}
                    />
                </>
            )}
        </>
    );
}

export default PdfItemList;

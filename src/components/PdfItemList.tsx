// Drop zone plus the cards of the PDFs added so far.
import { Button, Group, Text } from "@mantine/core";
import { useTranslation } from "react-i18next";

import PdfFileInput from "./PdfFileInput";
import PdfItemCard from "./PdfItemCard";
import SortableGrid from "./SortableGrid";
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
            <PdfFileInput list={list} />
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

import { useEffect, useRef, useState } from "react";
import { Button, Group, Menu, Text } from "@mantine/core";
import { IconArrowsShuffle } from "@tabler/icons-react";
import { useTranslation } from "react-i18next";

import PdfFileInput from "../components/PdfFileInput";
import ResultPanel from "../components/ResultPanel";
import SortableGrid from "../components/SortableGrid";
import SourceFileList, { FileTag } from "../components/SourceFileList";
import ThumbnailCard from "../components/ThumbnailCard";
import ToolPage from "../components/ToolPage";
import { pdfApi } from "../lib/api";
import { FILE_COLORS, THUMBNAIL_BATCH_SIZE, THUMBNAIL_WIDTH } from "../lib/constants";
import { PDF_EXTENSIONS, pickSavePath } from "../lib/dialogs";
import { newId } from "../lib/ids";
import { logger } from "../lib/logger";
import { PdfItem, toSource } from "../lib/pdfItems";
import { usePdfItems } from "../lib/usePdfItems";
import { useTask } from "../lib/useTask";
import type { PageOperation } from "../types/dto";
import { rotateBy, ROTATE_STEP } from "../utils/format";
import { fileLabel, insertAfter, interleave } from "../utils/pageOrder";
import { suggestName } from "../utils/path";

interface SourcePage {
    id: string;
    kind: "source";
    fileId: string;
    page: number;
    rotation: number;
}

interface BlankPage {
    id: string;
    kind: "blank";
}

type PageItem = SourcePage | BlankPage;

// Interleaving pairs the fronts in one file with the backs in another.
const INTERLEAVE_FILE_COUNT = 2;

// The file has been read and, where needed, unlocked, so its pages are known.
const isOpen = (file: PdfItem) => Boolean(file.info && !file.info.needsPassword);

const pagesOf = (file: PdfItem): SourcePage[] =>
    Array.from({ length: file.info?.pageCount ?? 0 }, (_, index) => ({
        id: newId(),
        kind: "source",
        fileId: file.id,
        page: index + 1,
        rotation: 0,
    }));

const thumbnailKey = (fileId: string, page: number) => `${fileId}:${page}`;

function PageEditor() {
    const { t } = useTranslation();
    const { busy, run } = useTask();
    const list = usePdfItems();
    const [pages, setPages] = useState<PageItem[]>([]);
    const [thumbnails, setThumbnails] = useState<Record<string, string>>({});
    const [outputs, setOutputs] = useState<string[]>([]);
    // Files whose pages are already in the grid.
    const expanded = useRef(new Set<string>());
    const mounted = useRef(true);

    useEffect(() => {
        mounted.current = true;
        return () => {
            mounted.current = false;
        };
    }, []);

    // Keeps the grid in step with the file list: a file that becomes readable adds its pages
    // at the end, a file that is removed takes its pages with it.
    useEffect(() => {
        const loadThumbnails = async (file: PdfItem) => {
            const pageCount = file.info?.pageCount ?? 0;
            for (let start = 1; start <= pageCount; start += THUMBNAIL_BATCH_SIZE) {
                if (!mounted.current || !expanded.current.has(file.id)) {
                    return;
                }
                const end = Math.min(start + THUMBNAIL_BATCH_SIZE - 1, pageCount);
                const batch = Array.from({ length: end - start + 1 }, (_, index) => start + index);
                try {
                    const rendered = await pdfApi.getPageThumbnails({ source: toSource(file), pages: batch, maxWidth: THUMBNAIL_WIDTH });
                    if (mounted.current && expanded.current.has(file.id)) {
                        const entries = rendered.map((thumbnail) => [thumbnailKey(file.id, thumbnail.page), thumbnail.dataUrl]);
                        setThumbnails((current) => ({ ...current, ...Object.fromEntries(entries) }));
                    }
                } catch (error) {
                    logger.warn(`page thumbnails ${start}-${end} of ${file.path} failed`, error);
                }
            }
        };

        const present = new Set(list.items.map((file) => file.id));
        const gone = Array.from(expanded.current).filter((fileId) => !present.has(fileId));
        if (gone.length > 0) {
            gone.forEach((fileId) => expanded.current.delete(fileId));
            setPages((current) => current.filter((page) => page.kind === "blank" || present.has(page.fileId)));
            setThumbnails((current) =>
                Object.fromEntries(Object.entries(current).filter(([key]) => !gone.some((fileId) => key.startsWith(`${fileId}:`)))),
            );
        }

        const fresh = list.items.filter((file) => isOpen(file) && !expanded.current.has(file.id));
        if (fresh.length > 0) {
            fresh.forEach((file) => expanded.current.add(file.id));
            setPages((current) => [...current, ...fresh.flatMap(pagesOf)]);
            fresh.forEach((file) => void loadThumbnails(file));
        }
    }, [list.items]);

    const openFiles = list.usable.filter(isOpen);
    const tags = new Map<string, FileTag>(
        list.usable.map((file, index) => [file.id, { label: fileLabel(index), color: FILE_COLORS[index % FILE_COLORS.length] }]),
    );
    const severalFiles = list.usable.length > 1;
    const hasSourcePage = pages.some((page) => page.kind === "source");

    const rotate = (id: string, delta: number) =>
        setPages((current) =>
            current.map((page) => (page.id === id && page.kind === "source" ? { ...page, rotation: rotateBy(page.rotation, delta) } : page)),
        );

    const removePage = (id: string) => setPages((current) => current.filter((page) => page.id !== id));

    const insertBlankAfter = (id: string) => setPages((current) => insertAfter<PageItem>(current, id, { id: newId(), kind: "blank" }));

    const restore = () => setPages(openFiles.flatMap(pagesOf));

    // Blank pages have no place in the alternation and are kept at the end.
    const applyInterleave = (reverseSecond: boolean) =>
        setPages((current) => {
            const [first, second] = openFiles;
            const of = (file: PdfItem) => current.filter((page) => page.kind === "source" && page.fileId === file.id);
            const blanks = current.filter((page) => page.kind === "blank");
            return [...interleave(of(first), of(second), reverseSecond), ...blanks];
        });

    const handleRun = async () => {
        const outputPath = await pickSavePath(
            suggestName(openFiles[0].path, t("pages.suffix"), PDF_EXTENSIONS[0]),
            t("common.pdfFilter"),
            PDF_EXTENSIONS,
        );
        if (!outputPath) {
            return;
        }
        const sourceIndex = new Map(openFiles.map((file, index) => [file.id, index]));
        const operations = pages.flatMap((page): PageOperation[] => {
            if (page.kind === "blank") {
                return [{ kind: "blank" }];
            }
            const source = sourceIndex.get(page.fileId);
            return source === undefined ? [] : [{ kind: "source", source, page: page.page, rotation: page.rotation }];
        });
        const result = await run(
            t("tools.pages.name"),
            () => pdfApi.editPages({ sources: openFiles.map(toSource), pages: operations, outputPath }),
            (value) => t("common.savedFiles", { count: value.outputPaths.length }),
        );
        if (result) {
            setOutputs(result.outputPaths);
        }
    };

    const renderPage = (item: PageItem, index: number) => {
        const position = `#${index + 1}`;
        if (item.kind === "blank") {
            return (
                <ThumbnailCard
                    title={t("pages.blank")}
                    subtitle={position}
                    placeholder={<div className="blank-page" />}
                    onInsertAfter={() => insertBlankAfter(item.id)}
                    onRemove={() => removePage(item.id)}
                />
            );
        }
        return (
            <ThumbnailCard
                src={thumbnails[thumbnailKey(item.fileId, item.page)]}
                title={t("common.page", { page: item.page })}
                subtitle={position}
                rotation={item.rotation}
                badge={severalFiles ? tags.get(item.fileId) : undefined}
                onRotateLeft={() => rotate(item.id, -ROTATE_STEP)}
                onRotateRight={() => rotate(item.id, ROTATE_STEP)}
                onInsertAfter={() => insertBlankAfter(item.id)}
                onRemove={() => removePage(item.id)}
            />
        );
    };

    return (
        <ToolPage title={t("tools.pages.name")} description={t("tools.pages.description")}>
            <PdfFileInput list={list} />
            {list.usable.length > 0 && (
                <SourceFileList
                    files={list.usable}
                    tagOf={(fileId) => (severalFiles ? tags.get(fileId) : undefined)}
                    onRemove={list.remove}
                    onUnlock={list.unlock}
                />
            )}
            {openFiles.length > 0 && (
                <>
                    <Group justify="space-between">
                        <Text size="sm" c="dimmed">
                            {t("pages.hint")}
                        </Text>
                        <Group gap="xs">
                            {openFiles.length === INTERLEAVE_FILE_COUNT && (
                                <Menu position="bottom-end">
                                    <Menu.Target>
                                        <Button variant="subtle" leftSection={<IconArrowsShuffle size={16} />}>
                                            {t("pages.interleave")}
                                        </Button>
                                    </Menu.Target>
                                    <Menu.Dropdown>
                                        <Menu.Label>{t("pages.interleaveHint")}</Menu.Label>
                                        <Menu.Item onClick={() => applyInterleave(false)}>{t("pages.interleaveForward")}</Menu.Item>
                                        <Menu.Item onClick={() => applyInterleave(true)}>{t("pages.interleaveReversed")}</Menu.Item>
                                    </Menu.Dropdown>
                                </Menu>
                            )}
                            <Button variant="subtle" onClick={restore}>
                                {t("pages.restore")}
                            </Button>
                        </Group>
                    </Group>
                    <SortableGrid items={pages} onReorder={setPages} renderItem={renderPage} />
                </>
            )}
            <Group>
                <Button onClick={handleRun} loading={busy} disabled={!list.ready || !hasSourcePage}>
                    {t("common.run")}
                </Button>
            </Group>
            <ResultPanel paths={outputs} />
        </ToolPage>
    );
}

export default PageEditor;

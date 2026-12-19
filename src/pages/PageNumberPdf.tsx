import { useState } from "react";
import { Group, NumberInput, SegmentedControl, Stack, Text, TextInput } from "@mantine/core";
import { useTranslation } from "react-i18next";

import AnchorPicker from "../components/AnchorPicker";
import FailureList from "../components/FailureList";
import PdfItemList from "../components/PdfItemList";
import ResultPanel from "../components/ResultPanel";
import RunBar from "../components/RunBar";
import StampPreview from "../components/StampPreview";
import ToolPage from "../components/ToolPage";
import { pdfApi } from "../lib/api";
import {
    DEFAULT_PAGE_NUMBER_FONT_SIZE,
    DEFAULT_STAMP_MARGIN_MM,
    DEFAULT_START_NUMBER,
    MAX_PAGE_NUMBER_FONT_SIZE,
    MAX_STAMP_MARGIN_MM,
    MAX_START_NUMBER,
    MIN_PAGE_NUMBER_FONT_SIZE,
    PAGE_NUMBER_FONT_FAMILY,
} from "../lib/constants";
import { pickOutputTarget } from "../lib/outputTarget";
import { toSource } from "../lib/pdfItems";
import { BatchFailure, useBatchTask } from "../lib/useBatchTask";
import { usePdfItems } from "../lib/usePdfItems";
import type { Anchor } from "../types/dto";
import { clamp } from "../utils/format";
import { anchorCentre, capHeight, fillTemplate, horizontalAlign, isPrintableAscii, mmToPoints, Size } from "../utils/stampLayout";

// "{n}" is the page's number and "{total}" the last number printed.
const FORMAT_PRESETS = ["{n}", "{n} / {total}", "- {n} -", "Page {n} of {total}"];
const CUSTOM_FORMAT = "custom";
// Numbers shown on the format buttons.
const SAMPLE_NUMBER = 1;
const SAMPLE_TOTAL = 10;
const OPTIONS_MIN_WIDTH = 320;
const OPTIONS_MAX_WIDTH = 480;
const NUMBER_FIELD_WIDTH = 150;
const TEXT_ANCHORS = { start: "start", middle: "middle", end: "end" } as const;

function PageNumberPdf() {
    const { t } = useTranslation();
    const { busy, progress, run } = useBatchTask();
    const list = usePdfItems();
    const [format, setFormat] = useState(FORMAT_PRESETS[0]);
    const [custom, setCustom] = useState(FORMAT_PRESETS[0]);
    const [anchor, setAnchor] = useState<Anchor>("bottomCenter");
    const [fontSizeInput, setFontSizeInput] = useState(DEFAULT_PAGE_NUMBER_FONT_SIZE);
    const [marginMm, setMarginMm] = useState(DEFAULT_STAMP_MARGIN_MM);
    const [startInput, setStartInput] = useState(DEFAULT_START_NUMBER);
    const [pages, setPages] = useState("");
    const [outputs, setOutputs] = useState<string[]>([]);
    const [failures, setFailures] = useState<BatchFailure[]>([]);

    const isCustom = format === CUSTOM_FORMAT;
    const template = isCustom ? custom : format;
    const printable = isPrintableAscii(template);
    const valid = printable && template.trim().length > 0;
    // The fields accept any number while it is being typed, so the values are limited here.
    const fontSize = clamp(fontSizeInput, MIN_PAGE_NUMBER_FONT_SIZE, MAX_PAGE_NUMBER_FONT_SIZE);
    const margin = clamp(marginMm, 0, MAX_STAMP_MARGIN_MM);
    const startNumber = clamp(Math.round(startInput), DEFAULT_START_NUMBER, MAX_START_NUMBER);

    const changeFormat = (value: string) => {
        // Custom text starts from the format shown so far.
        if (value === CUSTOM_FORMAT && !isCustom) {
            setCustom(format);
        }
        setFormat(value);
    };

    const handleRun = async () => {
        const resolveOutput = await pickOutputTarget(list.usable.map((item) => item.path), t("pageNumbers.suffix"), t);
        if (!resolveOutput) {
            return;
        }
        const result = await run(t("tools.pageNumbers.name"), list.usable, async (item) =>
            pdfApi.addPageNumbers({
                source: toSource(item),
                template,
                anchor,
                fontSize,
                marginMm: margin,
                startNumber,
                pages: pages.trim() || undefined,
                outputPath: await resolveOutput(item.path),
            }),
        );
        setOutputs(result.values.flatMap((value) => value.outputPaths));
        setFailures(result.failures);
    };

    const previewItem = list.usable[0];
    const pageCount = previewItem?.info?.pageCount ?? 1;
    const sample = fillTemplate(template, startNumber, startNumber + pageCount - 1);

    const drawNumber = (page: Size) => {
        if (!valid) {
            return null;
        }
        const height = capHeight(fontSize);
        // A box without width puts the centre on the edge the text is aligned to.
        const centre = anchorCentre(page, { width: 0, height }, anchor, mmToPoints(margin));
        // The SVG has its origin at the top. `y` is the baseline of the text.
        return (
            <text
                x={centre.x}
                y={page.height - (centre.y - height / 2)}
                fontSize={fontSize}
                fontFamily={PAGE_NUMBER_FONT_FAMILY}
                textAnchor={TEXT_ANCHORS[horizontalAlign(anchor)]}
            >
                {sample}
            </text>
        );
    };

    return (
        <ToolPage title={t("tools.pageNumbers.name")} description={t("tools.pageNumbers.description")}>
            <PdfItemList list={list} />
            <Group align="flex-start" gap="xl">
                <Stack gap="md" miw={OPTIONS_MIN_WIDTH} maw={OPTIONS_MAX_WIDTH} style={{ flex: 1 }}>
                    <div>
                        <Text size="sm" fw={500} mb={4}>
                            {t("pageNumbers.format")}
                        </Text>
                        <SegmentedControl
                            value={format}
                            onChange={changeFormat}
                            data={[
                                ...FORMAT_PRESETS.map((preset) => ({
                                    value: preset,
                                    label: fillTemplate(preset, SAMPLE_NUMBER, SAMPLE_TOTAL),
                                })),
                                { value: CUSTOM_FORMAT, label: t("pageNumbers.custom") },
                            ]}
                        />
                    </div>
                    {isCustom && (
                        <TextInput
                            label={t("pageNumbers.customLabel")}
                            description={t("pageNumbers.customHint")}
                            value={custom}
                            onChange={(event) => setCustom(event.currentTarget.value)}
                            error={printable ? undefined : t("pageNumbers.asciiOnly")}
                        />
                    )}
                    <Group align="flex-start" gap="xl">
                        <AnchorPicker label={t("stamp.position")} value={anchor} onChange={setAnchor} />
                        <Stack gap="sm">
                            <NumberInput
                                label={t("stamp.margin")}
                                value={marginMm}
                                onChange={(value) => setMarginMm(Number(value) || 0)}
                                min={0}
                                max={MAX_STAMP_MARGIN_MM}
                                allowNegative={false}
                                w={NUMBER_FIELD_WIDTH * 1.5}
                            />
                            <Group>
                                <NumberInput
                                    label={t("pageNumbers.fontSize")}
                                    value={fontSizeInput}
                                    onChange={(value) => setFontSizeInput(Number(value) || DEFAULT_PAGE_NUMBER_FONT_SIZE)}
                                    min={MIN_PAGE_NUMBER_FONT_SIZE}
                                    max={MAX_PAGE_NUMBER_FONT_SIZE}
                                    allowNegative={false}
                                    w={NUMBER_FIELD_WIDTH}
                                />
                                <NumberInput
                                    label={t("pageNumbers.startNumber")}
                                    value={startInput}
                                    onChange={(value) => setStartInput(Number(value) || DEFAULT_START_NUMBER)}
                                    min={DEFAULT_START_NUMBER}
                                    max={MAX_START_NUMBER}
                                    allowNegative={false}
                                    allowDecimal={false}
                                    w={NUMBER_FIELD_WIDTH}
                                />
                            </Group>
                        </Stack>
                    </Group>
                    <TextInput
                        label={t("stamp.pages")}
                        description={t("pageNumbers.pagesHint")}
                        value={pages}
                        onChange={(event) => setPages(event.currentTarget.value)}
                    />
                </Stack>
                <StampPreview item={previewItem}>{drawNumber}</StampPreview>
            </Group>
            <RunBar onRun={handleRun} busy={busy} disabled={!list.ready || !valid} progress={progress} />
            <ResultPanel paths={outputs} />
            <FailureList failures={failures} />
        </ToolPage>
    );
}

export default PageNumberPdf;

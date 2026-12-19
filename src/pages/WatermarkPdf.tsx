import { useMemo, useRef, useState } from "react";
import { Button, Checkbox, ColorInput, Group, NumberInput, SegmentedControl, Stack, Text, TextInput } from "@mantine/core";
import { IconPhoto } from "@tabler/icons-react";
import { useTranslation } from "react-i18next";

import AnchorPicker from "../components/AnchorPicker";
import FailureList from "../components/FailureList";
import LabeledSlider from "../components/LabeledSlider";
import PdfItemList from "../components/PdfItemList";
import ResultPanel from "../components/ResultPanel";
import RunBar from "../components/RunBar";
import StampPreview from "../components/StampPreview";
import ToolPage from "../components/ToolPage";
import { pdfApi } from "../lib/api";
import {
    DEFAULT_STAMP_MARGIN_MM,
    DEFAULT_WATERMARK_COLOR,
    DEFAULT_WATERMARK_OPACITY_PERCENT,
    DEFAULT_WATERMARK_ROTATION,
    DEFAULT_WATERMARK_WIDTH_PERCENT,
    MAX_STAMP_MARGIN_MM,
    MAX_WATERMARK_OPACITY_PERCENT,
    MAX_WATERMARK_WIDTH_PERCENT,
    MIN_WATERMARK_OPACITY_PERCENT,
    MIN_WATERMARK_WIDTH_PERCENT,
    WATERMARK_COLOR_SWATCHES,
    WATERMARK_PREVIEW_IMAGE_WIDTH,
    WATERMARK_ROTATION_LIMIT,
} from "../lib/constants";
import { IMAGE_EXTENSIONS, pickFiles } from "../lib/dialogs";
import { describeError } from "../lib/errors";
import { logger } from "../lib/logger";
import { pickOutputTarget } from "../lib/outputTarget";
import { toSource } from "../lib/pdfItems";
import { dataUrlPayload, renderTextImage } from "../lib/textImage";
import { BatchFailure, useBatchTask } from "../lib/useBatchTask";
import { useImageSize } from "../lib/useImageSize";
import { usePdfItems } from "../lib/usePdfItems";
import type { Anchor, WatermarkImage } from "../types/dto";
import { clamp } from "../utils/format";
import { baseName } from "../utils/path";
import { anchorCentre, mmToPoints, rotatedBounds, Size } from "../utils/stampLayout";

type WatermarkKind = "text" | "image";

// What the preview draws: an image and its height divided by its width.
interface PreviewStamp {
    src: string;
    aspect: number;
}

const PERCENT = 100;
const OPTIONS_MIN_WIDTH = 320;
const OPTIONS_MAX_WIDTH = 480;
const BUTTON_ICON_SIZE = 16;
const ROTATION_MARKS = [-WATERMARK_ROTATION_LIMIT, -DEFAULT_WATERMARK_ROTATION, 0, DEFAULT_WATERMARK_ROTATION, WATERMARK_ROTATION_LIMIT];

const percentText = (value: number) => `${value}%`;
const degreesText = (value: number) => `${value}°`;

function WatermarkPdf() {
    const { t } = useTranslation();
    const { busy, progress, run } = useBatchTask();
    const list = usePdfItems();
    const [kind, setKind] = useState<WatermarkKind>("text");
    const [text, setText] = useState("");
    const [color, setColor] = useState(DEFAULT_WATERMARK_COLOR);
    const [bold, setBold] = useState(true);
    const [imagePath, setImagePath] = useState<string | null>(null);
    const [imagePreview, setImagePreview] = useState<string | null>(null);
    const [imageError, setImageError] = useState<string | null>(null);
    const [anchor, setAnchor] = useState<Anchor>("center");
    const [widthPercent, setWidthPercent] = useState(DEFAULT_WATERMARK_WIDTH_PERCENT);
    const [opacityPercent, setOpacityPercent] = useState(DEFAULT_WATERMARK_OPACITY_PERCENT);
    const [rotation, setRotation] = useState(DEFAULT_WATERMARK_ROTATION);
    const [marginMm, setMarginMm] = useState(DEFAULT_STAMP_MARGIN_MM);
    const [pages, setPages] = useState("");
    const [outputs, setOutputs] = useState<string[]>([]);
    const [failures, setFailures] = useState<BatchFailure[]>([]);
    // The image chosen last, so a slow preview of an earlier choice is dropped.
    const latestImage = useRef<string | null>(null);

    const textImage = useMemo(() => (kind === "text" ? renderTextImage(text, color, bold) : null), [kind, text, color, bold]);
    const imageSize = useImageSize(kind === "image" ? imagePreview : null);
    const margin = clamp(marginMm, 0, MAX_STAMP_MARGIN_MM);

    const image: WatermarkImage | null =
        kind === "text"
            ? textImage && { kind: "png", dataBase64: dataUrlPayload(textImage.dataUrl) }
            : imagePath !== null && !imageError
              ? { kind: "file", path: imagePath }
              : null;

    const previewStamp: PreviewStamp | null =
        kind === "text"
            ? textImage && { src: textImage.dataUrl, aspect: textImage.height / textImage.width }
            : imagePreview && imageSize && imageSize.width > 0
              ? { src: imagePreview, aspect: imageSize.height / imageSize.width }
              : null;

    const chooseImage = async () => {
        const [path] = await pickFiles(IMAGE_EXTENSIONS, t("common.imageFilter"), false);
        if (!path) {
            return;
        }
        latestImage.current = path;
        setImagePath(path);
        setImagePreview(null);
        setImageError(null);
        try {
            const preview = await pdfApi.getImageThumbnail(path, WATERMARK_PREVIEW_IMAGE_WIDTH);
            if (latestImage.current === path) {
                setImagePreview(preview);
            }
        } catch (error) {
            logger.warn(`reading the watermark image ${path} failed`, error);
            if (latestImage.current === path) {
                setImageError(describeError(t, error));
            }
        }
    };

    const handleRun = async () => {
        if (!image) {
            return;
        }
        const resolveOutput = await pickOutputTarget(list.usable.map((item) => item.path), t("watermark.suffix"), t);
        if (!resolveOutput) {
            return;
        }
        const result = await run(t("tools.watermark.name"), list.usable, async (item) =>
            pdfApi.addWatermark({
                source: toSource(item),
                image,
                anchor,
                widthPercent,
                opacityPercent,
                rotationDegrees: rotation,
                marginMm: margin,
                pages: pages.trim() || undefined,
                outputPath: await resolveOutput(item.path),
            }),
        );
        setOutputs(result.values.flatMap((value) => value.outputPaths));
        setFailures(result.failures);
    };

    const drawStamp = (page: Size) => {
        if (!previewStamp) {
            return null;
        }
        const width = page.width * (widthPercent / PERCENT);
        const size = { width, height: width * previewStamp.aspect };
        const centre = anchorCentre(page, rotatedBounds(size, rotation), anchor, mmToPoints(margin));
        // The SVG has its origin at the top and its positive angles turn clockwise.
        return (
            <image
                href={previewStamp.src}
                x={-size.width / 2}
                y={-size.height / 2}
                width={size.width}
                height={size.height}
                preserveAspectRatio="none"
                opacity={opacityPercent / PERCENT}
                transform={`translate(${centre.x} ${page.height - centre.y}) rotate(${-rotation})`}
            />
        );
    };

    return (
        <ToolPage title={t("tools.watermark.name")} description={t("tools.watermark.description")}>
            <PdfItemList list={list} />
            <Group align="flex-start" gap="xl">
                <Stack gap="md" miw={OPTIONS_MIN_WIDTH} maw={OPTIONS_MAX_WIDTH} style={{ flex: 1 }}>
                    <SegmentedControl
                        value={kind}
                        onChange={(value) => setKind(value as WatermarkKind)}
                        data={[
                            { value: "text", label: t("watermark.text") },
                            { value: "image", label: t("watermark.image") },
                        ]}
                    />
                    {kind === "text" && (
                        <>
                            <TextInput
                                label={t("watermark.textLabel")}
                                placeholder={t("watermark.textPlaceholder")}
                                value={text}
                                onChange={(event) => setText(event.currentTarget.value)}
                            />
                            <Group align="flex-end">
                                <ColorInput
                                    label={t("watermark.color")}
                                    value={color}
                                    onChange={setColor}
                                    format="hex"
                                    swatches={WATERMARK_COLOR_SWATCHES}
                                    maw={200}
                                />
                                <Checkbox
                                    label={t("watermark.bold")}
                                    checked={bold}
                                    onChange={(event) => setBold(event.currentTarget.checked)}
                                    mb={8}
                                />
                            </Group>
                        </>
                    )}
                    {kind === "image" && (
                        <div>
                            <Group>
                                <Button variant="default" leftSection={<IconPhoto size={BUTTON_ICON_SIZE} />} onClick={chooseImage}>
                                    {t("watermark.chooseImage")}
                                </Button>
                                {imagePath && (
                                    <Text size="sm" truncate="end" title={imagePath}>
                                        {baseName(imagePath)}
                                    </Text>
                                )}
                            </Group>
                            <Text size="xs" c={imageError ? "red" : "dimmed"} mt={4}>
                                {imageError ?? t("watermark.imageHint")}
                            </Text>
                        </div>
                    )}
                    <LabeledSlider
                        label={t("watermark.size")}
                        value={widthPercent}
                        onChange={setWidthPercent}
                        min={MIN_WATERMARK_WIDTH_PERCENT}
                        max={MAX_WATERMARK_WIDTH_PERCENT}
                        format={percentText}
                    />
                    <LabeledSlider
                        label={t("watermark.opacity")}
                        value={opacityPercent}
                        onChange={setOpacityPercent}
                        min={MIN_WATERMARK_OPACITY_PERCENT}
                        max={MAX_WATERMARK_OPACITY_PERCENT}
                        format={percentText}
                    />
                    <LabeledSlider
                        label={t("watermark.rotation")}
                        value={rotation}
                        onChange={setRotation}
                        min={-WATERMARK_ROTATION_LIMIT}
                        max={WATERMARK_ROTATION_LIMIT}
                        format={degreesText}
                        marks={ROTATION_MARKS}
                    />
                    <Group align="flex-start" gap="xl">
                        <AnchorPicker label={t("stamp.position")} value={anchor} onChange={setAnchor} />
                        <NumberInput
                            label={t("stamp.margin")}
                            value={marginMm}
                            onChange={(value) => setMarginMm(Number(value) || 0)}
                            min={0}
                            max={MAX_STAMP_MARGIN_MM}
                            allowNegative={false}
                            disabled={anchor === "center"}
                            maw={200}
                        />
                    </Group>
                    <TextInput
                        label={t("stamp.pages")}
                        description={t("stamp.pagesHint")}
                        value={pages}
                        onChange={(event) => setPages(event.currentTarget.value)}
                    />
                </Stack>
                <StampPreview item={list.usable[0]}>{drawStamp}</StampPreview>
            </Group>
            <RunBar onRun={handleRun} busy={busy} disabled={!list.ready || image === null} progress={progress} />
            <ResultPanel paths={outputs} />
            <FailureList failures={failures} />
        </ToolPage>
    );
}

export default WatermarkPdf;

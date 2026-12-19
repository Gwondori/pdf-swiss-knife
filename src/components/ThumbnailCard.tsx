import { ReactNode } from "react";
import { ActionIcon, Badge, Card, Center, Group, Image, Loader, Text, Tooltip } from "@mantine/core";
import { IconFilePlus, IconRotate2, IconRotateClockwise2, IconTrash } from "@tabler/icons-react";
import { useTranslation } from "react-i18next";

interface ThumbnailCardProps {
    src?: string;
    title: string;
    subtitle?: string;
    rotation?: number;
    // Small tag in the corner of the preview, for telling the source files apart.
    badge?: { label: string; color: string };
    // Shown instead of the spinner when the card has no image and never will.
    placeholder?: ReactNode;
    onRotateLeft?: () => void;
    onRotateRight?: () => void;
    onInsertAfter?: () => void;
    onRemove?: () => void;
}

const PREVIEW_HEIGHT = 160;
const ACTION_ICON_SIZE = 16;
const BADGE_OFFSET = 6;

// Keeps button presses from starting a drag on the surrounding sortable cell.
const stopDrag = (event: React.PointerEvent) => event.stopPropagation();

function ThumbnailCard({ src, title, subtitle, rotation = 0, badge, placeholder, onRotateLeft, onRotateRight, onInsertAfter, onRemove }: ThumbnailCardProps) {
    const { t } = useTranslation();

    return (
        <Card withBorder radius="md" padding="xs">
            <Card.Section pos="relative">
                <Center h={PREVIEW_HEIGHT} className="thumbnail-frame">
                    {src ? (
                        <Image
                            src={src}
                            alt={title}
                            fit="contain"
                            mah={PREVIEW_HEIGHT - 8}
                            maw="100%"
                            draggable={false}
                            style={{ transform: `rotate(${rotation}deg)`, transition: "transform 150ms ease" }}
                        />
                    ) : (
                        (placeholder ?? <Loader size="sm" />)
                    )}
                </Center>
                {badge && (
                    <Badge color={badge.color} variant="filled" radius="sm" size="sm" pos="absolute" top={BADGE_OFFSET} left={BADGE_OFFSET}>
                        {badge.label}
                    </Badge>
                )}
            </Card.Section>
            <Text size="sm" fw={500} truncate="end" mt="xs" title={title}>
                {title}
            </Text>
            <Group justify="space-between" gap={4} wrap="nowrap">
                <Text size="xs" c="dimmed" truncate="end">
                    {subtitle}
                </Text>
                <Group gap={2} wrap="nowrap" onPointerDown={stopDrag}>
                    {onRotateLeft && (
                        <Tooltip label={t("common.rotateLeft")}>
                            <ActionIcon variant="subtle" size="sm" onClick={onRotateLeft} aria-label={t("common.rotateLeft")}>
                                <IconRotate2 size={ACTION_ICON_SIZE} />
                            </ActionIcon>
                        </Tooltip>
                    )}
                    {onRotateRight && (
                        <Tooltip label={t("common.rotateRight")}>
                            <ActionIcon variant="subtle" size="sm" onClick={onRotateRight} aria-label={t("common.rotateRight")}>
                                <IconRotateClockwise2 size={ACTION_ICON_SIZE} />
                            </ActionIcon>
                        </Tooltip>
                    )}
                    {onInsertAfter && (
                        <Tooltip label={t("pages.insertBlank")}>
                            <ActionIcon variant="subtle" size="sm" onClick={onInsertAfter} aria-label={t("pages.insertBlank")}>
                                <IconFilePlus size={ACTION_ICON_SIZE} />
                            </ActionIcon>
                        </Tooltip>
                    )}
                    {onRemove && (
                        <Tooltip label={t("common.remove")}>
                            <ActionIcon variant="subtle" color="red" size="sm" onClick={onRemove} aria-label={t("common.remove")}>
                                <IconTrash size={ACTION_ICON_SIZE} />
                            </ActionIcon>
                        </Tooltip>
                    )}
                </Group>
            </Group>
        </Card>
    );
}

export default ThumbnailCard;

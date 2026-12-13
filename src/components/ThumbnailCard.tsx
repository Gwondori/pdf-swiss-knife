import { ActionIcon, Card, Center, Group, Image, Loader, Text, Tooltip } from "@mantine/core";
import { IconRotate2, IconRotateClockwise2, IconTrash } from "@tabler/icons-react";
import { useTranslation } from "react-i18next";

interface ThumbnailCardProps {
    src?: string;
    title: string;
    subtitle?: string;
    rotation?: number;
    onRotateLeft?: () => void;
    onRotateRight?: () => void;
    onRemove?: () => void;
}

const PREVIEW_HEIGHT = 160;
const ACTION_ICON_SIZE = 16;

// Keeps button presses from starting a drag on the surrounding sortable cell.
const stopDrag = (event: React.PointerEvent) => event.stopPropagation();

function ThumbnailCard({ src, title, subtitle, rotation = 0, onRotateLeft, onRotateRight, onRemove }: ThumbnailCardProps) {
    const { t } = useTranslation();

    return (
        <Card withBorder radius="md" padding="xs">
            <Card.Section>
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
                        <Loader size="sm" />
                    )}
                </Center>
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
                            <ActionIcon variant="subtle" size="sm" onClick={onRotateLeft}>
                                <IconRotate2 size={ACTION_ICON_SIZE} />
                            </ActionIcon>
                        </Tooltip>
                    )}
                    {onRotateRight && (
                        <Tooltip label={t("common.rotateRight")}>
                            <ActionIcon variant="subtle" size="sm" onClick={onRotateRight}>
                                <IconRotateClockwise2 size={ACTION_ICON_SIZE} />
                            </ActionIcon>
                        </Tooltip>
                    )}
                    {onRemove && (
                        <Tooltip label={t("common.remove")}>
                            <ActionIcon variant="subtle" color="red" size="sm" onClick={onRemove}>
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

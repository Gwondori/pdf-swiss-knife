// 3 x 3 grid for choosing where on the page something is placed.
import { ActionIcon, Input, SimpleGrid, Tooltip } from "@mantine/core";
import { IconPointFilled } from "@tabler/icons-react";
import { useTranslation } from "react-i18next";

import type { Anchor } from "../types/dto";
import { ANCHORS } from "../utils/stampLayout";

interface AnchorPickerProps {
    label: string;
    value: Anchor;
    onChange: (anchor: Anchor) => void;
}

const COLUMNS = 3;
const CELL_SIZE = 32;
const CELL_GAP = 4;
const DOT_SIZE = 14;
const GRID_WIDTH = CELL_SIZE * COLUMNS + CELL_GAP * (COLUMNS - 1);

function AnchorPicker({ label, value, onChange }: AnchorPickerProps) {
    const { t } = useTranslation();

    return (
        <Input.Wrapper label={label}>
            <SimpleGrid cols={COLUMNS} spacing={CELL_GAP} verticalSpacing={CELL_GAP} w={GRID_WIDTH} mt={4}>
                {ANCHORS.map((anchor) => {
                    const name = t(`stamp.anchor.${anchor}`);
                    const selected = anchor === value;
                    return (
                        <Tooltip key={anchor} label={name}>
                            <ActionIcon
                                variant={selected ? "filled" : "default"}
                                size={CELL_SIZE}
                                aria-label={name}
                                aria-pressed={selected}
                                onClick={() => onChange(anchor)}
                            >
                                <IconPointFilled size={DOT_SIZE} />
                            </ActionIcon>
                        </Tooltip>
                    );
                })}
            </SimpleGrid>
        </Input.Wrapper>
    );
}

export default AnchorPicker;

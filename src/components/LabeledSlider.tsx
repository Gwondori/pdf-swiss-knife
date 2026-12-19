// Slider with its name and current value shown above it.
import { Group, Slider, Text } from "@mantine/core";

interface LabeledSliderProps {
    label: string;
    value: number;
    onChange: (value: number) => void;
    min: number;
    max: number;
    step?: number;
    // Text for a value, such as "60%".
    format: (value: number) => string;
    // Values that get a tick on the track.
    marks?: number[];
}

function LabeledSlider({ label, value, onChange, min, max, step = 1, format, marks }: LabeledSliderProps) {
    return (
        <div>
            <Group justify="space-between" mb={4}>
                <Text size="sm" fw={500}>
                    {label}
                </Text>
                <Text size="sm" c="dimmed">
                    {format(value)}
                </Text>
            </Group>
            <Slider
                value={value}
                onChange={onChange}
                min={min}
                max={max}
                step={step}
                label={format}
                thumbLabel={label}
                marks={marks?.map((mark) => ({ value: mark }))}
            />
        </div>
    );
}

export default LabeledSlider;

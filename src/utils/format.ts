const BYTE_UNITS = ["B", "KB", "MB", "GB"];
const BYTE_STEP = 1024;

export function formatBytes(bytes: number): string {
    let value = bytes;
    let unit = 0;
    while (value >= BYTE_STEP && unit < BYTE_UNITS.length - 1) {
        value /= BYTE_STEP;
        unit += 1;
    }
    const digits = unit === 0 ? 0 : 1;
    return `${value.toFixed(digits)} ${BYTE_UNITS[unit]}`;
}

// Percentage saved, never negative.
export function savedPercent(original: number, compressed: number): number {
    if (original <= 0) {
        return 0;
    }
    return Math.max(0, Math.round((1 - compressed / original) * 100));
}

export function clamp(value: number, min: number, max: number): number {
    return Math.min(Math.max(value, min), max);
}

// Rotation helpers in clockwise degrees.
const RIGHT_ANGLE = 90;
const FULL_TURN = 360;

export function rotateBy(current: number, delta: number): number {
    return (((current + delta) % FULL_TURN) + FULL_TURN) % FULL_TURN;
}

export const ROTATE_STEP = RIGHT_ANGLE;

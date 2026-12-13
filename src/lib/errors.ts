import type { TFunction } from "i18next";

import type { AppError } from "../types/dto";

const KNOWN_CODES = ["io", "pdf", "image", "invalidPassword", "invalidArgument", "render", "task"];

export function isAppError(value: unknown): value is AppError {
    return typeof value === "object" && value !== null && "code" in value && "message" in value;
}

// Localized message for an error thrown by a command, with the backend detail appended.
export function describeError(t: TFunction, error: unknown): string {
    if (isAppError(error) && KNOWN_CODES.includes(error.code)) {
        return `${t(`errors.${error.code}`)} (${error.message})`;
    }
    return `${t("errors.unknown")} (${String(error)})`;
}

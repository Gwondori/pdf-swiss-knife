import { useCallback } from "react";
import { revealItemInDir } from "@tauri-apps/plugin-opener";

import { logger } from "./logger";

export function useRevealInFolder() {
    return useCallback((path: string) => {
        revealItemInDir(path).catch((error) => logger.warn("reveal in folder failed", error));
    }, []);
}

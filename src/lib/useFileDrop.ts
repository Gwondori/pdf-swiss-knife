// Subscribes to files dropped on the window. Tauri delivers real paths, which HTML drag events do not.
import { useEffect, useRef, useState } from "react";
import { getCurrentWebview } from "@tauri-apps/api/webview";

import { hasExtension } from "../utils/path";
import { logger } from "./logger";

export function useFileDrop(extensions: string[], onDrop: (paths: string[]) => void) {
    const [hovering, setHovering] = useState(false);
    const onDropRef = useRef(onDrop);
    onDropRef.current = onDrop;
    const extensionKey = extensions.join(",");

    useEffect(() => {
        let disposed = false;
        let unlisten: (() => void) | undefined;
        getCurrentWebview()
            .onDragDropEvent((event) => {
                const payload = event.payload;
                if (payload.type === "enter" || payload.type === "over") {
                    setHovering(true);
                    return;
                }
                setHovering(false);
                if (payload.type === "drop") {
                    const accepted = payload.paths.filter((path) => hasExtension(path, extensionKey.split(",")));
                    if (accepted.length > 0) {
                        onDropRef.current(accepted);
                    }
                }
            })
            .then((stop) => {
                if (disposed) {
                    stop();
                } else {
                    unlisten = stop;
                }
            })
            .catch((error) => logger.warn("drag and drop listener failed", error));
        return () => {
            disposed = true;
            unlisten?.();
        };
    }, [extensionKey]);

    return hovering;
}

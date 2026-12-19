// Pixel size of an image given by URL, once the browser has decoded it.
import { useEffect, useState } from "react";

import type { Size } from "../utils/stampLayout";

interface LoadedSize {
    source: string;
    size: Size;
}

export function useImageSize(source: string | null): Size | null {
    const [loaded, setLoaded] = useState<LoadedSize | null>(null);

    useEffect(() => {
        if (!source) {
            return;
        }
        const image = new Image();
        image.onload = () => setLoaded({ source, size: { width: image.naturalWidth, height: image.naturalHeight } });
        image.src = source;
        return () => {
            image.onload = null;
        };
    }, [source]);

    // A size read from an earlier image is not reported for the current one.
    return loaded && loaded.source === source ? loaded.size : null;
}

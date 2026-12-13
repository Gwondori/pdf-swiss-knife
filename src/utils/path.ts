// Path helpers that work for both Windows and POSIX separators.
const SEPARATOR_PATTERN = /[\\/]/;

export function baseName(path: string): string {
    const parts = path.split(SEPARATOR_PATTERN);
    return parts[parts.length - 1] ?? path;
}

export function stem(path: string): string {
    const name = baseName(path);
    const dot = name.lastIndexOf(".");
    return dot > 0 ? name.substring(0, dot) : name;
}

export function extension(path: string): string {
    const name = baseName(path);
    const dot = name.lastIndexOf(".");
    return dot > 0 ? name.substring(dot + 1).toLowerCase() : "";
}

export function hasExtension(path: string, extensions: string[]): boolean {
    return extensions.includes(extension(path));
}

// Suggested output file name: "<stem>_<suffix>.<ext>".
export function suggestName(sourcePath: string, suffix: string, ext: string): string {
    return `${stem(sourcePath)}_${suffix}.${ext}`;
}

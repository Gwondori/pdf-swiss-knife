// Native file dialogs. Each helper returns null when the user cancels.
import { open, save } from "@tauri-apps/plugin-dialog";

export const PDF_EXTENSIONS = ["pdf"];
export const IMAGE_EXTENSIONS = ["png", "jpg", "jpeg", "bmp", "gif", "tif", "tiff", "webp"];

function toList(selection: string | string[] | null): string[] {
    if (selection === null) {
        return [];
    }
    return Array.isArray(selection) ? selection : [selection];
}

export async function pickFiles(extensions: string[], filterName: string, multiple: boolean): Promise<string[]> {
    const selection = await open({ multiple, directory: false, filters: [{ name: filterName, extensions }] });
    return toList(selection);
}

export async function pickDirectory(title: string): Promise<string | null> {
    const selection = await open({ directory: true, multiple: false, title });
    return typeof selection === "string" ? selection : null;
}

export async function pickSavePath(defaultPath: string, filterName: string, extensions: string[]): Promise<string | null> {
    return save({ defaultPath, filters: [{ name: filterName, extensions }] });
}

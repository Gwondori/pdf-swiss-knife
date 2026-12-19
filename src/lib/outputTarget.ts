// Decides where the PDF made from each source file is saved.
import type { TFunction } from "i18next";

import { pdfApi } from "./api";
import { PDF_EXTENSIONS, pickDirectory, pickSavePath } from "./dialogs";
import { stem, suggestName } from "../utils/path";

// Gives the output path for a source file. Called right before that file is processed.
export type OutputResolver = (sourcePath: string) => Promise<string>;

// One file: asks where to save it. Several: asks for a folder once and names each output
// "<source name>_<suffix>.pdf". The name is taken when the file is about to be written, so two
// sources with the same name do not overwrite each other. Returns null when the user cancels.
export async function pickOutputTarget(sourcePaths: string[], suffix: string, t: TFunction): Promise<OutputResolver | null> {
    const extension = PDF_EXTENSIONS[0];
    if (sourcePaths.length === 1) {
        const path = await pickSavePath(suggestName(sourcePaths[0], suffix, extension), t("common.pdfFilter"), PDF_EXTENSIONS);
        return path ? async () => path : null;
    }
    const directory = await pickDirectory(t("common.chooseFolder"));
    if (!directory) {
        return null;
    }
    return (sourcePath) => pdfApi.uniqueOutputPath(directory, `${stem(sourcePath)}_${suffix}`, extension);
}

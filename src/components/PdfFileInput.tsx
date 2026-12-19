// Drop zone for PDFs plus an alert for each file that could not be read.
import { Alert } from "@mantine/core";
import { useTranslation } from "react-i18next";

import FileDropZone from "./FileDropZone";
import { PDF_EXTENSIONS } from "../lib/dialogs";
import type { PdfItemList } from "../lib/usePdfItems";

interface PdfFileInputProps {
    list: PdfItemList;
}

function PdfFileInput({ list }: PdfFileInputProps) {
    const { t } = useTranslation();

    return (
        <>
            <FileDropZone
                extensions={PDF_EXTENSIONS}
                filterName={t("common.pdfFilter")}
                multiple
                onFiles={list.addFiles}
                compact={list.items.length > 0}
            />
            {list.failed.map((item) => (
                <Alert key={item.id} color="red" withCloseButton onClose={() => list.remove(item.id)}>
                    {item.path}: {item.error}
                </Alert>
            ))}
        </>
    );
}

export default PdfFileInput;

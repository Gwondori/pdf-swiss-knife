// Single list of tools, shared by the sidebar, the home page and the router.
import { ReactNode } from "react";
import {
    IconArrowsSplit2,
    IconFileStack,
    IconLayoutGrid,
    IconLock,
    IconNumber123,
    IconPhoto,
    IconPhotoDown,
    IconRubberStamp,
    IconZip,
} from "@tabler/icons-react";

import ImageToPdf from "../pages/ImageToPdf";
import MergePdf from "../pages/MergePdf";
import SplitPdf from "../pages/SplitPdf";
import PageEditor from "../pages/PageEditor";
import CompressPdf from "../pages/CompressPdf";
import SecurityPdf from "../pages/SecurityPdf";
import PdfToImage from "../pages/PdfToImage";
import WatermarkPdf from "../pages/WatermarkPdf";
import PageNumberPdf from "../pages/PageNumberPdf";

export interface ToolRoute {
    // i18n key under "tools".
    key: string;
    path: string;
    icon: (size: number) => ReactNode;
    element: ReactNode;
}

const STROKE = 1.5;

export const TOOL_ROUTES: ToolRoute[] = [
    { key: "imageToPdf", path: "/image-to-pdf", icon: (size) => <IconPhoto size={size} stroke={STROKE} />, element: <ImageToPdf /> },
    { key: "merge", path: "/merge", icon: (size) => <IconFileStack size={size} stroke={STROKE} />, element: <MergePdf /> },
    { key: "split", path: "/split", icon: (size) => <IconArrowsSplit2 size={size} stroke={STROKE} />, element: <SplitPdf /> },
    { key: "pages", path: "/pages", icon: (size) => <IconLayoutGrid size={size} stroke={STROKE} />, element: <PageEditor /> },
    { key: "watermark", path: "/watermark", icon: (size) => <IconRubberStamp size={size} stroke={STROKE} />, element: <WatermarkPdf /> },
    { key: "pageNumbers", path: "/page-numbers", icon: (size) => <IconNumber123 size={size} stroke={STROKE} />, element: <PageNumberPdf /> },
    { key: "compress", path: "/compress", icon: (size) => <IconZip size={size} stroke={STROKE} />, element: <CompressPdf /> },
    { key: "security", path: "/security", icon: (size) => <IconLock size={size} stroke={STROKE} />, element: <SecurityPdf /> },
    { key: "pdfToImage", path: "/pdf-to-image", icon: (size) => <IconPhotoDown size={size} stroke={STROKE} />, element: <PdfToImage /> },
];

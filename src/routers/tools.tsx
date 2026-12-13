// Single list of tools, shared by the sidebar, the home page and the router.
import { ReactNode } from "react";
import {
    IconArrowsSplit2,
    IconFileStack,
    IconLayoutGrid,
    IconLock,
    IconPhoto,
    IconPhotoDown,
    IconZip,
} from "@tabler/icons-react";

import ImageToPdf from "../pages/ImageToPdf";
import MergePdf from "../pages/MergePdf";
import SplitPdf from "../pages/SplitPdf";
import PageEditor from "../pages/PageEditor";
import CompressPdf from "../pages/CompressPdf";
import SecurityPdf from "../pages/SecurityPdf";
import PdfToImage from "../pages/PdfToImage";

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
    { key: "compress", path: "/compress", icon: (size) => <IconZip size={size} stroke={STROKE} />, element: <CompressPdf /> },
    { key: "security", path: "/security", icon: (size) => <IconLock size={size} stroke={STROKE} />, element: <SecurityPdf /> },
    { key: "pdfToImage", path: "/pdf-to-image", icon: (size) => <IconPhotoDown size={size} stroke={STROKE} />, element: <PdfToImage /> },
];

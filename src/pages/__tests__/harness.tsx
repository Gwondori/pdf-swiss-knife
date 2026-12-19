// Shared pieces for page tests: a fake backend behind `invoke` and a render helper.
// Each test file still has to declare its own vi.mock calls, which vitest hoists per file.
import type { ReactElement } from "react";
// Brings the DOM matchers (toBeEnabled and the like) and their types to vitest's expect.
import "@testing-library/jest-dom/vitest";
import { render } from "@testing-library/react";
import { MantineProvider } from "@mantine/core";

import i18n from "../../i18n";

export type CommandHandler = (args: Record<string, unknown>) => unknown;

export interface FakeBackend {
    invoke: (command: string, args?: Record<string, unknown>) => Promise<unknown>;
    // Arguments of every call to one command, in call order.
    calls: (command: string) => Record<string, unknown>[];
}

// Commands every page triggers while it loads files, answered with small fixed values.
const DEFAULT_HANDLERS: Record<string, CommandHandler> = {
    relay_log: () => undefined,
    get_pdf_info: () => ({ pageCount: 2, encrypted: false, needsPassword: false, fileSize: 1000 }),
    get_page_thumbnails: (args) => {
        const request = args.request as { pages: number[] };
        return request.pages.map((page) => ({ page, dataUrl: "data:image/jpeg;base64,AA==", pageWidth: 200, pageHeight: 300 }));
    },
    unique_output_path: (args) => `${args.directory}/${args.stem}.${args.extension}`,
};

export function createFakeBackend(handlers: Record<string, CommandHandler>): FakeBackend {
    const log: { command: string; args: Record<string, unknown> }[] = [];
    const all = { ...DEFAULT_HANDLERS, ...handlers };
    return {
        invoke: async (command, args = {}) => {
            log.push({ command, args });
            const handler = all[command];
            if (!handler) {
                throw new Error(`unexpected command: ${command}`);
            }
            return handler(args);
        },
        calls: (command) => log.filter((entry) => entry.command === command).map((entry) => entry.args),
    };
}

export async function renderPage(page: ReactElement) {
    await i18n.changeLanguage("en");
    return render(<MantineProvider>{page}</MantineProvider>);
}

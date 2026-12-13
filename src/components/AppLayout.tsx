import { NavLink as RouterNavLink, Outlet, useLocation } from "react-router-dom";
import {
    ActionIcon,
    AppShell,
    Badge,
    Burger,
    Group,
    NavLink,
    SegmentedControl,
    Title,
    Tooltip,
    useComputedColorScheme,
    useMantineColorScheme,
} from "@mantine/core";
import { useDisclosure } from "@mantine/hooks";
import { IconFileText, IconHome, IconMoon, IconSun, IconTerminal2 } from "@tabler/icons-react";
import { invoke } from "@tauri-apps/api/core";
import { useTranslation } from "react-i18next";

import { changeLanguage, Language, SUPPORTED_LANGUAGES } from "../i18n";
import { logger } from "../lib/logger";
import { TOOL_ROUTES } from "../routers/tools";

const HEADER_HEIGHT = 56;
const NAVBAR_WIDTH = 240;
const NAV_ICON_SIZE = 18;
const LANGUAGE_LABELS: Record<Language, string> = { ko: "한국어", en: "EN" };

function AppLayout() {
    const { t, i18n } = useTranslation();
    const location = useLocation();
    const [opened, { toggle, close }] = useDisclosure();
    const { setColorScheme } = useMantineColorScheme();
    const computedScheme = useComputedColorScheme("light");

    const openLogViewer = () => {
        invoke("toggle_log_window").catch((error) => logger.warn("log viewer toggle failed", error));
    };

    return (
        <AppShell
            header={{ height: HEADER_HEIGHT }}
            navbar={{ width: NAVBAR_WIDTH, breakpoint: "sm", collapsed: { mobile: !opened } }}
            padding="lg"
        >
            <AppShell.Header>
                <Group h="100%" px="md" justify="space-between">
                    <Group gap="sm">
                        <Burger opened={opened} onClick={toggle} hiddenFrom="sm" size="sm" />
                        <IconFileText size={24} stroke={1.5} />
                        <Title order={4}>{t("app.title")}</Title>
                        <Tooltip label={t("app.offlineHint")} multiline w={260}>
                            <Badge variant="light" color="teal">
                                {t("app.offlineBadge")}
                            </Badge>
                        </Tooltip>
                    </Group>
                    <Group gap="xs">
                        <SegmentedControl
                            size="xs"
                            value={i18n.language}
                            onChange={(value) => changeLanguage(value as Language)}
                            data={SUPPORTED_LANGUAGES.map((language) => ({ value: language, label: LANGUAGE_LABELS[language] }))}
                            aria-label={t("app.language")}
                        />
                        <Tooltip label={t("app.colorScheme")}>
                            <ActionIcon
                                variant="default"
                                onClick={() => setColorScheme(computedScheme === "dark" ? "light" : "dark")}
                            >
                                {computedScheme === "dark" ? <IconSun size={NAV_ICON_SIZE} /> : <IconMoon size={NAV_ICON_SIZE} />}
                            </ActionIcon>
                        </Tooltip>
                        <Tooltip label={t("app.openLogs")}>
                            <ActionIcon variant="default" onClick={openLogViewer}>
                                <IconTerminal2 size={NAV_ICON_SIZE} />
                            </ActionIcon>
                        </Tooltip>
                    </Group>
                </Group>
            </AppShell.Header>

            <AppShell.Navbar p="xs">
                <NavLink
                    component={RouterNavLink}
                    to="/"
                    label={t("app.home")}
                    leftSection={<IconHome size={NAV_ICON_SIZE} stroke={1.5} />}
                    active={location.pathname === "/"}
                    onClick={close}
                />
                {TOOL_ROUTES.map((tool) => (
                    <NavLink
                        key={tool.path}
                        component={RouterNavLink}
                        to={tool.path}
                        label={t(`tools.${tool.key}.name`)}
                        leftSection={tool.icon(NAV_ICON_SIZE)}
                        active={location.pathname === tool.path}
                        onClick={close}
                    />
                ))}
            </AppShell.Navbar>

            <AppShell.Main>
                <Outlet />
            </AppShell.Main>
        </AppShell>
    );
}

export default AppLayout;

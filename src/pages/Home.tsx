import { useNavigate } from "react-router-dom";
import { Card, Group, SimpleGrid, Stack, Text, ThemeIcon, Title } from "@mantine/core";
import { useTranslation } from "react-i18next";

import { TOOL_ROUTES } from "../routers/tools";

const CARD_ICON_SIZE = 26;
const GRID_COLUMNS = { base: 1, sm: 2, lg: 3 };

function Home() {
    const { t } = useTranslation();
    const navigate = useNavigate();

    return (
        <Stack gap="lg" maw={1200}>
            <div>
                <Title order={2}>{t("app.title")}</Title>
                <Text c="dimmed">{t("app.offlineHint")}</Text>
            </div>
            <SimpleGrid cols={GRID_COLUMNS}>
                {TOOL_ROUTES.map((tool) => (
                    <Card
                        key={tool.path}
                        withBorder
                        radius="md"
                        padding="lg"
                        className="tool-card"
                        onClick={() => navigate(tool.path)}
                    >
                        <Group wrap="nowrap" align="flex-start">
                            <ThemeIcon size="xl" radius="md" variant="light">
                                {tool.icon(CARD_ICON_SIZE)}
                            </ThemeIcon>
                            <div>
                                <Text fw={600}>{t(`tools.${tool.key}.name`)}</Text>
                                <Text size="sm" c="dimmed">
                                    {t(`tools.${tool.key}.description`)}
                                </Text>
                            </div>
                        </Group>
                    </Card>
                ))}
            </SimpleGrid>
        </Stack>
    );
}

export default Home;

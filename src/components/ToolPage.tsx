// Common frame for tool pages: title, description and content.
import { ReactNode } from "react";
import { Stack, Text, Title } from "@mantine/core";

interface ToolPageProps {
    title: string;
    description: string;
    children: ReactNode;
}

function ToolPage({ title, description, children }: ToolPageProps) {
    return (
        <Stack gap="lg" maw={1200}>
            <div>
                <Title order={2}>{title}</Title>
                <Text c="dimmed">{description}</Text>
            </div>
            {children}
        </Stack>
    );
}

export default ToolPage;

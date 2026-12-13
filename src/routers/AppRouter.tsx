import { BrowserRouter, Routes, Route } from "react-router-dom";
import { MantineProvider } from "@mantine/core";
import { Notifications } from "@mantine/notifications";

import "@mantine/core/styles.css";
import "@mantine/notifications/styles.css";
import "../styles/App.css";

import AppLayout from "../components/AppLayout";
import Home from "../pages/Home";
import LogViewer from "../pages/LogViewer";
import { TOOL_ROUTES } from "./tools";

export default function AppRouter() {
    return (
        <MantineProvider defaultColorScheme="auto">
            <Notifications position="bottom-right" />
            <BrowserRouter>
                <Routes>
                    <Route element={<AppLayout />}>
                        <Route path="/" element={<Home />} />
                        {TOOL_ROUTES.map((tool) => (
                            <Route key={tool.path} path={tool.path} element={tool.element} />
                        ))}
                    </Route>
                    <Route path="/log-viewer" element={<LogViewer />} />
                </Routes>
            </BrowserRouter>
        </MantineProvider>
    );
}

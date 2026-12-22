import "../css/app.css";
import React from "react";
import { createRoot } from "react-dom/client";
import { createInertiaApp } from "@inertiajs/react";
import { PlayerLayout } from "./components/PlayerLayout";
import { captureBrowserErrors } from "./errorReports";

type PageComponent = React.ComponentType<any> & {
    layout?: (page: React.ReactNode) => React.ReactNode;
};

const pages = import.meta.glob<{ default: PageComponent }>("./Pages/**/*.tsx", {
    eager: true,
});

const withPlayer = (page: React.ReactNode) => <PlayerLayout>{page}</PlayerLayout>;

captureBrowserErrors();

createInertiaApp({
    resolve: (name) => {
        const page = pages[`./Pages/${name}.tsx`];
        if (!page) {
            throw new Error(`Página Inertia não encontrada: ${name}`);
        }
        page.default.layout ??= withPlayer;
        return page.default;
    },
    setup({ el, App, props }) {
        createRoot(el).render(<App {...props} />);
    },
    progress: {
        color: "#6366f1",
    },
});

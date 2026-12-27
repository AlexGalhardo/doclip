import React, { useState } from "react";
import { Head } from "@inertiajs/react";
import { AppLayout } from "../components/AppLayout";
import { AudioTab } from "../components/learn/AudioTab";
import { BasicsTab } from "../components/learn/BasicsTab";
import { ChooseTab } from "../components/learn/ChooseTab";
import { SubtitlesTab } from "../components/learn/SubtitlesTab";
import { TutorialTab } from "../components/learn/TutorialTab";
import { VideoTab } from "../components/learn/VideoTab";
import { tabAfterKey } from "../components/learn/tabKeys";
import type { Content, Tab, TabId } from "../components/learn/types";
import { cx } from "../components/ui/cx";

const tabId = (id: TabId) => `learn-tab-${id}`;
const panelId = (id: TabId) => `learn-panel-${id}`;

function Tabs({
    label,
    tabs,
    active,
    onSelect,
}: {
    label: string;
    tabs: Tab[];
    active: TabId;
    onSelect: (id: TabId) => void;
}): React.JSX.Element {
    const onKeyDown = (event: React.KeyboardEvent, index: number) => {
        const next = tabAfterKey(event.key, index, tabs.length);
        const tab = next === null ? undefined : tabs[next];
        if (!tab) return;
        event.preventDefault();
        onSelect(tab.id);
        document.getElementById(tabId(tab.id))?.focus();
    };

    return (
        <div
            role="tablist"
            aria-label={label}
            // Wraps when narrow: a row that scrolls sideways would hide the last tabs without a sign.
            className="flex max-w-full shrink-0 flex-wrap gap-1 rounded-control border border-line bg-canvas p-1"
        >
            {tabs.map((tab, index) => (
                <button
                    key={tab.id}
                    type="button"
                    role="tab"
                    id={tabId(tab.id)}
                    aria-selected={tab.id === active}
                    aria-controls={panelId(tab.id)}
                    tabIndex={tab.id === active ? 0 : -1}
                    onClick={() => onSelect(tab.id)}
                    onKeyDown={(event) => onKeyDown(event, index)}
                    className={cx(
                        "h-9 shrink-0 cursor-pointer rounded px-4 text-support whitespace-nowrap",
                        tab.id === active ? "bg-raised font-semibold text-fg" : "text-muted hover:text-fg"
                    )}
                >
                    {tab.label}
                </button>
            ))}
        </div>
    );
}

export default function Learn({ content }: { content: Content }): React.JSX.Element {
    const [active, setActive] = useState<TabId>("basics");
    const current = content.tabs.find((tab) => tab.id === active);

    const select = (id: TabId) => {
        setActive(id);
        // The tabs stay at the top while the page scrolls: the new one starts at its beginning.
        window.scrollTo({ top: 0 });
    };

    const panels: Record<TabId, () => React.JSX.Element> = {
        basics: () => <BasicsTab basics={content.basics} />,
        video: () => <VideoTab video={content.video} />,
        audio: () => <AudioTab audio={content.audio} label={current?.label ?? ""} />,
        choose: () => <ChooseTab choose={content.choose} />,
        subtitles: () => <SubtitlesTab subtitles={content.subtitles} />,
        tutorial: () => <TutorialTab tutorial={content.tutorial} />,
    };

    return (
        <AppLayout
            active="learn"
            title={content.title}
            header={
                <>
                    <div className="min-w-0 flex-[1_1_14rem]">
                        <h1 className="text-title leading-tight font-bold">{content.title}</h1>
                        <p className="text-support text-muted">{current?.subtitle}</p>
                    </div>
                    <Tabs label={content.title} tabs={content.tabs} active={active} onSelect={select} />
                </>
            }
        >
            <Head title={`${content.title} · DoClip`} />

            {content.tabs.map((tab) => (
                <div
                    key={tab.id}
                    role="tabpanel"
                    id={panelId(tab.id)}
                    aria-labelledby={tabId(tab.id)}
                    tabIndex={0}
                    hidden={tab.id !== active}
                    className="@container pb-4"
                >
                    {tab.id === active && panels[tab.id]()}
                </div>
            ))}
        </AppLayout>
    );
}

import React from "react";
import { Film } from "lucide-react";
import { Lang, t } from "../../i18n";
import { Button } from "../ui/Button";
import { Panel } from "../ui/Panel";

/** The video being worked on, and the way back to choose another. */
export function SourceStrip({
    lang,
    image,
    title,
    facts,
    onChange,
    children,
}: {
    lang: Lang;
    image: string | null;
    title: string;
    facts: string;
    onChange: () => void;
    children?: React.ReactNode;
}): React.JSX.Element {
    return (
        <Panel className="flex flex-wrap items-center gap-4 p-2.5">
            <span className="flex h-13.5 w-24 shrink-0 items-center justify-center overflow-hidden rounded bg-raised text-muted">
                {image ? (
                    <img src={image} alt="" className="size-full object-cover" />
                ) : (
                    <Film aria-hidden="true" className="size-6" />
                )}
            </span>
            <span className="min-w-40 flex-1">
                <h2 className="truncate text-body font-semibold" title={title}>
                    {title}
                </h2>
                <p className="truncate text-support text-muted">{facts}</p>
            </span>
            {children}
            <Button icon={Film} onClick={onChange}>
                {t(lang, "studio.change")}
            </Button>
        </Panel>
    );
}

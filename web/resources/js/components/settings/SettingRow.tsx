import React from "react";
import { Panel } from "../ui/Panel";
import { cx } from "../ui/cx";

const ROW = "border-t border-line py-4 first-of-type:border-t-0";

/** A titled group of settings, reached from the index at its side. */
export function Section({
    id,
    title,
    note,
    action,
    children,
}: {
    id: string;
    title: string;
    note?: string;
    action?: React.ReactNode;
    children: React.ReactNode;
}): React.JSX.Element {
    return (
        <Panel id={id} aria-labelledby={`${id}-title`} className="scroll-mt-24 px-6 pt-5 pb-2">
            <div className="flex flex-wrap items-center justify-between gap-3 pb-1">
                <div className="min-w-0">
                    <h2 id={`${id}-title`} className="text-section font-bold">
                        {title}
                    </h2>
                    {note && <p className="text-support text-muted">{note}</p>}
                </div>
                {action}
            </div>
            {children}
        </Panel>
    );
}

/** What a setting is, at the left, and its control at the right. */
export function SettingRow({
    title,
    hint,
    children,
    className,
}: {
    title: string;
    hint?: React.ReactNode;
    children?: React.ReactNode;
    className?: string;
}): React.JSX.Element {
    return (
        <div className={cx(ROW, "flex flex-wrap items-center justify-between gap-3", className)}>
            <div className="min-w-0 flex-[1_1_15rem]">
                <p className="text-body font-semibold">{title}</p>
                {hint && <p className="text-support break-words text-muted">{hint}</p>}
            </div>
            {children && <div className="flex shrink-0 items-center gap-2">{children}</div>}
        </div>
    );
}

/** The two lines of a switch, so that its name and what it does are one label. */
export function SwitchText({ title, hint }: { title: string; hint: string }): React.JSX.Element {
    return (
        <span className="block">
            <span className="block font-semibold">{title}</span>
            <span className="block text-support text-muted">{hint}</span>
        </span>
    );
}

export function SwitchRow({ children }: { children: React.ReactNode }): React.JSX.Element {
    return <div className={ROW}>{children}</div>;
}

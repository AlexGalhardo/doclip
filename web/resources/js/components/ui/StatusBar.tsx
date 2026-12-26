import React from "react";
import { AlertTriangle, CheckCircle2, Info, XCircle, type LucideIcon } from "lucide-react";
import { cx } from "./cx";

export type StatusTone = "ok" | "info" | "warn" | "danger";

const TONES: Record<StatusTone, { icon: LucideIcon; bar: string; soft: string; text: string }> = {
    ok: { icon: CheckCircle2, bar: "border-l-ok", soft: "bg-ok-soft", text: "text-ok" },
    info: { icon: Info, bar: "border-l-info", soft: "bg-info-soft", text: "text-info" },
    warn: { icon: AlertTriangle, bar: "border-l-warn", soft: "bg-warn-soft", text: "text-warn" },
    danger: { icon: XCircle, bar: "border-l-danger", soft: "bg-danger-soft", text: "text-danger" },
};

/** A status by icon and words as well as color. */
export function StatusBar({
    tone,
    children,
    action,
    className,
}: {
    tone: StatusTone;
    children: React.ReactNode;
    action?: React.ReactNode;
    className?: string;
}): React.JSX.Element {
    const { icon: Icon, bar, soft, text } = TONES[tone];
    return (
        <div
            className={cx(
                "flex items-center gap-3 rounded-control border-l-4 py-2 pr-2 pl-3",
                bar,
                soft,
                className
            )}
        >
            <Icon aria-hidden="true" className={cx("size-5 shrink-0", text)} />
            <div className="min-w-0 flex-1 py-1 text-support break-words text-fg">{children}</div>
            {action}
        </div>
    );
}

export function Tag({
    tone,
    children,
}: {
    tone: StatusTone;
    children: React.ReactNode;
}): React.JSX.Element {
    const { icon: Icon, soft, text } = TONES[tone];
    return (
        <span
            className={cx(
                "inline-flex h-7 items-center gap-1.5 rounded px-2.5 text-label font-semibold",
                soft,
                text
            )}
        >
            <Icon aria-hidden="true" className="size-4 shrink-0" />
            {children}
        </span>
    );
}

import React, { useEffect, useLayoutEffect, useRef, useState } from "react";
import { X } from "lucide-react";
import { buildToastIssueUrl } from "../errorReports";
import { Lang, t } from "../i18n";
import { ToastItem, ToastKind, dismissToast, subscribeToasts } from "../types";
import { IconButton } from "./ui/Button";
import { StatusBar, StatusTone } from "./ui/StatusBar";

const TONES: Record<ToastKind, StatusTone> = {
    success: "ok",
    warning: "warn",
    error: "danger",
};

export function Toasts({ lang }: { lang: Lang }): React.JSX.Element {
    const [toasts, setToasts] = useState<ToastItem[]>([]);
    const regionRef = useRef<HTMLDivElement | null>(null);
    useEffect(() => subscribeToasts(setToasts), []);

    // A popover opened again goes above everything else, a modal dialog included.
    useLayoutEffect(() => {
        const region = regionRef.current;
        if (!region?.showPopover) return;
        if (region.matches(":popover-open")) region.hidePopover();
        if (toasts.length > 0) region.showPopover();
    }, [toasts]);

    return (
        <>
            <div role="status" className="sr-only">
                {toasts.at(-1)?.message}
            </div>
            <div
                ref={regionRef}
                popover="manual"
                className="fixed inset-auto top-4 right-4 m-0 w-full max-w-sm flex-col gap-2 overflow-visible border-0 bg-transparent p-0 text-fg open:flex"
            >
                {toasts.map((toast) => {
                    const action =
                        toast.action ??
                        (toast.kind === "error" || toast.kind === "warning"
                            ? {
                                  label: t(lang, "report.action"),
                                  href: buildToastIssueUrl(
                                      toast.kind,
                                      toast.message,
                                      typeof window !== "undefined" ? window.location.pathname : "/"
                                  ),
                              }
                            : undefined);
                    return (
                        <StatusBar
                            key={toast.id}
                            tone={TONES[toast.kind]}
                            className="shadow-xl"
                            action={
                                <>
                                    {action && (
                                        <a
                                            href={action.href}
                                            target="_blank"
                                            rel="noopener noreferrer"
                                            onClick={() => dismissToast(toast.id)}
                                            className="shrink-0 rounded px-2 py-1 text-support font-semibold text-fg underline"
                                        >
                                            {action.label}
                                        </a>
                                    )}
                                    <IconButton
                                        size="sm"
                                        label={t(lang, "btn.close")}
                                        icon={X}
                                        onClick={() => dismissToast(toast.id)}
                                    />
                                </>
                            }
                        >
                            {toast.message}
                        </StatusBar>
                    );
                })}
            </div>
        </>
    );
}

import React, { useId, useLayoutEffect, useRef } from "react";
import { X } from "lucide-react";
import { IconButton } from "./Button";
import { cx } from "./cx";

interface DialogProps {
    title: string;
    closeLabel: string;
    onClose: () => void;
    /** Keeps `Esc` and the close button from leaving a running action. */
    busy?: boolean;
    /** Buttons under the content, the main one last. */
    footer?: React.ReactNode;
    size?: "md" | "lg";
    describedBy?: string;
    children: React.ReactNode;
}

/**
 * A modal dialog for as long as it is mounted. The element with `data-autofocus` gets the focus,
 * and the focus goes back to what opened it.
 */
export function Dialog({
    title,
    closeLabel,
    onClose,
    busy = false,
    footer,
    size = "md",
    describedBy,
    children,
}: DialogProps): React.JSX.Element {
    const ref = useRef<HTMLDialogElement | null>(null);
    const titleId = useId();

    // A dialog removed while open does not give the focus back to the button that opened it.
    useLayoutEffect(() => {
        const dialog = ref.current;
        dialog?.showModal();
        dialog?.querySelector<HTMLElement>("[data-autofocus]")?.focus();
        return () => dialog?.close();
    }, []);

    return (
        <dialog
            ref={ref}
            data-ui
            aria-labelledby={titleId}
            aria-describedby={describedBy}
            onCancel={(event) => {
                if (busy) event.preventDefault();
            }}
            onClose={onClose}
            className={cx(
                "m-auto max-h-[90dvh] w-full flex-col rounded-panel border border-line bg-surface p-0 text-fg shadow-2xl open:flex",
                "break-words backdrop:bg-scrim",
                size === "md" ? "max-w-md" : "max-w-2xl"
            )}
        >
            <header className="flex shrink-0 items-center justify-between gap-3 px-6 pt-5 pb-3">
                <h1 id={titleId} className="min-w-0 text-section font-bold">
                    {title}
                </h1>
                <IconButton
                    label={closeLabel}
                    icon={X}
                    disabled={busy}
                    onClick={() => ref.current?.close()}
                />
            </header>
            <div className="min-h-0 flex-1 overflow-y-auto overscroll-contain px-6 pb-5">
                {children}
            </div>
            {footer && (
                <footer className="flex shrink-0 flex-wrap justify-end gap-3 border-t border-line px-6 py-4">
                    {footer}
                </footer>
            )}
        </dialog>
    );
}

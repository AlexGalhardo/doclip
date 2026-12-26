import React, { useId, useState } from "react";
import { failureText } from "../../api";
import { Lang, t } from "../../i18n";
import { Button } from "./Button";
import { Dialog } from "./Dialog";
import { StatusBar } from "./StatusBar";

/**
 * A dialog that submits one form. It stays open while the action runs, closes when it works and
 * says why inside the dialog when it does not.
 */
export function FormDialog({
    lang,
    title,
    submitLabel,
    busyLabel,
    onSubmit,
    onClose,
    children,
}: {
    lang: Lang;
    title: string;
    submitLabel: string;
    busyLabel?: string;
    onSubmit: () => Promise<void>;
    onClose: () => void;
    children: React.ReactNode;
}): React.JSX.Element {
    const formId = useId();
    const [busy, setBusy] = useState(false);
    const [error, setError] = useState<string | null>(null);

    const submit = async (event: React.FormEvent) => {
        event.preventDefault();
        setBusy(true);
        setError(null);
        try {
            await onSubmit();
            onClose();
        } catch (reason) {
            setError(failureText(lang, reason));
        } finally {
            setBusy(false);
        }
    };

    return (
        <Dialog
            title={title}
            closeLabel={t(lang, "btn.close")}
            onClose={onClose}
            busy={busy}
            footer={
                <>
                    <Button variant="quiet" disabled={busy} onClick={onClose}>
                        {t(lang, "btn.cancel")}
                    </Button>
                    <Button type="submit" form={formId} variant="primary" disabled={busy}>
                        {busy && busyLabel ? busyLabel : submitLabel}
                    </Button>
                </>
            }
        >
            <form id={formId} data-ui onSubmit={submit} className="flex flex-col gap-4">
                {error && (
                    <div role="alert">
                        <StatusBar tone="danger">{error}</StatusBar>
                    </div>
                )}
                {children}
            </form>
        </Dialog>
    );
}

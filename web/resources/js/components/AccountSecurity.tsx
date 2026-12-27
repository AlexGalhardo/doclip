import React, { useState } from "react";
import { router } from "@inertiajs/react";
import { Copy } from "lucide-react";
import { Lang, t } from "../i18n";
import { apiJson, failureText, jsonBody } from "../api";
import { evaluatePasswordStrength, pushToast } from "../types";
import { BackupCodeList, PasswordField, PasswordRules } from "./Credentials";
import { copyText } from "./library/text";
import { SettingRow } from "./settings/SettingRow";
import { Button } from "./ui/Button";
import { StatusBar } from "./ui/StatusBar";

/** One request of a form at a time, and why it was refused, to show above the fields. */
function useRequest(lang: Lang) {
    const [busy, setBusy] = useState(false);
    const [error, setError] = useState<string | null>(null);
    const run = async (action: () => Promise<void>) => {
        setBusy(true);
        setError(null);
        try {
            await action();
        } catch (failure) {
            setError(failureText(lang, failure));
        } finally {
            setBusy(false);
        }
    };
    return { busy, error, setError, run };
}

function Refusal({ text }: { text: string | null }): React.JSX.Element | null {
    if (!text) return null;
    return (
        <div role="alert">
            <StatusBar tone="danger">{text}</StatusBar>
        </div>
    );
}

/** Password managers need to know whose password the form changes or confirms. */
function AccountName({ username }: { username: string }): React.JSX.Element {
    return (
        <input
            type="text"
            name="username"
            autoComplete="username"
            value={username}
            readOnly
            hidden
        />
    );
}

function PasswordRow({ lang, username }: { lang: Lang; username: string }): React.JSX.Element {
    const [open, setOpen] = useState(false);
    const [current, setCurrent] = useState("");
    const [next, setNext] = useState("");
    const { busy, error, setError, run } = useRequest(lang);

    const close = () => {
        setOpen(false);
        setCurrent("");
        setNext("");
        setError(null);
    };

    const submit = (event: React.FormEvent) => {
        event.preventDefault();
        void run(async () => {
            await apiJson(
                "/api/v1/auth/password",
                jsonBody("POST", { current_password: current, new_password: next })
            );
            close();
            pushToast("success", t(lang, "cfg.password_changed"));
            // Takes the notice about the default password away.
            router.reload({ only: ["auth"] });
        });
    };

    return (
        <>
            <SettingRow title={t(lang, "login.password")} hint={t(lang, "cfg.password_hint")}>
                {!open && (
                    <Button onClick={() => setOpen(true)}>{t(lang, "cfg.password_change")}</Button>
                )}
            </SettingRow>
            {open && (
                <form
                    aria-label={t(lang, "cfg.password_save")}
                    onSubmit={submit}
                    className="flex max-w-sm flex-col gap-3 pb-4"
                >
                    <AccountName username={username} />
                    <Refusal text={error} />
                    <PasswordField
                        lang={lang}
                        label={t(lang, "cfg.current_password")}
                        name="current-password"
                        autoComplete="current-password"
                        autoFocus
                        value={current}
                        onChange={setCurrent}
                    />
                    <PasswordField
                        lang={lang}
                        label={t(lang, "auth.new_password")}
                        name="new-password"
                        autoComplete="new-password"
                        value={next}
                        onChange={setNext}
                    />
                    <PasswordRules lang={lang} password={next} />
                    <div className="flex flex-wrap gap-2">
                        <Button
                            type="submit"
                            variant="primary"
                            disabled={busy || !evaluatePasswordStrength(next).allValid}
                        >
                            {t(lang, "cfg.password_save")}
                        </Button>
                        <Button disabled={busy} onClick={close}>
                            {t(lang, "btn.cancel")}
                        </Button>
                    </div>
                </form>
            )}
        </>
    );
}

function BackupCodesRow({ lang, username }: { lang: Lang; username: string }): React.JSX.Element {
    const [open, setOpen] = useState(false);
    const [password, setPassword] = useState("");
    /** Shown once: nothing can ask the server for them again. */
    const [codes, setCodes] = useState<string[]>([]);
    const { busy, error, setError, run } = useRequest(lang);

    const close = () => {
        setOpen(false);
        setPassword("");
        setCodes([]);
        setError(null);
    };

    const submit = (event: React.FormEvent) => {
        event.preventDefault();
        void run(async () => {
            const data = await apiJson<{ backup_codes: string[] }>(
                "/api/v1/auth/backup-codes/regenerate",
                jsonBody("POST", { password })
            );
            setPassword("");
            setCodes(data.backup_codes);
        });
    };

    return (
        <>
            <SettingRow title={t(lang, "cfg.codes_title")} hint={t(lang, "cfg.codes_hint")}>
                {!open && (
                    <Button onClick={() => setOpen(true)}>{t(lang, "cfg.codes_new")}</Button>
                )}
            </SettingRow>
            {open && codes.length === 0 && (
                <form
                    aria-label={t(lang, "cfg.codes_new")}
                    onSubmit={submit}
                    className="flex max-w-sm flex-col gap-3 pb-4"
                >
                    <AccountName username={username} />
                    <StatusBar tone="warn">{t(lang, "cfg.codes_warning")}</StatusBar>
                    <Refusal text={error} />
                    <PasswordField
                        lang={lang}
                        label={t(lang, "cfg.current_password")}
                        name="current-password"
                        autoComplete="current-password"
                        autoFocus
                        value={password}
                        onChange={setPassword}
                    />
                    <div className="flex flex-wrap gap-2">
                        <Button type="submit" variant="primary" disabled={busy}>
                            {t(lang, "cfg.codes_confirm")}
                        </Button>
                        <Button disabled={busy} onClick={close}>
                            {t(lang, "btn.cancel")}
                        </Button>
                    </div>
                </form>
            )}
            {codes.length > 0 && (
                <div className="flex max-w-sm flex-col gap-3 pb-4">
                    <div role="status">
                        <StatusBar tone="warn">{t(lang, "cfg.codes_once")}</StatusBar>
                    </div>
                    <BackupCodeList codes={codes} />
                    <div className="flex flex-wrap gap-2">
                        <Button
                            icon={Copy}
                            onClick={() =>
                                void copyText(
                                    lang,
                                    `DoClip (${username}):\n${codes.join("\n")}`,
                                    t(lang, "msg.codes_copied")
                                )
                            }
                        >
                            {t(lang, "auth.copy_codes")}
                        </Button>
                        <Button variant="primary" onClick={close}>
                            {t(lang, "cfg.codes_saved")}
                        </Button>
                    </div>
                </div>
            )}
        </>
    );
}

/** The rows of Settings that change how the signed-in account gets in. */
export function AccountSecurityRows({
    lang,
    username,
}: {
    lang: Lang;
    username: string;
}): React.JSX.Element {
    return (
        <>
            <PasswordRow lang={lang} username={username} />
            <BackupCodesRow lang={lang} username={username} />
        </>
    );
}

import React, { useEffect, useState } from "react";
import { Copy } from "lucide-react";
import { Lang, t } from "../i18n";
import { apiJson, jsonBody, showError } from "../api";
import { pushToast } from "../types";
import { copyText } from "./library/text";
import { SettingRow } from "./settings/SettingRow";
import { Button, IconButton } from "./ui/Button";
import { Field } from "./ui/Field";

interface TotpSetupBundle {
    secret_base32: string;
    formatted_secret: string;
    otpauth_uri: string;
    qr_svg: string;
}

/** The two-step sign-in row of Settings, with the forms that turn it on and off. */
export function TwoFactorCard({ lang }: { lang: Lang }): React.JSX.Element {
    /** `null` until the server answers. */
    const [enabled, setEnabled] = useState<boolean | null>(null);
    const [setup, setSetup] = useState<TotpSetupBundle | null>(null);
    const [turningOff, setTurningOff] = useState(false);
    const [verifyCode, setVerifyCode] = useState("");
    const [password, setPassword] = useState("");
    const [busy, setBusy] = useState(false);

    useEffect(() => {
        apiJson<{ enabled: boolean }>("/api/v1/auth/2fa")
            .then((data) => setEnabled(data.enabled))
            .catch((error: unknown) => showError(lang, error));
    }, [lang]);

    const run = async (action: () => Promise<void>) => {
        setBusy(true);
        try {
            await action();
        } catch (error) {
            showError(lang, error);
        } finally {
            setBusy(false);
        }
    };

    const close = () => {
        setSetup(null);
        setTurningOff(false);
        setVerifyCode("");
        setPassword("");
    };

    const startSetup = () =>
        run(async () => {
            const data = await apiJson<TotpSetupBundle>("/api/v1/auth/2fa/setup", {
                method: "POST",
            });
            close();
            setSetup(data);
        });

    const confirmEnable = (event: React.FormEvent) => {
        event.preventDefault();
        void run(async () => {
            await apiJson(
                "/api/v1/auth/2fa/enable",
                jsonBody("POST", { password, code: verifyCode.trim() })
            );
            setEnabled(true);
            close();
            pushToast("success", t(lang, "cfg.2fa_enabled"));
        });
    };

    const confirmDisable = (event: React.FormEvent) => {
        event.preventDefault();
        void run(async () => {
            await apiJson("/api/v1/auth/2fa/disable", jsonBody("POST", { credential: password }));
            setEnabled(false);
            close();
            pushToast("success", t(lang, "cfg.2fa_disabled"));
        });
    };

    const open = setup !== null || turningOff;

    return (
        <>
            <SettingRow
                title={t(lang, "cfg.2fa_title")}
                hint={
                    enabled === null ? "…" : t(lang, enabled ? "cfg.2fa_on_hint" : "cfg.2fa_off_hint")
                }
            >
                {enabled !== null && !open && (
                    <Button
                        disabled={busy}
                        onClick={() => (enabled ? setTurningOff(true) : void startSetup())}
                    >
                        {t(lang, enabled ? "cfg.2fa_disable_btn" : "cfg.2fa_setup_btn")}
                    </Button>
                )}
            </SettingRow>

            {setup && (
                <div className="flex flex-wrap items-start gap-5 pb-4">
                    <div
                        className="size-44 shrink-0 overflow-hidden rounded-control bg-[#fff] p-2"
                        // Offline SVG generated directly by our Rust `shared/auth.rs` QR encoder
                        dangerouslySetInnerHTML={{ __html: setup.qr_svg }}
                    />
                    <form data-ui onSubmit={confirmEnable} className="flex min-w-60 flex-1 flex-col gap-3">
                        <div>
                            <p className="text-label font-semibold text-muted">
                                {t(lang, "cfg.2fa_manual_key")}
                            </p>
                            <div className="flex items-center gap-2">
                                <code className="min-w-0 flex-1 text-support font-semibold break-all">
                                    {setup.formatted_secret}
                                </code>
                                <IconButton
                                    size="sm"
                                    icon={Copy}
                                    label={t(lang, "cfg.2fa_copy_key")}
                                    onClick={() =>
                                        void copyText(
                                            lang,
                                            setup.secret_base32,
                                            t(lang, "msg.key_copied")
                                        )
                                    }
                                />
                            </div>
                        </div>
                        <Field
                            type="password"
                            label={t(lang, "login.password")}
                            autoComplete="current-password"
                            required
                            value={password}
                            onChange={(e) => setPassword(e.target.value)}
                        />
                        <Field
                            label={t(lang, "auth.2fa_code_label")}
                            placeholder="123456"
                            inputMode="numeric"
                            autoComplete="one-time-code"
                            required
                            value={verifyCode}
                            onChange={(e) => setVerifyCode(e.target.value)}
                        />
                        <div className="flex gap-2">
                            <Button type="submit" variant="primary" disabled={busy}>
                                {t(lang, "cfg.2fa_confirm_btn")}
                            </Button>
                            <Button onClick={close}>{t(lang, "btn.cancel")}</Button>
                        </div>
                    </form>
                </div>
            )}

            {turningOff && (
                <form data-ui onSubmit={confirmDisable} className="flex flex-wrap items-end gap-2 pb-4">
                    <Field
                        type="password"
                        label={t(lang, "cfg.2fa_disable_hint")}
                        required
                        autoFocus
                        value={password}
                        onChange={(e) => setPassword(e.target.value)}
                        className="min-w-52 flex-1"
                    />
                    <Button type="submit" variant="danger" disabled={busy}>
                        {t(lang, "cfg.2fa_disable_btn")}
                    </Button>
                    <Button onClick={close}>{t(lang, "btn.cancel")}</Button>
                </form>
            )}
        </>
    );
}

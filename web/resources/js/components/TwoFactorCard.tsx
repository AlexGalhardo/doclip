import React, { useEffect, useState } from "react";
import { Copy, ShieldCheck, ShieldOff } from "lucide-react";
import { Lang, t } from "../i18n";
import { pushToast } from "../types";
import { apiFetch } from "../api";

interface TotpSetupBundle {
    secret_base32: string;
    formatted_secret: string;
    otpauth_uri: string;
    qr_svg: string;
}

export function TwoFactorCard({ lang }: { lang: Lang }) {
    const [enabled, setEnabled] = useState(false);
    const [accountUsername, setAccountUsername] = useState("");
    const [loading, setLoading] = useState(true);
    const [setup, setSetup] = useState<TotpSetupBundle | null>(null);
    const [verifyCode, setVerifyCode] = useState("");
    const [password, setPassword] = useState("");
    const [disableCredential, setDisableCredential] = useState("");
    const [busy, setBusy] = useState(false);

    useEffect(() => {
        apiFetch("/api/v1/auth/2fa")
            .then((r) => (r.ok ? r.json() : null))
            .then((data) => {
                if (data && typeof data.enabled === "boolean") {
                    setEnabled(data.enabled);
                }
                if (data && typeof data.username === "string") {
                    setAccountUsername(data.username);
                }
            })
            .catch(() => {})
            .finally(() => setLoading(false));
    }, []);

    const startSetup = async () => {
        setBusy(true);
        try {
            const resp = await apiFetch("/api/v1/auth/2fa/setup", { method: "POST" });
            const data = await resp.json();
            if (!resp.ok) {
                pushToast("error", data.error || "Failed to start 2FA setup.");
                return;
            }
            setSetup(data);
            setVerifyCode("");
            setPassword("");
        } catch {
            pushToast("error", "Network error starting 2FA setup.");
        } finally {
            setBusy(false);
        }
    };

    const confirmEnable = async (e: React.FormEvent) => {
        e.preventDefault();
        if (!setup) return;
        setBusy(true);
        try {
            const resp = await apiFetch("/api/v1/auth/2fa/enable", {
                method: "POST",
                headers: { "Content-Type": "application/json" },
                body: JSON.stringify({ password, code: verifyCode.trim() }),
            });
            const data = await resp.json();
            if (!resp.ok) {
                pushToast("error", data.error || t(lang, "auth.2fa_invalid"));
                return;
            }
            setEnabled(true);
            setSetup(null);
            setVerifyCode("");
            setPassword("");
            pushToast("success", t(lang, "cfg.2fa_enabled"));
        } catch {
            pushToast("error", "Network error enabling 2FA.");
        } finally {
            setBusy(false);
        }
    };

    const confirmDisable = async (e: React.FormEvent) => {
        e.preventDefault();
        setBusy(true);
        try {
            const resp = await apiFetch("/api/v1/auth/2fa/disable", {
                method: "POST",
                headers: { "Content-Type": "application/json" },
                body: JSON.stringify({ credential: disableCredential }),
            });
            const data = await resp.json();
            if (!resp.ok) {
                pushToast("error", data.error || "Could not disable 2FA.");
                return;
            }
            setEnabled(false);
            setDisableCredential("");
            pushToast("success", t(lang, "cfg.2fa_disabled"));
        } catch {
            pushToast("error", "Network error disabling 2FA.");
        } finally {
            setBusy(false);
        }
    };

    const copyKey = async () => {
        if (!setup) return;
        try {
            await navigator.clipboard.writeText(setup.secret_base32);
            pushToast("success", "2FA setup key copied.");
        } catch {
            pushToast("warning", "Clipboard unavailable.");
        }
    };

    return (
        <section className="rounded-2xl border border-slate-800 bg-slate-900/70 p-6">
            <div className="flex flex-wrap items-center justify-between gap-3">
                <div>
                    <h2 className="text-base font-bold text-white">
                        {t(lang, "cfg.2fa_title")}
                    </h2>
                    <p className="text-xs text-slate-400">
                        {accountUsername ? `@${accountUsername} · ` : ""}
                        {t(lang, "cfg.2fa_desc")}
                    </p>
                </div>

                <div className="flex items-center gap-2">
                    <span
                        className={`inline-flex items-center gap-1.5 rounded-full px-3 py-1 text-xs font-semibold ${
                            enabled
                                ? "bg-emerald-500/15 text-emerald-400"
                                : "bg-slate-800 text-slate-300"
                        }`}
                    >
                        {enabled ? (
                            <ShieldCheck className="h-3.5 w-3.5" />
                        ) : (
                            <ShieldOff className="h-3.5 w-3.5" />
                        )}
                        {loading
                            ? "..."
                            : enabled
                              ? t(lang, "cfg.2fa_enabled")
                              : t(lang, "cfg.2fa_disabled")}
                    </span>

                    {!loading && !enabled && !setup && (
                        <button
                            type="button"
                            disabled={busy}
                            onClick={startSetup}
                            className="rounded-xl bg-emerald-600 px-3.5 py-2 text-xs font-semibold text-white transition hover:bg-emerald-500 disabled:opacity-60"
                        >
                            {t(lang, "cfg.2fa_setup_btn")}
                        </button>
                    )}
                </div>
            </div>

            {setup && (
                <div className="mt-4 flex flex-wrap items-start gap-5 border-t border-slate-800 pt-4">
                    <div
                        className="h-44 w-44 shrink-0 overflow-hidden rounded-xl border border-slate-700 bg-white p-2"
                        // Offline SVG generated directly by our Rust `shared/auth.rs` QR encoder
                        dangerouslySetInnerHTML={{ __html: setup.qr_svg }}
                    />
                    <div className="min-w-[260px] flex-1 space-y-3">
                        <div>
                            <div className="mb-1 text-xs font-semibold text-slate-400">
                                {t(lang, "cfg.2fa_manual_key")}
                            </div>
                            <div className="flex items-center gap-2">
                                <code className="flex-1 rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-xs font-bold tracking-wider text-slate-100">
                                    {setup.formatted_secret}
                                </code>
                                <button
                                    type="button"
                                    onClick={copyKey}
                                    className="inline-flex items-center gap-1.5 rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-xs font-medium text-slate-200 hover:bg-slate-800"
                                >
                                    <Copy className="h-3.5 w-3.5" />
                                    Copy
                                </button>
                            </div>
                        </div>

                        <form onSubmit={confirmEnable} className="space-y-2">
                            <label className="block text-xs font-semibold text-slate-400">
                                {t(lang, "login.password")}
                                <input
                                    type="password"
                                    name="password"
                                    value={password}
                                    onChange={(e) => setPassword(e.target.value)}
                                    autoComplete="current-password"
                                    required
                                    className="mt-1 block w-64 rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white outline-none focus:border-emerald-500"
                                />
                            </label>
                            <label className="block text-xs font-semibold text-slate-400">
                                {t(lang, "auth.2fa_code_label")}
                            </label>
                            <div className="flex flex-wrap items-center gap-2">
                                <input
                                    type="text"
                                    value={verifyCode}
                                    onChange={(e) => setVerifyCode(e.target.value)}
                                    placeholder="123456"
                                    inputMode="numeric"
                                    required
                                    className="w-40 rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white outline-none focus:border-emerald-500"
                                />
                                <button
                                    type="submit"
                                    disabled={busy}
                                    className="rounded-lg bg-emerald-600 px-3.5 py-2 text-xs font-semibold text-white hover:bg-emerald-500 disabled:opacity-60"
                                >
                                    {t(lang, "cfg.2fa_confirm_btn")}
                                </button>
                                <button
                                    type="button"
                                    onClick={() => setSetup(null)}
                                    className="rounded-lg border border-slate-700 px-3 py-2 text-xs text-slate-300 hover:bg-slate-800"
                                >
                                    {t(lang, "btn.cancel")}
                                </button>
                            </div>
                        </form>
                    </div>
                </div>
            )}

            {enabled && (
                <form
                    onSubmit={confirmDisable}
                    className="mt-4 flex flex-wrap items-center gap-2 border-t border-slate-800 pt-4"
                >
                    <input
                        type="password"
                        value={disableCredential}
                        onChange={(e) => setDisableCredential(e.target.value)}
                        placeholder={t(lang, "cfg.2fa_disable_hint")}
                        required
                        className="w-64 rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-white outline-none focus:border-rose-500"
                    />
                    <button
                        type="submit"
                        disabled={busy}
                        className="rounded-lg border border-rose-500/40 bg-rose-500/10 px-3.5 py-2 text-xs font-semibold text-rose-400 hover:bg-rose-500/20 disabled:opacity-60"
                    >
                        {t(lang, "cfg.2fa_disable_btn")}
                    </button>
                </form>
            )}
        </section>
    );
}

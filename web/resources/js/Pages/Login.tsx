import React, { useEffect, useState } from "react";
import { router, usePage } from "@inertiajs/react";
import {
    Lock,
    User,
    LogIn,
    Sun,
    Moon,
    UserPlus,
    KeyRound,
    CheckCircle2,
    Circle,
    Copy,
    ArrowRight,
    ShieldCheck,
} from "lucide-react";
import {
    SharedProps,
    USERNAME_MAX_LEN,
    USERNAME_MIN_LEN,
    evaluatePasswordStrength,
    sanitizeUsernameInput,
    setSessionDeleteEnabled,
} from "../types";
import { normalizeLang, t } from "../i18n";
import { useAccent } from "../accent";
import { apiFetch } from "../api";

interface LoginProps {
    error?: string;
    first_setup?: boolean;
    two_factor_required?: boolean;
    pending_username?: string;
}

type AuthMode = "login" | "totp" | "register" | "backup_codes" | "recover";

/** Only the username: the password is the browser password manager's job. */
const REMEMBERED_USERNAME_KEY = "doclip.remembered_username";

function rememberedUsername(): string | null {
    try {
        return window.localStorage.getItem(REMEMBERED_USERNAME_KEY);
    } catch {
        return null;
    }
}

function rememberUsername(username: string | null): void {
    try {
        if (username) window.localStorage.setItem(REMEMBERED_USERNAME_KEY, username);
        else window.localStorage.removeItem(REMEMBERED_USERNAME_KEY);
    } catch {
        // Storage blocked: the field just starts empty next time.
    }
}

export default function Login({
    error: serverError,
    first_setup,
    two_factor_required,
}: LoginProps) {
    const { props } = usePage<{ [key: string]: unknown }>();
    const shared = props as unknown as SharedProps;
    const lang = normalizeLang(shared.prefs?.lang);
    // Nobody is signed in here, so the toggle changes this page only and saves nothing.
    const [themeChoice, setThemeChoice] = useState<"dark" | "light" | null>(null);
    const dark = (themeChoice ?? shared.prefs?.theme ?? "dark") !== "light";
    useAccent(shared);

    const [mode, setMode] = useState<AuthMode>(
        two_factor_required ? "totp" : first_setup ? "register" : "login"
    );
    const [username, setUsername] = useState(() => rememberedUsername() ?? "");
    const [password, setPassword] = useState("");
    const [remember, setRemember] = useState(() => rememberedUsername() !== null);
    const [totpCode, setTotpCode] = useState("");
    const [backupCode, setBackupCode] = useState("");
    const [generatedCodes, setGeneratedCodes] = useState<string[]>([]);
    const [createdUsername, setCreatedUsername] = useState("");
    const [copiedCodes, setCopiedCodes] = useState(false);
    const [localError, setLocalError] = useState<string | null>(null);
    const [submitting, setSubmitting] = useState(false);

    // Also reached without a logout, when the server session expired.
    useEffect(() => setSessionDeleteEnabled(false), []);

    useEffect(() => {
        if (two_factor_required) {
            setMode("totp");
            setTotpCode("");
        }
    }, [two_factor_required]);

    const appVersion = shared.app_version ?? "0.16.0";
    const error = localError ?? serverError ?? null;
    const pwChecks = evaluatePasswordStrength(password);
    const usernameValid =
        username.length >= USERNAME_MIN_LEN && username.length <= USERNAME_MAX_LEN;

    useEffect(() => {
        if (!dark) {
            document.documentElement.classList.remove("dark");
        } else {
            document.documentElement.classList.add("dark");
        }
    }, [dark]);

    const toggleTheme = () => setThemeChoice(dark ? "light" : "dark");

    const switchMode = (next: AuthMode) => {
        setMode(next);
        setLocalError(null);
        setTotpCode("");
        setBackupCode("");
        if (next === "register" || next === "recover") {
            setPassword("");
            if (!remember) setUsername("");
        } else if (next === "login" && !remember) {
            setPassword("");
        }
    };

    const handleLoginSubmit = (e: React.FormEvent) => {
        e.preventDefault();
        setLocalError(null);
        setSubmitting(true);
        const cleanUser = sanitizeUsernameInput(username);
        rememberUsername(remember ? cleanUser : null);
        router.post(
            "/login",
            { username: cleanUser, password },
            {
                onFinish: () => setSubmitting(false),
            }
        );
    };

    const handleTotpSubmit = (e: React.FormEvent) => {
        e.preventDefault();
        setLocalError(null);
        setSubmitting(true);
        router.post(
            "/login/2fa",
            { code: totpCode.trim() },
            {
                onFinish: () => setSubmitting(false),
            }
        );
    };

    const handleRegisterSubmit = async (e: React.FormEvent) => {
        e.preventDefault();
        setLocalError(null);
        const cleanUser = sanitizeUsernameInput(username);
        if (cleanUser.length < USERNAME_MIN_LEN || cleanUser.length > USERNAME_MAX_LEN) {
            setLocalError(
                lang === "pt"
                    ? "O nome de usuário deve ter entre 4 e 16 caracteres minúsculos."
                    : lang === "es"
                      ? "El usuario debe tener entre 4 y 16 caracteres en minúsculas."
                      : "Username must be 4 to 16 lowercase characters."
            );
            return;
        }
        if (!pwChecks.allValid) {
            setLocalError(
                lang === "pt"
                    ? "Preencha todos os requisitos da senha forte abaixo."
                    : lang === "es"
                      ? "Completa todos los requisitos de contraseña fuerte abajo."
                      : "Complete all strong password requirements below."
            );
            return;
        }

        setSubmitting(true);
        try {
            const resp = await apiFetch("/register", {
                method: "POST",
                headers: { "Content-Type": "application/json" },
                body: JSON.stringify({ username: cleanUser, password }),
            });
            const data = await resp.json();
            if (!resp.ok) {
                setLocalError(data.error || "Failed to create account.");
                return;
            }
            setCreatedUsername(data.session?.username ?? cleanUser);
            setGeneratedCodes(Array.isArray(data.backup_codes) ? data.backup_codes : []);
            setCopiedCodes(false);
            setMode("backup_codes");
        } catch {
            setLocalError("Network error while creating account.");
        } finally {
            setSubmitting(false);
        }
    };

    const handleRecoverSubmit = async (e: React.FormEvent) => {
        e.preventDefault();
        setLocalError(null);
        if (!pwChecks.allValid) {
            setLocalError(
                lang === "pt"
                    ? "A nova senha precisa atender todos os requisitos abaixo."
                    : lang === "es"
                      ? "La nueva contraseña debe cumplir todos los requisitos."
                      : "The new password must meet all requirements below."
            );
            return;
        }
        setSubmitting(true);
        try {
            const resp = await apiFetch("/recover-password", {
                method: "POST",
                headers: { "Content-Type": "application/json" },
                body: JSON.stringify({
                    username: sanitizeUsernameInput(username),
                    backup_code: backupCode.trim().toUpperCase(),
                    new_password: password,
                }),
            });
            const data = await resp.json();
            if (!resp.ok) {
                setLocalError(data.error || "Invalid backup code.");
                return;
            }
            router.visit("/biblioteca");
        } catch {
            setLocalError("Network error while recovering password.");
        } finally {
            setSubmitting(false);
        }
    };

    const copyAllBackupCodes = async () => {
        if (generatedCodes.length === 0) return;
        const text = `DoClip Backup Codes (@${createdUsername}):\n${generatedCodes.join("\n")}`;
        try {
            await navigator.clipboard.writeText(text);
            setCopiedCodes(true);
        } catch {
            setCopiedCodes(false);
        }
    };

    const inputClass = dark
        ? "w-full rounded-xl border border-slate-700 bg-slate-900 py-2.5 pr-4 pl-10 text-sm text-slate-100 outline-none transition focus:border-indigo-500"
        : "w-full rounded-xl border border-slate-300 bg-white py-2.5 pr-4 pl-10 text-sm text-slate-900 outline-none transition focus:border-indigo-500";

    const checklistRows = [
        {
            ok: pwChecks.minLen,
            label:
                lang === "pt"
                    ? "Mínimo de 8 caracteres"
                    : lang === "es"
                      ? "Mínimo 8 caracteres"
                      : "At least 8 characters",
        },
        {
            ok: pwChecks.hasUpper,
            label:
                lang === "pt"
                    ? "1 letra maiúscula (A-Z)"
                    : lang === "es"
                      ? "1 letra mayúscula (A-Z)"
                      : "1 uppercase letter (A-Z)",
        },
        {
            ok: pwChecks.hasLower,
            label:
                lang === "pt"
                    ? "1 letra minúscula (a-z)"
                    : lang === "es"
                      ? "1 letra minúscula (a-z)"
                      : "1 lowercase letter (a-z)",
        },
        {
            ok: pwChecks.hasDigit,
            label:
                lang === "pt"
                    ? "1 número (0-9)"
                    : lang === "es"
                      ? "1 número (0-9)"
                      : "1 number (0-9)",
        },
        {
            ok: pwChecks.hasSpecial,
            label:
                lang === "pt"
                    ? "1 caractere especial (!@#$%...)"
                    : lang === "es"
                      ? "1 carácter especial (!@#$%...)"
                      : "1 special character (!@#$%...)",
        },
    ];

    return (
        <div
            className={`flex min-h-screen flex-col items-center justify-between px-4 py-6 ${
                dark ? "bg-slate-950 text-slate-100" : "bg-slate-50 text-slate-900"
            }`}
        >
            <div />

            <div className="w-full max-w-[300px]">
                <div className="flex flex-col items-center text-center">
                    <img
                        src="/logo.png"
                        alt="DoClip"
                        className="mb-2.5 h-14 w-14 rounded-md object-contain"
                    />
                    <h1 className="text-xl font-bold tracking-tight">
                        {mode === "login"
                            ? "Login"
                            : mode === "totp"
                              ? t(lang, "auth.2fa_title")
                              : mode === "register"
                                ? "Create Account"
                                : mode === "backup_codes"
                                  ? "Backup Codes"
                                  : "Recover Account"}
                    </h1>
                </div>

                {error && (
                    <div className="mt-4 rounded-xl border border-rose-500/40 bg-rose-500/10 px-3 py-2 text-center text-xs font-medium text-rose-400">
                        {error}
                    </div>
                )}

                {mode === "totp" && (
                    <form onSubmit={handleTotpSubmit} className="mt-6 space-y-4">
                        <p className="text-center text-xs text-slate-400">
                            {t(lang, "auth.2fa_prompt")}
                        </p>
                        <div>
                            <label className="mb-1.5 block text-xs font-semibold">
                                {t(lang, "auth.2fa_code_label")}
                            </label>
                            <div className="relative">
                                <ShieldCheck className="pointer-events-none absolute top-1/2 left-3.5 h-4 w-4 -translate-y-1/2 opacity-60" />
                                <input
                                    type="text"
                                    value={totpCode}
                                    onChange={(e) => setTotpCode(e.target.value)}
                                    placeholder="123456"
                                    autoComplete="one-time-code"
                                    inputMode="numeric"
                                    required
                                    className={inputClass}
                                />
                            </div>
                        </div>

                        <button
                            type="submit"
                            disabled={submitting}
                            className="flex w-full items-center justify-center gap-2 rounded-xl bg-indigo-600 px-4 py-2.5 text-sm font-semibold text-white transition hover:bg-indigo-500 disabled:opacity-60"
                        >
                            <ShieldCheck className="h-4 w-4" />
                            {submitting ? "..." : t(lang, "auth.2fa_verify")}
                        </button>

                        <div className="flex items-center justify-center pt-1 text-xs text-slate-400">
                            <button
                                type="button"
                                onClick={() => switchMode("login")}
                                className="font-medium underline-offset-4 transition hover:text-indigo-400 hover:underline"
                            >
                                {t(lang, "auth.2fa_back")}
                            </button>
                        </div>
                    </form>
                )}

                {mode === "login" && (
                    <form onSubmit={handleLoginSubmit} className="mt-6 space-y-4">
                        <div>
                            <label className="mb-1.5 block text-xs font-semibold">
                                {t(lang, "login.username")}
                            </label>
                            <div className="relative">
                                <User className="pointer-events-none absolute top-1/2 left-3.5 h-4 w-4 -translate-y-1/2 opacity-60" />
                                <input
                                    type="text"
                                    name="username"
                                    value={username}
                                    onChange={(e) =>
                                        setUsername(sanitizeUsernameInput(e.target.value))
                                    }
                                    placeholder="username (4-16 lowercase)"
                                    autoComplete="username"
                                    maxLength={USERNAME_MAX_LEN}
                                    required
                                    className={inputClass}
                                />
                            </div>
                        </div>

                        <div>
                            <label className="mb-1.5 block text-xs font-semibold">
                                {t(lang, "login.password")}
                            </label>
                            <div className="relative">
                                <Lock className="pointer-events-none absolute top-1/2 left-3.5 h-4 w-4 -translate-y-1/2 opacity-60" />
                                <input
                                    type="password"
                                    name="password"
                                    value={password}
                                    onChange={(e) => setPassword(e.target.value)}
                                    autoComplete="current-password"
                                    required
                                    className={inputClass}
                                />
                            </div>
                        </div>

                        <label className="flex cursor-pointer items-center gap-2 text-xs text-slate-400 select-none">
                            <input
                                type="checkbox"
                                checked={remember}
                                onChange={(e) => setRemember(e.target.checked)}
                                className="h-4 w-4 rounded border-slate-600 accent-emerald-500"
                            />
                            <span>{t(lang, "login.remember")}</span>
                        </label>

                        <button
                            type="submit"
                            disabled={submitting}
                            className="flex w-full items-center justify-center gap-2 rounded-xl bg-indigo-600 px-4 py-2.5 text-sm font-semibold text-white transition hover:bg-indigo-500 disabled:opacity-60"
                        >
                            <LogIn className="h-4 w-4" />
                            {submitting ? "..." : "Login"}
                        </button>

                        <div className="flex items-center justify-center gap-3 pt-1 text-xs text-slate-400">
                            <button
                                type="button"
                                onClick={() => switchMode("register")}
                                className="font-medium underline-offset-4 transition hover:text-indigo-400 hover:underline"
                            >
                                Create Account
                            </button>
                            <span>·</span>
                            <button
                                type="button"
                                onClick={() => switchMode("recover")}
                                className="font-medium underline-offset-4 transition hover:text-indigo-400 hover:underline"
                            >
                                Recover Account
                            </button>
                        </div>
                    </form>
                )}

                {mode === "register" && (
                    <form onSubmit={handleRegisterSubmit} className="mt-6 space-y-4">
                        <div>
                            <div className="mb-1.5 flex items-center justify-between text-xs">
                                <label className="font-semibold">
                                    {t(lang, "login.username")}
                                </label>
                                <span
                                    className={
                                        usernameValid
                                            ? "font-semibold text-emerald-400"
                                            : "text-slate-400"
                                    }
                                >
                                    {username.length}/{USERNAME_MAX_LEN} (min {USERNAME_MIN_LEN},
                                    a-z)
                                </span>
                            </div>
                            <div className="relative">
                                <User className="pointer-events-none absolute top-1/2 left-3.5 h-4 w-4 -translate-y-1/2 opacity-60" />
                                <input
                                    type="text"
                                    value={username}
                                    onChange={(e) =>
                                        setUsername(sanitizeUsernameInput(e.target.value))
                                    }
                                    placeholder="lowercase (4-16)"
                                    autoComplete="username"
                                    minLength={USERNAME_MIN_LEN}
                                    maxLength={USERNAME_MAX_LEN}
                                    required
                                    className={inputClass}
                                />
                            </div>
                        </div>

                        <div>
                            <label className="mb-1.5 block text-xs font-semibold">
                                {t(lang, "login.password")}
                            </label>
                            <div className="relative">
                                <Lock className="pointer-events-none absolute top-1/2 left-3.5 h-4 w-4 -translate-y-1/2 opacity-60" />
                                <input
                                    type="password"
                                    value={password}
                                    onChange={(e) => setPassword(e.target.value)}
                                    autoComplete="new-password"
                                    required
                                    className={inputClass}
                                />
                            </div>

                            <div
                                className={`mt-2.5 space-y-1 rounded-xl border p-3 text-xs ${
                                    dark
                                        ? "border-slate-800 bg-slate-900/70"
                                        : "border-slate-200 bg-white"
                                }`}
                            >
                                {checklistRows.map((row) => (
                                    <div
                                        key={row.label}
                                        className={`flex items-center gap-2 ${
                                            row.ok
                                                ? "font-medium text-emerald-400"
                                                : "text-slate-400"
                                        }`}
                                    >
                                        {row.ok ? (
                                            <CheckCircle2 className="h-3.5 w-3.5 shrink-0 text-emerald-400" />
                                        ) : (
                                            <Circle className="h-3.5 w-3.5 shrink-0 text-slate-500" />
                                        )}
                                        <span>{row.label}</span>
                                    </div>
                                ))}
                            </div>
                        </div>

                        <button
                            type="submit"
                            disabled={submitting || !usernameValid || !pwChecks.allValid}
                            className="flex w-full items-center justify-center gap-2 rounded-xl bg-indigo-600 px-4 py-2.5 text-sm font-semibold text-white transition hover:bg-indigo-500 disabled:cursor-not-allowed disabled:opacity-50"
                        >
                            <UserPlus className="h-4 w-4" />
                            {submitting ? "..." : "Create Account"}
                        </button>

                        <div className="flex items-center justify-center gap-3 pt-1 text-xs text-slate-400">
                            <button
                                type="button"
                                onClick={() => switchMode("login")}
                                className="font-medium underline-offset-4 transition hover:text-indigo-400 hover:underline"
                            >
                                Login
                            </button>
                            <span>·</span>
                            <button
                                type="button"
                                onClick={() => switchMode("recover")}
                                className="font-medium underline-offset-4 transition hover:text-indigo-400 hover:underline"
                            >
                                Recover Account
                            </button>
                        </div>
                    </form>
                )}

                {mode === "backup_codes" && (
                    <div
                        className={`mt-6 space-y-4 rounded-2xl border p-5 ${
                            dark
                                ? "border-emerald-500/40 bg-slate-900/80"
                                : "border-emerald-500/40 bg-white"
                        }`}
                    >
                        <div className="flex items-center gap-2 text-emerald-400">
                            <ShieldCheck className="h-5 w-5 shrink-0" />
                            <h2 className="text-sm font-bold">
                                {t(lang, "auth.backup_codes_title")}
                            </h2>
                        </div>
                        <p className="text-xs leading-relaxed text-slate-400">
                            {t(lang, "auth.backup_codes_hint")}
                        </p>
                        <div className="grid grid-cols-1 gap-2">
                            {generatedCodes.map((code, idx) => (
                                <div
                                    key={code}
                                    className={`flex items-center justify-between rounded-xl border px-3 py-2 font-mono text-sm font-bold tracking-wider ${
                                        dark
                                            ? "border-slate-700 bg-slate-950 text-emerald-300"
                                            : "border-slate-200 bg-slate-50 text-emerald-700"
                                    }`}
                                >
                                    <span className="text-[11px] font-normal text-slate-500">
                                        #{idx + 1}
                                    </span>
                                    <span>{code}</span>
                                </div>
                            ))}
                        </div>
                        <div className="flex flex-col gap-2 pt-1">
                            <button
                                type="button"
                                onClick={copyAllBackupCodes}
                                className={`flex w-full items-center justify-center gap-2 rounded-xl border px-4 py-2 text-xs font-semibold transition ${
                                    dark
                                        ? "border-slate-700 bg-slate-950 text-slate-200 hover:bg-slate-800"
                                        : "border-slate-300 bg-slate-100 text-slate-800 hover:bg-slate-200"
                                }`}
                            >
                                <Copy className="h-3.5 w-3.5" />
                                {copiedCodes ? "Copied!" : "Copy All 5 Backup Codes"}
                            </button>
                            <button
                                type="button"
                                onClick={() => router.visit("/biblioteca")}
                                className="flex w-full items-center justify-center gap-2 rounded-xl bg-emerald-600 px-4 py-2.5 text-sm font-semibold text-white transition hover:bg-emerald-500"
                            >
                                <span>Enter DoClip (@{createdUsername})</span>
                                <ArrowRight className="h-4 w-4" />
                            </button>
                        </div>
                    </div>
                )}

                {mode === "recover" && (
                    <form onSubmit={handleRecoverSubmit} className="mt-6 space-y-4">
                        <div>
                            <label className="mb-1.5 block text-xs font-semibold">
                                {t(lang, "login.username")}
                            </label>
                            <div className="relative">
                                <User className="pointer-events-none absolute top-1/2 left-3.5 h-4 w-4 -translate-y-1/2 opacity-60" />
                                <input
                                    type="text"
                                    value={username}
                                    onChange={(e) =>
                                        setUsername(sanitizeUsernameInput(e.target.value))
                                    }
                                    placeholder="username"
                                    maxLength={USERNAME_MAX_LEN}
                                    required
                                    className={inputClass}
                                />
                            </div>
                        </div>

                        <div>
                            <label className="mb-1.5 block text-xs font-semibold">
                                Backup Code (XXXX-XXXX)
                            </label>
                            <div className="relative">
                                <KeyRound className="pointer-events-none absolute top-1/2 left-3.5 h-4 w-4 -translate-y-1/2 opacity-60" />
                                <input
                                    type="text"
                                    value={backupCode}
                                    onChange={(e) => setBackupCode(e.target.value.toUpperCase())}
                                    placeholder="ABCD-1234"
                                    required
                                    className={`${inputClass} font-mono tracking-wider uppercase`}
                                />
                            </div>
                        </div>

                        <div>
                            <label className="mb-1.5 block text-xs font-semibold">
                                New Strong Password
                            </label>
                            <div className="relative">
                                <Lock className="pointer-events-none absolute top-1/2 left-3.5 h-4 w-4 -translate-y-1/2 opacity-60" />
                                <input
                                    type="password"
                                    value={password}
                                    onChange={(e) => setPassword(e.target.value)}
                                    autoComplete="new-password"
                                    required
                                    className={inputClass}
                                />
                            </div>
                            <div
                                className={`mt-2.5 space-y-1 rounded-xl border p-3 text-xs ${
                                    dark
                                        ? "border-slate-800 bg-slate-900/70"
                                        : "border-slate-200 bg-white"
                                }`}
                            >
                                {checklistRows.map((row) => (
                                    <div
                                        key={row.label}
                                        className={`flex items-center gap-2 ${
                                            row.ok
                                                ? "font-medium text-emerald-400"
                                                : "text-slate-400"
                                        }`}
                                    >
                                        {row.ok ? (
                                            <CheckCircle2 className="h-3.5 w-3.5 shrink-0 text-emerald-400" />
                                        ) : (
                                            <Circle className="h-3.5 w-3.5 shrink-0 text-slate-500" />
                                        )}
                                        <span>{row.label}</span>
                                    </div>
                                ))}
                            </div>
                        </div>

                        <button
                            type="submit"
                            disabled={submitting || !pwChecks.allValid}
                            className="flex w-full items-center justify-center gap-2 rounded-xl bg-indigo-600 px-4 py-2.5 text-sm font-semibold text-white transition hover:bg-indigo-500 disabled:opacity-50"
                        >
                            <KeyRound className="h-4 w-4" />
                            {submitting ? "..." : "Recover Account"}
                        </button>

                        <div className="flex items-center justify-center gap-3 pt-1 text-xs text-slate-400">
                            <button
                                type="button"
                                onClick={() => switchMode("login")}
                                className="font-medium underline-offset-4 transition hover:text-indigo-400 hover:underline"
                            >
                                Login
                            </button>
                            <span>·</span>
                            <button
                                type="button"
                                onClick={() => switchMode("register")}
                                className="font-medium underline-offset-4 transition hover:text-indigo-400 hover:underline"
                            >
                                Create Account
                            </button>
                        </div>
                    </form>
                )}
            </div>

            <div className="flex flex-col items-center gap-1 pt-4">
                <button
                    type="button"
                    onClick={toggleTheme}
                    className="inline-flex items-center gap-2 rounded-lg px-3 py-1.5 text-xs font-medium text-slate-400 transition hover:bg-slate-800/40 hover:text-slate-100"
                >
                    {dark ? <Sun className="h-3.5 w-3.5" /> : <Moon className="h-3.5 w-3.5" />}
                    <span>{dark ? t(lang, "theme.light") : t(lang, "theme.dark")}</span>
                </button>
                <span className="text-xs text-slate-400">Build {appVersion}</span>
            </div>
        </div>
    );
}

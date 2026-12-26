import React, { useEffect, useState } from "react";
import { router, usePage } from "@inertiajs/react";
import {
    ArrowLeft,
    CheckCircle2,
    Circle,
    Copy,
    Eye,
    EyeOff,
    KeyRound,
    Lock,
    Moon,
    ShieldCheck,
    Sun,
    User,
} from "lucide-react";
import {
    SharedProps,
    USERNAME_MAX_LEN,
    USERNAME_MIN_LEN,
    evaluatePasswordStrength,
    sanitizeUsernameInput,
    setSessionDeleteEnabled,
} from "../types";
import { Lang, normalizeLang, t } from "../i18n";
import { useAccent } from "../accent";
import { useDisplayProfile } from "../display";
import { apiJson, failureText, jsonBody } from "../api";
import { copyText } from "../components/library/text";
import { Button, IconButton } from "../components/ui/Button";
import { Field } from "../components/ui/Field";
import { StatusBar } from "../components/ui/StatusBar";
import { Checkbox } from "../components/ui/Toggle";
import { cx } from "../components/ui/cx";

interface LoginProps {
    error?: string;
    first_setup?: boolean;
    two_factor_required?: boolean;
    pending_username?: string;
}

type AuthMode = "login" | "totp" | "register" | "backup_codes" | "recover";

const TITLES: Record<AuthMode, string> = {
    login: "auth.sign_in_title",
    totp: "auth.2fa_title",
    register: "auth.create_title",
    backup_codes: "auth.backup_codes_title",
    recover: "auth.recover_title",
};

/** Film stills beside the form (Blender Foundation, CC BY); the credit is in Settings. */
const STILLS = [
    { name: "bunny", className: "" },
    { name: "agent", className: "row-span-2" },
    { name: "llama", className: "" },
    { name: "spring", className: "" },
    { name: "sintel", className: "" },
];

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

function PasswordField({
    lang,
    label,
    value,
    onChange,
    autoComplete,
    autoFocus,
}: {
    lang: Lang;
    label: string;
    value: string;
    onChange: (value: string) => void;
    autoComplete: "current-password" | "new-password";
    autoFocus?: boolean;
}): React.JSX.Element {
    const [shown, setShown] = useState(false);
    return (
        <Field
            type={shown ? "text" : "password"}
            name="password"
            label={label}
            icon={Lock}
            autoComplete={autoComplete}
            autoFocus={autoFocus}
            spellCheck={false}
            required
            value={value}
            onChange={(e) => onChange(e.target.value)}
            trailing={
                <IconButton
                    size="sm"
                    icon={shown ? EyeOff : Eye}
                    label={t(lang, shown ? "auth.hide_password" : "auth.show_password")}
                    aria-pressed={shown}
                    onClick={() => setShown(!shown)}
                />
            }
        />
    );
}

/** What a new password still needs, each item with its own mark. */
function PasswordRules({ lang, password }: { lang: Lang; password: string }): React.JSX.Element {
    const checks = evaluatePasswordStrength(password);
    const rules = [
        { ok: checks.minLen, label: "auth.rule_length" },
        { ok: checks.hasUpper, label: "auth.rule_upper" },
        { ok: checks.hasLower, label: "auth.rule_lower" },
        { ok: checks.hasDigit, label: "auth.rule_digit" },
        { ok: checks.hasSpecial, label: "auth.rule_special" },
    ];
    return (
        <ul className="flex flex-col gap-1 text-label">
            {rules.map(({ ok, label }) => {
                const Icon = ok ? CheckCircle2 : Circle;
                return (
                    <li
                        key={label}
                        className={cx("flex items-center gap-2", ok ? "text-ok" : "text-muted")}
                    >
                        <Icon aria-hidden="true" className="size-4 shrink-0" />
                        {t(lang, label)}
                        <span className="sr-only">
                            {t(lang, ok ? "auth.rule_met" : "auth.rule_missing")}
                        </span>
                    </li>
                );
            })}
        </ul>
    );
}

function LinkButton({
    onClick,
    children,
}: {
    onClick: () => void;
    children: React.ReactNode;
}): React.JSX.Element {
    return (
        <button
            type="button"
            onClick={onClick}
            className="cursor-pointer rounded text-support font-semibold text-accent underline-offset-4 hover:underline"
        >
            {children}
        </button>
    );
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
    const display = useDisplayProfile();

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

    useEffect(() => {
        document.documentElement.classList.toggle("dark", dark);
        document.documentElement.style.fontSize = `${display.baseFontPx}px`;
    }, [dark, display.baseFontPx]);

    const error = localError ?? serverError ?? null;
    const passwordOk = evaluatePasswordStrength(password).allValid;
    const usernameOk =
        username.length >= USERNAME_MIN_LEN && username.length <= USERNAME_MAX_LEN;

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

    /** Sends a form that the server answers with a page, errors and all. */
    const visit = (path: string, data: Record<string, string>) => {
        setLocalError(null);
        setSubmitting(true);
        router.post(path, data, { onFinish: () => setSubmitting(false) });
    };

    /** Sends a form that the server answers with data; its refusal shows above the form. */
    const send = async (action: () => Promise<void>) => {
        setLocalError(null);
        setSubmitting(true);
        try {
            await action();
        } catch (failure) {
            setLocalError(failureText(lang, failure));
        } finally {
            setSubmitting(false);
        }
    };

    const submit = (event: React.FormEvent) => {
        event.preventDefault();
        const name = sanitizeUsernameInput(username);
        switch (mode) {
            case "login":
                rememberUsername(remember ? name : null);
                visit("/login", { username: name, password });
                break;
            case "totp":
                visit("/login/2fa", { code: totpCode.trim() });
                break;
            case "register":
                void send(async () => {
                    const data = await apiJson<{
                        session?: { username?: string };
                        backup_codes?: string[];
                    }>("/register", jsonBody("POST", { username: name, password }));
                    setCreatedUsername(data.session?.username ?? name);
                    setGeneratedCodes(data.backup_codes ?? []);
                    setMode("backup_codes");
                });
                break;
            case "recover":
                void send(async () => {
                    await apiJson(
                        "/recover-password",
                        jsonBody("POST", {
                            username: name,
                            backup_code: backupCode.trim().toUpperCase(),
                            new_password: password,
                        })
                    );
                    router.visit("/biblioteca");
                });
                break;
        }
    };

    const usernameField = (
        <Field
            name="username"
            label={t(lang, "login.username")}
            icon={User}
            autoComplete="username"
            autoFocus={!username}
            autoCapitalize="none"
            spellCheck={false}
            required
            minLength={mode === "register" ? USERNAME_MIN_LEN : undefined}
            maxLength={USERNAME_MAX_LEN}
            hint={
                mode === "register"
                    ? t(lang, "auth.username_hint")
                          .replace("{min}", String(USERNAME_MIN_LEN))
                          .replace("{max}", String(USERNAME_MAX_LEN))
                    : undefined
            }
            value={username}
            onChange={(e) => setUsername(sanitizeUsernameInput(e.target.value))}
        />
    );

    const submitButton = (label: string, ready = true) => (
        <Button type="submit" variant="primary" disabled={submitting || !ready} className="h-field!">
            {submitting ? "…" : t(lang, label)}
        </Button>
    );

    const subtitle: Partial<Record<AuthMode, string>> = {
        login: "auth.sign_in_note",
        totp: "auth.2fa_prompt",
        register: "auth.create_note",
        backup_codes: "auth.backup_codes_hint",
        recover: "auth.recover_note",
    };
    const note = subtitle[mode];

    return (
        <div data-ui className="flex h-dvh bg-canvas text-fg">
            <main
                data-ui
                className="flex w-full shrink-0 flex-col overflow-y-auto px-6 py-6 lg:w-[clamp(26rem,31vw,50rem)]"
            >
                <div className="mx-auto my-auto w-full max-w-[25rem] py-6">
                    <img src="/logo.png" alt="DoClip" className="mb-5 size-13 object-contain" />
                    <h1 className="text-title leading-tight font-bold">{t(lang, TITLES[mode])}</h1>
                    {note && <p className="mt-1 text-support text-muted">{t(lang, note)}</p>}

                    {error && (
                        <div role="alert" className="mt-4">
                            <StatusBar tone="danger">{error}</StatusBar>
                        </div>
                    )}

                    {mode === "backup_codes" ? (
                        <div className="mt-6 flex flex-col gap-4">
                            <ol className="flex flex-col gap-2">
                                {generatedCodes.map((code) => (
                                    <li
                                        key={code}
                                        className="rounded-control border border-line bg-surface px-4 py-2 text-center font-mono text-body font-semibold tracking-wider"
                                    >
                                        {code}
                                    </li>
                                ))}
                            </ol>
                            <Button
                                icon={Copy}
                                onClick={() =>
                                    void copyText(
                                        lang,
                                        `DoClip (${createdUsername}):\n${generatedCodes.join("\n")}`,
                                        t(lang, "msg.codes_copied")
                                    )
                                }
                            >
                                {t(lang, "auth.copy_codes")}
                            </Button>
                            <Button
                                variant="primary"
                                className="h-field!"
                                onClick={() => router.visit("/biblioteca")}
                            >
                                {t(lang, "auth.enter")}
                            </Button>
                        </div>
                    ) : (
                        <form key={mode} data-ui onSubmit={submit} className="mt-6 flex flex-col gap-4">
                            {mode === "totp" && (
                                <Field
                                    label={t(lang, "auth.2fa_code_label")}
                                    icon={ShieldCheck}
                                    placeholder="123456"
                                    inputMode="numeric"
                                    autoComplete="one-time-code"
                                    autoFocus
                                    required
                                    value={totpCode}
                                    onChange={(e) => setTotpCode(e.target.value)}
                                />
                            )}
                            {mode !== "totp" && usernameField}
                            {mode === "recover" && (
                                <Field
                                    label={t(lang, "auth.backup_code")}
                                    icon={KeyRound}
                                    placeholder="ABCD-1234"
                                    spellCheck={false}
                                    required
                                    value={backupCode}
                                    onChange={(e) => setBackupCode(e.target.value.toUpperCase())}
                                    inputClassName="font-mono uppercase"
                                />
                            )}
                            {mode === "login" && (
                                <PasswordField
                                    lang={lang}
                                    label={t(lang, "login.password")}
                                    value={password}
                                    onChange={setPassword}
                                    autoComplete="current-password"
                                    autoFocus={Boolean(username)}
                                />
                            )}
                            {(mode === "register" || mode === "recover") && (
                                <>
                                    <PasswordField
                                        lang={lang}
                                        label={t(
                                            lang,
                                            mode === "recover" ? "auth.new_password" : "login.password"
                                        )}
                                        value={password}
                                        onChange={setPassword}
                                        autoComplete="new-password"
                                    />
                                    <PasswordRules lang={lang} password={password} />
                                </>
                            )}
                            {mode === "login" && (
                                <Checkbox
                                    label={t(lang, "login.remember")}
                                    checked={remember}
                                    onChange={(e) => setRemember(e.target.checked)}
                                />
                            )}

                            {mode === "login" && submitButton("login.submit")}
                            {mode === "totp" && submitButton("auth.2fa_verify")}
                            {mode === "register" &&
                                submitButton("auth.create_account", usernameOk && passwordOk)}
                            {mode === "recover" && submitButton("auth.recover_submit", passwordOk)}

                            {mode === "login" ? (
                                <div className="flex flex-wrap justify-between gap-3">
                                    <LinkButton onClick={() => switchMode("register")}>
                                        {t(lang, "auth.create_account")}
                                    </LinkButton>
                                    <LinkButton onClick={() => switchMode("recover")}>
                                        {t(lang, "auth.forgot")}
                                    </LinkButton>
                                </div>
                            ) : (
                                <div>
                                    <LinkButton onClick={() => switchMode("login")}>
                                        <span className="inline-flex items-center gap-1.5">
                                            <ArrowLeft aria-hidden="true" className="size-4" />
                                            {t(lang, "auth.2fa_back")}
                                        </span>
                                    </LinkButton>
                                </div>
                            )}
                        </form>
                    )}
                </div>

                <div className="mx-auto flex w-full max-w-[25rem] items-center justify-between gap-3">
                    <Button
                        variant="quiet"
                        size="sm"
                        icon={dark ? Sun : Moon}
                        onClick={() => setThemeChoice(dark ? "light" : "dark")}
                    >
                        {t(lang, dark ? "theme.light" : "theme.dark")}
                    </Button>
                    <span className="text-label text-dim">DoClip {shared.app_version}</span>
                </div>
            </main>

            <div
                aria-hidden="true"
                className="hidden min-w-0 flex-1 grid-cols-2 grid-rows-3 gap-3.5 p-3.5 lg:grid"
            >
                {STILLS.map((still) => (
                    <img
                        key={still.name}
                        src={`/stills/${still.name}.webp`}
                        alt=""
                        loading="lazy"
                        className={cx("size-full min-h-0 rounded-panel object-cover", still.className)}
                    />
                ))}
            </div>
        </div>
    );
}

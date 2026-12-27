import React, { useState } from "react";
import { CheckCircle2, Circle, Eye, EyeOff, Lock } from "lucide-react";
import { Lang, t } from "../i18n";
import { evaluatePasswordStrength } from "../types";
import { IconButton } from "./ui/Button";
import { Field } from "./ui/Field";
import { cx } from "./ui/cx";

/** A password box that can show what was typed. */
export function PasswordField({
    lang,
    label,
    value,
    onChange,
    name = "password",
    autoComplete,
    autoFocus,
}: {
    lang: Lang;
    label: string;
    value: string;
    onChange: (value: string) => void;
    name?: string;
    autoComplete: "current-password" | "new-password";
    autoFocus?: boolean;
}): React.JSX.Element {
    const [shown, setShown] = useState(false);
    return (
        <Field
            type={shown ? "text" : "password"}
            name={name}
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
export function PasswordRules({
    lang,
    password,
}: {
    lang: Lang;
    password: string;
}): React.JSX.Element {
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

export function BackupCodeList({ codes }: { codes: readonly string[] }): React.JSX.Element {
    return (
        <ol className="flex flex-col gap-2">
            {codes.map((code) => (
                <li
                    key={code}
                    className="rounded-control border border-line bg-surface px-4 py-2 text-center font-mono text-body font-semibold tracking-wider"
                >
                    {code}
                </li>
            ))}
        </ol>
    );
}

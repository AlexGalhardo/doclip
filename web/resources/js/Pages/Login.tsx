import React, { useState } from "react";
import { router, usePage } from "@inertiajs/react";
import { Lock, User, LogIn } from "lucide-react";
import { SharedProps } from "../types";
import { normalizeLang, t } from "../i18n";

interface LoginProps {
    error?: string;
}

export default function Login({ error }: LoginProps) {
    const { props } = usePage<{ [key: string]: unknown }>();
    const shared = props as unknown as SharedProps;
    const lang = normalizeLang(shared.prefs?.lang);
    const dark = (shared.prefs?.theme ?? "dark") !== "light";

    const [username, setUsername] = useState("alex");
    const [password, setPassword] = useState("");
    const [submitting, setSubmitting] = useState(false);

    const handleSubmit = (e: React.FormEvent) => {
        e.preventDefault();
        setSubmitting(true);
        router.post(
            "/login",
            { username, password },
            {
                onFinish: () => setSubmitting(false),
            }
        );
    };

    // Tasks 13, 14, 15: Flat login directly on background (no card box, no subtitle, concise submit button)
    return (
        <div
            className={`flex min-h-screen items-center justify-center px-4 ${
                dark ? "bg-slate-950 text-slate-100" : "bg-white text-black"
            }`}
        >
            <div className="w-full max-w-xs">
                <div className="flex flex-col items-center text-center">
                    <img
                        src="/logo.png"
                        alt="MemeVault"
                        className="mb-3 h-20 w-20 rounded-2xl object-contain"
                    />
                    <h1 className="text-2xl font-bold tracking-tight">MemeVault</h1>
                </div>

                {error && (
                    <div className="mt-4 text-center text-xs font-medium text-rose-500">
                        {error}
                    </div>
                )}

                <form onSubmit={handleSubmit} className="mt-6 space-y-4">
                    <div>
                        <label className="mb-1.5 block text-xs font-semibold">
                            {t(lang, "login.username")}
                        </label>
                        <div className="relative">
                            <User className="pointer-events-none absolute top-1/2 left-3.5 h-4 w-4 -translate-y-1/2 opacity-60" />
                            <input
                                type="text"
                                value={username}
                                onChange={(e) => setUsername(e.target.value)}
                                placeholder="alex"
                                autoComplete="username"
                                required
                                className="w-full rounded-xl border border-slate-700 bg-slate-950 py-2.5 pr-4 pl-10 text-sm outline-none transition focus:border-indigo-500"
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
                                placeholder="••••••••"
                                autoComplete="current-password"
                                required
                                className="w-full rounded-xl border border-slate-700 bg-slate-950 py-2.5 pr-4 pl-10 text-sm outline-none transition focus:border-indigo-500"
                            />
                        </div>
                    </div>

                    <button
                        type="submit"
                        disabled={submitting}
                        className="flex w-full items-center justify-center gap-2 rounded-xl bg-indigo-600 px-4 py-2.5 text-sm font-semibold text-white transition hover:bg-indigo-500 disabled:opacity-60"
                    >
                        <LogIn className="h-4 w-4" />
                        {submitting ? "..." : t(lang, "login.submit")}
                    </button>
                </form>
            </div>
        </div>
    );
}

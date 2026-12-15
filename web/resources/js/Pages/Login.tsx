import React, { useState } from "react";
import { router } from "@inertiajs/react";
import { Lock, User, LogIn } from "lucide-react";

interface LoginProps {
    error?: string;
    build_display?: string;
}

export default function Login({ error, build_display }: LoginProps) {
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

    return (
        <div className="flex min-h-screen items-center justify-center bg-slate-950 px-4 text-slate-100">
            <div className="w-full max-w-md rounded-3xl border border-slate-800 bg-slate-900/90 p-8 shadow-2xl">
                <div className="flex flex-col items-center text-center">
                    <img
                        src="/logo.svg"
                        alt="MemeVault"
                        className="mb-4 h-16 w-16 rounded-2xl shadow-lg"
                    />
                    <h1 className="text-2xl font-bold tracking-tight text-white">MemeVault</h1>
                    <p className="mt-1 text-sm text-slate-400">
                        Hub pessoal de vídeos curtos, memes e edições rápidas
                    </p>
                </div>

                {error && (
                    <div className="mt-5 rounded-xl border border-rose-500/40 bg-rose-500/10 px-4 py-3 text-center text-sm text-rose-200">
                        {error}
                    </div>
                )}

                <form onSubmit={handleSubmit} className="mt-6 space-y-4">
                    <div>
                        <label className="mb-1.5 block text-xs font-semibold uppercase tracking-wider text-slate-400">
                            Usuário
                        </label>
                        <div className="relative">
                            <User className="pointer-events-none absolute top-1/2 left-3.5 h-4 w-4 -translate-y-1/2 text-slate-500" />
                            <input
                                type="text"
                                value={username}
                                onChange={(e) => setUsername(e.target.value)}
                                placeholder="alex"
                                autoComplete="username"
                                required
                                className="w-full rounded-xl border border-slate-700 bg-slate-950 py-2.5 pr-4 pl-10 text-sm text-white outline-none transition focus:border-indigo-500 focus:ring-2 focus:ring-indigo-500/30"
                            />
                        </div>
                    </div>

                    <div>
                        <label className="mb-1.5 block text-xs font-semibold uppercase tracking-wider text-slate-400">
                            Senha
                        </label>
                        <div className="relative">
                            <Lock className="pointer-events-none absolute top-1/2 left-3.5 h-4 w-4 -translate-y-1/2 text-slate-500" />
                            <input
                                type="password"
                                value={password}
                                onChange={(e) => setPassword(e.target.value)}
                                placeholder="Digite sua senha"
                                autoComplete="current-password"
                                required
                                className="w-full rounded-xl border border-slate-700 bg-slate-950 py-2.5 pr-4 pl-10 text-sm text-white outline-none transition focus:border-indigo-500 focus:ring-2 focus:ring-indigo-500/30"
                            />
                        </div>
                    </div>

                    <button
                        type="submit"
                        disabled={submitting}
                        className="flex w-full items-center justify-center gap-2 rounded-xl bg-indigo-600 px-4 py-2.5 text-sm font-semibold text-white shadow-lg shadow-indigo-950/50 transition hover:bg-indigo-500 disabled:opacity-60"
                    >
                        <LogIn className="h-4 w-4" />
                        {submitting ? "Entrando..." : "Entrar no MemeVault"}
                    </button>
                </form>

                <p className="mt-6 text-center text-xs text-slate-500">
                    Laravel Rust + React + Inertia + Tailwind v4 · {build_display || "v1.0.0"}
                </p>
            </div>
        </div>
    );
}

import React, { useEffect } from "react";
import { router, usePage } from "@inertiajs/react";
import { useReportPrompt } from "../errorReports";
import { normalizeLang } from "../i18n";
import { applyRepeat, usePlayerRepeat } from "../playerRepeat";
import { closeSession, revalidateSession, usePlayerSession } from "../playerSession";
import { applyVolume, usePlayerVolume } from "../playerVolume";
import { SharedProps } from "../types";
import { MiniPlayer } from "./MiniPlayer";

/** Persistent Inertia layout: it stays mounted across page visits, and so does playback. */
export function PlayerLayout({ children }: { children: React.ReactNode }): React.JSX.Element {
    const page = usePage<{ [key: string]: unknown }>();
    const shared = page.props as unknown as SharedProps;
    const signedOut = page.component === "Login" || !shared.auth;
    const volume = usePlayerVolume(shared.prefs?.volume_pct);
    const repeat = usePlayerRepeat(signedOut ? undefined : shared.prefs?.repeat);
    const { element } = usePlayerSession();
    useReportPrompt(!signedOut, normalizeLang(shared.prefs?.lang));

    useEffect(() => {
        if (signedOut) closeSession();
    }, [signedOut]);

    useEffect(() => router.on("success", () => void revalidateSession()), []);

    useEffect(() => {
        if (element) applyVolume(element, volume);
    }, [element, volume]);

    useEffect(() => {
        if (element) applyRepeat(element, repeat);
    }, [element, repeat]);

    return (
        <>
            {children}
            {!signedOut && <MiniPlayer lang={normalizeLang(shared.prefs?.lang)} volume={volume} />}
        </>
    );
}

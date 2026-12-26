import { useEffect } from "react";
import { SharedProps } from "./types";

/** Publishes the accent saved in Settings as the CSS custom properties used by `app.css`. */
export function useAccent(shared: SharedProps): void {
    const dark = (shared.prefs?.theme ?? "dark") !== "light";
    const code = shared.prefs?.accent ?? "green";
    const swatch = shared.accent_swatches?.find((item) => item.code === code);

    useEffect(() => {
        if (!swatch) return;
        const root = document.documentElement.style;
        root.setProperty("--accent", dark ? swatch.dark : swatch.light);
        root.setProperty(
            "--accent-foreground",
            dark ? swatch.dark_foreground : swatch.light_foreground
        );
        root.setProperty("--accent-soft", dark ? swatch.dark_soft : swatch.light_soft);
        // Video surfaces stay black in both themes.
        root.setProperty("--accent-on-dark", swatch.dark);
    }, [dark, swatch]);
}

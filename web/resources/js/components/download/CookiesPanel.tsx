import React, { useState } from "react";
import { router } from "@inertiajs/react";
import { apiJson, jsonBody, showError } from "../../api";
import { Lang, t } from "../../i18n";
import { pushToast } from "../../types";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";
import { Panel } from "../ui/Panel";
import { cx } from "../ui/cx";

const BROWSERS = ["", "firefox", "chrome", "edge", "brave"] as const;

/** Reddit refuses some videos to strangers: its cookies come from a browser or from a file. */
export function CookiesPanel({
    lang,
    browser: savedBrowser,
    file: savedFile,
}: {
    lang: Lang;
    browser: string;
    file: string;
}): React.JSX.Element {
    const [browser, setBrowser] = useState(savedBrowser);
    const [file, setFile] = useState(savedFile);

    const save = async (nextBrowser: string, nextFile: string) => {
        setBrowser(nextBrowser);
        setFile(nextFile);
        try {
            await apiJson(
                "/api/v1/prefs",
                jsonBody("PUT", {
                    yt_dlp_cookies_browser: nextBrowser,
                    yt_dlp_cookies_file: nextFile,
                })
            );
            pushToast("success", t(lang, "msg.cookies_saved"));
            router.reload({ only: ["prefs"] });
        } catch (error) {
            showError(lang, error);
        }
    };

    return (
        <Panel className="flex flex-col gap-3 p-4" aria-label={t(lang, "reddit.auth_title")}>
            <h2 className="text-body font-semibold">{t(lang, "reddit.auth_title")}</h2>
            <p className="text-support text-muted">{t(lang, "cookies.help")}</p>
            <div role="group" aria-label={t(lang, "cookies.browser")} className="flex flex-wrap gap-2">
                {BROWSERS.map((name) => {
                    const pressed = browser === name && !file;
                    return (
                        <button
                            key={name || "none"}
                            type="button"
                            aria-pressed={pressed}
                            onClick={() => void save(name, "")}
                            className={cx(
                                "h-9 cursor-pointer rounded-full border px-4 text-support capitalize",
                                pressed
                                    ? "border-accent bg-accent-soft font-semibold text-accent"
                                    : "border-line text-muted hover:text-fg"
                            )}
                        >
                            {name || t(lang, "cookies.none")}
                        </button>
                    );
                })}
            </div>
            <form
                data-ui
                className="flex items-end gap-3"
                onSubmit={(event) => {
                    event.preventDefault();
                    void save("", file);
                }}
            >
                <Field
                    label={t(lang, "cookies.file")}
                    size="sm"
                    placeholder="C:\…\cookies.txt"
                    value={file}
                    spellCheck={false}
                    onChange={(e) => setFile(e.target.value)}
                    className="flex-1"
                />
                <Button type="submit">{t(lang, "btn.save_short")}</Button>
            </form>
        </Panel>
    );
}

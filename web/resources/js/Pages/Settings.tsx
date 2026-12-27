import React, { useEffect, useState } from "react";
import { router, usePage } from "@inertiajs/react";
import {
    Bug,
    Check,
    Copy,
    Download,
    FolderOpen,
    Palette,
    RefreshCw,
    Shield,
    type LucideIcon,
} from "lucide-react";
import { AccountSecurityRows } from "../components/AccountSecurity";
import { AppLayout } from "../components/AppLayout";
import { ErrorReportsCard } from "../components/ErrorReportsCard";
import { TwoFactorCard } from "../components/TwoFactorCard";
import { CookiesPanel } from "../components/download/CookiesPanel";
import { copyText } from "../components/library/text";
import { Section, SettingRow, SwitchRow, SwitchText } from "../components/settings/SettingRow";
import { Button, IconButton } from "../components/ui/Button";
import { Select } from "../components/ui/Field";
import { Handle } from "../components/ui/Panel";
import { Segmented } from "../components/ui/Segmented";
import { Tag } from "../components/ui/StatusBar";
import { Switch } from "../components/ui/Toggle";
import { cx } from "../components/ui/cx";
import {
    AUTO_LOGOUT_OPTIONS,
    AccentCode,
    AppPrefs,
    DEFAULT_AUTO_LOGOUT_MINS,
    SharedProps,
    getSessionDeleteEnabled,
    pushToast,
    setSessionDeleteEnabled,
    subscribeSessionDelete,
} from "../types";
import { LANG_OPTIONS, Lang, normalizeLang, t } from "../i18n";
import { useDisplayProfile } from "../display";
import { ApiError, UpdateReply, apiJson, jsonBody, showError } from "../api";

interface SettingsPageProps {
    exports_dir: string;
    uploads_dir: string;
    db_path: string;
    prefs: AppPrefs;
}

const SECTIONS: { id: string; label: string; icon: LucideIcon }[] = [
    { id: "appearance", label: "cfg.appearance", icon: Palette },
    { id: "account", label: "cfg.account", icon: Shield },
    { id: "folders", label: "cfg.folders", icon: FolderOpen },
    { id: "updates", label: "cfg.updates", icon: Download },
    { id: "reports", label: "report.title", icon: Bug },
];

const ZOOM_STEPS = [80, 100, 120];

const logoutLabel = (lang: Lang, mins: number): string =>
    mins === 0 ? t(lang, "cfg.auto_logout_never") : t(lang, `cfg.auto_logout_${mins}m`);

function Index({ lang }: { lang: Lang }): React.JSX.Element {
    const [current, setCurrent] = useState(SECTIONS[0].id);
    return (
        <nav
            aria-label={t(lang, "cfg.index")}
            className="flex flex-wrap gap-1 self-start lg:sticky lg:top-24 lg:flex-col"
        >
            {SECTIONS.map(({ id, label, icon: Icon }) => (
                <a
                    key={id}
                    href={`#${id}`}
                    aria-current={current === id ? "location" : undefined}
                    onClick={() => setCurrent(id)}
                    className={cx(
                        "relative flex h-[2.875rem] items-center gap-3 rounded-control px-4 text-body",
                        current === id
                            ? "bg-accent-soft font-semibold text-fg"
                            : "text-muted hover:bg-raised hover:text-fg"
                    )}
                >
                    {current === id && <Handle />}
                    <Icon
                        aria-hidden="true"
                        className={cx("size-5 shrink-0", current === id && "text-accent")}
                    />
                    {t(lang, label)}
                </a>
            ))}
        </nav>
    );
}

export default function Settings({
    exports_dir,
    uploads_dir,
    db_path,
    prefs: initialPrefs,
}: SettingsPageProps) {
    const { props } = usePage<{ [key: string]: unknown }>();
    const shared = props as unknown as SharedProps;

    const [sessionDelete, setSessionDelete] = useState<boolean>(getSessionDeleteEnabled());
    const [prefs, setPrefs] = useState<AppPrefs>(initialPrefs);
    const [isFullscreen, setIsFullscreen] = useState<boolean>(Boolean(document.fullscreenElement));
    const [installingYtDlp, setInstallingYtDlp] = useState(false);
    const [checking, setChecking] = useState(false);

    const lang = normalizeLang(prefs.lang);
    const display = useDisplayProfile();
    const light = prefs.theme === "light";
    const zoom = prefs.zoom_pct ?? 100;
    useEffect(() => subscribeSessionDelete(setSessionDelete), []);
    useEffect(() => {
        const follow = () => setIsFullscreen(Boolean(document.fullscreenElement));
        document.addEventListener("fullscreenchange", follow);
        return () => document.removeEventListener("fullscreenchange", follow);
    }, []);
    // Other parts of the page change preferences too, like the theme in the menu of the user.
    useEffect(() => setPrefs(initialPrefs), [initialPrefs]);

    const savePrefs = async (patch: Partial<AppPrefs>) => {
        const before = prefs;
        setPrefs({ ...prefs, ...patch });
        try {
            await apiJson("/api/v1/prefs", jsonBody("PUT", patch));
            router.reload({ only: ["prefs"] });
        } catch (error) {
            setPrefs(before);
            showError(lang, error);
        }
    };

    const toggleSessionDelete = () => {
        const next = !sessionDelete;
        setSessionDeleteEnabled(next);
        pushToast(next ? "warning" : "success", t(lang, next ? "msg.delete_on" : "msg.delete_off"));
    };

    const toggleFullscreen = async () => {
        try {
            const enter = !document.fullscreenElement;
            if (enter) await document.documentElement.requestFullscreen();
            else await document.exitFullscreen();
            await savePrefs({ fullscreen: enter });
        } catch {
            pushToast("warning", t(lang, "msg.fullscreen_blocked"));
        }
    };

    const installYtDlp = async () => {
        setInstallingYtDlp(true);
        try {
            await apiJson("/api/v1/tools/install-ytdlp", { method: "POST" });
            pushToast("success", t(lang, "msg.ytdlp_installed"));
            router.reload();
        } catch (error) {
            showError(lang, error);
        } finally {
            setInstallingYtDlp(false);
        }
    };

    const checkUpdates = async () => {
        setChecking(true);
        try {
            const data = await apiJson<UpdateReply>("/api/v1/updates/check?force=1");
            if (data.error) throw new ApiError("refused", data.error);
            if (data.update_available && data.latest) {
                try {
                    sessionStorage.setItem(
                        "doclip_github_latest_update_v1",
                        JSON.stringify({ checkedAt: Date.now(), latest: data.latest })
                    );
                } catch {
                    // ignore
                }
                pushToast("warning", `${t(lang, "upd.available_title")}: ${data.latest.tag_name}`);
                router.reload();
            } else {
                pushToast(
                    "success",
                    t(lang, "msg.up_to_date").replace("{version}", String(data.current_version))
                );
            }
        } catch (error) {
            showError(lang, error);
        } finally {
            setChecking(false);
        }
    };

    const folders = [
        { label: "cfg.clips_folder", value: exports_dir },
        { label: "cfg.uploads_folder", value: uploads_dir },
        { label: "cfg.library_file", value: db_path },
    ];

    const tools = [
        { name: "yt-dlp", path: shared.tools?.yt_dlp },
        { name: "FFmpeg", path: shared.tools?.ffmpeg },
    ];

    return (
        <AppLayout active="settings" title={t(lang, "nav.settings")}>
            <div className="grid gap-5 lg:grid-cols-[15.5rem_minmax(0,1fr)]">
                <Index lang={lang} />

                <div className="@container min-w-0">
                    <div className="grid items-start gap-5 @min-[64rem]:grid-cols-2">
                        <div className="flex min-w-0 flex-col gap-5">
                            <Section id="appearance" title={t(lang, "cfg.appearance")}>
                                <SettingRow
                                    title={t(lang, "cfg.theme")}
                                    hint={t(lang, "cfg.theme_hint")}
                                >
                                    <Segmented<"dark" | "light">
                                        label={t(lang, "cfg.theme")}
                                        value={light ? "light" : "dark"}
                                        onChange={(theme) => void savePrefs({ theme })}
                                        options={[
                                            { value: "dark", label: t(lang, "cfg.dark") },
                                            { value: "light", label: t(lang, "cfg.light") },
                                        ]}
                                    />
                                </SettingRow>
                                <SettingRow
                                    title={t(lang, "cfg.accent_title")}
                                    hint={t(lang, "cfg.accent_desc")}
                                >
                                    <fieldset className="flex flex-wrap gap-2">
                                        <legend className="sr-only">
                                            {t(lang, "cfg.accent_title")}
                                        </legend>
                                        {shared.accent_swatches.map((swatch) => {
                                            const code = swatch.code as AccentCode;
                                            const active = (prefs.accent ?? "green") === code;
                                            const color = light ? swatch.light : swatch.dark;
                                            return (
                                                <label
                                                    key={code}
                                                    title={t(lang, `accent.${code}`)}
                                                    className={cx(
                                                        "flex size-10 cursor-pointer items-center justify-center rounded-full border-2 p-0.5 has-focus-visible:outline-2 has-focus-visible:outline-accent",
                                                        active ? "border-fg" : "border-transparent"
                                                    )}
                                                >
                                                    <input
                                                        type="radio"
                                                        name="accent"
                                                        className="sr-only"
                                                        checked={active}
                                                        aria-label={t(lang, `accent.${code}`)}
                                                        onChange={() =>
                                                            void savePrefs({ accent: code })
                                                        }
                                                    />
                                                    <span
                                                        className="flex size-full items-center justify-center rounded-full border border-line"
                                                        style={{ backgroundColor: color }}
                                                    >
                                                        {active && (
                                                            <Check
                                                                aria-hidden="true"
                                                                className="size-4 text-[#000] drop-shadow-[0_0_2px_#fff]"
                                                            />
                                                        )}
                                                    </span>
                                                </label>
                                            );
                                        })}
                                    </fieldset>
                                </SettingRow>
                                <SettingRow
                                    title={t(lang, "cfg.text_size")}
                                    hint={t(lang, "cfg.text_size_hint").replace(
                                        "{screen}",
                                        `${display.width}×${display.height}`
                                    )}
                                >
                                    <Select
                                        label={t(lang, "cfg.text_size")}
                                        hideLabel
                                        size="sm"
                                        value={zoom}
                                        onChange={(e) =>
                                            void savePrefs({ zoom_pct: Number(e.target.value) })
                                        }
                                        className="w-44"
                                    >
                                        {Array.from(new Set([...ZOOM_STEPS, zoom]))
                                            .sort((a, b) => a - b)
                                            .map((pct) => (
                                                <option key={pct} value={pct}>
                                                    {pct}%
                                                </option>
                                            ))}
                                    </Select>
                                </SettingRow>
                                <SettingRow
                                    title={t(lang, "cfg.lang_title")}
                                    hint={t(lang, "cfg.lang_hint")}
                                >
                                    <Select
                                        label={t(lang, "cfg.lang_title")}
                                        hideLabel
                                        size="sm"
                                        value={lang}
                                        onChange={(e) =>
                                            void savePrefs({ lang: normalizeLang(e.target.value) })
                                        }
                                        className="w-44"
                                    >
                                        {LANG_OPTIONS.map((option) => (
                                            <option key={option.code} value={option.code}>
                                                {option.label}
                                            </option>
                                        ))}
                                    </Select>
                                </SettingRow>
                                <SwitchRow>
                                    <Switch
                                        label={
                                            <SwitchText
                                                title={t(lang, "cfg.fullscreen")}
                                                hint={t(lang, "cfg.fullscreen_hint")}
                                            />
                                        }
                                        checked={isFullscreen}
                                        onChange={() => void toggleFullscreen()}
                                    />
                                </SwitchRow>
                            </Section>

                            <Section
                                id="folders"
                                title={t(lang, "cfg.folders")}
                                action={
                                    <Button size="sm" icon={RefreshCw} onClick={() => router.reload()}>
                                        {t(lang, "cfg.check_again")}
                                    </Button>
                                }
                            >
                                {folders.map((folder) => (
                                    <SettingRow
                                        key={folder.label}
                                        title={t(lang, folder.label)}
                                        hint={folder.value}
                                    >
                                        <IconButton
                                            icon={Copy}
                                            label={`${t(lang, "btn.copy_path")}: ${t(lang, folder.label)}`}
                                            onClick={() =>
                                                void copyText(
                                                    lang,
                                                    folder.value,
                                                    t(lang, "msg.path_copied")
                                                )
                                            }
                                        />
                                    </SettingRow>
                                ))}
                                {tools.map((tool) => (
                                    <SettingRow
                                        key={tool.name}
                                        title={tool.name}
                                        hint={tool.path || t(lang, "cfg.tool_missing_hint")}
                                    >
                                        {tool.path ? (
                                            <Tag tone="ok">{t(lang, "cfg.tool_ready")}</Tag>
                                        ) : (
                                            <>
                                                <Tag tone="warn">{t(lang, "cfg.tool_missing")}</Tag>
                                                {tool.name === "yt-dlp" && (
                                                    <Button
                                                        size="sm"
                                                        disabled={installingYtDlp}
                                                        onClick={() => void installYtDlp()}
                                                    >
                                                        {t(
                                                            lang,
                                                            installingYtDlp
                                                                ? "cfg.installing"
                                                                : "cfg.install"
                                                        )}
                                                    </Button>
                                                )}
                                            </>
                                        )}
                                    </SettingRow>
                                ))}
                            </Section>

                            <CookiesPanel
                                lang={lang}
                                browser={prefs.yt_dlp_cookies_browser ?? ""}
                                file={prefs.yt_dlp_cookies_file ?? ""}
                            />

                            <Section id="updates" title={t(lang, "cfg.updates")}>
                                <SwitchRow>
                                    <Switch
                                        label={
                                            <SwitchText
                                                title={t(lang, "cfg.auto_upgrade")}
                                                hint={t(lang, "cfg.auto_upgrade_hint")}
                                            />
                                        }
                                        checked={prefs.auto_upgrade !== false}
                                        onChange={() =>
                                            void savePrefs({
                                                auto_upgrade: prefs.auto_upgrade === false,
                                            })
                                        }
                                    />
                                </SwitchRow>
                                <SettingRow
                                    title={t(lang, "cfg.version").replace(
                                        "{version}",
                                        shared.app_version ?? ""
                                    )}
                                    hint={
                                        <span title={shared.build_tag}>{shared.build_display}</span>
                                    }
                                >
                                    <Button disabled={checking} onClick={() => void checkUpdates()}>
                                        {t(lang, "cfg.check_updates")}
                                    </Button>
                                </SettingRow>
                            </Section>

                            <ErrorReportsCard
                                lang={lang}
                                enabled={prefs.error_reports !== false}
                                onToggle={(enabled) => void savePrefs({ error_reports: enabled })}
                            />
                        </div>

                        <div className="flex min-w-0 flex-col gap-5">
                            <Section
                                id="account"
                                title={t(lang, "cfg.account")}
                                note={t(lang, "cfg.signed_in_as").replace(
                                    "{name}",
                                    () => shared.auth?.username ?? ""
                                )}
                            >
                                {shared.accounts_enabled && (
                                    <>
                                        <AccountSecurityRows
                                            lang={lang}
                                            username={shared.auth?.username ?? ""}
                                        />
                                        <TwoFactorCard lang={lang} />
                                    </>
                                )}
                                <SettingRow
                                    title={t(lang, "cfg.auto_logout_title")}
                                    hint={t(lang, "cfg.auto_logout_desc")}
                                >
                                    <Select
                                        label={t(lang, "cfg.auto_logout_title")}
                                        hideLabel
                                        size="sm"
                                        value={prefs.auto_logout_mins ?? DEFAULT_AUTO_LOGOUT_MINS}
                                        onChange={(e) =>
                                            void savePrefs({
                                                auto_logout_mins: Number(e.target.value),
                                            })
                                        }
                                        className="w-44"
                                    >
                                        {AUTO_LOGOUT_OPTIONS.map((mins) => (
                                            <option key={mins} value={mins}>
                                                {logoutLabel(lang, mins)}
                                            </option>
                                        ))}
                                    </Select>
                                </SettingRow>
                                <SwitchRow>
                                    <Switch
                                        label={
                                            <SwitchText
                                                title={t(lang, "cfg.delete_title")}
                                                hint={t(lang, "cfg.delete_hint")}
                                            />
                                        }
                                        checked={sessionDelete}
                                        onChange={toggleSessionDelete}
                                    />
                                </SwitchRow>
                            </Section>
                        </div>
                    </div>
                </div>
            </div>
        </AppLayout>
    );
}

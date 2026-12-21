import React, { useEffect, useMemo, useRef, useState } from "react";
import { router, usePage } from "@inertiajs/react";
import {
    CheckCircle2,
    Film,
    FolderPlus,
    ImagePlus,
    Minimize2,
    Music,
    Pause,
    Play,
    Search,
    Settings2,
    SkipBack,
    SkipForward,
    Tag,
    Trash2,
    Upload,
    X,
} from "lucide-react";
import { AppLayout } from "../components/AppLayout";
import { ManageLibraryModal, ManageModalTab } from "../components/ManageLibraryModal";
import {
    Category,
    MAX_CATEGORIES,
    MediaAsset,
    PLAYBACK_SPEEDS,
    SharedProps,
    VaultFolder,
    formatBytes,
    formatDuration,
    getSessionDeleteEnabled,
    pushToast,
    sanitizeCategoryInput,
    sanitizeVaultFolderName,
    subscribeSessionDelete,
    validateCoverImageFile,
    vaultCoverUrl,
} from "../types";
import { normalizeLang, t } from "../i18n";

interface LibraryPageProps {
    vaults: VaultFolder[];
    assets: MediaAsset[];
    categories: Category[];
}

const FALLBACK_COLORS = [
    "#10b981",
    "#f59e0b",
    "#ec4899",
    "#14b8a6",
    "#3b82f6",
    "#8b5cf6",
    "#f43f5e",
    "#f97316",
    "#06b6d4",
    "#84cc16",
    "#eab308",
];

function playlistMonogram(name: string): string {
    const leaf = name.split("/").pop() ?? name;
    const clean = leaf.replace(/[^a-zA-Z0-9]/g, "").slice(0, 2).toUpperCase();
    return clean || "PL";
}

function playlistColor(name: string, idx: number, categories: Category[]): string {
    const linked = name.replace(/[/_-]+/g, " ").trim().toUpperCase();
    const match = categories.find((c) => c.name.toUpperCase() === linked);
    return match?.color ?? FALLBACK_COLORS[idx % FALLBACK_COLORS.length];
}

export default function Library({ vaults, assets, categories }: LibraryPageProps) {
    const { props } = usePage<{ [key: string]: unknown }>();
    const shared = props as unknown as SharedProps;
    const lang = normalizeLang(shared.prefs?.lang);

    const [selectedVaultId, setSelectedVaultId] = useState<number | "all">("all");
    const [selectedCategoryId, setSelectedCategoryId] = useState<number | "all">("all");
    const [formatFilter, setFormatFilter] = useState<"all" | "mp4" | "mp3">("all");
    const [search, setSearch] = useState("");
    const [canDelete, setCanDelete] = useState<boolean>(getSessionDeleteEnabled());

    // Playback state
    const [activeAsset, setActiveAsset] = useState<MediaAsset | null>(assets[0] ?? null);
    const [isPlaying, setIsPlaying] = useState(false);
    const [showVideoStage, setShowVideoStage] = useState(true);
    const [playbackRate, setPlaybackRate] = useState<number>(1);
    const [curTime, setCurTime] = useState(0);
    const [durTime, setDurTime] = useState(0);
    const mediaRef = useRef<HTMLVideoElement | HTMLAudioElement | null>(null);
    const heroCoverInputRef = useRef<HTMLInputElement | null>(null);

    // Modals
    const [manageOpen, setManageOpen] = useState(false);
    const [manageTab, setManageTab] = useState<ManageModalTab>("playlists");
    const [createFolderOpen, setCreateFolderOpen] = useState(false);
    const [newFolderName, setNewFolderName] = useState("");
    const [newFolderDesc, setNewFolderDesc] = useState("");
    const [createCatOpen, setCreateCatOpen] = useState(false);
    const [newCatName, setNewCatName] = useState("");
    const [editingAsset, setEditingAsset] = useState<MediaAsset | null>(null);
    const [editAssetName, setEditAssetName] = useState("");
    const [editAssetVaultId, setEditAssetVaultId] = useState<number>(0);
    const [editAssetCatId, setEditAssetCatId] = useState<number | "">("");
    const [uploadOpen, setUploadOpen] = useState(false);
    const [uploadFile, setUploadFile] = useState<File | null>(null);
    const [uploadName, setUploadName] = useState("");
    const [uploadVaultId, setUploadVaultId] = useState<number | "none">("none");
    const [uploadCatId, setUploadCatId] = useState<number | "">("");
    const [uploading, setUploading] = useState(false);
    const [compressing, setCompressing] = useState(false);

    useEffect(() => subscribeSessionDelete(setCanDelete), []);

    useEffect(() => {
        if (mediaRef.current) {
            mediaRef.current.playbackRate = playbackRate;
        }
    }, [playbackRate, activeAsset?.id]);

    const totalVaultBytes = useMemo(
        () => vaults.reduce((sum, v) => sum + v.size_bytes, 0),
        [vaults]
    );

    const selectedVault = useMemo(
        () => (selectedVaultId === "all" ? null : vaults.find((v) => v.id === selectedVaultId) ?? null),
        [vaults, selectedVaultId]
    );

    const selectedVaultIdx = useMemo(
        () => (selectedVault ? vaults.findIndex((v) => v.id === selectedVault.id) : 0),
        [vaults, selectedVault]
    );

    const playlistScope = useMemo(
        () =>
            selectedVaultId === "all"
                ? assets
                : assets.filter((a) => a.vault_id === selectedVaultId),
        [assets, selectedVaultId]
    );

    const mp4Count = useMemo(
        () => playlistScope.filter((a) => a.format.toLowerCase() !== "mp3").length,
        [playlistScope]
    );
    const mp3Count = useMemo(
        () => playlistScope.filter((a) => a.format.toLowerCase() === "mp3").length,
        [playlistScope]
    );
    const scopeDuration = useMemo(
        () => playlistScope.reduce((acc, a) => acc + Math.max(0, a.duration_secs), 0),
        [playlistScope]
    );
    const uncompressedCount = useMemo(
        () => playlistScope.filter((a) => !a.compressed).length,
        [playlistScope]
    );
    const scopeSize = selectedVault ? selectedVault.size_bytes : totalVaultBytes;

    const tracks = useMemo(() => {
        const q = search.trim().toLowerCase();
        return playlistScope.filter((a) => {
            if (selectedCategoryId !== "all" && a.category_id !== selectedCategoryId) return false;
            if (formatFilter === "mp4" && a.format.toLowerCase() === "mp3") return false;
            if (formatFilter === "mp3" && a.format.toLowerCase() !== "mp3") return false;
            if (
                q &&
                !a.title.toLowerCase().includes(q) &&
                !a.file_name.toLowerCase().includes(q) &&
                !a.category_name.toLowerCase().includes(q)
            ) {
                return false;
            }
            return true;
        });
    }, [playlistScope, selectedCategoryId, formatFilter, search]);

    const playTrack = (asset: MediaAsset) => {
        const isVideo = asset.format.toLowerCase() !== "mp3";
        setActiveAsset(asset);
        if (isVideo) setShowVideoStage(true);
        setCurTime(0);
        setDurTime(asset.duration_secs);
        setTimeout(() => {
            if (mediaRef.current) {
                mediaRef.current.playbackRate = playbackRate;
                mediaRef.current.play().catch(() => {});
            }
        }, 40);
    };

    const togglePlayPause = () => {
        if (!activeAsset) {
            if (tracks[0]) playTrack(tracks[0]);
            return;
        }
        const el = mediaRef.current;
        if (!el) return;
        if (el.paused) {
            el.play().catch(() => {});
        } else {
            el.pause();
        }
    };

    const stepTrack = (delta: number) => {
        if (tracks.length === 0) return;
        const curIdx = activeAsset ? tracks.findIndex((x) => x.id === activeAsset.id) : -1;
        const nextIdx =
            curIdx < 0 ? 0 : (curIdx + delta + tracks.length) % tracks.length;
        playTrack(tracks[nextIdx]);
    };

    const handleExtractMp3 = async (assetId: number) => {
        const res = await fetch(`/api/v1/assets/${assetId}/extract-mp3`, { method: "POST" });
        const data = await res.json();
        if (!res.ok) {
            pushToast("error", data.error || "Failed to extract .mp3 audio.");
            return;
        }
        pushToast("success", "Audio (.mp3) saved into playlist audio/ folder.");
        router.reload();
    };

    const handleDeleteAsset = async (asset: MediaAsset) => {
        if (!confirm(`Delete "${asset.file_name}" permanently from disk and SQLite?`)) return;
        const res = await fetch(`/api/v1/assets/${asset.id}`, { method: "DELETE" });
        if (!res.ok) {
            pushToast("error", "Failed to delete asset.");
            return;
        }
        if (activeAsset?.id === asset.id) {
            setActiveAsset(null);
            setIsPlaying(false);
        }
        pushToast("success", "Asset deleted.");
        router.reload();
    };

    const handleCreateFolder = async (e: React.FormEvent) => {
        e.preventDefault();
        const clean = sanitizeVaultFolderName(newFolderName);
        if (!clean) {
            pushToast("error", "Playlist folder name must use snake_case.");
            return;
        }
        const res = await fetch("/api/v1/vaults", {
            method: "POST",
            headers: { "Content-Type": "application/json" },
            body: JSON.stringify({ name: clean, description: newFolderDesc }),
        });
        const data = await res.json();
        if (!res.ok) {
            pushToast("error", data.error || "Failed to create playlist.");
            return;
        }
        setCreateFolderOpen(false);
        setNewFolderName("");
        setNewFolderDesc("");
        pushToast("success", `Playlist 'exports/${clean}/' created.`);
        router.reload();
    };

    const handleCreateCategory = async (e: React.FormEvent) => {
        e.preventDefault();
        const clean = sanitizeCategoryInput(newCatName).trim();
        if (!clean) {
            pushToast("error", "Category name cannot be empty.");
            return;
        }
        const res = await fetch("/api/v1/categories", {
            method: "POST",
            headers: { "Content-Type": "application/json" },
            body: JSON.stringify({ name: clean }),
        });
        const data = await res.json();
        if (!res.ok) {
            pushToast("error", data.error || "Failed to create category.");
            return;
        }
        setCreateCatOpen(false);
        setNewCatName("");
        pushToast("success", `Category '${data.category?.name ?? clean}' created.`);
        router.reload();
    };

    const openEditAsset = (asset: MediaAsset) => {
        setEditingAsset(asset);
        setEditAssetName(asset.title);
        setEditAssetVaultId(asset.vault_id);
        setEditAssetCatId(asset.category_id ?? "");
    };

    const openUploadModal = () => {
        setUploadFile(null);
        setUploadName("");
        setUploadVaultId(selectedVaultId === "all" ? "none" : selectedVaultId);
        setUploadCatId(selectedCategoryId === "all" ? "" : selectedCategoryId);
        setUploadOpen(true);
    };

    const handleUploadMedia = async (e: React.FormEvent) => {
        e.preventDefault();
        if (!uploadFile) {
            pushToast("warning", "Select a video or audio file first.");
            return;
        }
        setUploading(true);
        try {
            const form = new FormData();
            form.append("media", uploadFile);
            if (uploadVaultId !== "none") {
                form.append("vault_id", String(uploadVaultId));
            }
            if (uploadCatId !== "") {
                form.append("category_id", String(uploadCatId));
            }
            if (uploadName.trim()) {
                form.append("custom_name", uploadName.trim());
            }
            const res = await fetch("/api/v1/assets/upload", {
                method: "POST",
                body: form,
            });
            const data = await res.json();
            if (!res.ok) {
                pushToast("error", data.error || "Upload failed.");
                return;
            }
            setUploadOpen(false);
            pushToast(
                "success",
                `Uploaded '${data.asset?.file_name ?? uploadFile.name}'${
                    data.asset?.compressed ? " (✓ Compressed)" : ""
                }.`
            );
            router.reload();
        } finally {
            setUploading(false);
        }
    };

    const handleCompressMedia = async () => {
        if (compressing) return;
        if (uncompressedCount === 0) {
            pushToast("success", "All videos and .mp3 audios here are already compressed ✓");
            return;
        }
        setCompressing(true);
        try {
            const res = await fetch("/api/v1/assets/compress", {
                method: "POST",
                headers: { "Content-Type": "application/json" },
                body: JSON.stringify({
                    vault_id: selectedVaultId === "all" ? null : selectedVaultId,
                }),
            });
            const data = await res.json();
            if (!res.ok) {
                pushToast("error", data.error || "Compression failed.");
                return;
            }
            pushToast(
                "success",
                `Compressed ${data.compressed_count ?? 0} item(s) · Saved ${formatBytes(
                    data.saved_bytes ?? 0
                )} (skipped ${data.skipped_already_compressed ?? 0} already ✓).`
            );
            router.reload();
        } finally {
            setCompressing(false);
        }
    };

    const handleHeroCoverUpload = async (e: React.ChangeEvent<HTMLInputElement>) => {
        const file = e.target.files?.[0];
        e.target.value = "";
        if (!file || !selectedVault) return;
        const err = await validateCoverImageFile(file);
        if (err) {
            pushToast("error", err);
            return;
        }
        const form = new FormData();
        form.append("cover", file);
        const res = await fetch(`/api/v1/vaults/${selectedVault.id}/cover`, {
            method: "POST",
            body: form,
        });
        const data = await res.json();
        if (!res.ok) {
            pushToast("error", data.error || "Failed to import playlist cover.");
            return;
        }
        pushToast(
            "success",
            `Cover updated for '${selectedVault.name}' (${data.width}×${data.height}).`
        );
        router.reload();
    };

    const handleSaveEditAsset = async (e: React.FormEvent) => {
        e.preventDefault();
        if (!editingAsset) return;
        const res = await fetch(`/api/v1/assets/${editingAsset.id}`, {
            method: "PUT",
            headers: { "Content-Type": "application/json" },
            body: JSON.stringify({
                title: editAssetName,
                file_stem: editAssetName,
                vault_id: editAssetVaultId,
                category_id: editAssetCatId === "" ? null : Number(editAssetCatId),
            }),
        });
        const data = await res.json();
        if (!res.ok) {
            pushToast("error", data.error || "Failed to update track.");
            return;
        }
        setEditingAsset(null);
        pushToast("success", "Track renamed/moved cleanly.");
        router.reload();
    };

    const heroColor = selectedVault
        ? playlistColor(selectedVault.name, selectedVaultIdx, categories)
        : "#1db954";

    const headerActions = (
        <>
            <button
                type="button"
                onClick={openUploadModal}
                className="inline-flex items-center gap-1.5 rounded-xl bg-emerald-600 px-3.5 py-2 text-xs font-bold text-white shadow-md transition hover:bg-emerald-500"
            >
                <Upload className="h-4 w-4" />
                {t(lang, "btn.upload_media")}
            </button>
            <button
                type="button"
                disabled={compressing}
                onClick={handleCompressMedia}
                className={`inline-flex items-center gap-1.5 rounded-xl border px-3.5 py-2 text-xs font-bold transition disabled:opacity-50 ${
                    uncompressedCount > 0
                        ? "border-amber-500/70 bg-amber-500/15 text-amber-700 hover:bg-amber-500/25 dark:text-amber-300"
                        : "border-emerald-500/50 bg-emerald-500/10 text-emerald-700 dark:text-emerald-300"
                }`}
            >
                {uncompressedCount > 0 ? (
                    <Minimize2 className="h-4 w-4" />
                ) : (
                    <CheckCircle2 className="h-4 w-4" />
                )}
                {compressing
                    ? "Compressing..."
                    : uncompressedCount > 0
                      ? `${t(lang, "btn.compress_media")} (${uncompressedCount})`
                      : `✓ ${t(lang, "lbl.compressed")}`}
            </button>
            <button
                type="button"
                onClick={() => {
                    setManageTab("playlists");
                    setManageOpen(true);
                }}
                className="inline-flex items-center gap-1.5 rounded-xl border border-slate-300 bg-white px-3.5 py-2 text-xs font-bold text-black transition hover:bg-slate-100 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-100 dark:hover:bg-slate-800"
            >
                <Settings2 className="h-4 w-4" />
                {t(lang, "lib.manage_btn")}
            </button>
            <button
                type="button"
                onClick={() => setCreateFolderOpen(true)}
                className="inline-flex items-center gap-1.5 rounded-xl bg-black px-3.5 py-2 text-xs font-bold text-white shadow-md transition hover:opacity-90 dark:bg-white dark:text-black"
            >
                <FolderPlus className="h-4 w-4" />
                {t(lang, "btn.create_folder")}
            </button>
            <button
                type="button"
                onClick={() => setCreateCatOpen(true)}
                className="inline-flex items-center gap-1.5 rounded-xl border border-slate-300 bg-white px-3.5 py-2 text-xs font-bold text-black transition hover:bg-slate-100 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-100 dark:hover:bg-slate-800"
            >
                <Tag className="h-4 w-4" />
                {t(lang, "btn.create_category")}
            </button>
        </>
    );

    const activeIsMp4 = activeAsset ? activeAsset.format.toLowerCase() !== "mp3" : false;

    return (
        <AppLayout
            active="library"
            title={t(lang, "nav.library")}
            subtitle={t(lang, "sub.library")}
            headerActions={headerActions}
        >
            <div className="grid items-start gap-5 xl:grid-cols-12">
                {/* LEFT RAIL: Spotify Playlists (exports/ folders) + Categories */}
                <aside className="rounded-2xl border border-slate-200 bg-white p-3.5 shadow-xs xl:col-span-3 dark:border-slate-800 dark:bg-slate-900/70">
                    <div className="mb-3 flex items-center justify-between px-1">
                        <span className="text-xs font-bold uppercase tracking-wider text-slate-500 dark:text-slate-400">
                            {t(lang, "lib.playlists")} ({vaults.length})
                        </span>
                        <button
                            type="button"
                            onClick={() => {
                                setManageTab("playlists");
                                setManageOpen(true);
                            }}
                            className="text-xs font-semibold text-emerald-700 hover:underline dark:text-emerald-400"
                        >
                            {t(lang, "btn.edit")}
                        </button>
                    </div>

                    {/* All Playlists */}
                    <button
                        type="button"
                        onClick={() => setSelectedVaultId("all")}
                        className={`mb-2 flex w-full items-center gap-3 rounded-xl border p-2.5 text-left transition ${
                            selectedVaultId === "all"
                                ? "border-emerald-500 bg-emerald-50 dark:bg-emerald-950/40"
                                : "border-slate-200 bg-slate-50 hover:bg-slate-100 dark:border-slate-800 dark:bg-slate-950/60 dark:hover:bg-slate-800/70"
                        }`}
                    >
                        <div className="flex h-10 w-10 shrink-0 items-center justify-center rounded-lg bg-emerald-600 text-xs font-extrabold text-white">
                            ALL
                        </div>
                        <div className="min-w-0 flex-1">
                            <div className="truncate text-xs font-bold">
                                {t(lang, "lib.all_playlists")}
                            </div>
                            <div className="truncate text-[11px] text-slate-600 dark:text-slate-400">
                                {assets.length} items · {formatBytes(totalVaultBytes)}
                            </div>
                        </div>
                    </button>

                    {/* Playlists List from exports/ */}
                    <div className="max-h-[420px] space-y-1.5 overflow-y-auto pr-0.5">
                        {vaults.map((v, idx) => {
                            const active = selectedVaultId === v.id;
                            const vMp4 = assets.filter(
                                (a) => a.vault_id === v.id && a.format.toLowerCase() !== "mp3"
                            ).length;
                            const vMp3 = assets.filter(
                                (a) => a.vault_id === v.id && a.format.toLowerCase() === "mp3"
                            ).length;
                            const col = playlistColor(v.name, idx, categories);
                            const coverUrl = vaultCoverUrl(v);
                            return (
                                <button
                                    key={v.id}
                                    type="button"
                                    onClick={() => setSelectedVaultId(v.id)}
                                    className={`flex w-full items-center gap-3 rounded-xl border p-2 text-left transition ${
                                        active
                                            ? "border-emerald-500 bg-emerald-50 dark:bg-emerald-950/40"
                                            : "border-slate-200 bg-white hover:bg-slate-100 dark:border-slate-800/80 dark:bg-slate-950/40 dark:hover:bg-slate-800/70"
                                    }`}
                                >
                                    <div
                                        className="flex h-10 w-10 shrink-0 items-center justify-center overflow-hidden rounded-lg text-xs font-extrabold text-white"
                                        style={{ backgroundColor: col }}
                                    >
                                        {coverUrl ? (
                                            <img
                                                src={coverUrl}
                                                alt={v.name}
                                                className="h-full w-full object-cover"
                                            />
                                        ) : (
                                            playlistMonogram(v.name)
                                        )}
                                    </div>
                                    <div className="min-w-0 flex-1">
                                        <div className="flex items-center justify-between gap-1">
                                            <span className="truncate text-xs font-bold">
                                                {v.name}
                                            </span>
                                            <span className="shrink-0 text-[10px] font-semibold text-slate-500 dark:text-slate-400">
                                                {formatBytes(v.size_bytes)}
                                            </span>
                                        </div>
                                        <div className="truncate text-[11px] text-slate-500 dark:text-slate-400">
                                            {vMp4} mp4 · {vMp3} mp3
                                        </div>
                                    </div>
                                </button>
                            );
                        })}
                    </div>

                    {/* Categories */}
                    <div className="mt-4 border-t border-slate-200 pt-3 dark:border-slate-800">
                        <div className="mb-2 flex items-center justify-between px-1">
                            <span className="text-[11px] font-bold uppercase tracking-wider text-slate-500 dark:text-slate-400">
                                Categories ({categories.length}/{MAX_CATEGORIES})
                            </span>
                            <button
                                type="button"
                                onClick={() => {
                                    setManageTab("categories");
                                    setManageOpen(true);
                                }}
                                className="text-xs font-semibold text-emerald-700 hover:underline dark:text-emerald-400"
                            >
                                {t(lang, "btn.edit")}
                            </button>
                        </div>
                        <div className="flex flex-wrap gap-1.5">
                            <button
                                type="button"
                                onClick={() => setSelectedCategoryId("all")}
                                className={`rounded-full border px-2.5 py-1 text-[10px] font-bold transition ${
                                    selectedCategoryId === "all"
                                        ? "border-black bg-black text-white dark:border-white dark:bg-white dark:text-black"
                                        : "border-slate-300 bg-slate-50 text-black dark:border-slate-700 dark:bg-slate-950 dark:text-slate-200"
                                }`}
                            >
                                ALL
                            </button>
                            {categories.map((cat) => {
                                const active = selectedCategoryId === cat.id;
                                return (
                                    <button
                                        key={cat.id}
                                        type="button"
                                        onClick={() =>
                                            setSelectedCategoryId(active ? "all" : cat.id)
                                        }
                                        className={`inline-flex items-center gap-1.5 rounded-full border px-2.5 py-1 text-[10px] font-bold transition ${
                                            active
                                                ? "border-emerald-500 bg-emerald-50 text-emerald-900 dark:bg-emerald-950/60 dark:text-emerald-200"
                                                : "border-slate-300 bg-white text-black hover:bg-slate-100 dark:border-slate-700 dark:bg-slate-950 dark:text-slate-200 dark:hover:bg-slate-800"
                                        }`}
                                    >
                                        <span
                                            className="h-2 w-2 rounded-full"
                                            style={{ backgroundColor: cat.color }}
                                        />
                                        {cat.name}
                                    </button>
                                );
                            })}
                        </div>
                    </div>
                </aside>

                {/* CENTER STAGE: Spotify Playlist Hero + Search + Tracklist */}
                <section
                    className={`min-w-0 space-y-4 ${
                        showVideoStage ? "xl:col-span-5" : "xl:col-span-9"
                    }`}
                >
                    {/* Spotify Hero Card */}
                    <div className="rounded-2xl border border-emerald-200 bg-emerald-50/70 p-4 dark:border-emerald-900/60 dark:bg-emerald-950/25">
                        <div className="flex flex-col gap-4 sm:flex-row sm:items-center">
                            <div
                                className="flex h-24 w-24 shrink-0 flex-col items-center justify-center overflow-hidden rounded-2xl text-white shadow-lg"
                                style={{ backgroundColor: heroColor }}
                            >
                                {selectedVault && vaultCoverUrl(selectedVault) ? (
                                    <img
                                        src={vaultCoverUrl(selectedVault) ?? ""}
                                        alt={selectedVault.name}
                                        className="h-full w-full object-cover"
                                    />
                                ) : (
                                    <>
                                        <span className="text-3xl font-black tracking-tight">
                                            {selectedVault
                                                ? playlistMonogram(selectedVault.name)
                                                : "ALL"}
                                        </span>
                                        <span className="mt-1 text-[10px] font-bold tracking-widest opacity-90">
                                            MP4 + MP3
                                        </span>
                                    </>
                                )}
                            </div>
                            <div className="min-w-0 flex-1 space-y-2">
                                <div className="text-xs font-extrabold uppercase tracking-wider text-emerald-700 dark:text-emerald-400">
                                    {selectedVault
                                        ? `PLAYLIST · exports/${selectedVault.name}/`
                                        : "LIBRARY · exports/"}
                                </div>
                                <h2 className="truncate text-2xl font-black tracking-tight">
                                    {selectedVault
                                        ? selectedVault.name
                                        : t(lang, "lib.all_playlists")}
                                </h2>
                                <p className="text-xs text-slate-700 dark:text-slate-300">
                                    {selectedVault?.description
                                        ? `${selectedVault.description} · `
                                        : ""}
                                    {playlistScope.length} items ({mp4Count} .mp4 · {mp3Count} .mp3)
                                    · {formatDuration(scopeDuration)} · {formatBytes(scopeSize)}
                                </p>
                                <div className="flex flex-wrap items-center gap-2 pt-1">
                                    <button
                                        type="button"
                                        onClick={() => {
                                            if (activeAsset && isPlaying) {
                                                togglePlayPause();
                                            } else if (tracks[0]) {
                                                playTrack(tracks[0]);
                                            }
                                        }}
                                        className="inline-flex items-center gap-2 rounded-full bg-emerald-600 px-5 py-2 text-xs font-extrabold text-white shadow-md transition hover:bg-emerald-500"
                                    >
                                        {isPlaying ? (
                                            <Pause className="h-4 w-4" />
                                        ) : (
                                            <Play className="h-4 w-4" />
                                        )}
                                        {isPlaying ? t(lang, "btn.pause") : t(lang, "btn.play")}
                                    </button>
                                    <button
                                        type="button"
                                        onClick={() => setFormatFilter("all")}
                                        className={`rounded-full border px-3.5 py-1.5 text-xs font-bold transition ${
                                            formatFilter === "all"
                                                ? "border-black bg-black text-white dark:border-white dark:bg-white dark:text-black"
                                                : "border-slate-300 bg-white text-black dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200"
                                        }`}
                                    >
                                        All ({playlistScope.length})
                                    </button>
                                    <button
                                        type="button"
                                        onClick={() => setFormatFilter("mp4")}
                                        className={`rounded-full border px-3.5 py-1.5 text-xs font-bold transition ${
                                            formatFilter === "mp4"
                                                ? "border-black bg-black text-white dark:border-white dark:bg-white dark:text-black"
                                                : "border-slate-300 bg-white text-black dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200"
                                        }`}
                                    >
                                        {t(lang, "lib.videos_only")} ({mp4Count})
                                    </button>
                                    <button
                                        type="button"
                                        onClick={() => setFormatFilter("mp3")}
                                        className={`rounded-full border px-3.5 py-1.5 text-xs font-bold transition ${
                                            formatFilter === "mp3"
                                                ? "border-black bg-black text-white dark:border-white dark:bg-white dark:text-black"
                                                : "border-slate-300 bg-white text-black dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200"
                                        }`}
                                    >
                                        {t(lang, "lib.audios_only")} ({mp3Count})
                                    </button>
                                    {selectedVault && (
                                        <>
                                            <input
                                                ref={heroCoverInputRef}
                                                type="file"
                                                accept="image/png,image/jpeg,image/webp"
                                                onChange={handleHeroCoverUpload}
                                                className="hidden"
                                            />
                                            <button
                                                type="button"
                                                onClick={() => heroCoverInputRef.current?.click()}
                                                className="inline-flex items-center gap-1.5 rounded-full border border-slate-300 bg-white px-3.5 py-1.5 text-xs font-bold text-black hover:bg-slate-100 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200 dark:hover:bg-slate-800"
                                            >
                                                <ImagePlus className="h-3.5 w-3.5" />
                                                {t(lang, "lib.cover_import")}
                                            </button>
                                        </>
                                    )}
                                    <button
                                        type="button"
                                        onClick={() => {
                                            setManageTab("playlists");
                                            setManageOpen(true);
                                        }}
                                        className="inline-flex items-center gap-1.5 rounded-full border border-slate-300 bg-white px-3.5 py-1.5 text-xs font-bold text-black hover:bg-slate-100 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200 dark:hover:bg-slate-800"
                                    >
                                        <Settings2 className="h-3.5 w-3.5" />
                                        Edit / Move
                                    </button>
                                </div>
                            </div>
                        </div>
                    </div>

                    {/* Hidden media element fallback ONLY when right Video Preview panel is collapsed */}
                    {!showVideoStage && activeAsset && activeIsMp4 && (
                        <video
                            key={activeAsset.id}
                            ref={(el) => {
                                if (activeIsMp4) mediaRef.current = el;
                            }}
                            src={`/media/${activeAsset.id}`}
                            className="hidden"
                            onPlay={() => setIsPlaying(true)}
                            onPause={() => setIsPlaying(false)}
                            onTimeUpdate={(e) => setCurTime(e.currentTarget.currentTime)}
                            onLoadedMetadata={(e) => {
                                e.currentTarget.playbackRate = playbackRate;
                                setDurTime(e.currentTarget.duration || activeAsset.duration_secs);
                            }}
                            onEnded={() => stepTrack(1)}
                        />
                    )}
                    {!showVideoStage && activeAsset && !activeIsMp4 && (
                        <audio
                            key={activeAsset.id}
                            ref={(el) => {
                                if (!activeIsMp4) mediaRef.current = el;
                            }}
                            src={`/media/${activeAsset.id}`}
                            className="hidden"
                            onPlay={() => setIsPlaying(true)}
                            onPause={() => setIsPlaying(false)}
                            onTimeUpdate={(e) => setCurTime(e.currentTarget.currentTime)}
                            onLoadedMetadata={(e) => {
                                e.currentTarget.playbackRate = playbackRate;
                                setDurTime(e.currentTarget.duration || activeAsset.duration_secs);
                            }}
                            onEnded={() => stepTrack(1)}
                        />
                    )}

                    {/* Search Bar */}
                    <div className="flex items-center gap-3 rounded-xl border border-slate-200 bg-white px-3 py-2 dark:border-slate-800 dark:bg-slate-900/70">
                        <Search className="h-4 w-4 text-slate-400" />
                        <input
                            type="text"
                            value={search}
                            onChange={(e) => setSearch(e.target.value)}
                            placeholder="Filter tracks by title, filename, or category..."
                            className="flex-1 bg-transparent text-sm text-black outline-none placeholder:text-slate-400 dark:text-white"
                        />
                        <span className="text-xs font-semibold text-slate-500 dark:text-slate-400">
                            {tracks.length} / {playlistScope.length}
                        </span>
                    </div>

                    {/* Spotify Tracklist Table */}
                    <div className="overflow-hidden rounded-2xl border border-slate-200 bg-white dark:border-slate-800 dark:bg-slate-900/70">
                        <div className="overflow-x-auto">
                            <table className="w-full text-left text-sm">
                                <thead className="border-b border-slate-200 bg-slate-50 text-[11px] font-bold uppercase tracking-wider text-slate-500 dark:border-slate-800 dark:bg-slate-950/60 dark:text-slate-400">
                                    <tr>
                                        <th className="w-10 px-4 py-2.5">#</th>
                                        <th className="px-3 py-2.5">Title</th>
                                        <th className="px-3 py-2.5">Format</th>
                                        <th className="px-3 py-2.5">Category</th>
                                        <th className="px-3 py-2.5">Time</th>
                                        <th className="px-3 py-2.5">Size</th>
                                        <th className="px-4 py-2.5 text-right">Actions</th>
                                    </tr>
                                </thead>
                                <tbody className="divide-y divide-slate-100 dark:divide-slate-800/80">
                                    {tracks.length === 0 ? (
                                        <tr>
                                            <td
                                                colSpan={7}
                                                className="px-6 py-10 text-center text-sm text-slate-500 dark:text-slate-400"
                                            >
                                                No .mp4 videos or .mp3 audios in this playlist yet.
                                            </td>
                                        </tr>
                                    ) : (
                                        tracks.map((asset, idx) => {
                                            const active = activeAsset?.id === asset.id;
                                            const isMp4 = asset.format.toLowerCase() !== "mp3";
                                            return (
                                                <tr
                                                    key={asset.id}
                                                    onClick={() => playTrack(asset)}
                                                    className={`cursor-pointer transition ${
                                                        active
                                                            ? "bg-emerald-50 dark:bg-emerald-950/40"
                                                            : "hover:bg-slate-50 dark:hover:bg-slate-800/50"
                                                    }`}
                                                >
                                                    <td className="px-4 py-2.5 text-xs font-bold text-slate-500">
                                                        {active && isPlaying ? (
                                                            <span className="text-emerald-600 dark:text-emerald-400">
                                                                ▶
                                                            </span>
                                                        ) : (
                                                            idx + 1
                                                        )}
                                                    </td>
                                                    <td className="px-3 py-2.5">
                                                        <div className="flex items-center gap-3">
                                                            <div
                                                                className={`flex h-9 w-9 shrink-0 items-center justify-center rounded-lg ${
                                                                    isMp4
                                                                        ? "bg-blue-100 text-blue-700 dark:bg-blue-950 dark:text-blue-300"
                                                                        : "bg-purple-100 text-purple-700 dark:bg-purple-950 dark:text-purple-300"
                                                                }`}
                                                            >
                                                                {isMp4 ? (
                                                                    <Film className="h-4 w-4" />
                                                                ) : (
                                                                    <Music className="h-4 w-4" />
                                                                )}
                                                            </div>
                                                            <div className="min-w-0">
                                                                <div
                                                                    className={`truncate font-semibold ${
                                                                        active
                                                                            ? "text-emerald-700 dark:text-emerald-400"
                                                                            : ""
                                                                    }`}
                                                                >
                                                                    {asset.file_name}
                                                                </div>
                                                                <div className="truncate text-[11px] text-slate-500 dark:text-slate-400">
                                                                    exports/{asset.vault_name}/
                                                                    {isMp4 ? "video" : "audio"}/
                                                                </div>
                                                            </div>
                                                        </div>
                                                    </td>
                                                    <td className="px-3 py-2.5">
                                                        <div className="inline-flex items-center gap-1">
                                                            <span
                                                                className={`rounded-full px-2.5 py-0.5 text-[10px] font-bold uppercase ${
                                                                    isMp4
                                                                        ? "bg-blue-100 text-blue-700 dark:bg-blue-950 dark:text-blue-300"
                                                                        : "bg-purple-100 text-purple-700 dark:bg-purple-950 dark:text-purple-300"
                                                                }`}
                                                            >
                                                                .{asset.format}
                                                            </span>
                                                            {asset.compressed && (
                                                                <span
                                                                    title={t(lang, "lbl.compressed")}
                                                                    className="inline-flex items-center gap-0.5 rounded-full bg-emerald-600 px-1.5 py-0.5 text-[10px] font-extrabold text-white"
                                                                >
                                                                    ✓
                                                                </span>
                                                            )}
                                                        </div>
                                                    </td>
                                                    <td className="px-3 py-2.5">
                                                        <span className="inline-flex items-center gap-1.5 rounded-full border border-slate-200 bg-slate-50 px-2.5 py-0.5 text-[11px] font-bold dark:border-slate-700 dark:bg-slate-950">
                                                            <span
                                                                className="h-2 w-2 rounded-full"
                                                                style={{
                                                                    backgroundColor:
                                                                        asset.category_color,
                                                                }}
                                                            />
                                                            {asset.category_name}
                                                        </span>
                                                    </td>
                                                    <td className="px-3 py-2.5 text-xs text-slate-600 dark:text-slate-400">
                                                        {formatDuration(asset.duration_secs)}
                                                    </td>
                                                    <td className="px-3 py-2.5 text-xs font-semibold">
                                                        {formatBytes(asset.size_bytes)}
                                                    </td>
                                                    <td
                                                        className="px-4 py-2.5 text-right"
                                                        onClick={(e) => e.stopPropagation()}
                                                    >
                                                        <div className="inline-flex items-center gap-1.5">
                                                            <button
                                                                type="button"
                                                                onClick={() => openEditAsset(asset)}
                                                                className="rounded-lg border border-slate-300 px-2.5 py-1 text-[11px] font-bold hover:bg-slate-100 dark:border-slate-700 dark:hover:bg-slate-800"
                                                            >
                                                                Move
                                                            </button>
                                                            {isMp4 && (
                                                                <button
                                                                    type="button"
                                                                    onClick={() =>
                                                                        handleExtractMp3(asset.id)
                                                                    }
                                                                    className="rounded-lg border border-slate-300 px-2 py-1 text-[11px] font-bold hover:bg-slate-100 dark:border-slate-700 dark:hover:bg-slate-800"
                                                                >
                                                                    MP3
                                                                </button>
                                                            )}
                                                            {canDelete && (
                                                                <button
                                                                    type="button"
                                                                    onClick={() =>
                                                                        handleDeleteAsset(asset)
                                                                    }
                                                                    className="rounded-lg border border-rose-400/60 p-1 text-rose-600 hover:bg-rose-600 hover:text-white dark:text-rose-400"
                                                                >
                                                                    <Trash2 className="h-3.5 w-3.5" />
                                                                </button>
                                                            )}
                                                        </div>
                                                    </td>
                                                </tr>
                                            );
                                        })
                                    )}
                                </tbody>
                            </table>
                        </div>
                    </div>

                    {/* Sticky Spotify Now Playing Bar */}
                    {activeAsset && (
                        <div className="sticky bottom-3 flex flex-wrap items-center justify-between gap-4 rounded-2xl border border-emerald-500 bg-white/95 px-4 py-3 shadow-xl backdrop-blur dark:bg-slate-950/95">
                            <div className="flex min-w-0 items-center gap-3 sm:w-64">
                                <div className="flex h-11 w-11 shrink-0 items-center justify-center rounded-xl bg-emerald-600 text-white">
                                    {activeIsMp4 ? (
                                        <Film className="h-5 w-5" />
                                    ) : (
                                        <Music className="h-5 w-5" />
                                    )}
                                </div>
                                <div className="min-w-0">
                                    <div className="truncate text-xs font-bold">
                                        {activeAsset.file_name}
                                    </div>
                                    <div className="truncate text-[11px] text-slate-500 dark:text-slate-400">
                                        Playlist: {activeAsset.vault_name} ·{" "}
                                        {activeAsset.category_name}
                                    </div>
                                </div>
                            </div>

                            <div className="flex flex-1 flex-col items-center gap-1.5">
                                <div className="flex items-center gap-3">
                                    <button
                                        type="button"
                                        onClick={() => stepTrack(-1)}
                                        className="rounded-full p-1.5 text-slate-500 hover:bg-slate-100 hover:text-black dark:hover:bg-slate-800 dark:hover:text-white"
                                    >
                                        <SkipBack className="h-4 w-4" />
                                    </button>
                                    <button
                                        type="button"
                                        onClick={togglePlayPause}
                                        className="flex h-9 w-9 items-center justify-center rounded-full bg-emerald-600 text-white shadow hover:bg-emerald-500"
                                    >
                                        {isPlaying ? (
                                            <Pause className="h-4 w-4" />
                                        ) : (
                                            <Play className="h-4 w-4" />
                                        )}
                                    </button>
                                    <button
                                        type="button"
                                        onClick={() => stepTrack(1)}
                                        className="rounded-full p-1.5 text-slate-500 hover:bg-slate-100 hover:text-black dark:hover:bg-slate-800 dark:hover:text-white"
                                    >
                                        <SkipForward className="h-4 w-4" />
                                    </button>
                                </div>
                                <div className="flex w-full max-w-md items-center gap-2 text-[10px] font-semibold text-slate-500 dark:text-slate-400">
                                    <span>{formatDuration(curTime)}</span>
                                    <input
                                        type="range"
                                        min={0}
                                        max={Math.max(durTime, activeAsset.duration_secs, 1)}
                                        step={0.1}
                                        value={curTime}
                                        onChange={(e) => {
                                            const v = Number(e.target.value);
                                            setCurTime(v);
                                            if (mediaRef.current) mediaRef.current.currentTime = v;
                                        }}
                                        className="h-1.5 flex-1 accent-emerald-600"
                                    />
                                    <span>
                                        {formatDuration(
                                            Math.max(durTime, activeAsset.duration_secs)
                                        )}
                                    </span>
                                </div>
                            </div>

                            <div className="flex items-center gap-2">
                                <select
                                    value={playbackRate}
                                    onChange={(e) => setPlaybackRate(Number(e.target.value))}
                                    className="rounded-lg border border-slate-300 bg-slate-50 px-2 py-1 text-xs font-bold text-black dark:border-slate-700 dark:bg-slate-900 dark:text-white"
                                >
                                    {PLAYBACK_SPEEDS.map((spd) => (
                                        <option key={spd} value={spd}>
                                            {spd}x
                                        </option>
                                    ))}
                                </select>
                                <button
                                    type="button"
                                    onClick={() => setShowVideoStage((s) => !s)}
                                    className="rounded-lg border border-slate-300 px-3 py-1.5 text-xs font-bold hover:bg-slate-100 dark:border-slate-700 dark:hover:bg-slate-800"
                                >
                                    {showVideoStage ? "Video Preview: ON" : "Video Preview: OFF"}
                                </button>
                            </div>
                        </div>
                    )}
                </section>

                {/* RIGHT STICKY PANEL: Live Video Preview (.mp4) & Audio Player */}
                {showVideoStage && (
                    <aside className="space-y-4 rounded-2xl border border-emerald-500/40 bg-white p-4 shadow-sm xl:sticky xl:top-5 xl:col-span-4 dark:border-emerald-500/30 dark:bg-slate-900/80">
                        <div className="flex items-center justify-between gap-2">
                            <span className="text-[11px] font-extrabold uppercase tracking-wider text-emerald-700 dark:text-emerald-400">
                                {activeAsset
                                    ? activeIsMp4
                                        ? "NOW PLAYING · VIDEO PREVIEW (.MP4)"
                                        : "NOW PLAYING · AUDIO (.MP3)"
                                    : "NOW PLAYING · VIDEO PREVIEW"}
                            </span>
                            <button
                                type="button"
                                onClick={() => setShowVideoStage(false)}
                                className="rounded-lg px-2 py-0.5 text-[11px] font-bold text-slate-500 hover:bg-slate-100 hover:text-black dark:text-slate-400 dark:hover:bg-slate-800 dark:hover:text-white"
                            >
                                Hide
                            </button>
                        </div>

                        {activeAsset ? (
                            <>
                                {activeIsMp4 ? (
                                    <div className="overflow-hidden rounded-xl border border-slate-800 bg-black shadow-md">
                                        <video
                                            key={activeAsset.id}
                                            ref={(el) => {
                                                if (activeIsMp4) mediaRef.current = el;
                                            }}
                                            src={`/media/${activeAsset.id}`}
                                            poster={`/thumb/${activeAsset.id}`}
                                            controls
                                            playsInline
                                            className="aspect-video w-full bg-black object-contain"
                                            onPlay={() => setIsPlaying(true)}
                                            onPause={() => setIsPlaying(false)}
                                            onTimeUpdate={(e) =>
                                                setCurTime(e.currentTarget.currentTime)
                                            }
                                            onLoadedMetadata={(e) => {
                                                e.currentTarget.playbackRate = playbackRate;
                                                setDurTime(
                                                    e.currentTarget.duration ||
                                                        activeAsset.duration_secs
                                                );
                                            }}
                                            onEnded={() => stepTrack(1)}
                                        />
                                    </div>
                                ) : (
                                    <div className="space-y-3 rounded-xl border border-purple-300/40 bg-purple-50/70 p-4 dark:border-purple-900/50 dark:bg-purple-950/30">
                                        <div className="flex items-center gap-3">
                                            <div className="flex h-14 w-14 shrink-0 items-center justify-center rounded-xl bg-purple-600 text-white shadow">
                                                <Music className="h-7 w-7" />
                                            </div>
                                            <div className="min-w-0">
                                                <div className="text-[11px] font-bold uppercase text-purple-700 dark:text-purple-300">
                                                    AUDIO TRACK (.MP3)
                                                </div>
                                                <div className="truncate text-sm font-bold">
                                                    {activeAsset.file_name}
                                                </div>
                                            </div>
                                        </div>
                                        <audio
                                            key={activeAsset.id}
                                            ref={(el) => {
                                                if (!activeIsMp4) mediaRef.current = el;
                                            }}
                                            src={`/media/${activeAsset.id}`}
                                            controls
                                            className="w-full"
                                            onPlay={() => setIsPlaying(true)}
                                            onPause={() => setIsPlaying(false)}
                                            onTimeUpdate={(e) =>
                                                setCurTime(e.currentTarget.currentTime)
                                            }
                                            onLoadedMetadata={(e) => {
                                                e.currentTarget.playbackRate = playbackRate;
                                                setDurTime(
                                                    e.currentTarget.duration ||
                                                        activeAsset.duration_secs
                                                );
                                            }}
                                            onEnded={() => stepTrack(1)}
                                        />
                                    </div>
                                )}

                                {/* Active Track Metadata Card */}
                                <div className="space-y-2 rounded-xl border border-slate-200 bg-slate-50 p-3 dark:border-slate-800 dark:bg-slate-950/70">
                                    <div className="truncate text-sm font-bold">
                                        {activeAsset.file_name}
                                    </div>
                                    <div className="flex flex-wrap items-center gap-1.5 text-[11px] text-slate-600 dark:text-slate-400">
                                        <span className="rounded-md bg-slate-200/80 px-2 py-0.5 font-mono text-[10px] font-semibold text-black dark:bg-slate-800 dark:text-slate-200">
                                            exports/{activeAsset.vault_name}/
                                            {activeIsMp4 ? "video" : "audio"}/
                                        </span>
                                        <span className="inline-flex items-center gap-1 rounded-full border border-slate-300 px-2 py-0.5 text-[10px] font-bold dark:border-slate-700">
                                            <span
                                                className="h-2 w-2 rounded-full"
                                                style={{
                                                    backgroundColor: activeAsset.category_color,
                                                }}
                                            />
                                            {activeAsset.category_name}
                                        </span>
                                    </div>
                                    <div className="flex items-center justify-between text-xs text-slate-600 dark:text-slate-400">
                                        <span>{formatDuration(activeAsset.duration_secs)}</span>
                                        <span className="font-semibold text-black dark:text-white">
                                            {formatBytes(activeAsset.size_bytes)}
                                        </span>
                                    </div>
                                    <div className="flex flex-wrap items-center gap-2 pt-1">
                                        <button
                                            type="button"
                                            onClick={() => openEditAsset(activeAsset)}
                                            className="flex-1 rounded-lg border border-slate-300 bg-white px-2.5 py-1.5 text-xs font-bold hover:bg-slate-100 dark:border-slate-700 dark:bg-slate-900 dark:hover:bg-slate-800"
                                        >
                                            Rename / Move
                                        </button>
                                        {activeIsMp4 && (
                                            <button
                                                type="button"
                                                onClick={() => handleExtractMp3(activeAsset.id)}
                                                className="flex-1 rounded-lg border border-slate-300 bg-white px-2.5 py-1.5 text-xs font-bold hover:bg-slate-100 dark:border-slate-700 dark:bg-slate-900 dark:hover:bg-slate-800"
                                            >
                                                Save Audio .mp3
                                            </button>
                                        )}
                                        {canDelete && (
                                            <button
                                                type="button"
                                                onClick={() => handleDeleteAsset(activeAsset)}
                                                className="rounded-lg border border-rose-400/60 p-1.5 text-rose-600 hover:bg-rose-600 hover:text-white dark:text-rose-400"
                                                title={t(lang, "btn.delete")}
                                            >
                                                <Trash2 className="h-4 w-4" />
                                            </button>
                                        )}
                                    </div>
                                </div>
                            </>
                        ) : (
                            <div className="flex aspect-video flex-col items-center justify-center rounded-xl border border-dashed border-slate-300 bg-slate-50 p-6 text-center text-xs text-slate-500 dark:border-slate-700 dark:bg-slate-950/50 dark:text-slate-400">
                                <Film className="mb-2 h-7 w-7 opacity-60" />
                                Click any .mp4 video or .mp3 track in the playlist to watch the
                                live preview here.
                            </div>
                        )}
                    </aside>
                )}
            </div>

            {/* Manage Playlists & Categories Modal */}
            <ManageLibraryModal
                open={manageOpen}
                initialTab={manageTab}
                initialVaultId={selectedVaultId === "all" ? null : selectedVaultId}
                initialCategoryId={selectedCategoryId === "all" ? null : selectedCategoryId}
                vaults={vaults}
                categories={categories}
                assets={assets}
                lang={lang}
                canDelete={canDelete}
                onClose={() => setManageOpen(false)}
                onAfterVaultDeleted={(deletedId, fallbackId) => {
                    if (selectedVaultId === deletedId) {
                        setSelectedVaultId(fallbackId ?? "all");
                    }
                }}
                onAfterCategoryDeleted={(deletedId, fallbackId) => {
                    if (selectedCategoryId === deletedId) {
                        setSelectedCategoryId(fallbackId ?? "all");
                    }
                }}
            />

            {/* Upload Local Video/Audio Modal (pre-created playlist OR no playlist -> exports/outros/) */}
            {uploadOpen && (
                <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4">
                    <form
                        onSubmit={handleUploadMedia}
                        className="w-full max-w-md space-y-4 rounded-2xl border border-slate-200 bg-white p-6 text-black shadow-2xl dark:border-slate-700 dark:bg-slate-900 dark:text-white"
                    >
                        <div className="flex items-center justify-between">
                            <h3 className="text-base font-bold">{t(lang, "btn.upload_media")}</h3>
                            <button type="button" onClick={() => setUploadOpen(false)}>
                                <X className="h-5 w-5" />
                            </button>
                        </div>
                        <p className="text-xs text-slate-600 dark:text-slate-400">
                            Supports .mp4, .mov, .mkv, .webm, .avi, .m4v, .mp3, .wav, .m4a, .ogg,
                            .flac (max 10 min · auto-compressed on save).
                        </p>
                        <input
                            type="file"
                            required
                            accept=".mp4,.mov,.mkv,.webm,.avi,.m4v,.flv,.wmv,.mp3,.wav,.m4a,.ogg,.flac,.aac,.opus,video/*,audio/*"
                            onChange={(e) => setUploadFile(e.target.files?.[0] ?? null)}
                            className="w-full rounded-xl border border-slate-300 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-950"
                        />
                        <input
                            type="text"
                            value={uploadName}
                            onChange={(e) => setUploadName(e.target.value)}
                            placeholder="Optional custom name (4–128 chars)"
                            className="w-full rounded-xl border border-slate-300 bg-slate-50 px-3 py-2 text-sm dark:border-slate-700 dark:bg-slate-950"
                        />
                        <select
                            value={uploadVaultId === "none" ? "none" : String(uploadVaultId)}
                            onChange={(e) =>
                                setUploadVaultId(
                                    e.target.value === "none" ? "none" : Number(e.target.value)
                                )
                            }
                            className="w-full rounded-xl border border-slate-300 bg-slate-50 px-3 py-2 text-sm dark:border-slate-700 dark:bg-slate-950"
                        >
                            <option value="none">{t(lang, "lbl.no_playlist")}</option>
                            {vaults.map((v) => (
                                <option key={v.id} value={v.id}>
                                    Playlist: exports/{v.name}/
                                </option>
                            ))}
                        </select>
                        <select
                            value={uploadCatId}
                            onChange={(e) =>
                                setUploadCatId(
                                    e.target.value === "" ? "" : Number(e.target.value)
                                )
                            }
                            className="w-full rounded-xl border border-slate-300 bg-slate-50 px-3 py-2 text-sm dark:border-slate-700 dark:bg-slate-950"
                        >
                            <option value="">No category</option>
                            {categories.map((c) => (
                                <option key={c.id} value={c.id}>
                                    {c.name}
                                </option>
                            ))}
                        </select>
                        <div className="flex justify-end gap-2">
                            <button
                                type="button"
                                onClick={() => setUploadOpen(false)}
                                className="rounded-xl border border-slate-300 px-4 py-2 text-xs font-bold dark:border-slate-700"
                            >
                                {t(lang, "btn.cancel")}
                            </button>
                            <button
                                type="submit"
                                disabled={uploading || !uploadFile}
                                className="rounded-xl bg-emerald-600 px-4 py-2 text-xs font-bold text-white disabled:opacity-50"
                            >
                                {uploading ? "Uploading & Compressing..." : t(lang, "btn.upload_media")}
                            </button>
                        </div>
                    </form>
                </div>
            )}

            {/* Quick Create Playlist Modal */}
            {createFolderOpen && (
                <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4">
                    <form
                        onSubmit={handleCreateFolder}
                        className="w-full max-w-md space-y-4 rounded-2xl border border-slate-200 bg-white p-6 text-black shadow-2xl dark:border-slate-700 dark:bg-slate-900 dark:text-white"
                    >
                        <div className="flex items-center justify-between">
                            <h3 className="text-base font-bold">{t(lang, "btn.create_folder")}</h3>
                            <button type="button" onClick={() => setCreateFolderOpen(false)}>
                                <X className="h-5 w-5" />
                            </button>
                        </div>
                        <input
                            type="text"
                            required
                            value={newFolderName}
                            onChange={(e) => setNewFolderName(e.target.value)}
                            placeholder="playlist_name (snake_case)"
                            className="w-full rounded-xl border border-slate-300 bg-slate-50 px-3 py-2 text-sm dark:border-slate-700 dark:bg-slate-950"
                        />
                        <input
                            type="text"
                            value={newFolderDesc}
                            onChange={(e) => setNewFolderDesc(e.target.value)}
                            placeholder="Optional description"
                            className="w-full rounded-xl border border-slate-300 bg-slate-50 px-3 py-2 text-sm dark:border-slate-700 dark:bg-slate-950"
                        />
                        <div className="flex justify-end gap-2">
                            <button
                                type="button"
                                onClick={() => setCreateFolderOpen(false)}
                                className="rounded-xl border border-slate-300 px-4 py-2 text-xs font-bold dark:border-slate-700"
                            >
                                {t(lang, "btn.cancel")}
                            </button>
                            <button
                                type="submit"
                                className="rounded-xl bg-black px-4 py-2 text-xs font-bold text-white dark:bg-white dark:text-black"
                            >
                                {t(lang, "btn.create_folder")}
                            </button>
                        </div>
                    </form>
                </div>
            )}

            {/* Quick Create Category Modal */}
            {createCatOpen && (
                <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4">
                    <form
                        onSubmit={handleCreateCategory}
                        className="w-full max-w-md space-y-4 rounded-2xl border border-slate-200 bg-white p-6 text-black shadow-2xl dark:border-slate-700 dark:bg-slate-900 dark:text-white"
                    >
                        <div className="flex items-center justify-between">
                            <h3 className="text-base font-bold">
                                {t(lang, "cat.modal_title")} ({categories.length}/{MAX_CATEGORIES})
                            </h3>
                            <button type="button" onClick={() => setCreateCatOpen(false)}>
                                <X className="h-5 w-5" />
                            </button>
                        </div>
                        <input
                            type="text"
                            required
                            value={newCatName}
                            onChange={(e) => setNewCatName(sanitizeCategoryInput(e.target.value))}
                            placeholder="E.G. MEMES 2026"
                            className="w-full rounded-xl border border-slate-300 bg-slate-50 px-3 py-2 text-sm font-semibold uppercase dark:border-slate-700 dark:bg-slate-950"
                        />
                        <div className="flex justify-end gap-2">
                            <button
                                type="button"
                                onClick={() => setCreateCatOpen(false)}
                                className="rounded-xl border border-slate-300 px-4 py-2 text-xs font-bold dark:border-slate-700"
                            >
                                {t(lang, "btn.cancel")}
                            </button>
                            <button
                                type="submit"
                                className="rounded-xl bg-black px-4 py-2 text-xs font-bold text-white dark:bg-white dark:text-black"
                            >
                                {t(lang, "btn.create_category")}
                            </button>
                        </div>
                    </form>
                </div>
            )}

            {/* Rename / Move Single Track Modal */}
            {editingAsset && (
                <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4">
                    <form
                        onSubmit={handleSaveEditAsset}
                        className="w-full max-w-md space-y-4 rounded-2xl border border-slate-200 bg-white p-6 text-black shadow-2xl dark:border-slate-700 dark:bg-slate-900 dark:text-white"
                    >
                        <div className="flex items-center justify-between">
                            <h3 className="text-base font-bold">{t(lang, "btn.rename_edit")}</h3>
                            <button type="button" onClick={() => setEditingAsset(null)}>
                                <X className="h-5 w-5" />
                            </button>
                        </div>
                        <input
                            type="text"
                            required
                            value={editAssetName}
                            onChange={(e) => setEditAssetName(e.target.value)}
                            className="w-full rounded-xl border border-slate-300 bg-slate-50 px-3 py-2 text-sm dark:border-slate-700 dark:bg-slate-950"
                        />
                        <select
                            value={editAssetVaultId}
                            onChange={(e) => setEditAssetVaultId(Number(e.target.value))}
                            className="w-full rounded-xl border border-slate-300 bg-slate-50 px-3 py-2 text-sm dark:border-slate-700 dark:bg-slate-950"
                        >
                            {vaults.map((v) => (
                                <option key={v.id} value={v.id}>
                                    exports/{v.name}/
                                </option>
                            ))}
                        </select>
                        <select
                            value={editAssetCatId}
                            onChange={(e) =>
                                setEditAssetCatId(
                                    e.target.value === "" ? "" : Number(e.target.value)
                                )
                            }
                            className="w-full rounded-xl border border-slate-300 bg-slate-50 px-3 py-2 text-sm dark:border-slate-700 dark:bg-slate-950"
                        >
                            <option value="">No category</option>
                            {categories.map((c) => (
                                <option key={c.id} value={c.id}>
                                    {c.name}
                                </option>
                            ))}
                        </select>
                        <div className="flex justify-end gap-2">
                            <button
                                type="button"
                                onClick={() => setEditingAsset(null)}
                                className="rounded-xl border border-slate-300 px-4 py-2 text-xs font-bold dark:border-slate-700"
                            >
                                {t(lang, "btn.cancel")}
                            </button>
                            <button
                                type="submit"
                                className="rounded-xl bg-black px-4 py-2 text-xs font-bold text-white dark:bg-white dark:text-black"
                            >
                                {t(lang, "btn.save")}
                            </button>
                        </div>
                    </form>
                </div>
            )}
        </AppLayout>
    );
}

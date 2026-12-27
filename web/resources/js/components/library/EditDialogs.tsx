import React, { useId, useRef, useState } from "react";
import { router } from "@inertiajs/react";
import { ArrowRight, ImagePlus, Trash2 } from "lucide-react";
import {
    ApiError,
    CategoryReply,
    CoverReply,
    MovedReply,
    apiJson,
    failureText,
    jsonBody,
} from "../../api";
import { Lang, t } from "../../i18n";
import {
    Category,
    VaultFolder,
    markCoverChanged,
    pushToast,
    sanitizeCategoryInput,
    sanitizeVaultFolderName,
    validateCoverImageFile,
} from "../../types";
import { Button } from "../ui/Button";
import { Dialog } from "../ui/Dialog";
import { Field, Select } from "../ui/Field";
import { StatusBar } from "../ui/StatusBar";
import { PlaylistCover } from "./PlaylistRail";
import { categoryTitle } from "../../library";

/** One action at a time, with its failure shown inside the dialog. */
function useDialogAction(lang: Lang) {
    const [busy, setBusy] = useState(false);
    const [error, setError] = useState<string | null>(null);
    const run = async (action: () => Promise<void>) => {
        setBusy(true);
        setError(null);
        try {
            await action();
        } catch (reason) {
            setError(failureText(lang, reason));
        } finally {
            setBusy(false);
        }
    };
    return { busy, error, run };
}

/** The dialog of an item that exists: Cancel and Save below, the other actions in the body. */
function EditDialog({
    lang,
    title,
    busy,
    error,
    formId,
    onClose,
    children,
}: {
    lang: Lang;
    title: string;
    busy: boolean;
    error: string | null;
    formId: string;
    onClose: () => void;
    children: React.ReactNode;
}): React.JSX.Element {
    return (
        <Dialog
            title={title}
            closeLabel={t(lang, "btn.close")}
            onClose={onClose}
            busy={busy}
            size="lg"
            footer={
                <>
                    <Button variant="quiet" disabled={busy} onClick={onClose}>
                        {t(lang, "btn.cancel")}
                    </Button>
                    <Button type="submit" form={formId} variant="primary" disabled={busy}>
                        {t(lang, "btn.save_short")}
                    </Button>
                </>
            }
        >
            <div className="flex flex-col gap-4">
                {error && (
                    <div role="alert">
                        <StatusBar tone="danger">{error}</StatusBar>
                    </div>
                )}
                {children}
            </div>
        </Dialog>
    );
}

function MoveClips({
    lang,
    title,
    targetLabel,
    targets,
    busy,
    onMove,
}: {
    lang: Lang;
    title: string;
    targetLabel: string;
    targets: readonly { id: number; name: string }[];
    busy: boolean;
    onMove: (targetId: number) => void;
}): React.JSX.Element {
    const [targetId, setTargetId] = useState<number | null>(null);
    const chosen = targets.some((target) => target.id === targetId) ? targetId : null;
    return (
        <section className="border-t border-line pt-4">
            <h2 className="mb-3 text-body font-semibold">{title}</h2>
            <div className="flex gap-3">
                <Select
                    label={targetLabel}
                    hideLabel
                    value={chosen ?? ""}
                    onChange={(e) => setTargetId(e.target.value ? Number(e.target.value) : null)}
                    className="flex-1"
                >
                    <option value="">{targetLabel}</option>
                    {targets.map((target) => (
                        <option key={target.id} value={target.id}>
                            {target.name}
                        </option>
                    ))}
                </Select>
                <Button
                    icon={ArrowRight}
                    disabled={busy || chosen === null}
                    onClick={() => chosen !== null && onMove(chosen)}
                    className="h-field"
                >
                    {t(lang, "edit_playlist.move")}
                </Button>
            </div>
        </section>
    );
}

function DeleteSection({
    lang,
    title,
    hint,
    canDelete,
    busy,
    onDelete,
}: {
    lang: Lang;
    title: string;
    hint: string;
    canDelete: boolean;
    busy: boolean;
    onDelete: () => void;
}): React.JSX.Element {
    return (
        <section className="flex items-center justify-between gap-4 border-t border-line pt-4">
            <div className="min-w-0">
                <h2 className="text-body font-semibold">{title}</h2>
                <p className="text-support text-muted">
                    {canDelete ? hint : t(lang, "lib.delete_locked_hint")}
                </p>
            </div>
            {canDelete && (
                <Button variant="danger" icon={Trash2} disabled={busy} onClick={onDelete}>
                    {t(lang, "btn.delete")}
                </Button>
            )}
        </section>
    );
}

export function EditPlaylistDialog({
    lang,
    vault,
    vaults,
    canDelete,
    onDelete,
    onClose,
}: {
    lang: Lang;
    vault: VaultFolder;
    vaults: readonly VaultFolder[];
    canDelete: boolean;
    onDelete: () => void;
    onClose: () => void;
}): React.JSX.Element {
    const formId = useId();
    const fileRef = useRef<HTMLInputElement | null>(null);
    const [name, setName] = useState(vault.name.split("/").pop() ?? vault.name);
    const [description, setDescription] = useState(vault.description);
    const { busy, error, run } = useDialogAction(lang);

    const save = (event: React.FormEvent) => {
        event.preventDefault();
        void run(async () => {
            const clean = sanitizeVaultFolderName(name);
            if (!clean) throw new ApiError("refused", t(lang, "playlist.name_needed"));
            await apiJson(
                `/api/v1/vaults/${vault.id}`,
                jsonBody("PUT", { name: clean, description })
            );
            pushToast("success", t(lang, "msg.playlist_saved"));
            router.reload();
            onClose();
        });
    };

    const changeCover = (event: React.ChangeEvent<HTMLInputElement>) => {
        const file = event.target.files?.[0];
        event.target.value = "";
        if (!file) return;
        void run(async () => {
            const refusal = await validateCoverImageFile(lang, file);
            if (refusal) throw new ApiError("refused", refusal);
            const form = new FormData();
            form.append("cover", file);
            await apiJson<CoverReply>(`/api/v1/vaults/${vault.id}/cover`, {
                method: "POST",
                body: form,
            });
            markCoverChanged(vault.id);
            pushToast("success", t(lang, "msg.cover_updated").replace("{name}", () => vault.name));
            router.reload();
        });
    };

    const removeCover = () =>
        void run(async () => {
            await apiJson(`/api/v1/vaults/${vault.id}/cover`, { method: "DELETE" });
            pushToast("success", t(lang, "msg.cover_removed"));
            router.reload();
        });

    const move = (targetId: number) =>
        void run(async () => {
            const data = await apiJson<MovedReply>(
                `/api/v1/vaults/${vault.id}/move-all`,
                jsonBody("POST", { target_vault_id: targetId })
            );
            pushToast("success", t(lang, "msg.moved").replace("{n}", String(data.moved)));
            router.reload();
        });

    return (
        <EditDialog
            lang={lang}
            title={t(lang, "lib.edit_playlist")}
            busy={busy}
            error={error}
            formId={formId}
            onClose={onClose}
        >
            <div className="flex flex-col gap-5 sm:flex-row">
                <div className="flex w-37 shrink-0 flex-col gap-2.5">
                    <PlaylistCover vault={vault} className="size-37 rounded-panel text-title" />
                    <input
                        ref={fileRef}
                        type="file"
                        accept="image/png,image/jpeg,image/webp"
                        onChange={changeCover}
                        className="hidden"
                    />
                    <Button
                        size="sm"
                        icon={ImagePlus}
                        disabled={busy}
                        onClick={() => fileRef.current?.click()}
                        title={t(lang, "lib.cover_hint")}
                    >
                        {t(lang, "edit_playlist.change_cover")}
                    </Button>
                    {vault.cover_image_path && (
                        <Button size="sm" variant="quiet" disabled={busy} onClick={removeCover}>
                            {t(lang, "lib.cover_remove")}
                        </Button>
                    )}
                </div>
                <form id={formId} onSubmit={save} className="flex flex-1 flex-col gap-4">
                    <Field
                        label={t(lang, "form.name")}
                        hint={t(lang, "edit_playlist.name_hint")}
                        required
                        value={name}
                        onChange={(e) => setName(e.target.value)}
                        data-autofocus
                    />
                    <Field
                        label={t(lang, "form.description_optional")}
                        value={description}
                        onChange={(e) => setDescription(e.target.value)}
                    />
                    <p className="text-label break-all text-dim">{vault.folder_path}</p>
                </form>
            </div>

            {vault.asset_count > 0 && vaults.length > 1 && (
                <MoveClips
                    lang={lang}
                    title={
                        vault.asset_count === 1
                            ? t(lang, "edit_playlist.move_one")
                            : t(lang, "edit_playlist.move_many").replace(
                                  "{n}",
                                  String(vault.asset_count)
                              )
                    }
                    targetLabel={t(lang, "edit_playlist.target")}
                    targets={vaults.filter((v) => v.id !== vault.id)}
                    busy={busy}
                    onMove={move}
                />
            )}

            <DeleteSection
                lang={lang}
                title={t(lang, "lib.delete_playlist")}
                hint={t(lang, "edit_playlist.delete_hint")}
                canDelete={canDelete}
                busy={busy}
                onDelete={onDelete}
            />
        </EditDialog>
    );
}

export function EditCategoryDialog({
    lang,
    category,
    categories,
    clipCount,
    canDelete,
    onDelete,
    onClose,
}: {
    lang: Lang;
    category: Category;
    categories: readonly Category[];
    clipCount: number;
    canDelete: boolean;
    onDelete: () => void;
    onClose: () => void;
}): React.JSX.Element {
    const formId = useId();
    const [name, setName] = useState(category.name);
    const { busy, error, run } = useDialogAction(lang);

    const save = (event: React.FormEvent) => {
        event.preventDefault();
        void run(async () => {
            const clean = sanitizeCategoryInput(name).trim();
            if (!clean) throw new ApiError("refused", t(lang, "category.name_needed"));
            const data = await apiJson<CategoryReply>(
                `/api/v1/categories/${category.id}`,
                jsonBody("PUT", { name: clean })
            );
            pushToast(
                "success",
                t(lang, "msg.category_saved").replace("{name}", () => categoryTitle(data.category.name))
            );
            router.reload();
            onClose();
        });
    };

    const move = (targetId: number) =>
        void run(async () => {
            const data = await apiJson<MovedReply>(
                `/api/v1/categories/${category.id}/move-all`,
                jsonBody("POST", { target_category_id: targetId })
            );
            pushToast("success", t(lang, "msg.moved").replace("{n}", String(data.moved)));
            router.reload();
        });

    return (
        <EditDialog
            lang={lang}
            title={t(lang, "lib.edit_category")}
            busy={busy}
            error={error}
            formId={formId}
            onClose={onClose}
        >
            <form id={formId} onSubmit={save}>
                <Field
                    label={t(lang, "form.name")}
                    hint={t(lang, "cat.hint")}
                    required
                    maxLength={48}
                    value={name}
                    onChange={(e) => setName(sanitizeCategoryInput(e.target.value))}
                    inputClassName="uppercase"
                    data-autofocus
                />
            </form>

            {clipCount > 0 && categories.length > 1 && (
                <MoveClips
                    lang={lang}
                    title={
                        clipCount === 1
                            ? t(lang, "edit_category.move_one")
                            : t(lang, "edit_category.move_many").replace("{n}", String(clipCount))
                    }
                    targetLabel={t(lang, "edit_category.target")}
                    targets={categories
                        .filter((c) => c.id !== category.id)
                        .map((c) => ({ id: c.id, name: categoryTitle(c.name) }))}
                    busy={busy}
                    onMove={move}
                />
            )}

            <DeleteSection
                lang={lang}
                title={t(lang, "edit_category.delete")}
                hint={t(lang, "edit_category.delete_hint")}
                canDelete={canDelete}
                busy={busy}
                onDelete={onDelete}
            />
        </EditDialog>
    );
}

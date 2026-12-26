import React, { useEffect, useRef, useState } from "react";
import { router } from "@inertiajs/react";
import { AssetReply, apiJson, showError } from "../../api";
import { Lang, t } from "../../i18n";
import {
    Category,
    MediaAsset,
    VaultFolder,
    getSessionDeleteEnabled,
    pushToast,
    subscribeSessionDelete,
} from "../../types";
import { ClipDialog, saveClip } from "./ClipDialogs";
import { ConfirmDelete } from "./DeleteDialogs";
import type { ClipActions } from "./clipMenu";
import { copyText } from "./text";

/** What can be done to a clip from any screen that lists it, with the dialogs those actions open. */
export function useClipActions({
    lang,
    vaults,
    categories,
    play,
    onRemoved,
}: {
    lang: Lang;
    vaults: readonly VaultFolder[];
    categories: readonly Category[];
    play: (asset: MediaAsset) => void;
    onRemoved?: (asset: MediaAsset) => void;
}) {
    const [canDelete, setCanDelete] = useState<boolean>(getSessionDeleteEnabled());
    useEffect(() => subscribeSessionDelete(setCanDelete), []);

    const [dialog, setDialog] = useState<{ kind: "clip" | "delete"; asset: MediaAsset } | null>(null);
    const close = () => setDialog(null);
    const [savingMp3, setSavingMp3] = useState(false);
    const extracting = useRef(false);

    const saveMp3 = async (asset: MediaAsset) => {
        if (extracting.current) return;
        extracting.current = true;
        setSavingMp3(true);
        try {
            const data = await apiJson<AssetReply>(`/api/v1/assets/${asset.id}/extract-mp3`, {
                method: "POST",
            });
            const name = data.asset?.file_name ?? `${asset.title}.mp3`;
            pushToast("success", t(lang, "msg.mp3_saved").replace("{name}", () => name));
            router.reload();
        } catch (error) {
            showError(lang, error);
        } finally {
            extracting.current = false;
            setSavingMp3(false);
        }
    };

    const move = async (asset: MediaAsset, vaultId: number, categoryId: number | null) => {
        try {
            await saveClip(asset, { title: asset.title, vaultId, categoryId });
            pushToast("success", t(lang, "msg.clip_saved"));
            router.reload();
        } catch (error) {
            showError(lang, error);
        }
    };

    const remove = async (asset: MediaAsset) => {
        try {
            await apiJson(`/api/v1/assets/${asset.id}`, { method: "DELETE" });
            onRemoved?.(asset);
            pushToast("success", t(lang, "msg.clip_deleted"));
            router.reload();
        } catch (error) {
            showError(lang, error);
        }
    };

    const actions: ClipActions = {
        play,
        rename: (asset) => setDialog({ kind: "clip", asset }),
        saveMp3: (asset) => void saveMp3(asset),
        copyPath: (asset) => void copyText(lang, asset.file_path, t(lang, "msg.path_copied")),
        remove: canDelete ? (asset) => setDialog({ kind: "delete", asset }) : undefined,
    };

    const dialogs =
        dialog?.kind === "clip" ? (
            <ClipDialog
                lang={lang}
                asset={dialog.asset}
                vaults={vaults}
                categories={categories}
                onClose={close}
            />
        ) : dialog ? (
            <ConfirmDelete
                lang={lang}
                title={t(lang, "delete.clip_title").replace("{name}", () => dialog.asset.title)}
                summary={[dialog.asset.file_path, t(lang, "lib.delete_clip_summary")]}
                confirmLabel={t(lang, "lib.delete_clip")}
                onConfirm={() => remove(dialog.asset)}
                onClose={close}
            />
        ) : null;

    return { actions, move, savingMp3, canDelete, dialogs };
}

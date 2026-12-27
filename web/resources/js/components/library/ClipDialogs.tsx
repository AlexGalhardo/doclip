import React, { useState } from "react";
import { router } from "@inertiajs/react";
import { ApiError, AssetReply, apiJson, jsonBody } from "../../api";
import { Lang, t } from "../../i18n";
import {
    Category,
    MAX_ASSET_NAME_LEN,
    MIN_ASSET_NAME_LEN,
    MediaAsset,
    VaultFolder,
    pushToast,
} from "../../types";
import { Field, Select } from "../ui/Field";
import { FormDialog } from "../ui/FormDialog";
import { categoryTitle } from "../../library";

/** Saves the name, the playlist and the category of a clip; its file on disk follows. */
export async function saveClip(
    asset: MediaAsset,
    change: { title: string; vaultId: number; categoryId: number | null }
): Promise<void> {
    await apiJson(
        `/api/v1/assets/${asset.id}`,
        jsonBody("PUT", {
            title: change.title,
            file_stem: change.title,
            vault_id: change.vaultId,
            category_id: change.categoryId,
        })
    );
}

function CategorySelect({
    lang,
    categories,
    value,
    onChange,
}: {
    lang: Lang;
    categories: readonly Category[];
    value: number | null;
    onChange: (value: number | null) => void;
}): React.JSX.Element {
    return (
        <Select
            label={t(lang, "lib.category")}
            value={value ?? ""}
            onChange={(e) => onChange(e.target.value ? Number(e.target.value) : null)}
        >
            <option value="">{t(lang, "lib.no_category")}</option>
            {categories.map((category) => (
                <option key={category.id} value={category.id}>
                    {categoryTitle(category.name)}
                </option>
            ))}
        </Select>
    );
}

export function ClipDialog({
    lang,
    asset,
    vaults,
    categories,
    onClose,
}: {
    lang: Lang;
    asset: MediaAsset;
    vaults: readonly VaultFolder[];
    categories: readonly Category[];
    onClose: () => void;
}): React.JSX.Element {
    const [name, setName] = useState(asset.file_name.replace(/\.[^.]+$/, "") || asset.title);
    const [vaultId, setVaultId] = useState(asset.vault_id);
    const [categoryId, setCategoryId] = useState(asset.category_id);

    return (
        <FormDialog
            lang={lang}
            title={t(lang, "lib.rename")}
            submitLabel={t(lang, "btn.save_short")}
            onClose={onClose}
            onSubmit={async () => {
                await saveClip(asset, { title: name, vaultId, categoryId });
                pushToast("success", t(lang, "msg.clip_saved"));
                router.reload();
            }}
        >
            <Field
                label={t(lang, "form.name")}
                hint={t(lang, "form.name_hint")}
                required
                minLength={MIN_ASSET_NAME_LEN}
                maxLength={MAX_ASSET_NAME_LEN}
                value={name}
                onChange={(e) => setName(e.target.value)}
                data-autofocus
            />
            <Select
                label={t(lang, "lib.playlist")}
                value={vaultId}
                onChange={(e) => setVaultId(Number(e.target.value))}
            >
                {vaults.map((vault) => (
                    <option key={vault.id} value={vault.id}>
                        {vault.name}
                    </option>
                ))}
            </Select>
            <CategorySelect
                lang={lang}
                categories={categories}
                value={categoryId}
                onChange={setCategoryId}
            />
        </FormDialog>
    );
}

export function UploadDialog({
    lang,
    vaults,
    categories,
    initialVaultId,
    initialCategoryId,
    onClose,
}: {
    lang: Lang;
    vaults: readonly VaultFolder[];
    categories: readonly Category[];
    initialVaultId: number | null;
    initialCategoryId: number | null;
    onClose: () => void;
}): React.JSX.Element {
    const [file, setFile] = useState<File | null>(null);
    const [name, setName] = useState("");
    const [vaultId, setVaultId] = useState(initialVaultId);
    const [categoryId, setCategoryId] = useState(initialCategoryId);

    return (
        <FormDialog
            lang={lang}
            title={t(lang, "lib.send_file")}
            submitLabel={t(lang, "upload.submit")}
            busyLabel={t(lang, "upload.busy")}
            onClose={onClose}
            onSubmit={async () => {
                if (!file) throw new ApiError("refused", t(lang, "upload.pick"));
                const form = new FormData();
                form.append("media", file);
                if (vaultId !== null) form.append("vault_id", String(vaultId));
                if (categoryId !== null) form.append("category_id", String(categoryId));
                if (name.trim()) form.append("custom_name", name.trim());
                const data = await apiJson<AssetReply>("/api/v1/assets/upload", {
                    method: "POST",
                    body: form,
                });
                const added = data.asset?.file_name ?? file.name;
                pushToast("success", t(lang, "msg.uploaded").replace("{name}", () => added));
                router.reload();
            }}
        >
            <Field
                type="file"
                label={t(lang, "upload.file")}
                hint={t(lang, "upload.file_hint")}
                required
                accept=".mp4,.mov,.mkv,.webm,.avi,.m4v,.flv,.wmv,.mp3,.wav,.m4a,.ogg,.flac,.aac,.opus,video/*,audio/*"
                onChange={(e) => setFile(e.target.files?.[0] ?? null)}
                inputClassName="py-2.5 text-support! file:mr-3 file:rounded file:border-0 file:bg-raised file:px-3 file:py-1 file:text-fg"
                data-autofocus
            />
            <Field
                label={t(lang, "form.name_optional")}
                minLength={MIN_ASSET_NAME_LEN}
                maxLength={MAX_ASSET_NAME_LEN}
                value={name}
                onChange={(e) => setName(e.target.value)}
            />
            <Select
                label={t(lang, "lib.playlist")}
                value={vaultId ?? ""}
                onChange={(e) => setVaultId(e.target.value ? Number(e.target.value) : null)}
            >
                <option value="">{t(lang, "upload.no_playlist")}</option>
                {vaults.map((vault) => (
                    <option key={vault.id} value={vault.id}>
                        {vault.name}
                    </option>
                ))}
            </Select>
            <CategorySelect
                lang={lang}
                categories={categories}
                value={categoryId}
                onChange={setCategoryId}
            />
        </FormDialog>
    );
}

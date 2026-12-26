import React, { useState } from "react";
import { router } from "@inertiajs/react";
import { ApiError, CategoryReply, apiJson, jsonBody } from "../../api";
import { Lang, t } from "../../i18n";
import {
    Category,
    MAX_CATEGORIES,
    VaultFolder,
    pushToast,
    sanitizeCategoryInput,
    sanitizeVaultFolderName,
} from "../../types";
import { Field, Select } from "../ui/Field";
import { FormDialog } from "../ui/FormDialog";
import { categoryTitle } from "../../library";

export function NewPlaylistDialog({
    lang,
    vaults,
    onClose,
}: {
    lang: Lang;
    vaults: readonly VaultFolder[];
    onClose: () => void;
}): React.JSX.Element {
    const [parentId, setParentId] = useState<number | null>(null);
    const [name, setName] = useState("");
    const [description, setDescription] = useState("");
    // Playlists go two levels deep at most.
    const parents = vaults.filter((vault) => !vault.name.includes("/"));
    const parent = parents.find((vault) => vault.id === parentId);
    const clean = sanitizeVaultFolderName(name);
    const path = parent ? `${parent.name}/${clean}` : clean;

    return (
        <FormDialog
            lang={lang}
            title={t(lang, "lib.new_playlist")}
            submitLabel={t(lang, "playlist.create")}
            onClose={onClose}
            onSubmit={async () => {
                if (!clean) throw new ApiError("refused", t(lang, "playlist.name_needed"));
                await apiJson(
                    "/api/v1/vaults",
                    jsonBody("POST", {
                        name: clean,
                        folder_path: "",
                        description,
                        parent_vault_id: parentId,
                    })
                );
                pushToast("success", t(lang, "msg.playlist_created").replace("{name}", () => path));
                router.reload();
            }}
        >
            <Field
                label={t(lang, "form.name")}
                hint={
                    clean
                        ? t(lang, "playlist.folder").replace("{path}", () => path)
                        : t(lang, "playlist.name_hint")
                }
                required
                value={name}
                onChange={(e) => setName(e.target.value)}
                data-autofocus
            />
            <Select
                label={t(lang, "playlist.parent")}
                value={parentId ?? ""}
                onChange={(e) => setParentId(e.target.value ? Number(e.target.value) : null)}
            >
                <option value="">{t(lang, "playlist.top")}</option>
                {parents.map((vault) => (
                    <option key={vault.id} value={vault.id}>
                        {vault.name}
                    </option>
                ))}
            </Select>
            <Field
                label={t(lang, "form.description_optional")}
                value={description}
                onChange={(e) => setDescription(e.target.value)}
            />
        </FormDialog>
    );
}

export function NewCategoryDialog({
    lang,
    categories,
    onClose,
}: {
    lang: Lang;
    categories: readonly Category[];
    onClose: () => void;
}): React.JSX.Element {
    const [name, setName] = useState("");
    const full = categories.length >= MAX_CATEGORIES;

    return (
        <FormDialog
            lang={lang}
            title={t(lang, "category.title")
                .replace("{n}", String(categories.length))
                .replace("{max}", String(MAX_CATEGORIES))}
            submitLabel={t(lang, "category.create")}
            onClose={onClose}
            onSubmit={async () => {
                const clean = sanitizeCategoryInput(name).trim();
                if (!clean) throw new ApiError("refused", t(lang, "category.name_needed"));
                const data = await apiJson<CategoryReply>(
                    "/api/v1/categories",
                    jsonBody("POST", { name: clean })
                );
                pushToast(
                    "success",
                    t(lang, "msg.category_created").replace("{name}", () => categoryTitle(data.category.name))
                );
                router.reload();
            }}
        >
            <Field
                label={t(lang, "form.name")}
                hint={
                    full
                        ? t(lang, "category.limit").replace("{max}", String(MAX_CATEGORIES))
                        : t(lang, "cat.hint")
                }
                required
                maxLength={48}
                disabled={full}
                value={name}
                onChange={(e) => setName(sanitizeCategoryInput(e.target.value))}
                inputClassName="uppercase"
                data-autofocus
            />
        </FormDialog>
    );
}

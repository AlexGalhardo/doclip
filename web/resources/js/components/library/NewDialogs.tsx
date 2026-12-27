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
import { Segmented } from "../ui/Segmented";
import { categoryTitle } from "../../library";

type NewVaultKind = "artist" | "playlist";

export function NewPlaylistDialog({
    lang,
    vaults,
    initialParentId = null,
    onClose,
}: {
    lang: Lang;
    vaults: readonly VaultFolder[];
    initialParentId?: number | null;
    onClose: () => void;
}): React.JSX.Element {
    // Playlists go two levels deep at most.
    const parents = vaults.filter((vault) => !vault.name.includes("/"));
    const [kind, setKind] = useState<NewVaultKind>(initialParentId ? "playlist" : "artist");
    const [parentId, setParentId] = useState<number | null>(initialParentId);
    const [name, setName] = useState("");
    const [description, setDescription] = useState("");
    const effectiveParentId = kind === "playlist" ? (parentId ?? parents[0]?.id ?? null) : null;
    const parent = parents.find((vault) => vault.id === effectiveParentId);
    const clean = sanitizeVaultFolderName(name);
    const path = parent ? `${parent.name}/${clean}` : clean;

    return (
        <FormDialog
            lang={lang}
            title={t(lang, kind === "playlist" ? "lib.new_playlist" : "lib.new_artist")}
            submitLabel={t(lang, kind === "playlist" ? "playlist.create" : "playlist.create_artist")}
            onClose={onClose}
            onSubmit={async () => {
                if (!clean) throw new ApiError("refused", t(lang, "playlist.name_needed"));
                await apiJson(
                    "/api/v1/vaults",
                    jsonBody("POST", {
                        name: clean,
                        folder_path: "",
                        description,
                        parent_vault_id: effectiveParentId,
                    })
                );
                pushToast("success", t(lang, "msg.playlist_created").replace("{name}", () => path));
                router.reload();
            }}
        >
            {parents.length > 0 && (
                <Segmented<NewVaultKind>
                    label={t(lang, "playlist.parent")}
                    value={kind}
                    onChange={(next) => {
                        setKind(next);
                        if (next === "playlist" && parentId === null && parents[0]) {
                            setParentId(parents[0].id);
                        }
                    }}
                    options={[
                        { value: "artist", label: t(lang, "playlist.kind_artist") },
                        { value: "playlist", label: t(lang, "playlist.kind_playlist") },
                    ]}
                />
            )}
            {kind === "playlist" && parents.length > 0 && (
                <Select
                    label={t(lang, "playlist.parent")}
                    value={effectiveParentId ?? ""}
                    onChange={(e) => setParentId(e.target.value ? Number(e.target.value) : null)}
                >
                    {parents.map((vault) => (
                        <option key={vault.id} value={vault.id}>
                            {vault.name}
                        </option>
                    ))}
                </Select>
            )}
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

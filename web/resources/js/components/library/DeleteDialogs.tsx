import React, { useId, useState } from "react";
import { Trash2 } from "lucide-react";
import { PendingDelete, categoryDeletion, deleteSummary, playlistDeletion } from "../../deletion";
import { Lang, t } from "../../i18n";
import type { Category, VaultFolder } from "../../types";
import { Button } from "../ui/Button";
import { Dialog } from "../ui/Dialog";
import { Select } from "../ui/Field";
import { Checkbox } from "../ui/Toggle";
import { categoryTitle } from "../../library";

/** A destructive confirmation: the safe button has the focus. */
export function ConfirmDelete({
    lang,
    title,
    summary,
    confirmLabel,
    blocked = false,
    onConfirm,
    onClose,
    children,
}: {
    lang: Lang;
    title: string;
    summary: readonly string[];
    confirmLabel: string;
    /** The summary says why it cannot be deleted. */
    blocked?: boolean;
    onConfirm: () => Promise<void>;
    onClose: () => void;
    /** Choices, shown above the summary. */
    children?: React.ReactNode;
}): React.JSX.Element {
    const summaryId = useId();
    const [deleting, setDeleting] = useState(false);
    const confirm = async () => {
        setDeleting(true);
        try {
            await onConfirm();
        } finally {
            onClose();
        }
    };

    return (
        <Dialog
            title={title}
            closeLabel={t(lang, "btn.close")}
            onClose={onClose}
            busy={deleting}
            describedBy={summaryId}
            footer={
                <>
                    <Button variant="quiet" disabled={deleting} onClick={onClose} data-autofocus>
                        {t(lang, "btn.cancel")}
                    </Button>
                    <Button
                        variant="danger"
                        icon={Trash2}
                        disabled={deleting || blocked}
                        onClick={() => void confirm()}
                    >
                        {confirmLabel}
                    </Button>
                </>
            }
        >
            <div className="flex flex-col gap-4">
                {children}
                <div id={summaryId} aria-live="polite" className="flex flex-col gap-1.5">
                    {summary.map((line) => (
                        <p key={line} className="text-support text-muted">
                            {line}
                        </p>
                    ))}
                </div>
            </div>
        </Dialog>
    );
}

/** Move the clips somewhere first, or not. */
function ClipsChoice({
    legend,
    moveLabel,
    keepLabel,
    targetLabel,
    targets,
    targetId,
    onTarget,
}: {
    legend: string;
    moveLabel: string;
    keepLabel: string;
    targetLabel: string;
    targets: readonly { id: number; name: string }[];
    /** `null` when the clips are not moved. */
    targetId: number | null;
    onTarget: (id: number | null) => void;
}): React.JSX.Element {
    const name = useId();
    const radio = "flex cursor-pointer items-center gap-3 text-support";
    return (
        <fieldset className="flex flex-col gap-3">
            <legend className="mb-3 text-body font-semibold">{legend}</legend>
            {targets.length > 0 && (
                <label className={radio}>
                    <input
                        type="radio"
                        name={name}
                        className="size-5 accent-(--accent)"
                        checked={targetId !== null}
                        onChange={() => onTarget(targets[0].id)}
                    />
                    {moveLabel}
                </label>
            )}
            {targetId !== null && (
                <Select
                    label={targetLabel}
                    hideLabel
                    value={targetId}
                    onChange={(e) => onTarget(Number(e.target.value))}
                    className="pl-8"
                >
                    {targets.map((target) => (
                        <option key={target.id} value={target.id}>
                            {target.name}
                        </option>
                    ))}
                </Select>
            )}
            <label className={radio}>
                <input
                    type="radio"
                    name={name}
                    className="size-5 accent-(--accent)"
                    checked={targetId === null}
                    onChange={() => onTarget(null)}
                />
                {keepLabel}
            </label>
        </fieldset>
    );
}

export function DeletePlaylistDialog({
    lang,
    vault,
    vaults,
    onDelete,
    onClose,
}: {
    lang: Lang;
    vault: VaultFolder;
    vaults: readonly VaultFolder[];
    onDelete: (pending: PendingDelete) => Promise<void>;
    onClose: () => void;
}): React.JSX.Element {
    const others = vaults.filter((v) => v.id !== vault.id);
    const [targetId, setTargetId] = useState<number | null>(
        vault.asset_count > 0 ? (others[0]?.id ?? null) : null
    );
    const [removeDiskFiles, setRemoveDiskFiles] = useState(false);
    const target = others.find((v) => v.id === targetId) ?? null;
    const pending = playlistDeletion(vault, vaults, target, removeDiskFiles);
    const blocked = pending.subfolders.length > 0;

    return (
        <ConfirmDelete
            lang={lang}
            title={t(lang, "delete.playlist_title").replace("{name}", () => vault.name)}
            summary={deleteSummary(lang, pending)}
            confirmLabel={t(lang, "lib.delete_playlist")}
            blocked={blocked}
            onConfirm={() => onDelete(pending)}
            onClose={onClose}
        >
            {!blocked && (
                <>
                    {vault.asset_count > 0 && (
                        <ClipsChoice
                            legend={t(lang, "delete.clips_legend")}
                            moveLabel={t(lang, "delete.move_first")}
                            keepLabel={t(lang, "delete.with_playlist")}
                            targetLabel={t(lang, "edit_playlist.target")}
                            targets={others}
                            targetId={targetId}
                            onTarget={setTargetId}
                        />
                    )}
                    <Checkbox
                        label={t(lang, "delete.folder")}
                        checked={removeDiskFiles}
                        onChange={(e) => setRemoveDiskFiles(e.target.checked)}
                    />
                </>
            )}
        </ConfirmDelete>
    );
}

export function DeleteCategoryDialog({
    lang,
    category,
    categories,
    clipCount,
    onDelete,
    onClose,
}: {
    lang: Lang;
    category: Category;
    categories: readonly Category[];
    clipCount: number;
    onDelete: (pending: PendingDelete) => Promise<void>;
    onClose: () => void;
}): React.JSX.Element {
    const others = categories
        .filter((c) => c.id !== category.id)
        .map((c) => ({ id: c.id, name: categoryTitle(c.name) }));
    const [targetId, setTargetId] = useState<number | null>(null);
    const target = others.find((c) => c.id === targetId) ?? null;
    const shown = categoryTitle(category.name);
    const pending = categoryDeletion({ id: category.id, name: shown }, clipCount, target);

    return (
        <ConfirmDelete
            lang={lang}
            title={t(lang, "delete.category_title").replace("{name}", () => shown)}
            summary={deleteSummary(lang, pending)}
            confirmLabel={t(lang, "edit_category.delete")}
            onConfirm={() => onDelete(pending)}
            onClose={onClose}
        >
            {clipCount > 0 && (
                <ClipsChoice
                    legend={t(lang, "delete.clips_legend")}
                    moveLabel={t(lang, "delete.move_category")}
                    keepLabel={t(lang, "delete.uncategorized")}
                    targetLabel={t(lang, "edit_category.target")}
                    targets={others}
                    targetId={targetId}
                    onTarget={setTargetId}
                />
            )}
        </ConfirmDelete>
    );
}

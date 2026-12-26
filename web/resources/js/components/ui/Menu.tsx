import React, { useId, useRef, useState } from "react";
import { Check, type LucideIcon } from "lucide-react";
import { cx } from "./cx";

export interface MenuItem {
    label: string;
    icon?: LucideIcon;
    onSelect: () => void;
    danger?: boolean;
    disabled?: boolean;
    /** Set on every item of a list where one is chosen. */
    checked?: boolean;
}

interface MenuProps {
    /** Names the button and the menu. */
    label: string;
    items: readonly MenuItem[];
    /** What the button shows. */
    children: React.ReactNode;
    className?: string;
    /** Extra lines shown above the items, not focusable. */
    header?: React.ReactNode;
}

const ITEM = 'button[role^="menuitem"]:not(:disabled)';

/**
 * A button and its popup menu. The native popover gives light dismiss and `Esc`; CSS anchor
 * positioning places it next to the button that opened it.
 */
export function Menu({ label, items, children, className, header }: MenuProps): React.JSX.Element {
    const id = useId();
    const triggerRef = useRef<HTMLButtonElement | null>(null);
    const menuRef = useRef<HTMLDivElement | null>(null);
    const enterOnOpen = useRef(false);
    const [open, setOpen] = useState(false);

    const focusItem = (pick: (index: number, count: number) => number) => {
        const found = Array.from(menuRef.current?.querySelectorAll<HTMLButtonElement>(ITEM) ?? []);
        const current = found.indexOf(document.activeElement as HTMLButtonElement);
        found[pick(current, found.length)]?.focus();
    };

    const onKeyDown = (event: React.KeyboardEvent) => {
        const moves: Record<string, (index: number, count: number) => number> = {
            ArrowDown: (index, count) => (index + 1) % count,
            ArrowUp: (index, count) => (index <= 0 ? count : index) - 1,
            Home: () => 0,
            End: (_, count) => count - 1,
        };
        const move = moves[event.key];
        if (move) {
            event.preventDefault();
            focusItem(move);
        } else if (event.key === "Tab") {
            menuRef.current?.hidePopover();
        }
    };

    return (
        <>
            <button
                ref={triggerRef}
                type="button"
                popoverTarget={id}
                aria-haspopup="menu"
                aria-expanded={open}
                aria-label={label}
                title={label}
                className={cx("cursor-pointer", className)}
                onClick={(event) => {
                    // `detail` is 0 when the keyboard pressed the button.
                    enterOnOpen.current = event.detail === 0;
                }}
                onKeyDown={(event) => {
                    if (event.key !== "ArrowDown") return;
                    event.preventDefault();
                    if (open) focusItem(() => 0);
                    // A script click has no `detail`, so it opens as the keyboard does.
                    else event.currentTarget.click();
                }}
            >
                {children}
            </button>
            <div
                ref={menuRef}
                id={id}
                popover="auto"
                data-menu
                onKeyDown={onKeyDown}
                onToggle={(event) => {
                    const opened = event.newState === "open";
                    setOpen(opened);
                    if (opened && enterOnOpen.current) focusItem(() => 0);
                }}
                className="max-h-[min(24rem,80dvh)] min-w-52 overflow-y-auto rounded-panel border border-line bg-surface p-1 text-fg shadow-xl"
            >
                {header}
                <div role="menu" aria-label={label}>
                    {items.map((item) => {
                        const Icon = item.checked ? Check : item.icon;
                        const choice = item.checked !== undefined;
                        return (
                            <button
                                key={item.label}
                                type="button"
                                role={choice ? "menuitemradio" : "menuitem"}
                                aria-checked={choice ? item.checked : undefined}
                                tabIndex={-1}
                                disabled={item.disabled}
                                onClick={() => {
                                    menuRef.current?.hidePopover();
                                    // A dialog opened by the item returns the focus to this button.
                                    triggerRef.current?.focus();
                                    item.onSelect();
                                }}
                                className={cx(
                                    "flex h-10 w-full cursor-pointer items-center gap-3 rounded-control px-3 text-left text-support whitespace-nowrap",
                                    "hover:bg-raised focus-visible:bg-raised disabled:cursor-default disabled:text-dim",
                                    item.danger ? "text-danger" : "text-fg"
                                )}
                            >
                                <span className="flex size-4 shrink-0 items-center justify-center">
                                    {Icon && <Icon aria-hidden="true" className="size-4" />}
                                </span>
                                {item.label}
                            </button>
                        );
                    })}
                </div>
            </div>
        </>
    );
}

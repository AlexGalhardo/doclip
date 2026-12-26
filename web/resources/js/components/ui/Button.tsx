import React from "react";
import type { LucideIcon } from "lucide-react";
import { cx } from "./cx";

/** One `primary` per screen. */
export type ButtonVariant = "primary" | "secondary" | "quiet" | "danger";

const VARIANTS: Record<ButtonVariant, string> = {
    primary: "bg-accent text-on-accent hover:brightness-110",
    secondary: "bg-raised text-fg hover:brightness-110",
    quiet: "text-muted hover:bg-raised hover:text-fg",
    danger: "bg-danger-soft text-danger hover:brightness-110",
};

/** The look of a button, for links that act as one. */
export function buttonClass(variant: ButtonVariant = "secondary", size: "md" | "sm" = "md"): string {
    return cx(
        "inline-flex shrink-0 cursor-pointer items-center justify-center gap-2 rounded-control font-semibold whitespace-nowrap",
        size === "md" ? "h-button px-4 text-body" : "h-9 px-3 text-support",
        "disabled:cursor-default disabled:bg-raised disabled:text-dim disabled:hover:brightness-100",
        VARIANTS[variant]
    );
}

interface ButtonProps extends React.ButtonHTMLAttributes<HTMLButtonElement> {
    variant?: ButtonVariant;
    icon?: LucideIcon;
    size?: "md" | "sm";
    ref?: React.Ref<HTMLButtonElement>;
}

export function Button({
    variant = "secondary",
    icon: Icon,
    size = "md",
    className,
    children,
    ...rest
}: ButtonProps): React.JSX.Element {
    return (
        <button
            type="button"
            {...rest}
            className={cx(buttonClass(variant, size), className)}
        >
            {Icon && <Icon aria-hidden="true" className="size-[1.2em] shrink-0" />}
            {children}
        </button>
    );
}

interface IconButtonProps extends React.ButtonHTMLAttributes<HTMLButtonElement> {
    /** The accessible name, also shown as a tooltip. */
    label: string;
    icon: LucideIcon;
    size?: "md" | "sm";
    ref?: React.Ref<HTMLButtonElement>;
}

export function IconButton({
    label,
    icon: Icon,
    size = "md",
    className,
    ...rest
}: IconButtonProps): React.JSX.Element {
    return (
        <button
            type="button"
            {...rest}
            aria-label={label}
            title={label}
            className={cx(
                "inline-flex shrink-0 cursor-pointer items-center justify-center rounded-control text-muted",
                "hover:bg-raised hover:text-fg disabled:cursor-default disabled:text-dim",
                size === "md" ? "size-button" : "size-9",
                className
            )}
        >
            <Icon aria-hidden="true" className="size-5" />
        </button>
    );
}

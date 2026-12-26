import React, { useId } from "react";
import { ChevronDown, type LucideIcon } from "lucide-react";
import { cx } from "./cx";

const CONTROL =
    "w-full rounded-control border border-field bg-canvas text-fg placeholder:text-dim aria-invalid:border-danger";

interface FieldFrameProps {
    id: string;
    label: string;
    /** Keeps the label for screen readers only, as in a search box. */
    hideLabel?: boolean;
    hint?: React.ReactNode;
    error?: string | null;
    className?: string;
    children: React.ReactNode;
}

function FieldFrame({
    id,
    label,
    hideLabel,
    hint,
    error,
    className,
    children,
}: FieldFrameProps): React.JSX.Element {
    return (
        <div className={cx("min-w-0", className)}>
            <label
                htmlFor={id}
                className={hideLabel ? "sr-only" : "mb-2 block text-label font-semibold text-muted"}
            >
                {label}
            </label>
            {children}
            {error ? (
                <p id={`${id}-note`} role="alert" className="mt-2 text-label text-danger">
                    {error}
                </p>
            ) : (
                hint && (
                    <p id={`${id}-note`} className="mt-2 text-label text-dim">
                        {hint}
                    </p>
                )
            )}
        </div>
    );
}

interface FieldProps extends Omit<React.InputHTMLAttributes<HTMLInputElement>, "size"> {
    label: string;
    hideLabel?: boolean;
    hint?: React.ReactNode;
    error?: string | null;
    icon?: LucideIcon;
    /** A small button inside the box, at its end. */
    trailing?: React.ReactNode;
    size?: "md" | "sm";
    inputClassName?: string;
    ref?: React.Ref<HTMLInputElement>;
}

export function Field({
    label,
    hideLabel,
    hint,
    error,
    icon: Icon,
    trailing,
    size = "md",
    className,
    inputClassName,
    id: givenId,
    ...rest
}: FieldProps): React.JSX.Element {
    const ownId = useId();
    const id = givenId ?? ownId;
    return (
        <FieldFrame {...{ id, label, hideLabel, hint, error, className }}>
            <div className="relative">
                {Icon && (
                    <Icon
                        aria-hidden="true"
                        className="pointer-events-none absolute top-1/2 left-4 size-5 -translate-y-1/2 text-dim"
                    />
                )}
                <input
                    {...rest}
                    id={id}
                    data-ui
                    aria-invalid={error ? true : undefined}
                    aria-describedby={error || hint ? `${id}-note` : undefined}
                    className={cx(
                        CONTROL,
                        size === "md" ? "h-field text-body" : "h-button text-support",
                        Icon ? "pr-4 pl-11" : "px-4",
                        trailing != null && "pr-12",
                        inputClassName
                    )}
                />
                {trailing != null && (
                    <span className="absolute top-1/2 right-1.5 -translate-y-1/2">{trailing}</span>
                )}
            </div>
        </FieldFrame>
    );
}

interface SelectProps extends Omit<React.SelectHTMLAttributes<HTMLSelectElement>, "size"> {
    label: string;
    hideLabel?: boolean;
    hint?: React.ReactNode;
    error?: string | null;
    size?: "md" | "sm";
}

export function Select({
    label,
    hideLabel,
    hint,
    error,
    size = "md",
    className,
    id: givenId,
    children,
    ...rest
}: SelectProps): React.JSX.Element {
    const ownId = useId();
    const id = givenId ?? ownId;
    return (
        <FieldFrame {...{ id, label, hideLabel, hint, error, className }}>
            <div className="relative">
                <select
                    {...rest}
                    id={id}
                    data-ui
                    aria-invalid={error ? true : undefined}
                    aria-describedby={error || hint ? `${id}-note` : undefined}
                    className={cx(
                        CONTROL,
                        "cursor-pointer appearance-none truncate pr-11 pl-4",
                        size === "md" ? "h-field text-body" : "h-button text-support"
                    )}
                >
                    {children}
                </select>
                <ChevronDown
                    aria-hidden="true"
                    className="pointer-events-none absolute top-1/2 right-4 size-5 -translate-y-1/2 text-muted"
                />
            </div>
        </FieldFrame>
    );
}

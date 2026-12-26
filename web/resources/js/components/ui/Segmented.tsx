import React, { useId } from "react";
import { cx } from "./cx";

export interface Option<T extends string> {
    value: T;
    label: React.ReactNode;
}

interface OptionGroupProps<T extends string> {
    /** Names the group for screen readers. */
    label: string;
    options: readonly Option<T>[];
    value: T;
    onChange: (value: T) => void;
    className?: string;
}

/** Radio buttons, so arrows move between the options and one `Tab` stop holds them all. */
function Radios<T extends string>({
    label,
    options,
    value,
    onChange,
    className,
    optionClassName,
}: OptionGroupProps<T> & { optionClassName: (checked: boolean) => string }): React.JSX.Element {
    const name = useId();
    return (
        <fieldset className={cx("min-w-0 shrink-0", className)}>
            <legend className="sr-only">{label}</legend>
            {options.map((option) => (
                <label
                    key={option.value}
                    className={cx(
                        "cursor-pointer whitespace-nowrap has-focus-visible:outline-2 has-focus-visible:outline-accent",
                        optionClassName(option.value === value)
                    )}
                >
                    <input
                        type="radio"
                        name={name}
                        value={option.value}
                        checked={option.value === value}
                        onChange={() => onChange(option.value)}
                        className="sr-only"
                        data-ui
                    />
                    {option.label}
                </label>
            ))}
        </fieldset>
    );
}

export function Segmented<T extends string>({
    className,
    ...props
}: OptionGroupProps<T>): React.JSX.Element {
    return (
        <Radios
            {...props}
            className={cx("flex h-button gap-1 rounded-control border border-line bg-canvas p-1", className)}
            optionClassName={(checked) =>
                cx(
                    "inline-flex flex-1 items-center justify-center rounded px-3 text-support",
                    checked ? "bg-raised font-semibold text-fg" : "text-muted hover:text-fg"
                )
            }
        />
    );
}

export function Chips<T extends string>({
    className,
    ...props
}: OptionGroupProps<T>): React.JSX.Element {
    return (
        <Radios
            {...props}
            className={cx("flex flex-wrap gap-2", className)}
            optionClassName={(checked) =>
                cx(
                    "inline-flex h-9 items-center rounded-full border px-4 text-support",
                    checked
                        ? "border-accent bg-accent-soft font-semibold text-accent"
                        : "border-line text-muted hover:text-fg"
                )
            }
        />
    );
}

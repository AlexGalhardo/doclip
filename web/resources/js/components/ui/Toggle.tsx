import React, { useId } from "react";

interface ToggleProps extends Omit<React.InputHTMLAttributes<HTMLInputElement>, "type"> {
    label: React.ReactNode;
}

export function Checkbox({ label, id: givenId, ...rest }: ToggleProps): React.JSX.Element {
    const ownId = useId();
    const id = givenId ?? ownId;
    return (
        <div className="flex items-start gap-3">
            <input
                {...rest}
                id={id}
                type="checkbox"
                data-ui
                className="mt-0.5 size-5 shrink-0 cursor-pointer accent-(--accent)"
            />
            <label htmlFor={id} className="cursor-pointer text-support text-fg">
                {label}
            </label>
        </div>
    );
}

/** A setting that applies at once. The label says what is on. */
export function Switch({ label, id: givenId, ...rest }: ToggleProps): React.JSX.Element {
    const ownId = useId();
    const id = givenId ?? ownId;
    return (
        <div className="flex items-center justify-between gap-4">
            <label htmlFor={id} className="cursor-pointer text-body text-fg">
                {label}
            </label>
            <input
                {...rest}
                id={id}
                type="checkbox"
                role="switch"
                data-ui
                className="relative h-7 w-13 shrink-0 cursor-pointer appearance-none rounded-full border border-field bg-canvas after:absolute after:top-[3px] after:left-[3px] after:size-5 after:rounded-full after:bg-muted checked:border-accent checked:bg-accent checked:after:translate-x-6 checked:after:bg-on-accent motion-safe:after:transition-transform"
            />
        </div>
    );
}

import React from "react";
import { cx } from "./cx";

export function Panel({
    className,
    children,
    ...rest
}: React.HTMLAttributes<HTMLElement>): React.JSX.Element {
    return (
        <section
            {...rest}
            className={cx("rounded-panel border border-line bg-surface text-fg", className)}
        >
            {children}
        </section>
    );
}

/** The mark of the selected row: the grip of the trim timeline. The row must be `relative`. */
export function Handle(): React.JSX.Element {
    return (
        <span
            aria-hidden="true"
            className="pointer-events-none absolute top-1/2 left-0 h-3/5 w-[5px] -translate-y-1/2 rounded-full bg-accent"
        />
    );
}

export function rowClass(selected: boolean): string {
    return cx("relative rounded-control", selected ? "bg-accent-soft" : "hover:bg-raised");
}

/** Goes last in a panel that reaches the bottom, so its end can scroll clear of the floating video. */
export function MiniRoom(): React.JSX.Element {
    return <div aria-hidden="true" className="h-(--mini-room,0px) shrink-0" />;
}

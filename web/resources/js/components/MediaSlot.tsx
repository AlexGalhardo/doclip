import React, { useLayoutEffect, useRef } from "react";
import { park, registerPageView } from "../playerSession";

interface MediaSlotProps {
    element: HTMLVideoElement | null;
    className: string;
    poster?: string;
    /** `false` for the mini player, which does not count as the media's full preview. */
    pageView?: boolean;
}

/** Shows a media element that React does not own, without reloading it when it moves. */
export function MediaSlot({
    element,
    className,
    poster,
    pageView = true,
}: MediaSlotProps): React.JSX.Element {
    const hostRef = useRef<HTMLDivElement | null>(null);

    useLayoutEffect(() => {
        const host = hostRef.current;
        if (!host || !element) return;
        host.appendChild(element);
        const release = pageView ? registerPageView(element) : undefined;
        return () => {
            release?.();
            if (element.parentElement === host) park(element);
        };
    }, [element, pageView]);

    useLayoutEffect(() => {
        if (!element) return;
        element.className = className;
        if (poster) element.poster = poster;
        else element.removeAttribute("poster");
    }, [element, className, poster]);

    return <div ref={hostRef} className="contents" />;
}

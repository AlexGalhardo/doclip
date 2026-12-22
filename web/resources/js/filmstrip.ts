import { useEffect, useMemo, useState } from "react";
import { FILMSTRIP_FRAMES, filmstripTimestamp } from "./studio";

const FRAME_WIDTH = 160;

/** Frames of a file that is not uploaded yet, read by the browser itself. */
function useLocalFrames(url: string | null, duration: number): string[] {
    const [frames, setFrames] = useState<string[]>([]);

    useEffect(() => {
        setFrames([]);
        if (!url || duration <= 0) return;
        let cancelled = false;
        const video = document.createElement("video");
        video.muted = true;
        video.preload = "auto";
        const next = (event: "loadeddata" | "seeked") =>
            new Promise<void>((resolve, reject) => {
                video.addEventListener(event, () => resolve(), { once: true });
                video.addEventListener("error", () => reject(new Error("unreadable video")), {
                    once: true,
                });
            });

        const grab = async () => {
            const loaded = next("loadeddata");
            video.src = url;
            await loaded;
            const canvas = document.createElement("canvas");
            canvas.width = FRAME_WIDTH;
            canvas.height = Math.max(
                1,
                Math.round((FRAME_WIDTH * video.videoHeight) / Math.max(1, video.videoWidth))
            );
            const collected: string[] = [];
            for (let index = 0; index < FILMSTRIP_FRAMES && !cancelled; index++) {
                const seeked = next("seeked");
                video.currentTime = filmstripTimestamp(duration, index);
                await seeked;
                canvas.getContext("2d")?.drawImage(video, 0, 0, canvas.width, canvas.height);
                collected.push(canvas.toDataURL("image/jpeg", 0.6));
                if (!cancelled) setFrames([...collected]);
            }
        };
        // A codec the browser cannot decode leaves the timeline without pictures.
        void grab().catch(() => {});

        return () => {
            cancelled = true;
            video.removeAttribute("src");
            video.load();
        };
    }, [url, duration]);

    return frames;
}

/** Timeline thumbnails of a library video (from the server) or of a local file. */
export function useFilmstrip(
    assetId: number | null,
    localUrl: string | null,
    duration: number
): string[] {
    const local = useLocalFrames(localUrl, duration);
    const remote = useMemo(
        () =>
            assetId === null
                ? []
                : Array.from(
                      { length: FILMSTRIP_FRAMES },
                      (_, index) => `/filmstrip/${assetId}/${index}`
                  ),
        [assetId]
    );
    return localUrl ? local : remote;
}

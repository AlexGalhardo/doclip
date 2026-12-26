import { Lang, t } from "../../i18n";
import { originOf } from "../../library";
import { pushToast } from "../../types";

export function clipCountText(lang: Lang, count: number): string {
    return count === 1
        ? t(lang, "lib.clips_one")
        : t(lang, "lib.clips_many").replace("{n}", String(count));
}

export function originText(lang: Lang, platform: string): string {
    const origin = originOf(platform);
    return "name" in origin ? origin.name : t(lang, origin.key);
}

export async function copyText(lang: Lang, text: string, done: string): Promise<void> {
    try {
        await navigator.clipboard.writeText(text);
        pushToast("success", done);
    } catch {
        pushToast("warning", t(lang, "msg.clipboard"));
    }
}

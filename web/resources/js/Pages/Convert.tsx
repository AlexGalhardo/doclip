import React, { useState } from "react";
import { usePage } from "@inertiajs/react";
import { AudioLines, Film, Repeat, Shrink, Sparkles } from "lucide-react";
import { AppLayout } from "../components/AppLayout";
import { Button } from "../components/ui/Button";
import { Field, Select } from "../components/ui/Field";
import { Panel } from "../components/ui/Panel";
import { Segmented } from "../components/ui/Segmented";
import { StatusBar } from "../components/ui/StatusBar";
import { apiJson, jsonBody, showError } from "../api";
import { normalizeLang, t } from "../i18n";
import { MediaAsset, SharedProps, pushToast } from "../types";

type Mode = "video" | "audio" | "gif" | "compress";

interface ConvertProps {
    assets: MediaAsset[];
    ffmpeg_available: boolean;
}

interface ConvertReply {
    ok: boolean;
    output_path: string;
    input_bytes: number;
    output_bytes: number;
}

function fmtBytes(bytes: number): string {
    if (bytes >= 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
    if (bytes >= 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    return `${bytes} B`;
}

export default function Convert({ assets, ffmpeg_available }: ConvertProps) {
    const { props } = usePage<{ [key: string]: unknown }>();
    const shared = props as unknown as SharedProps;
    const lang = normalizeLang(shared.prefs?.lang);

    const [mode, setMode] = useState<Mode>("video");
    const [assetId, setAssetId] = useState<number>(assets[0]?.id ?? 0);
    const [busy, setBusy] = useState(false);
    const [result, setResult] = useState<ConvertReply | null>(null);

    // Video options
    const [vFormat, setVFormat] = useState("mp4");
    const [vCodec, setVCodec] = useState("h264");
    const [vAudio, setVAudio] = useState("aac");
    const [vCrf, setVCrf] = useState("23");
    const [vHeight, setVHeight] = useState("");
    const [vFps, setVFps] = useState("");

    // Audio options
    const [aFormat, setAFormat] = useState("mp3");
    const [aBitrate, setABitrate] = useState("192");
    const [aRate, setARate] = useState("48000");
    const [aChannels, setAChannels] = useState("original");
    const [aLoudness, setALoudness] = useState("two_pass");

    // GIF options
    const [gifStart, setGifStart] = useState("0");
    const [gifDuration, setGifDuration] = useState("5");
    const [gifFps, setGifFps] = useState("12");
    const [gifWidth, setGifWidth] = useState("480");
    const [gifDither, setGifDither] = useState("sierra2_4a");

    // Compress preset
    const [preset, setPreset] = useState("balanced");

    const run = async (event: React.FormEvent) => {
        event.preventDefault();
        if (!assetId) {
            pushToast("warning", "Select a clip from your library first.");
            return;
        }
        setBusy(true);
        setResult(null);
        try {
            let reply: ConvertReply;
            if (mode === "video") {
                reply = await apiJson<ConvertReply>(
                    "/api/v1/convert/video",
                    jsonBody("POST", {
                        asset_id: assetId,
                        format: vFormat,
                        video_codec: vCodec,
                        audio_codec: vAudio,
                        crf: vCrf ? Number(vCrf) : null,
                        max_height: vHeight ? Number(vHeight) : null,
                        fps: vFps ? Number(vFps) : null,
                    })
                );
            } else if (mode === "audio") {
                reply = await apiJson<ConvertReply>(
                    "/api/v1/convert/audio",
                    jsonBody("POST", {
                        asset_id: assetId,
                        format: aFormat,
                        bitrate_kbps: aBitrate ? Number(aBitrate) : null,
                        sample_rate: aRate ? Number(aRate) : null,
                        channels: aChannels,
                        loudness: aLoudness,
                    })
                );
            } else if (mode === "gif") {
                reply = await apiJson<ConvertReply>(
                    "/api/v1/convert/gif",
                    jsonBody("POST", {
                        asset_id: assetId,
                        start_secs: Number(gifStart) || 0,
                        duration_secs: Number(gifDuration) || 5,
                        fps: Number(gifFps) || 12,
                        width: Number(gifWidth) || 480,
                        dither: gifDither,
                    })
                );
            } else {
                reply = await apiJson<ConvertReply>(
                    "/api/v1/convert/compress",
                    jsonBody("POST", { asset_id: assetId, preset })
                );
            }
            setResult(reply);
            pushToast("success", `Saved to ${reply.output_path}`);
        } catch (err) {
            showError(lang, err);
        } finally {
            setBusy(false);
        }
    };

    return (
        <AppLayout active="convert" title={t(lang, "nav.convert")} subtitle={t(lang, "sub.convert")}>
            <div className="flex flex-col gap-5">
                {!ffmpeg_available && (
                    <StatusBar tone="warn">
                        FFmpeg was not detected on PATH. Install FFmpeg to run media conversions.
                    </StatusBar>
                )}

                <Segmented
                    label="Conversion mode"
                    value={mode}
                    onChange={(v) => setMode(v as Mode)}
                    options={[
                        { value: "video", label: "Video" },
                        { value: "audio", label: "Audio (-16 LUFS)" },
                        { value: "gif", label: "Video to GIF" },
                        { value: "compress", label: "Compress" },
                    ]}
                />

                <div className="grid grid-cols-1 gap-5 lg:grid-cols-[minmax(0,2fr)_minmax(0,1fr)]">
                    <Panel className="p-5">
                        <form onSubmit={(e) => void run(e)} className="flex flex-col gap-4">
                            <Select
                                label="Source clip from library"
                                value={assetId}
                                onChange={(e) => setAssetId(Number(e.target.value))}
                            >
                                {assets.length === 0 && <option value={0}>No clips in library yet</option>}
                                {assets.map((a) => (
                                    <option key={a.id} value={a.id}>
                                        {a.title} ({a.format.toUpperCase()})
                                    </option>
                                ))}
                            </Select>

                            {mode === "video" && (
                                <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
                                    <Select
                                        label="Output format"
                                        value={vFormat}
                                        onChange={(e) => {
                                            const next = e.target.value;
                                            setVFormat(next);
                                            if (next === "webm" && (vCodec === "h264" || vCodec === "h265")) {
                                                setVCodec("vp9");
                                                setVAudio("opus");
                                            }
                                        }}
                                    >
                                        <option value="mp4">MP4 (.mp4)</option>
                                        <option value="webm">WebM (.webm)</option>
                                        <option value="mkv">MKV (.mkv)</option>
                                        <option value="mov">MOV (.mov)</option>
                                    </Select>
                                    <Select
                                        label="Video codec"
                                        value={vCodec}
                                        onChange={(e) => setVCodec(e.target.value)}
                                    >
                                        <option value="h264">H.264 (libx264)</option>
                                        <option value="h265">H.265 / HEVC (libx265)</option>
                                        <option value="vp9">VP9 (libvpx-vp9)</option>
                                        <option value="av1">AV1 (libsvtav1)</option>
                                        <option value="copy">Stream Copy (remux)</option>
                                    </Select>
                                    <Field
                                        label="Quality (CRF 14–51)"
                                        type="number"
                                        min={14}
                                        max={51}
                                        value={vCrf}
                                        onChange={(e) => setVCrf(e.target.value)}
                                    />
                                    <Select
                                        label="Max resolution"
                                        value={vHeight}
                                        onChange={(e) => setVHeight(e.target.value)}
                                    >
                                        <option value="">Keep original</option>
                                        <option value="2160">4K (2160p)</option>
                                        <option value="1080">1080p</option>
                                        <option value="720">720p</option>
                                        <option value="480">480p</option>
                                    </Select>
                                    <Field
                                        label="FPS (optional)"
                                        type="number"
                                        min={1}
                                        max={120}
                                        placeholder="Original"
                                        value={vFps}
                                        onChange={(e) => setVFps(e.target.value)}
                                    />
                                    <Select
                                        label="Audio track"
                                        value={vAudio}
                                        onChange={(e) => setVAudio(e.target.value)}
                                    >
                                        <option value="aac">AAC</option>
                                        <option value="opus">Opus</option>
                                        <option value="mp3">MP3</option>
                                        <option value="flac">FLAC (lossless)</option>
                                        <option value="copy">Copy</option>
                                        <option value="mute">Mute (no audio)</option>
                                    </Select>
                                </div>
                            )}

                            {mode === "audio" && (
                                <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
                                    <Select
                                        label="Output audio format"
                                        value={aFormat}
                                        onChange={(e) => setAFormat(e.target.value)}
                                    >
                                        <option value="mp3">MP3 (.mp3)</option>
                                        <option value="wav">WAV PCM (.wav)</option>
                                        <option value="flac">FLAC lossless (.flac)</option>
                                        <option value="opus">Opus (.opus)</option>
                                        <option value="aac">AAC (.m4a)</option>
                                    </Select>
                                    <Select
                                        label="Bitrate (lossy)"
                                        value={aBitrate}
                                        onChange={(e) => setABitrate(e.target.value)}
                                    >
                                        <option value="96">96 kbps</option>
                                        <option value="128">128 kbps</option>
                                        <option value="192">192 kbps</option>
                                        <option value="256">256 kbps</option>
                                        <option value="320">320 kbps</option>
                                    </Select>
                                    <Select
                                        label="Sample rate"
                                        value={aRate}
                                        onChange={(e) => setARate(e.target.value)}
                                    >
                                        <option value="48000">48,000 Hz</option>
                                        <option value="44100">44,100 Hz</option>
                                        <option value="22050">22,050 Hz</option>
                                        <option value="16000">16,000 Hz (speech)</option>
                                    </Select>
                                    <Select
                                        label="Channels"
                                        value={aChannels}
                                        onChange={(e) => setAChannels(e.target.value)}
                                    >
                                        <option value="original">Keep original</option>
                                        <option value="stereo">Stereo (2 ch)</option>
                                        <option value="mono">Mono (1 ch)</option>
                                    </Select>
                                    <Select
                                        label="EBU R128 loudness (-16 LUFS)"
                                        value={aLoudness}
                                        onChange={(e) => setALoudness(e.target.value)}
                                    >
                                        <option value="off">Off</option>
                                        <option value="single_pass">Single-pass loudnorm</option>
                                        <option value="two_pass">Two-pass linear loudnorm (best)</option>
                                    </Select>
                                </div>
                            )}

                            {mode === "gif" && (
                                <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
                                    <Field
                                        label="Start (seconds)"
                                        type="number"
                                        step="0.5"
                                        min={0}
                                        value={gifStart}
                                        onChange={(e) => setGifStart(e.target.value)}
                                    />
                                    <Field
                                        label="Duration (max 15 s)"
                                        type="number"
                                        step="0.5"
                                        min={0.5}
                                        max={15}
                                        value={gifDuration}
                                        onChange={(e) => setGifDuration(e.target.value)}
                                    />
                                    <Field
                                        label="FPS (1–30)"
                                        type="number"
                                        min={1}
                                        max={30}
                                        value={gifFps}
                                        onChange={(e) => setGifFps(e.target.value)}
                                    />
                                    <Field
                                        label="Width (px, 64–1280)"
                                        type="number"
                                        min={64}
                                        max={1280}
                                        value={gifWidth}
                                        onChange={(e) => setGifWidth(e.target.value)}
                                    />
                                    <Select
                                        label="Palette dithering"
                                        value={gifDither}
                                        onChange={(e) => setGifDither(e.target.value)}
                                    >
                                        <option value="sierra2_4a">Sierra2 4A (balanced)</option>
                                        <option value="bayer">Bayer (ordered)</option>
                                        <option value="floyd_steinberg">Floyd-Steinberg</option>
                                        <option value="none">None</option>
                                    </Select>
                                </div>
                            )}

                            {mode === "compress" && (
                                <Select
                                    label="Compression profile"
                                    value={preset}
                                    onChange={(e) => setPreset(e.target.value)}
                                >
                                    <option value="balanced">Balanced (CRF 26 · 1080p · AAC 128k)</option>
                                    <option value="compact">Compact (CRF 30 · 720p · AAC 96k)</option>
                                    <option value="high_quality">High Quality (CRF 21 · Original · AAC 192k)</option>
                                </Select>
                            )}

                            <div className="pt-2">
                                <Button
                                    type="submit"
                                    variant="primary"
                                    icon={Repeat}
                                    disabled={busy || !ffmpeg_available || assets.length === 0}
                                >
                                    {busy ? "Processing…" : "Convert & save"}
                                </Button>
                            </div>
                        </form>

                        {result && (
                            <div className="mt-4 rounded-control border border-line bg-raised p-4 text-support">
                                <p className="font-semibold text-fg">Conversion completed</p>
                                <p className="mt-1 break-all font-mono text-label text-muted">
                                    {result.output_path}
                                </p>
                                <p className="mt-1 text-muted">
                                    {fmtBytes(result.input_bytes)} → {fmtBytes(result.output_bytes)}
                                </p>
                            </div>
                        )}
                    </Panel>

                    <Panel className="flex flex-col gap-3 p-5">
                        <h2 className="text-section font-semibold">Quick reference</h2>
                        <div className="flex items-start gap-3 text-support text-muted">
                            <Film className="mt-0.5 size-5 shrink-0 text-accent" />
                            <span>MP4 (H.264 + AAC) plays everywhere; WebM (VP9 + Opus) saves bandwidth.</span>
                        </div>
                        <div className="flex items-start gap-3 text-support text-muted">
                            <AudioLines className="mt-0.5 size-5 shrink-0 text-accent" />
                            <span>Two-pass EBU R128 loudnorm levels audio linearly to -16 LUFS without clipping.</span>
                        </div>
                        <div className="flex items-start gap-3 text-support text-muted">
                            <Sparkles className="mt-0.5 size-5 shrink-0 text-accent" />
                            <span>Video to GIF uses a two-pass custom palette (`palettegen` + `paletteuse`).</span>
                        </div>
                        <div className="flex items-start gap-3 text-support text-muted">
                            <Shrink className="mt-0.5 size-5 shrink-0 text-accent" />
                            <span>All files stay 100% local on your machine.</span>
                        </div>
                    </Panel>
                </div>
            </div>
        </AppLayout>
    );
}

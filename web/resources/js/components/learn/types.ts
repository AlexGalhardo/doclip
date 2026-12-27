/** Mirrors `Content` in `shared/learn.rs`, which writes every text of the Learn screen. */
export interface Content {
    title: string;
    tabs: Tab[];
    basics: Basics;
    video: Video;
    audio: Audio;
    choose: Choose;
    subtitles: Subtitles;
    tutorial: Tutorial;
}

export type TabId = "basics" | "video" | "audio" | "choose" | "subtitles" | "tutorial";

export interface Tab {
    id: TabId;
    label: string;
    subtitle: string;
}

export interface Note {
    icon: string;
    title: string;
    body: string;
}

export interface Kind {
    title: string;
    formats: string;
    note: string;
}

export interface Basics {
    heading: string;
    intro: string;
    file_name: string;
    track_picture: string;
    track_sound: string;
    track_subtitle: string;
    subtitle_sample: string;
    notes: Note[];
    examples_heading: string;
    examples: Note[];
    loss_heading: string;
    loss_intro: string;
    copies_heading: string;
    copies: string[];
    copies_note: string;
    lossy: Kind;
    lossless: Kind;
    warning_title: string;
    warning_body: string;
    credit: string;
}

export interface VideoFormatInfo {
    ext: string;
    headline: string;
    body: string;
    uses: string[];
    caution: string;
    opens: string;
    recommended: boolean;
}

/** One bar of a size chart. All bars of a chart share one scale, given by `mb`. */
export interface Bar {
    label: string;
    mb: number;
    shown: string;
}

export interface Video {
    recommended: string;
    use_for: string;
    formats: VideoFormatInfo[];
    chart_title: string;
    chart_note: string;
    sizes: Bar[];
    cut_title: string;
    cut_body: string;
    rename_tip: string;
}

export interface AudioFormatInfo {
    ext: string;
    what: string;
    when: string;
    lossless: boolean;
}

export interface Audio {
    columns: string[];
    formats: AudioFormatInfo[];
    lossy: string;
    lossless: string;
    chart_title: string;
    chart_note: string;
    sizes: Bar[];
    warning_title: string;
    warning_body: string;
    tip: string;
}

export interface Wish {
    icon: string;
    text: string;
    format: string;
    reason: string;
}

export interface Row {
    ext: string;
    opens: string;
    size: string;
    quality: string;
    lossless: boolean;
}

export interface Choose {
    heading: string;
    wishes: Wish[];
    button: string;
    table_title: string;
    columns: string[];
    rows: Row[];
}

export interface SubtitleKind {
    ext: string;
    name: string;
    what: string;
    when: string;
    recommended: boolean;
}

export interface Subtitles {
    heading: string;
    intro: string;
    sample_title: string;
    sample: string[];
    formats_heading: string;
    recommended: string;
    formats: SubtitleKind[];
    ways_heading: string;
    ways: Note[];
    doclip_saves: string;
    origins_heading: string;
    origins: Note[];
}

export interface Tutorial {
    heading: string;
    steps: Note[];
    watch_heading: string;
    watch: Note[];
    limit_title: string;
    limit_body: string;
    button: string;
}

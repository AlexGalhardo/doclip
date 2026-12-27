//! Fills the Learn screen from `shared/learn.rs`.

use slint::{ModelRc, SharedString, VecModel};

use crate::i18n::Lang;
use crate::learn;
use crate::{
    LearnAudio, LearnAudioFormat, LearnBasics, LearnChoose, LearnContent, LearnNote,
    LearnSubtitleKind, LearnSubtitles, LearnTutorial, LearnVideo, LearnVideoFormat, LearnWish,
};

fn model<T: Clone + 'static>(items: impl IntoIterator<Item = T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(items.into_iter().collect::<Vec<T>>()))
}

fn texts<const N: usize>(items: [&str; N]) -> ModelRc<SharedString> {
    model(items.map(SharedString::from))
}

fn notes<const N: usize>(items: [learn::Note; N]) -> ModelRc<LearnNote> {
    model(items.map(|note| LearnNote {
        icon: note.icon.into(),
        title: note.title.into(),
        body: note.body.into(),
    }))
}

/// Everything the Learn screen shows, in `lang`.
pub(super) fn content(lang: Lang) -> LearnContent {
    let content = learn::content(lang);
    // The line under the video tab: "When in doubt, pick MP4."
    let video_summary = content.tabs[1].subtitle;
    LearnContent {
        title: content.title.into(),
        entry_hint: content.entry_hint.into(),
        tabs: texts(content.tabs.map(|tab| tab.short)),
        basics: basics(content.basics),
        video: video(content.video, video_summary),
        audio: audio(content.audio),
        choose: choose(content.choose),
        subtitles: subtitles(content.subtitles),
        tutorial: tutorial(content.tutorial),
    }
}

fn basics(basics: learn::Basics) -> LearnBasics {
    LearnBasics {
        heading: basics.heading.into(),
        intro: basics.intro.into(),
        file_name: basics.file_name.into(),
        track_picture: basics.track_picture.into(),
        track_sound: basics.track_sound.into(),
        track_subtitle: basics.track_subtitle.into(),
        subtitle_sample: basics.subtitle_sample.into(),
        copies_heading: basics.copies_heading.into(),
        copies: texts(basics.copies),
        copies_note: basics.copies_note.into(),
        warning_title: basics.warning_title.into(),
        warning_body: basics.warning_body.into(),
        credit: basics.credit.into(),
    }
}

fn video(video: learn::Video, summary: &str) -> LearnVideo {
    LearnVideo {
        recommended: video.recommended.into(),
        formats: model(video.formats.map(|format| LearnVideoFormat {
            ext: format.ext.into(),
            headline: format.headline.into(),
            uses: texts(format.uses),
            caution: format.caution.into(),
            recommended: format.recommended,
        })),
        summary: summary.into(),
        cut_title: video.cut_title.into(),
        cut_body: video.cut_body.into(),
    }
}

/// The bar of the size chart that belongs to a format, and its length from 0 to 1.
fn size_of<'a>(sizes: &'a [learn::Bar], ext: &str) -> Option<(&'a learn::Bar, f32)> {
    let biggest = sizes.iter().map(|bar| bar.mb).max()?.max(1);
    let bar = sizes
        .iter()
        .find(|bar| bar.label.eq_ignore_ascii_case(ext))?;
    Some((bar, bar.mb as f32 / biggest as f32))
}

fn audio(audio: learn::Audio) -> LearnAudio {
    let formats = audio.formats.map(|format| {
        let (size, share) =
            size_of(&audio.sizes, format.ext).map_or(("", 0.0), |(bar, share)| (bar.shown, share));
        LearnAudioFormat {
            ext: format.ext.into(),
            what: format.what.into(),
            quality: if format.lossless {
                audio.lossless.into()
            } else {
                audio.lossy.into()
            },
            lossless: format.lossless,
            size: size.into(),
            share,
        }
    });
    LearnAudio {
        chart_title: audio.chart_title.into(),
        chart_note: audio.chart_note.into(),
        formats: model(formats),
    }
}

fn choose(choose: learn::Choose) -> LearnChoose {
    LearnChoose {
        heading: choose.heading.into(),
        wishes: model(choose.wishes.map(|wish| LearnWish {
            icon: wish.icon.into(),
            text: wish.text.into(),
            format: wish.format.into(),
        })),
        button: choose.button.into(),
    }
}

fn subtitles(subtitles: learn::Subtitles) -> LearnSubtitles {
    LearnSubtitles {
        heading: subtitles.heading.into(),
        intro: subtitles.intro.into(),
        sample_title: subtitles.sample_title.into(),
        sample: subtitles.sample.join("\n").into(),
        formats_heading: subtitles.formats_heading.into(),
        recommended: subtitles.recommended.into(),
        formats: model(subtitles.formats.map(|kind| LearnSubtitleKind {
            ext: kind.ext.into(),
            name: kind.name.into(),
            what: kind.what.into(),
            when_to_use: kind.when.into(),
            recommended: kind.recommended,
        })),
        ways_heading: subtitles.ways_heading.into(),
        ways: notes(subtitles.ways),
        doclip_saves: subtitles.doclip_saves.into(),
        origins_heading: subtitles.origins_heading.into(),
        origins: notes(subtitles.origins),
    }
}

fn tutorial(tutorial: learn::Tutorial) -> LearnTutorial {
    LearnTutorial {
        heading: tutorial.heading.into(),
        steps: notes(tutorial.steps),
        button: tutorial.button.into(),
        watch_heading: tutorial.watch_heading.into(),
        watch: notes(tutorial.watch),
        limit_title: tutorial.limit_title.into(),
        limit_body: tutorial.limit_body.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ICONS: &str = include_str!("../../ui/icons.slint");

    #[test]
    fn every_icon_the_content_names_is_drawn() {
        let content = learn::content(Lang::En);
        let names = content
            .basics
            .notes
            .iter()
            .chain(&content.basics.examples)
            .chain(&content.subtitles.ways)
            .chain(&content.subtitles.origins)
            .chain(&content.tutorial.steps)
            .chain(&content.tutorial.watch)
            .map(|note| note.icon)
            .chain(content.choose.wishes.iter().map(|wish| wish.icon));
        for name in names {
            assert!(
                ICONS.contains(&format!("name == \"{name}\" ? root.{name}()")),
                "ui/icons.slint has no glyph for `{name}`"
            );
        }
    }

    #[test]
    fn every_audio_format_has_its_size_bar() {
        for &lang in Lang::all() {
            let audio = learn::content(lang).audio;
            for format in audio.formats {
                let share = size_of(&audio.sizes, format.ext).map(|(_, share)| share);
                assert!(
                    share.is_some_and(|share| share > 0.0 && share <= 1.0),
                    "no size bar for `{}`",
                    format.ext
                );
            }
        }
    }
}

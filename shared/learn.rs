//! Content of the Learn screen, which explains video, audio and subtitle formats to anyone.
//!
//! Desktop, web and Android draw it; none of them writes text of its own, so they cannot drift.
//! Icons are Lucide names. Sizes were measured with DoClip's own download settings on the 10 minute
//! film Big Buck Bunny (© Blender Foundation, CC BY) on 2026-12-27.

use serde::Serialize;

use crate::i18n::Lang;

#[derive(Debug, Clone, Serialize)]
pub struct Content {
    pub title: &'static str,
    /// What the entry in the Android settings says under the title.
    pub entry_hint: &'static str,
    pub tabs: [Tab; 6],
    pub basics: Basics,
    pub video: Video,
    pub audio: Audio,
    pub choose: Choose,
    pub subtitles: Subtitles,
    pub tutorial: Tutorial,
}

/// Tabs come in this order: basics, video, audio, choose, subtitles, tutorial.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Tab {
    pub id: &'static str,
    pub label: &'static str,
    /// Label for the narrow Android chips.
    pub short: &'static str,
    pub subtitle: &'static str,
}

/// A titled explanation with an icon.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Note {
    pub icon: &'static str,
    pub title: &'static str,
    pub body: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct Basics {
    pub heading: &'static str,
    pub intro: &'static str,
    /// File name written on the drawing of the box.
    pub file_name: &'static str,
    pub track_picture: &'static str,
    pub track_sound: &'static str,
    pub track_subtitle: &'static str,
    pub subtitle_sample: &'static str,
    pub notes: [Note; 3],
    pub examples_heading: &'static str,
    /// The `title` is a file name; `body` says what it holds.
    pub examples: [Note; 2],
    pub loss_heading: &'static str,
    pub loss_intro: &'static str,
    pub copies_heading: &'static str,
    /// Under the four pictures: the original, then the 1st, 3rd and 10th new compression.
    pub copies: [&'static str; 4],
    pub copies_note: &'static str,
    pub lossy: Kind,
    pub lossless: Kind,
    pub warning_title: &'static str,
    pub warning_body: &'static str,
    pub credit: &'static str,
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Kind {
    pub title: &'static str,
    pub formats: &'static str,
    pub note: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct Video {
    pub recommended: &'static str,
    pub use_for: &'static str,
    pub formats: [VideoFormat; 4],
    pub chart_title: &'static str,
    pub chart_note: &'static str,
    pub sizes: [Bar; 4],
    pub cut_title: &'static str,
    pub cut_body: &'static str,
    pub rename_tip: &'static str,
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct VideoFormat {
    pub ext: &'static str,
    pub headline: &'static str,
    pub body: &'static str,
    pub uses: [&'static str; 2],
    pub caution: &'static str,
    pub opens: &'static str,
    pub recommended: bool,
}

/// One bar of a size chart. All bars of a chart share one scale, given by `mb`.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Bar {
    pub label: &'static str,
    pub mb: u32,
    pub shown: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct Audio {
    /// Column headers: format, what it is, choose it when, quality.
    pub columns: [&'static str; 4],
    pub formats: [AudioFormat; 7],
    pub lossy: &'static str,
    pub lossless: &'static str,
    pub chart_title: &'static str,
    pub chart_note: &'static str,
    pub sizes: [Bar; 7],
    pub warning_title: &'static str,
    pub warning_body: &'static str,
    pub tip: &'static str,
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct AudioFormat {
    pub ext: &'static str,
    pub what: &'static str,
    pub when: &'static str,
    pub lossless: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct Choose {
    pub heading: &'static str,
    pub wishes: [Wish; 8],
    /// Opens the Download screen.
    pub button: &'static str,
    pub table_title: &'static str,
    /// Column headers: format, where it opens, size, quality.
    pub columns: [&'static str; 4],
    pub rows: [Row; 11],
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Wish {
    pub icon: &'static str,
    pub text: &'static str,
    /// Shown as written, in capitals.
    pub format: &'static str,
    pub reason: &'static str,
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Row {
    pub ext: &'static str,
    pub opens: &'static str,
    pub size: &'static str,
    pub quality: &'static str,
    pub lossless: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct Subtitles {
    pub heading: &'static str,
    pub intro: &'static str,
    /// What an SRT file looks like inside, one line each, for a monospaced box.
    pub sample_title: &'static str,
    pub sample: [&'static str; 6],
    pub formats_heading: &'static str,
    pub recommended: &'static str,
    pub formats: [SubtitleKind; 4],
    pub ways_heading: &'static str,
    pub ways: [Note; 3],
    pub doclip_saves: &'static str,
    pub origins_heading: &'static str,
    pub origins: [Note; 2],
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct SubtitleKind {
    pub ext: &'static str,
    pub name: &'static str,
    pub what: &'static str,
    pub when: &'static str,
    pub recommended: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct Tutorial {
    pub heading: &'static str,
    /// Done in order, numbered from 1.
    pub steps: [Note; 5],
    pub watch_heading: &'static str,
    pub watch: [Note; 4],
    pub limit_title: &'static str,
    pub limit_body: &'static str,
    /// Opens the Download screen.
    pub button: &'static str,
}

const fn t(lang: Lang, en: &'static str, pt: &'static str, es: &'static str) -> &'static str {
    match lang {
        Lang::En => en,
        Lang::Pt => pt,
        Lang::Es => es,
    }
}

const fn note(icon: &'static str, title: &'static str, body: &'static str) -> Note {
    Note { icon, title, body }
}

/// Everything the Learn screen shows, in `lang`.
#[must_use]
pub fn content(lang: Lang) -> Content {
    Content {
        title: "Learn",
        entry_hint: t(
            lang,
            "Understand video, audio and subtitle formats",
            "Entenda os formatos de vídeo, áudio e legenda",
            "Entiende los formatos de video, audio y subtítulos",
        ),
        tabs: tabs(lang),
        basics: basics(lang),
        video: video(lang),
        audio: audio(lang),
        choose: choose(lang),
        subtitles: subtitles(lang),
        tutorial: tutorial(lang),
    }
}

fn tabs(lang: Lang) -> [Tab; 6] {
    let tab = |id, label, short, subtitle| Tab {
        id,
        label,
        short,
        subtitle,
    };
    [
        tab(
            "basics",
            t(lang, "The basics", "O básico", "Lo básico"),
            t(lang, "Basics", "Básico", "Básico"),
            t(
                lang,
                "Video and audio formats without the jargon.",
                "Entenda os formatos de vídeo e áudio sem complicação.",
                "Entiende los formatos de video y audio sin complicaciones.",
            ),
        ),
        tab(
            "video",
            t(lang, "Video", "Vídeo", "Video"),
            t(lang, "Video", "Vídeo", "Video"),
            t(
                lang,
                "DoClip's 4 video formats. When in doubt, pick MP4.",
                "Os 4 formatos de vídeo do DoClip. Na dúvida, escolha MP4.",
                "Los 4 formatos de video de DoClip. Si dudas, elige MP4.",
            ),
        ),
        tab(
            "audio",
            t(lang, "Audio", "Áudio", "Audio"),
            t(lang, "Audio", "Áudio", "Audio"),
            t(
                lang,
                "DoClip's 7 audio formats. When in doubt, pick MP3.",
                "Os 7 formatos de áudio do DoClip. Na dúvida, escolha MP3.",
                "Los 7 formatos de audio de DoClip. Si dudas, elige MP3.",
            ),
        ),
        tab(
            "choose",
            t(lang, "Which one?", "Qual escolher?", "¿Cuál elegir?"),
            t(lang, "Choose", "Escolher", "Elegir"),
            t(
                lang,
                "Say what you want to do and see the right format.",
                "Diga o que você quer fazer e veja o formato certo.",
                "Di lo que quieres hacer y mira el formato correcto.",
            ),
        ),
        tab(
            "subtitles",
            t(lang, "Subtitles", "Legendas", "Subtítulos"),
            t(lang, "Subtitles", "Legendas", "Subtítulos"),
            t(
                lang,
                "The kinds of subtitles and what each one is for.",
                "Os tipos de legenda e para que serve cada um.",
                "Los tipos de subtítulos y para qué sirve cada uno.",
            ),
        ),
        tab(
            "tutorial",
            "Tutorial",
            "Tutorial",
            t(
                lang,
                "How to get subtitles for the videos you download with DoClip.",
                "Como colocar legendas nos vídeos que você baixa com o DoClip.",
                "Cómo poner subtítulos en los videos que descargas con DoClip.",
            ),
        ),
    ]
}

fn basics(lang: Lang) -> Basics {
    Basics {
        heading: t(
            lang,
            "A file is like a box",
            "Um arquivo é como uma caixa",
            "Un archivo es como una caja",
        ),
        intro: t(
            lang,
            "The extension, the end of the name (.mp4, .mp3), says what kind of box it is. Inside go the picture, the sound and sometimes subtitles.",
            "A extensão, o final do nome (.mp4, .mp3), diz que tipo de caixa é. Dentro dela vão a imagem, o som e, às vezes, as legendas.",
            "La extensión, el final del nombre (.mp4, .mp3), dice qué tipo de caja es. Dentro van la imagen, el sonido y a veces los subtítulos.",
        ),
        file_name: "big_buck_bunny.mp4",
        track_picture: t(lang, "Picture", "Imagem", "Imagen"),
        track_sound: t(lang, "Sound", "Som", "Sonido"),
        track_subtitle: t(lang, "Subtitle", "Legenda", "Subtítulo"),
        subtitle_sample: t(
            lang,
            "[birds singing]",
            "[pássaros cantando]",
            "[pájaros cantando]",
        ),
        notes: [
            note(
                "package",
                t(
                    lang,
                    "Extension = the box",
                    "Extensão = a caixa",
                    "Extensión = la caja",
                ),
                t(
                    lang,
                    "It decides which programs and devices can open the file.",
                    "Define quais programas e aparelhos conseguem abrir o arquivo.",
                    "Define qué programas y aparatos pueden abrir el archivo.",
                ),
            ),
            note(
                "minimize-2",
                t(
                    lang,
                    "Codec = how it was folded",
                    "Codec = como foi dobrado",
                    "Códec = cómo se dobló",
                ),
                t(
                    lang,
                    "The method that shrinks picture and sound to fit, like folding clothes into a suitcase.",
                    "O método que encolhe imagem e som para caber, como dobrar roupa na mala.",
                    "El método que encoge imagen y sonido para que quepan, como doblar ropa en la maleta.",
                ),
            ),
            note(
                "monitor",
                t(
                    lang,
                    "Resolution = sharpness",
                    "Resolução = a nitidez",
                    "Resolución = la nitidez",
                ),
                t(
                    lang,
                    "720p, 1080p, 4K: more dots on the screen, more space on disk.",
                    "720p, 1080p, 4K: mais pontos na tela, mais espaço no disco.",
                    "720p, 1080p, 4K: más puntos en la pantalla, más espacio en disco.",
                ),
            ),
        ],
        examples_heading: t(
            lang,
            "Two different boxes",
            "Duas caixas diferentes",
            "Dos cajas diferentes",
        ),
        examples: [
            note(
                "audio-lines",
                t(lang, "music.mp3", "musica.mp3", "musica.mp3"),
                t(
                    lang,
                    "Sound only. That is why it is small.",
                    "Só o som. Por isso é pequeno.",
                    "Solo el sonido. Por eso es pequeño.",
                ),
            ),
            note(
                "film",
                t(lang, "movie.mkv", "filme.mkv", "pelicula.mkv"),
                t(
                    lang,
                    "Picture, audio in 2 languages and 3 subtitles.",
                    "Imagem, áudio em 2 idiomas e 3 legendas.",
                    "Imagen, audio en 2 idiomas y 3 subtítulos.",
                ),
            ),
        ],
        loss_heading: t(
            lang,
            "Lossy or lossless?",
            "Com perdas ou sem perdas?",
            "¿Con o sin pérdida?",
        ),
        loss_intro: t(
            lang,
            "To get smaller, most formats throw away details almost nobody notices. Lossless throws nothing away, and the file is much bigger.",
            "Para ficar menor, a maioria dos formatos joga fora detalhes que quase ninguém nota. Sem perdas, nada é jogado fora, e o arquivo fica bem maior.",
            "Para ocupar menos, la mayoría de los formatos descarta detalles que casi nadie nota. Sin pérdida no se descarta nada, y el archivo es mucho mayor.",
        ),
        copies_heading: t(
            lang,
            "A copy of a copy: each new compression loses a little more",
            "Cópia da cópia: cada nova compressão perde um pouco mais",
            "Copia de la copia: cada nueva compresión pierde un poco más",
        ),
        copies: [
            t(lang, "Original", "Original", "Original"),
            t(lang, "1st time", "1ª vez", "1ª vez"),
            t(lang, "3rd time", "3ª vez", "3ª vez"),
            t(lang, "10th time", "10ª vez", "10ª vez"),
        ],
        copies_note: t(
            lang,
            "Exaggerated, so that you can see the difference.",
            "Simulação exagerada, para dar para ver a diferença.",
            "Simulación exagerada, para que se note la diferencia.",
        ),
        lossy: Kind {
            title: t(lang, "Lossy", "Com perdas", "Con pérdida"),
            formats: t(
                lang,
                "MP3, M4A, AAC, OGG, OPUS and almost every video",
                "MP3, M4A, AAC, OGG, OPUS e quase todo vídeo",
                "MP3, M4A, AAC, OGG, OPUS y casi todo video",
            ),
            note: t(
                lang,
                "Small and great for every day",
                "Pequeno e ótimo para o dia a dia",
                "Pequeño e ideal para el día a día",
            ),
        },
        lossless: Kind {
            title: t(lang, "Lossless", "Sem perdas", "Sin pérdida"),
            formats: t(lang, "FLAC and WAV", "FLAC e WAV", "FLAC y WAV"),
            note: t(
                lang,
                "Big, ideal for editing and archiving",
                "Grande, ideal para editar e arquivar",
                "Grande, ideal para editar y archivar",
            ),
        },
        warning_title: t(
            lang,
            "The most common mistake",
            "O erro mais comum",
            "El error más común",
        ),
        warning_body: t(
            lang,
            "Downloading from YouTube as FLAC or WAV does not improve the sound: the site already delivers it lossy. The file only gets much bigger.",
            "Baixar do YouTube em FLAC ou WAV não melhora o som: o site já entrega com perdas. O arquivo só fica bem maior.",
            "Descargar de YouTube en FLAC o WAV no mejora el sonido: el sitio ya lo entrega con pérdida. El archivo solo se vuelve mucho mayor.",
        ),
        credit: t(
            lang,
            "Pictures: Big Buck Bunny © Blender Foundation, CC BY.",
            "Imagens: Big Buck Bunny © Blender Foundation, CC BY.",
            "Imágenes: Big Buck Bunny © Blender Foundation, CC BY.",
        ),
    }
}

fn video(lang: Lang) -> Video {
    let bar = |label, mb, shown| Bar { label, mb, shown };
    Video {
        recommended: t(lang, "Recommended", "Recomendado", "Recomendado"),
        use_for: t(lang, "Use it to", "Use para", "Úsalo para"),
        formats: [
            VideoFormat {
                ext: "mp4",
                headline: t(
                    lang,
                    "The one that works almost everywhere",
                    "O que funciona em quase tudo",
                    "El que funciona en casi todo",
                ),
                body: t(
                    lang,
                    "The format phones, TVs, computers and social networks accept the most.",
                    "É o formato mais aceito por celulares, TVs, computadores e redes sociais.",
                    "El formato más aceptado por teléfonos, televisores, ordenadores y redes sociales.",
                ),
                uses: [
                    t(
                        lang,
                        "Send on WhatsApp",
                        "Mandar no WhatsApp",
                        "Enviar por WhatsApp",
                    ),
                    t(
                        lang,
                        "Post on Instagram, TikTok or YouTube",
                        "Postar no Instagram, TikTok ou YouTube",
                        "Publicar en Instagram, TikTok o YouTube",
                    ),
                ],
                caution: t(
                    lang,
                    "From YouTube it often comes in AV1, a newer codec that older phones and TVs cannot play.",
                    "Do YouTube costuma vir em AV1, um codec novo que celulares e TVs antigos não tocam.",
                    "De YouTube suele venir en AV1, un códec nuevo que teléfonos y televisores antiguos no reproducen.",
                ),
                opens: t(
                    lang,
                    "Opens almost everywhere",
                    "Abre em quase tudo",
                    "Abre en casi todo",
                ),
                recommended: true,
            },
            VideoFormat {
                ext: "mkv",
                headline: t(
                    lang,
                    "The box that holds everything",
                    "A caixa que cabe tudo",
                    "La caja donde cabe todo",
                ),
                body: t(
                    lang,
                    "Carries several audios and subtitles in one file. DoClip takes the best tracks the site has.",
                    "Leva vários áudios e várias legendas no mesmo arquivo. O DoClip pega as melhores faixas do site.",
                    "Lleva varios audios y subtítulos en un archivo. DoClip toma las mejores pistas del sitio.",
                ),
                uses: [
                    t(
                        lang,
                        "Keep movies and classes",
                        "Guardar filmes e aulas",
                        "Guardar películas y clases",
                    ),
                    t(
                        lang,
                        "Get the best picture available",
                        "Ter a melhor imagem disponível",
                        "Tener la mejor imagen disponible",
                    ),
                ],
                caution: t(
                    lang,
                    "Many phones, TVs and social networks do not open it.",
                    "Muitos celulares, TVs e redes sociais não abrem.",
                    "Muchos teléfonos, televisores y redes sociales no lo abren.",
                ),
                opens: t(
                    lang,
                    "Computers and players such as VLC",
                    "Computador e players como o VLC",
                    "Ordenadores y reproductores como VLC",
                ),
                recommended: false,
            },
            VideoFormat {
                ext: "webm",
                headline: t(
                    lang,
                    "Made for the web",
                    "Feito para a internet",
                    "Hecho para internet",
                ),
                body: t(
                    lang,
                    "An open format created by Google. It is usually smaller than a common MP4.",
                    "Formato aberto criado pelo Google. Costuma ficar menor que um MP4 comum.",
                    "Formato abierto creado por Google. Suele ocupar menos que un MP4 común.",
                ),
                uses: [
                    t(
                        lang,
                        "Put a video on a website",
                        "Colocar vídeo num site",
                        "Poner un video en una web",
                    ),
                    t(lang, "Save space", "Economizar espaço", "Ahorrar espacio"),
                ],
                caution: t(
                    lang,
                    "Some editors and older devices do not open it.",
                    "Alguns editores e aparelhos antigos não abrem.",
                    "Algunos editores y aparatos antiguos no lo abren.",
                ),
                opens: t(
                    lang,
                    "Browsers and Android",
                    "Navegadores e Android",
                    "Navegadores y Android",
                ),
                recommended: false,
            },
            VideoFormat {
                ext: "mov",
                headline: t(
                    lang,
                    "Apple's format",
                    "O formato da Apple",
                    "El formato de Apple",
                ),
                body: t(
                    lang,
                    "In DoClip it is the same content as the MP4 in another box: the quality does not change.",
                    "No DoClip é o mesmo conteúdo do MP4 em outra caixa: a qualidade não muda.",
                    "En DoClip es el mismo contenido del MP4 en otra caja: la calidad no cambia.",
                ),
                uses: [
                    t(
                        lang,
                        "Edit in iMovie or Final Cut",
                        "Editar no iMovie ou Final Cut",
                        "Editar en iMovie o Final Cut",
                    ),
                    t(lang, "Work on a Mac", "Trabalhar no Mac", "Trabajar en Mac"),
                ],
                caution: t(
                    lang,
                    "It is not better than MP4, only different.",
                    "Não é melhor que o MP4, só diferente.",
                    "No es mejor que MP4, solo distinto.",
                ),
                opens: t(
                    lang,
                    "Mac, iPhone and editors",
                    "Mac, iPhone e editores",
                    "Mac, iPhone y editores",
                ),
                recommended: false,
            },
        ],
        chart_title: t(
            lang,
            "What weighs most is the resolution, not the extension",
            "O que mais pesa é a resolução, não a extensão",
            "Lo que más pesa es la resolución, no la extensión",
        ),
        chart_note: t(
            lang,
            "10 minutes of an animated film from YouTube. Scenes with a lot of movement weigh more.",
            "10 minutos de uma animação do YouTube. Cenas com muito movimento pesam mais.",
            "10 minutos de una animación de YouTube. Las escenas con mucho movimiento pesan más.",
        ),
        sizes: [
            bar("480p", 35, "35 MB"),
            bar("720p (HD)", 80, "80 MB"),
            bar("1080p (Full HD)", 140, "140 MB"),
            bar("2160p (4K)", 670, "670 MB"),
        ],
        cut_title: t(
            lang,
            "Cutting and splitting always give MP4",
            "Cortar e dividir sempre gera MP4",
            "Cortar y dividir siempre genera MP4",
        ),
        cut_body: t(
            lang,
            "Whatever the source format, cuts and 60-second parts come out as MP4, ready to post.",
            "Qualquer que seja o formato de origem, os cortes e as partes de 60 segundos saem em MP4, prontos para postar.",
            "Sea cual sea el formato de origen, los cortes y las partes de 60 segundos salen en MP4, listos para publicar.",
        ),
        rename_tip: t(
            lang,
            "Renaming video.webm to video.mp4 converts nothing: it is like changing the label on the box. Pick the format when you download.",
            "Renomear video.webm para video.mp4 não converte nada: é como trocar a etiqueta da caixa. Escolha o formato na hora de baixar.",
            "Renombrar video.webm a video.mp4 no convierte nada: es como cambiar la etiqueta de la caja. Elige el formato al descargar.",
        ),
    }
}

fn audio(lang: Lang) -> Audio {
    let format = |ext, what, when, lossless| AudioFormat {
        ext,
        what,
        when,
        lossless,
    };
    let bar = |label, mb, shown| Bar { label, mb, shown };
    Audio {
        columns: [
            t(lang, "Format", "Formato", "Formato"),
            t(lang, "What it is", "O que é", "Qué es"),
            t(
                lang,
                "Choose it when you want",
                "Escolha quando quiser",
                "Elígelo cuando quieras",
            ),
            t(lang, "Quality", "Qualidade", "Calidad"),
        ],
        formats: [
            format(
                "mp3",
                t(
                    lang,
                    "The best known. Plays on any device.",
                    "O mais conhecido. Toca em qualquer aparelho.",
                    "El más conocido. Suena en cualquier aparato.",
                ),
                t(
                    lang,
                    "To listen on a phone, in the car or on a speaker",
                    "Ouvir no celular, no carro, numa caixa de som",
                    "Escuchar en el teléfono, el coche o un altavoz",
                ),
                false,
            ),
            format(
                "m4a",
                t(
                    lang,
                    "MP3's successor. DoClip saves it in high quality, so it weighs more.",
                    "Sucessor do MP3. O DoClip grava em qualidade alta, por isso pesa mais.",
                    "Sucesor del MP3. DoClip lo guarda en calidad alta, por eso pesa más.",
                ),
                t(
                    lang,
                    "A music library on an iPhone or a Mac",
                    "Biblioteca de música no iPhone ou no Mac",
                    "Una biblioteca de música en iPhone o Mac",
                ),
                false,
            ),
            format(
                "aac",
                t(
                    lang,
                    "The sound inside M4A. In DoClip the file comes out as .m4a.",
                    "O som que vai dentro do M4A. No DoClip o arquivo sai como .m4a.",
                    "El sonido que va dentro del M4A. En DoClip el archivo sale como .m4a.",
                ),
                t(
                    lang,
                    "A program or device asks for AAC",
                    "Um programa ou aparelho pedir AAC",
                    "Un programa o aparato pida AAC",
                ),
                false,
            ),
            format(
                "ogg",
                t(
                    lang,
                    "An open and free alternative.",
                    "Alternativa aberta e gratuita.",
                    "Alternativa abierta y gratuita.",
                ),
                t(
                    lang,
                    "Games, Linux and open source programs",
                    "Jogos, Linux e programas de código aberto",
                    "Juegos, Linux y programas de código abierto",
                ),
                false,
            ),
            format(
                "opus",
                t(
                    lang,
                    "The most modern: better sound in less space.",
                    "O mais moderno: som melhor em menos espaço.",
                    "El más moderno: mejor sonido en menos espacio.",
                ),
                t(
                    lang,
                    "Voice, podcasts and saving space",
                    "Voz, podcasts e economizar espaço",
                    "Voz, pódcast y ahorrar espacio",
                ),
                false,
            ),
            format(
                "flac",
                t(
                    lang,
                    "Compresses without throwing anything away, like a ZIP.",
                    "Comprime sem jogar nada fora, como um ZIP.",
                    "Comprime sin descartar nada, como un ZIP.",
                ),
                t(
                    lang,
                    "To keep a high quality original",
                    "Guardar um original de alta qualidade",
                    "Guardar un original de alta calidad",
                ),
                true,
            ),
            format(
                "wav",
                t(
                    lang,
                    "No compression at all. Huge files.",
                    "Sem compressão nenhuma. Arquivos enormes.",
                    "Sin ninguna compresión. Archivos enormes.",
                ),
                t(
                    lang,
                    "To edit audio in professional programs",
                    "Editar áudio em programas profissionais",
                    "Editar audio en programas profesionales",
                ),
                true,
            ),
        ],
        lossy: t(lang, "Lossy", "Com perdas", "Con pérdida"),
        lossless: t(lang, "Lossless", "Sem perdas", "Sin pérdida"),
        chart_title: t(
            lang,
            "How much 3 minutes of sound weigh",
            "Quanto pesam 3 minutos de som",
            "Cuánto pesan 3 minutos de sonido",
        ),
        chart_note: t(
            lang,
            "Measured with DoClip's settings on a film soundtrack. Shorter bar, smaller file.",
            "Medido com as opções do DoClip na trilha de um filme. Barra menor, arquivo menor.",
            "Medido con las opciones de DoClip en la banda sonora de una película. Barra menor, archivo menor.",
        ),
        sizes: [
            bar("MP3", 3, "3 MB"),
            bar("OPUS", 3, "3 MB"),
            bar("OGG", 3, "3 MB"),
            bar("M4A", 9, "9 MB"),
            bar("AAC", 9, "9 MB"),
            bar("FLAC", 31, "31 MB"),
            bar("WAV", 35, "35 MB"),
        ],
        warning_title: t(
            lang,
            "More MB is not always better sound",
            "Mais MB não é sempre som melhor",
            "Más MB no siempre es mejor sonido",
        ),
        warning_body: t(
            lang,
            "If the original is already lossy, like YouTube audio, converting to FLAC or WAV brings nothing back.",
            "Se o original já tem perdas, como o áudio do YouTube, converter para FLAC ou WAV não traz nada de volta.",
            "Si el original ya tiene pérdida, como el audio de YouTube, convertir a FLAC o WAV no recupera nada.",
        ),
        tip: t(
            lang,
            "For everyday listening, MP3 does the job. If space is short, OPUS sounds better at the same size.",
            "Para ouvir no dia a dia, MP3 resolve. Se o espaço é curto, OPUS soa melhor com o mesmo tamanho.",
            "Para escuchar a diario, MP3 basta. Si falta espacio, OPUS suena mejor con el mismo tamaño.",
        ),
    }
}

fn choose(lang: Lang) -> Choose {
    let wish = |icon, text, format, reason| Wish {
        icon,
        text,
        format,
        reason,
    };
    let lossy = t(lang, "Lossy", "Com perdas", "Con pérdida");
    let lossless = t(lang, "Lossless", "Sem perdas", "Sin pérdida");
    let row = |ext, opens, size, is_lossless| Row {
        ext,
        opens,
        size,
        quality: if is_lossless { lossless } else { lossy },
        lossless: is_lossless,
    };
    let everywhere = t(lang, "Almost everywhere", "Quase tudo", "Casi todo");
    let medium = t(lang, "Medium", "Médio", "Mediano");
    let small = t(lang, "Small", "Pequeno", "Pequeño");
    Choose {
        heading: t(lang, "I want to...", "Eu quero...", "Quiero..."),
        wishes: [
            wish(
                "message-circle",
                t(
                    lang,
                    "Send a video on WhatsApp or post it",
                    "Mandar um vídeo no WhatsApp ou postar numa rede",
                    "Enviar un video por WhatsApp o publicarlo",
                ),
                "MP4",
                t(
                    lang,
                    "opens almost everywhere",
                    "abre em quase tudo",
                    "abre en casi todo",
                ),
            ),
            wish(
                "headphones",
                t(
                    lang,
                    "Listen to music on a phone or in the car",
                    "Ouvir música no celular ou no carro",
                    "Escuchar música en el teléfono o el coche",
                ),
                "MP3",
                t(
                    lang,
                    "plays on any device",
                    "toca em qualquer aparelho",
                    "suena en cualquier aparato",
                ),
            ),
            wish(
                "hard-drive",
                t(
                    lang,
                    "Use the least space without bad sound",
                    "Ocupar o menor espaço sem som ruim",
                    "Ocupar lo menos posible sin mal sonido",
                ),
                "OPUS",
                t(
                    lang,
                    "best sound per MB",
                    "melhor som por MB",
                    "mejor sonido por MB",
                ),
            ),
            wish(
                "captions",
                t(
                    lang,
                    "Keep a movie with subtitles and other languages",
                    "Guardar um filme com legendas e outros idiomas",
                    "Guardar una película con subtítulos y otros idiomas",
                ),
                "MKV",
                t(
                    lang,
                    "several tracks in one file",
                    "várias faixas num arquivo",
                    "varias pistas en un archivo",
                ),
            ),
            wish(
                "scissors",
                t(
                    lang,
                    "Edit video in iMovie or Final Cut",
                    "Editar vídeo no iMovie ou no Final Cut",
                    "Editar video en iMovie o Final Cut",
                ),
                "MOV",
                t(
                    lang,
                    "Apple's format",
                    "o formato da Apple",
                    "el formato de Apple",
                ),
            ),
            wish(
                "audio-lines",
                t(
                    lang,
                    "Edit the audio of a podcast",
                    "Editar o áudio de um podcast",
                    "Editar el audio de un pódcast",
                ),
                "WAV",
                t(lang, "no compression", "sem compressão", "sin compresión"),
            ),
            wish(
                "globe",
                t(
                    lang,
                    "Put a video on a website",
                    "Colocar um vídeo num site",
                    "Poner un video en una web",
                ),
                "WEBM",
                t(lang, "light and open", "leve e aberto", "ligero y abierto"),
            ),
            wish(
                "archive",
                t(
                    lang,
                    "Archive an original that is already lossless",
                    "Arquivar um original que já é sem perdas",
                    "Archivar un original que ya es sin pérdida",
                ),
                "FLAC",
                t(
                    lang,
                    "identical and smaller than WAV",
                    "idêntico e menor que WAV",
                    "idéntico y menor que WAV",
                ),
            ),
        ],
        button: t(lang, "Go to Download", "Ir para Baixar", "Ir a Descargar"),
        table_title: t(
            lang,
            "Quick comparison",
            "Comparação rápida",
            "Comparación rápida",
        ),
        columns: [
            t(lang, "Format", "Formato", "Formato"),
            t(lang, "Where it opens", "Onde abre", "Dónde abre"),
            t(lang, "Size", "Tamanho", "Tamaño"),
            t(lang, "Quality", "Qualidade", "Calidad"),
        ],
        rows: [
            row("mp4", everywhere, medium, false),
            row(
                "mkv",
                t(
                    lang,
                    "Computers, some TVs",
                    "Computador, algumas TVs",
                    "Ordenadores, algunos televisores",
                ),
                t(
                    lang,
                    "Medium to large",
                    "Médio a grande",
                    "Mediano a grande",
                ),
                false,
            ),
            row(
                "webm",
                t(
                    lang,
                    "Browsers, Android",
                    "Navegadores, Android",
                    "Navegadores, Android",
                ),
                t(lang, "Smaller", "Menor", "Menor"),
                false,
            ),
            row(
                "mov",
                t(
                    lang,
                    "Mac, iPhone, editors",
                    "Mac, iPhone, editores",
                    "Mac, iPhone, editores",
                ),
                medium,
                false,
            ),
            row("mp3", everywhere, small, false),
            row("m4a", everywhere, medium, false),
            row(
                "aac",
                t(lang, "Most devices", "A maioria", "La mayoría"),
                medium,
                false,
            ),
            row(
                "ogg",
                t(
                    lang,
                    "Android, computers, games",
                    "Android, computador, jogos",
                    "Android, ordenadores, juegos",
                ),
                small,
                false,
            ),
            row(
                "opus",
                t(
                    lang,
                    "Current apps, browsers",
                    "Apps atuais, navegadores",
                    "Apps actuales, navegadores",
                ),
                small,
                false,
            ),
            row(
                "flac",
                t(
                    lang,
                    "Current devices",
                    "Aparelhos atuais",
                    "Aparatos actuales",
                ),
                t(lang, "Large", "Grande", "Grande"),
                true,
            ),
            row(
                "wav",
                everywhere,
                t(lang, "Very large", "Muito grande", "Muy grande"),
                true,
            ),
        ],
    }
}

fn subtitles(lang: Lang) -> Subtitles {
    let kind = |ext, name, what, when, recommended| SubtitleKind {
        ext,
        name,
        what,
        when,
        recommended,
    };
    Subtitles {
        heading: t(
            lang,
            "A subtitle is a text with a clock",
            "Legenda é um texto com relógio",
            "Un subtítulo es un texto con reloj",
        ),
        intro: t(
            lang,
            "Each line says when it appears, when it goes away and what it says. It can be a small file next to the video.",
            "Cada fala diz quando aparece, quando some e o que está escrito. Pode ser um arquivo pequeno ao lado do vídeo.",
            "Cada línea dice cuándo aparece, cuándo desaparece y qué dice. Puede ser un archivo pequeño junto al video.",
        ),
        sample_title: t(
            lang,
            "Inside an .srt file",
            "Dentro de um arquivo .srt",
            "Dentro de un archivo .srt",
        ),
        sample: [
            "1",
            "00:00:01,000 --> 00:00:04,000",
            t(
                lang,
                "[birds singing]",
                "[pássaros cantando]",
                "[pájaros cantando]",
            ),
            "",
            "2",
            "00:00:05,500 --> 00:00:08,000",
        ],
        formats_heading: t(
            lang,
            "Subtitle formats",
            "Formatos de legenda",
            "Formatos de subtítulos",
        ),
        recommended: t(lang, "Recommended", "Recomendado", "Recomendado"),
        formats: [
            kind(
                "srt",
                "SubRip",
                t(
                    lang,
                    "Plain text with times. No colors or positions.",
                    "Texto simples com os tempos. Sem cores nem posição.",
                    "Texto simple con tiempos. Sin colores ni posición.",
                ),
                t(
                    lang,
                    "Almost always: players, TVs, YouTube and editors read it",
                    "Quase sempre: players, TVs, YouTube e editores leem",
                    "Casi siempre: reproductores, televisores, YouTube y editores lo leen",
                ),
                true,
            ),
            kind(
                "vtt",
                "WebVTT",
                t(
                    lang,
                    "Made for web pages. Allows position and simple style.",
                    "Feito para páginas da internet. Permite posição e estilo simples.",
                    "Hecho para páginas web. Permite posición y estilo sencillo.",
                ),
                t(
                    lang,
                    "To put a video with subtitles on a website",
                    "Colocar um vídeo legendado num site",
                    "Poner un video subtitulado en una web",
                ),
                false,
            ),
            kind(
                "ass",
                "Advanced SubStation Alpha",
                t(
                    lang,
                    "Fonts, colors, positions and karaoke effects.",
                    "Fontes, cores, posições e efeitos de karaokê.",
                    "Fuentes, colores, posiciones y efectos de karaoke.",
                ),
                t(
                    lang,
                    "Styled subtitles, common in anime",
                    "Legendas estilizadas, comuns em animes",
                    "Subtítulos con estilo, comunes en anime",
                ),
                false,
            ),
            kind(
                "ssa",
                "SubStation Alpha",
                t(
                    lang,
                    "The older version of ASS, with fewer features.",
                    "A versão antiga do ASS, com menos recursos.",
                    "La versión antigua de ASS, con menos funciones.",
                ),
                t(
                    lang,
                    "Only if an old program asks for it",
                    "Só se um programa antigo pedir",
                    "Solo si un programa antiguo lo pide",
                ),
                false,
            ),
        ],
        ways_heading: t(
            lang,
            "Three ways a video carries subtitles",
            "Três jeitos de o vídeo levar legenda",
            "Tres maneras de llevar subtítulos",
        ),
        ways: [
            note(
                "file-text",
                t(lang, "Separate file", "Arquivo separado", "Archivo aparte"),
                t(
                    lang,
                    "Next to the video, with the same name. You can turn it off or swap it.",
                    "Ao lado do vídeo, com o mesmo nome. Dá para desligar ou trocar.",
                    "Junto al video, con el mismo nombre. Se puede apagar o cambiar.",
                ),
            ),
            note(
                "package",
                t(
                    lang,
                    "Inside the box",
                    "Dentro da caixa",
                    "Dentro de la caja",
                ),
                t(
                    lang,
                    "Travels in the same file as the video, mostly MKV. You can still turn it off.",
                    "Vai no mesmo arquivo do vídeo, em geral MKV. Ainda dá para desligar.",
                    "Va en el mismo archivo que el video, normalmente MKV. Todavía se puede apagar.",
                ),
            ),
            note(
                "image",
                t(
                    lang,
                    "Burned into the picture",
                    "Gravada na imagem",
                    "Grabado en la imagen",
                ),
                t(
                    lang,
                    "Becomes part of the picture. Shows everywhere and cannot be turned off.",
                    "Vira parte da imagem. Aparece em todo lugar e não dá para desligar.",
                    "Pasa a ser parte de la imagen. Se ve en todas partes y no se puede apagar.",
                ),
            ),
        ],
        doclip_saves: t(
            lang,
            "What DoClip saves",
            "É o que o DoClip salva",
            "Lo que guarda DoClip",
        ),
        origins_heading: t(lang, "Who wrote it", "Quem escreveu", "Quién lo escribió"),
        origins: [
            note(
                "user",
                t(
                    lang,
                    "Written by people",
                    "Feita por pessoas",
                    "Hecho por personas",
                ),
                t(
                    lang,
                    "Sent by the video's owner. Usually right.",
                    "Enviada por quem publicou o vídeo. Costuma estar certa.",
                    "Enviado por quien publicó el video. Suele estar bien.",
                ),
            ),
            note(
                "bot",
                t(
                    lang,
                    "Automatic (auto)",
                    "Automática (auto)",
                    "Automático (auto)",
                ),
                t(
                    lang,
                    "Written by the site's computer. It can get words and names wrong.",
                    "Escrita pelo computador do site. Pode errar palavras e nomes.",
                    "Escrito por el ordenador del sitio. Puede fallar en palabras y nombres.",
                ),
            ),
        ],
    }
}

fn tutorial(lang: Lang) -> Tutorial {
    Tutorial {
        heading: t(
            lang,
            "Download a video with subtitles",
            "Baixe um vídeo com legenda",
            "Descarga un video con subtítulos",
        ),
        steps: [
            note(
                "link",
                t(lang, "Paste the link", "Cole o link", "Pega el enlace"),
                t(
                    lang,
                    "Open Download, paste the video's address and wait for the preview.",
                    "Abra Baixar, cole o endereço do vídeo e espere a prévia.",
                    "Abre Descargar, pega la dirección del video y espera la vista previa.",
                ),
            ),
            note(
                "captions",
                t(
                    lang,
                    "Pick the language",
                    "Escolha o idioma",
                    "Elige el idioma",
                ),
                t(
                    lang,
                    "Under Subtitles, click a language. If that field does not show up, the site has no subtitles for this video.",
                    "Em Legendas, clique num idioma. Se esse campo não aparecer, o site não tem legenda para esse vídeo.",
                    "En Subtítulos, haz clic en un idioma. Si ese campo no aparece, el sitio no tiene subtítulos para este video.",
                ),
            ),
            note(
                "file-text",
                t(lang, "Keep SRT", "Deixe em SRT", "Deja SRT"),
                t(
                    lang,
                    "Under Subtitle format, SRT works almost everywhere.",
                    "Em Formato da legenda, o SRT funciona em quase tudo.",
                    "En Formato de subtítulo, SRT funciona en casi todo.",
                ),
            ),
            note(
                "download",
                t(lang, "Download", "Baixe", "Descarga"),
                t(
                    lang,
                    "The video and the subtitle land side by side: name.mp4 and name.en.srt.",
                    "O vídeo e a legenda ficam lado a lado: nome.mp4 e nome.pt.srt.",
                    "El video y el subtítulo quedan juntos: nombre.mp4 y nombre.es.srt.",
                ),
            ),
            note(
                "refresh-cw",
                t(
                    lang,
                    "Already have the video?",
                    "Já tinha o vídeo?",
                    "¿Ya tenías el video?",
                ),
                t(
                    lang,
                    "Paste the same link, use the same name and playlist, and turn on Subtitles only.",
                    "Cole o mesmo link, use o mesmo nome e a mesma playlist e marque Só legenda.",
                    "Pega el mismo enlace, usa el mismo nombre y la misma playlist y marca Solo subtítulos.",
                ),
            ),
        ],
        watch_heading: t(
            lang,
            "Now watch it",
            "Agora é só assistir",
            "Ahora, a verlo",
        ),
        watch: [
            note(
                "monitor",
                t(
                    lang,
                    "On the computer, with VLC",
                    "No computador, com o VLC",
                    "En el ordenador, con VLC",
                ),
                t(
                    lang,
                    "Open the video in VLC: a subtitle with the same name in the same folder loads by itself.",
                    "Abra o vídeo no VLC: a legenda com o mesmo nome, na mesma pasta, entra sozinha.",
                    "Abre el video en VLC: el subtítulo con el mismo nombre, en la misma carpeta, se carga solo.",
                ),
            ),
            note(
                "globe",
                t(
                    lang,
                    "In the web version",
                    "Na versão web",
                    "En la versión web",
                ),
                t(
                    lang,
                    "Under the player there are links to download the subtitle file.",
                    "Abaixo do player há links para baixar o arquivo da legenda.",
                    "Debajo del reproductor hay enlaces para descargar el archivo de subtítulos.",
                ),
            ),
            note(
                "upload",
                t(lang, "On YouTube", "No YouTube", "En YouTube"),
                t(
                    lang,
                    "When you publish your video, send the .srt in the Subtitles part of YouTube Studio.",
                    "Ao publicar seu vídeo, envie o .srt na parte Legendas do YouTube Studio.",
                    "Al publicar tu video, sube el .srt en la sección Subtítulos de YouTube Studio.",
                ),
            ),
            note(
                "message-circle",
                t(
                    lang,
                    "WhatsApp, Instagram and TikTok",
                    "WhatsApp, Instagram e TikTok",
                    "WhatsApp, Instagram y TikTok",
                ),
                t(
                    lang,
                    "They ignore the separate file. Burn it into the picture with the free HandBrake: Subtitles tab, import the .srt and tick Burn In.",
                    "Eles ignoram o arquivo separado. Grave na imagem com o HandBrake, que é grátis: aba Subtitles, importe o .srt e marque Burn In.",
                    "Ignoran el archivo aparte. Grábalo en la imagen con HandBrake, que es gratis: pestaña Subtitles, importa el .srt y marca Burn In.",
                ),
            ),
        ],
        limit_title: t(
            lang,
            "What DoClip does not do yet",
            "O que o DoClip ainda não faz",
            "Lo que DoClip todavía no hace",
        ),
        limit_body: t(
            lang,
            "Its own players do not show subtitles on screen, and it does not burn them into the video.",
            "Os players dele não mostram a legenda na tela, e ele não grava a legenda dentro do vídeo.",
            "Sus reproductores no muestran los subtítulos en pantalla, y no los graba dentro del video.",
        ),
        button: t(lang, "Go to Download", "Ir para Baixar", "Ir a Descargar"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{DownloadFormat, SubtitleFormat};

    #[test]
    fn every_format_the_app_offers_is_explained() {
        for &lang in Lang::all() {
            let content = content(lang);
            let video: Vec<_> = content.video.formats.iter().map(|f| f.ext).collect();
            assert_eq!(
                video,
                DownloadFormat::ALL_VIDEO.map(DownloadFormat::extension)
            );
            for format in DownloadFormat::ALL_AUDIO {
                let explained = content
                    .audio
                    .formats
                    .iter()
                    .find(|f| f.ext == format.extension());
                assert_eq!(explained.map(|f| f.lossless), Some(format.is_lossless()));
            }
            let rows: Vec<_> = content.choose.rows.iter().map(|r| r.ext).collect();
            for format in DownloadFormat::ALL {
                assert!(rows.contains(&format.extension()), "{format:?}");
            }
            let subtitles: Vec<_> = content.subtitles.formats.iter().map(|f| f.ext).collect();
            assert_eq!(
                subtitles,
                SubtitleFormat::ALL.map(SubtitleFormat::extension)
            );
        }
    }

    #[test]
    fn the_three_languages_say_it_their_own_way() {
        let [en, pt, es] = [Lang::En, Lang::Pt, Lang::Es].map(content);
        for (en, other) in [(&en, &pt), (&en, &es)] {
            assert_ne!(en.basics.intro, other.basics.intro);
            assert_ne!(en.video.rename_tip, other.video.rename_tip);
            assert_ne!(en.audio.tip, other.audio.tip);
            assert_ne!(en.subtitles.intro, other.subtitles.intro);
            assert_ne!(en.tutorial.limit_body, other.tutorial.limit_body);
        }
    }
}

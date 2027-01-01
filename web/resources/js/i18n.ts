export type Lang = "en" | "pt" | "es";

export function normalizeLang(raw?: string | null): Lang {
    const v = (raw || "").trim().toLowerCase();
    if (v === "pt" || v === "pt-br") return "pt";
    if (v === "es" || v === "es-es") return "es";
    return "en";
}

export const LANG_OPTIONS: { code: Lang; label: string }[] = [
    { code: "en", label: "English" },
    { code: "pt", label: "Português" },
    { code: "es", label: "Español" },
];

const DICT: Record<string, Record<Lang, string>> = {
    "history.e_vault_cover_updated_many": {
        en: "{n} playlists got a new cover: {names}",
        pt: "{n} playlists com capa nova: {names}",
        es: "{n} playlists con portada nueva: {names}",
    },
    "auth.sign_in_title": {
        en: "Login",
        pt: "Login",
        es: "Login",
    },
    "auth.create_title": {
        en: "Create your account",
        pt: "Crie sua conta",
        es: "Crea tu cuenta",
    },
    "auth.recover_title": {
        en: "Recover your account",
        pt: "Recupere sua conta",
        es: "Recupera tu cuenta",
    },
    "auth.recover_note": {
        en: "Use one of your recovery codes to choose a new password.",
        pt: "Use um dos seus códigos de recuperação para escolher uma nova senha.",
        es: "Usa uno de tus códigos de recuperación para elegir una contraseña nueva.",
    },
    "auth.forgot": {
        en: "Forgot the password",
        pt: "Esqueci a senha",
        es: "Olvidé la contraseña",
    },
    "auth.recover_submit": {
        en: "Recover account",
        pt: "Recuperar conta",
        es: "Recuperar cuenta",
    },
    "auth.new_password": {
        en: "New password",
        pt: "Nova senha",
        es: "Nueva contraseña",
    },
    "auth.backup_code": {
        en: "Recovery code",
        pt: "Código de recuperação",
        es: "Código de recuperación",
    },
    "auth.copy_codes": {
        en: "Copy the codes",
        pt: "Copiar os códigos",
        es: "Copiar los códigos",
    },
    "auth.enter": {
        en: "Enter DoClip",
        pt: "Entrar no DoClip",
        es: "Entrar en DoClip",
    },
    "auth.show_password": {
        en: "Show the password",
        pt: "Mostrar a senha",
        es: "Mostrar la contraseña",
    },
    "auth.hide_password": {
        en: "Hide the password",
        pt: "Esconder a senha",
        es: "Ocultar la contraseña",
    },
    "auth.username_hint": {
        en: "{min} to {max} lowercase letters",
        pt: "De {min} a {max} letras minúsculas",
        es: "De {min} a {max} letras minúsculas",
    },
    "auth.rule_length": {
        en: "At least 8 characters",
        pt: "Pelo menos 8 caracteres",
        es: "Al menos 8 caracteres",
    },
    "auth.rule_upper": {
        en: "One capital letter",
        pt: "Uma letra maiúscula",
        es: "Una letra mayúscula",
    },
    "auth.rule_lower": {
        en: "One small letter",
        pt: "Uma letra minúscula",
        es: "Una letra minúscula",
    },
    "auth.rule_digit": {
        en: "One number",
        pt: "Um número",
        es: "Un número",
    },
    "auth.rule_special": {
        en: "One symbol, like ! @ # $",
        pt: "Um símbolo, como ! @ # $",
        es: "Un símbolo, como ! @ # $",
    },
    "auth.rule_met": {
        en: "done",
        pt: "atendido",
        es: "cumplido",
    },
    "auth.rule_missing": {
        en: "missing",
        pt: "faltando",
        es: "falta",
    },
    "msg.codes_copied": {
        en: "Codes copied.",
        pt: "Códigos copiados.",
        es: "Códigos copiados.",
    },
    "cfg.index": {
        en: "Sections of the settings",
        pt: "Seções das configurações",
        es: "Secciones de los ajustes",
    },
    "cfg.account": {
        en: "Account and security",
        pt: "Conta e segurança",
        es: "Cuenta y seguridad",
    },
    "cfg.folders": {
        en: "Folders and tools",
        pt: "Pastas e ferramentas",
        es: "Carpetas y herramientas",
    },
    "cfg.updates": {
        en: "Updates",
        pt: "Atualizações",
        es: "Actualizaciones",
    },
    "cfg.signed_in_as": {
        en: "Signed in as {name}",
        pt: "Conectado como {name}",
        es: "Conectado como {name}",
    },
    "cfg.theme": {
        en: "Theme",
        pt: "Tema",
        es: "Tema",
    },
    "cfg.theme_hint": {
        en: "Also at the bottom of the sidebar",
        pt: "Também dá para trocar no rodapé da barra lateral",
        es: "También está al pie de la barra lateral",
    },
    "cfg.dark": {
        en: "Dark",
        pt: "Escuro",
        es: "Oscuro",
    },
    "cfg.light": {
        en: "Light",
        pt: "Claro",
        es: "Claro",
    },
    "cfg.text_size": {
        en: "Text size",
        pt: "Tamanho do texto",
        es: "Tamaño del texto",
    },
    "cfg.text_size_hint": {
        en: "DoClip already fits your screen ({screen})",
        pt: "O DoClip já se ajusta à sua tela ({screen})",
        es: "DoClip ya se adapta a tu pantalla ({screen})",
    },
    "cfg.lang_hint": {
        en: "For the whole app",
        pt: "Vale para o app inteiro",
        es: "Para toda la aplicación",
    },
    "cfg.fullscreen": {
        en: "Full screen",
        pt: "Tela cheia",
        es: "Pantalla completa",
    },
    "cfg.fullscreen_hint": {
        en: "DoClip takes the whole screen",
        pt: "O DoClip ocupa a tela toda",
        es: "DoClip ocupa toda la pantalla",
    },
    "cfg.2fa_on_hint": {
        en: "On. A code from your phone is asked when you sign in",
        pt: "Ligada. Um código do celular é pedido ao entrar",
        es: "Activada. Al entrar se pide un código del móvil",
    },
    "cfg.2fa_off_hint": {
        en: "Off. Ask for a code from your phone when signing in",
        pt: "Desligada. Peça um código do celular ao entrar",
        es: "Desactivada. Pide un código del móvil al entrar",
    },
    "cfg.2fa_copy_key": {
        en: "Copy the key",
        pt: "Copiar a chave",
        es: "Copiar la clave",
    },
    "cfg.delete_hint": {
        en: "Locks again when you sign out or reload",
        pt: "Volta a ficar bloqueado ao sair ou recarregar",
        es: "Se bloquea de nuevo al salir o recargar",
    },
    "cfg.clips_folder": {
        en: "Folder of your clips",
        pt: "Pasta dos clipes",
        es: "Carpeta de los clips",
    },
    "cfg.uploads_folder": {
        en: "Folder of sent files",
        pt: "Pasta dos arquivos enviados",
        es: "Carpeta de los archivos enviados",
    },
    "cfg.library_file": {
        en: "Library file",
        pt: "Arquivo da biblioteca",
        es: "Archivo de la biblioteca",
    },
    "cfg.check_again": {
        en: "Check again",
        pt: "Verificar",
        es: "Comprobar",
    },
    "cfg.tool_ready": {
        en: "Found",
        pt: "Encontrado",
        es: "Encontrado",
    },
    "cfg.tool_missing": {
        en: "Missing",
        pt: "Faltando",
        es: "Falta",
    },
    "cfg.tool_missing_hint": {
        en: "Not found on this computer",
        pt: "Não encontrado neste computador",
        es: "No se encontró en este equipo",
    },
    "cfg.install": {
        en: "Install",
        pt: "Instalar",
        es: "Instalar",
    },
    "cfg.installing": {
        en: "Installing…",
        pt: "Instalando…",
        es: "Instalando…",
    },
    "cfg.auto_upgrade": {
        en: "Automatic updates",
        pt: "Atualizações automáticas",
        es: "Actualizaciones automáticas",
    },
    "cfg.auto_upgrade_hint": {
        en: "Looks for a new version when you sign in and every hour",
        pt: "Procura uma versão nova ao entrar e a cada hora",
        es: "Busca una versión nueva al entrar y cada hora",
    },
    "cfg.version": {
        en: "Version {version}",
        pt: "Versão {version}",
        es: "Versión {version}",
    },
    "cfg.check_updates": {
        en: "Check now",
        pt: "Procurar",
        es: "Buscar",
    },
    "report.send": {
        en: "Send error reports",
        pt: "Enviar relatórios de erro",
        es: "Enviar informes de error",
    },
    "msg.delete_on": {
        en: "You can delete clips until you sign out or reload.",
        pt: "Você pode apagar clipes até sair ou recarregar.",
        es: "Puedes eliminar clips hasta salir o recargar.",
    },
    "msg.delete_off": {
        en: "Deleting is locked again.",
        pt: "Apagar está bloqueado de novo.",
        es: "Eliminar vuelve a estar bloqueado.",
    },
    "msg.fullscreen_blocked": {
        en: "The browser did not allow full screen.",
        pt: "O navegador não permitiu a tela cheia.",
        es: "El navegador no permitió la pantalla completa.",
    },
    "msg.ytdlp_installed": {
        en: "yt-dlp installed.",
        pt: "yt-dlp instalado.",
        es: "yt-dlp instalado.",
    },
    "msg.up_to_date": {
        en: "You have the newest version ({version}).",
        pt: "Você está na versão mais nova ({version}).",
        es: "Tienes la versión más reciente ({version}).",
    },
    "msg.key_copied": {
        en: "Key copied.",
        pt: "Chave copiada.",
        es: "Clave copiada.",
    },
    "history.f_organisation": {
        en: "Organisation",
        pt: "Organização",
        es: "Organización",
    },
    "history.more": {
        en: "More actions for {name}",
        pt: "Mais ações para {name}",
        es: "Más acciones para {name}",
    },
    "history.from_site": {
        en: "Downloaded from {site}",
        pt: "Baixado do {site}",
        es: "Descargado de {site}",
    },
    "history.r_download": {
        en: "Downloaded",
        pt: "Baixado",
        es: "Descargado",
    },
    "history.r_cut": {
        en: "Cut of {time}",
        pt: "Corte de {time}",
        es: "Corte de {time}",
    },
    "history.r_edit": {
        en: "Edited video",
        pt: "Vídeo editado",
        es: "Video editado",
    },
    "history.r_split": {
        en: "60-second part",
        pt: "Parte de 60 segundos",
        es: "Parte de 60 segundos",
    },
    "history.r_audio": {
        en: "MP3 audio",
        pt: "Áudio MP3",
        es: "Audio MP3",
    },
    "history.r_upload": {
        en: "Sent from your computer",
        pt: "Enviado do computador",
        es: "Enviado desde el equipo",
    },
    "history.gone_short": {
        en: "no longer in the library",
        pt: "não está mais na biblioteca",
        es: "ya no está en la biblioteca",
    },
    "history.e_vault_created": {
        en: "Playlist {name} created",
        pt: "Playlist {name} criada",
        es: "Playlist {name} creada",
    },
    "history.e_vault_created_many": {
        en: "{n} playlists created: {names}",
        pt: "{n} playlists criadas: {names}",
        es: "{n} playlists creadas: {names}",
    },
    "history.e_vault_updated": {
        en: "Playlist {name} changed",
        pt: "Playlist {name} alterada",
        es: "Playlist {name} modificada",
    },
    "history.e_vault_deleted": {
        en: "Playlist {name} deleted",
        pt: "Playlist {name} apagada",
        es: "Playlist {name} eliminada",
    },
    "history.e_vault_cover_updated": {
        en: "New cover for the playlist {name}",
        pt: "Nova capa na playlist {name}",
        es: "Nueva portada en la playlist {name}",
    },
    "history.e_vault_cover_removed": {
        en: "Cover of the playlist {name} removed",
        pt: "Capa da playlist {name} removida",
        es: "Portada de la playlist {name} quitada",
    },
    "history.e_vault_assets_moved": {
        en: "Clips moved out of the playlist {name}",
        pt: "Clipes saíram da playlist {name}",
        es: "Los clips salieron de la playlist {name}",
    },
    "history.e_category_created": {
        en: "Category {name} created",
        pt: "Categoria {name} criada",
        es: "Categoría {name} creada",
    },
    "history.e_category_created_many": {
        en: "{n} categories created: {names}",
        pt: "{n} categorias criadas: {names}",
        es: "{n} categorías creadas: {names}",
    },
    "history.e_category_updated": {
        en: "Category {name} changed",
        pt: "Categoria {name} alterada",
        es: "Categoría {name} modificada",
    },
    "history.e_category_deleted": {
        en: "Category {name} deleted",
        pt: "Categoria {name} apagada",
        es: "Categoría {name} eliminada",
    },
    "history.e_category_assets_moved": {
        en: "Clips moved out of the category {name}",
        pt: "Clipes saíram da categoria {name}",
        es: "Los clips salieron de la categoría {name}",
    },
    "history.e_asset_moved": {
        en: "{name} went to the playlist {playlist}",
        pt: "{name} foi para a playlist {playlist}",
        es: "{name} pasó a la playlist {playlist}",
    },
    "history.e_asset_renamed": {
        en: "A clip was renamed to {name}",
        pt: "Um clipe passou a se chamar {name}",
        es: "Un clip pasó a llamarse {name}",
    },
    "history.e_asset_deleted": {
        en: "{name} deleted",
        pt: "{name} apagado",
        es: "{name} eliminado",
    },
    "history.e_media_compressed": {
        en: "{name} made smaller",
        pt: "{name} ficou menor",
        es: "{name} quedó más pequeño",
    },
    "history.e_user_registered": {
        en: "Account {name} created",
        pt: "Conta {name} criada",
        es: "Cuenta {name} creada",
    },
    "history.e_password_reset_backup_code": {
        en: "Password of {name} changed with a backup code",
        pt: "Senha de {name} trocada com um código reserva",
        es: "Contraseña de {name} cambiada con un código de respaldo",
    },
    "history.e_password_changed": {
        en: "Password of {name} changed",
        pt: "Senha de {name} trocada",
        es: "Contraseña de {name} cambiada",
    },
    "history.e_backup_codes_regenerated": {
        en: "New backup codes for {name}",
        pt: "Novos códigos de recuperação para {name}",
        es: "Nuevos códigos de recuperación para {name}",
    },
    "history.e_totp_enabled": {
        en: "Two-step sign-in turned on for {name}",
        pt: "Verificação em duas etapas ligada para {name}",
        es: "Verificación en dos pasos activada para {name}",
    },
    "history.e_totp_disabled": {
        en: "Two-step sign-in turned off for {name}",
        pt: "Verificação em duas etapas desligada para {name}",
        es: "Verificación en dos pasos desactivada para {name}",
    },
    "studio.change": {
        en: "Change video",
        pt: "Trocar vídeo",
        es: "Cambiar video",
    },
    "edit.pick_intro": {
        en: "Choose a video to start.",
        pt: "Escolha um vídeo para começar.",
        es: "Elige un video para empezar.",
    },
    "edit.intro": {
        en: "Choose the part, adjust the framing and save a new clip. The original does not change.",
        pt: "Escolha o trecho, ajuste o enquadramento e salve um clipe novo. O original não muda.",
        es: "Elige el fragmento, ajusta el encuadre y guarda un clip nuevo. El original no cambia.",
    },
    "edit.new_clip": {
        en: "New clip",
        pt: "Novo clipe",
        es: "Nuevo clip",
    },
    "edit.framing": {
        en: "Framing",
        pt: "Enquadramento",
        es: "Encuadre",
    },
    "edit.mark_start": {
        en: "Start here",
        pt: "Começar aqui",
        es: "Empezar aquí",
    },
    "edit.mark_end": {
        en: "End here",
        pt: "Terminar aqui",
        es: "Terminar aquí",
    },
    "edit.drag_to_move": {
        en: "drag to move",
        pt: "arraste para mover",
        es: "arrastra para mover",
    },
    "edit.save": {
        en: "Save clip of {t}",
        pt: "Salvar clipe de {t}",
        es: "Guardar clip de {t}",
    },
    "edit.save_clip": {
        en: "Save clip",
        pt: "Salvar clipe",
        es: "Guardar clip",
    },
    "edit.saving": {
        en: "Saving…",
        pt: "Salvando…",
        es: "Guardando…",
    },
    "split.marked": {
        en: "{n} of {total} selected",
        pt: "{n} de {total} marcadas",
        es: "{n} de {total} marcadas",
    },
    "split.none": {
        en: "Uncheck all",
        pt: "Desmarcar todas",
        es: "Desmarcar todas",
    },
    "split.all": {
        en: "Check all",
        pt: "Marcar todas",
        es: "Marcar todas",
    },
    "split.part": {
        en: "Part {n}",
        pt: "Parte {n}",
        es: "Parte {n}",
    },
    "split.gives": {
        en: "makes {n} parts",
        pt: "dá {n} partes",
        es: "da {n} partes",
    },
    "split.new_clips": {
        en: "New clips",
        pt: "Novos clipes",
        es: "Nuevos clips",
    },
    "split.new_list": {
        en: "Clips just created",
        pt: "Clipes recém-criados",
        es: "Clips recién creados",
    },
    "split.preview": {
        en: "Watch part {n}",
        pt: "Ver a parte {n}",
        es: "Ver la parte {n}",
    },
    "split.last_short": {
        en: "The last part has {n} seconds",
        pt: "A última parte tem {n} segundos",
        es: "La última parte tiene {n} segundos",
    },
    "split.splitting": {
        en: "Splitting…",
        pt: "Cortando…",
        es: "Dividiendo…",
    },
    "split.too_long": {
        en: "This video is longer than 3 hours.",
        pt: "Este vídeo tem mais de 3 horas.",
        es: "Este video dura más de 3 horas.",
    },
    "dl.intro": {
        en: "Paste the link. DoClip recognises the site and fills in the rest.",
        pt: "Cole o link. O DoClip reconhece o site e já preenche o resto.",
        es: "Pega el enlace. DoClip reconoce el sitio y rellena el resto.",
    },
    "dl.clear": {
        en: "Clear",
        pt: "Limpar",
        es: "Limpiar",
    },
    "dl.also": {
        en: "Also works with {sites}, +26 more sites and any video page (up to 3 hours)",
        pt: "Também funciona com {sites}, +26 sites e qualquer página com vídeo (até 3 horas)",
        es: "También funciona con {sites}, +26 sitios y cualquier página con video (hasta 3 horas)",
    },
    "dl.works": {
        en: "Works with {sites}, +26 more sites and any video page (up to 3 hours)",
        pt: "Funciona com {sites}, +26 sites e qualquer página com vídeo (até 3 horas)",
        es: "Funciona con {sites}, +26 sitios y cualquier página con video (hasta 3 horas)",
    },
    "dl.unknown": {
        en: "Link not recognised",
        pt: "Link não reconhecido",
        es: "Enlace no reconocido",
    },
    "dl.reading": {
        en: "Reading the link…",
        pt: "Lendo o link…",
        es: "Leyendo el enlace…",
    },
    "dl.retry": {
        en: "Try again",
        pt: "Tentar de novo",
        es: "Reintentar",
    },
    "dl.video": {
        en: "MP4 video",
        pt: "Vídeo MP4",
        es: "Video MP4",
    },
    "dl.audio": {
        en: "MP3 audio",
        pt: "Áudio MP3",
        es: "Audio MP3",
    },
    "dl.download_video": {
        en: "Download video",
        pt: "Baixar vídeo",
        es: "Descargar video",
    },
    "dl.download_audio": {
        en: "Download audio",
        pt: "Baixar áudio",
        es: "Descargar audio",
    },
    "dl.goes_to": {
        en: "Goes to {path}",
        pt: "Vai para {path}",
        es: "Va a {path}",
    },
    "dl.progress": {
        en: "Downloading {percent}%",
        pt: "Baixando {percent}%",
        es: "Descargando {percent}%",
    },
    "dl.empty": {
        en: "The video and its form show up here when you paste a link",
        pt: "O vídeo e o formulário aparecem aqui quando você colar um link",
        es: "El video y el formulario aparecen aquí al pegar un enlace",
    },
    "dl.none_recent": {
        en: "Nothing downloaded yet.",
        pt: "Nada baixado ainda.",
        es: "Todavía no hay descargas.",
    },
    "dl.play": {
        en: "Play {name}",
        pt: "Tocar {name}",
        es: "Reproducir {name}",
    },
    "dl.no_playlists": {
        en: "Create a playlist in the library before downloading.",
        pt: "Crie uma playlist na biblioteca antes de baixar.",
        es: "Crea una playlist en la biblioteca antes de descargar.",
    },
    "dl.show_in_library": {
        en: "Show in the library",
        pt: "Ver na biblioteca",
        es: "Ver en la biblioteca",
    },
    "dl.cancel": {
        en: "Cancel download",
        pt: "Cancelar download",
        es: "Cancelar descarga",
    },
    "dl.cancelling": {
        en: "Cancelling…",
        pt: "Cancelando…",
        es: "Cancelando…",
    },
    "dl.cancelled": {
        en: "Download cancelled.",
        pt: "Download cancelado.",
        es: "Descarga cancelada.",
    },
    "dl.quality": {
        en: "Quality",
        pt: "Qualidade",
        es: "Calidad",
    },
    "dl.quality_auto": {
        en: "Best available",
        pt: "Melhor disponível",
        es: "Mejor disponible",
    },
    "dl.video_formats": {
        en: "Video",
        pt: "Vídeo",
        es: "Video",
    },
    "dl.audio_formats": {
        en: "Audio",
        pt: "Áudio",
        es: "Audio",
    },
    "dl.size_preview": {
        en: "Estimated file size: ~{size} ({spec})",
        pt: "Tamanho estimado do arquivo: ~{size} ({spec})",
        es: "Tamaño estimado del archivo: ~{size} ({spec})",
    },
    "dl.size_preview_audio": {
        en: "Estimated audio size: ~{size} ({format})",
        pt: "Tamanho estimado do áudio: ~{size} ({format})",
        es: "Tamaño estimado del audio: ~{size} ({format})",
    },
    "dl.subtitles": {
        en: "Subtitles",
        pt: "Legendas",
        es: "Subtítulos",
    },
    "dl.subtitles_none": {
        en: "No subtitles",
        pt: "Sem legendas",
        es: "Sin subtítulos",
    },
    "dl.subtitles_only": {
        en: "Subtitles only",
        pt: "Só legenda",
        es: "Solo subtítulos",
    },
    "dl.subtitle_format": {
        en: "Subtitle format",
        pt: "Formato da legenda",
        es: "Formato de subtítulo",
    },
    "dl.subtitles_saved": {
        en: "Subtitles saved: {name}",
        pt: "Legenda salva: {name}",
        es: "Subtítulos guardados: {name}",
    },
    "dl.download_subtitles": {
        en: "Download subtitles",
        pt: "Baixar legendas",
        es: "Descargar subtítulos",
    },
    "dl.subtitles_auto_badge": {
        en: "auto",
        pt: "auto",
        es: "auto",
    },
    "clip.subtitles": {
        en: "Subtitles",
        pt: "Legendas",
        es: "Subtítulos",
    },
    "player.browser_preview_unsupported": {
        en: "This browser cannot play .{format} videos inline.",
        pt: "Este navegador não consegue reproduzir vídeos .{format} diretamente.",
        es: "Este navegador no puede reproducir videos .{format} en línea.",
    },
    "player.download_clip": {
        en: "Download file",
        pt: "Baixar arquivo",
        es: "Descargar archivo",
    },
    "cookies.on": {
        en: "Cookies: in use",
        pt: "Cookies: em uso",
        es: "Cookies: en uso",
    },
    "cookies.auto": {
        en: "Cookies: automatic",
        pt: "Cookies: automático",
        es: "Cookies: automático",
    },
    "cookies.help": {
        en: "Reddit refuses some videos to visitors. Choose the browser where you are signed in to reddit.com, or give the file of its cookies, exported with the extension “Get cookies.txt LOCALLY”. They are only used for Reddit links.",
        pt: "O Reddit recusa alguns vídeos a visitantes. Escolha o navegador em que você entrou no reddit.com, ou informe o arquivo de cookies, exportado com a extensão “Get cookies.txt LOCALLY”. Eles só são usados em links do Reddit.",
        es: "Reddit niega algunos videos a los visitantes. Elige el navegador donde entraste en reddit.com, o indica el archivo de cookies, exportado con la extensión “Get cookies.txt LOCALLY”. Solo se usan en enlaces de Reddit.",
    },
    "cookies.browser": {
        en: "Browser",
        pt: "Navegador",
        es: "Navegador",
    },
    "cookies.none": {
        en: "None",
        pt: "Nenhum",
        es: "Ninguno",
    },
    "cookies.file": {
        en: "Cookies file",
        pt: "Arquivo de cookies",
        es: "Archivo de cookies",
    },
    "msg.cookies_saved": {
        en: "Cookie settings saved.",
        pt: "Configuração de cookies salva.",
        es: "Configuración de cookies guardada.",
    },
    "msg.downloaded": {
        en: "{name} saved ({size}).",
        pt: "{name} salvo ({size}).",
        es: "{name} guardado ({size}).",
    },
    "lib.clips_shown": {
        en: "{n} of {total} clips",
        pt: "{n} de {total} clipes",
        es: "{n} de {total} clips",
    },
    "delete.clip_title": {
        en: "Delete the clip {name}?",
        pt: "Apagar o clipe {name}?",
        es: "¿Eliminar el clip {name}?",
    },
    "cover.type": {
        en: "Use a PNG, JPG or WebP image.",
        pt: "Use uma imagem PNG, JPG ou WebP.",
        es: "Usa una imagen PNG, JPG o WebP.",
    },
    "cover.too_heavy": {
        en: "The image has {size}. The limit is 5 MB.",
        pt: "A imagem tem {size}. O limite é 5 MB.",
        es: "La imagen ocupa {size}. El límite es 5 MB.",
    },
    "cover.too_small": {
        en: "The image has {size} pixels. It needs at least 256×256.",
        pt: "A imagem tem {size} pixels. O mínimo é 256×256.",
        es: "La imagen tiene {size} píxeles. El mínimo es 256×256.",
    },
    "cover.too_large": {
        en: "The image has {size} pixels. The limit is 4096×4096.",
        pt: "A imagem tem {size} pixels. O limite é 4096×4096.",
        es: "La imagen tiene {size} píxeles. El límite es 4096×4096.",
    },
    "cover.not_square": {
        en: "The image has {size} pixels, too far from a square. Use 1:1, or at most 3:2.",
        pt: "A imagem tem {size} pixels, longe de um quadrado. Use 1:1, ou no máximo 3:2.",
        es: "La imagen tiene {size} píxeles, lejos de un cuadrado. Usa 1:1, o como máximo 3:2.",
    },
    "cover.unreadable": {
        en: "This image could not be read.",
        pt: "Não foi possível ler esta imagem.",
        es: "No se pudo leer esta imagen.",
    },
    "edit_playlist.change_cover": {
        en: "Change cover",
        pt: "Trocar capa",
        es: "Cambiar portada",
    },
    "edit_playlist.name_hint": {
        en: "The folder on your computer changes with it.",
        pt: "A pasta no computador muda junto.",
        es: "La carpeta del ordenador cambia con él.",
    },
    "edit_playlist.move_one": {
        en: "Move the clip to another playlist",
        pt: "Mover o clipe para outra playlist",
        es: "Mover el clip a otra playlist",
    },
    "edit_playlist.move_many": {
        en: "Move the {n} clips to another playlist",
        pt: "Mover os {n} clipes para outra playlist",
        es: "Mover los {n} clips a otra playlist",
    },
    "edit_playlist.target": {
        en: "Choose the playlist",
        pt: "Escolha a playlist",
        es: "Elige la playlist",
    },
    "edit_playlist.move": {
        en: "Move",
        pt: "Mover",
        es: "Mover",
    },
    "edit_playlist.delete_hint": {
        en: "You first choose whether the clips go with it.",
        pt: "Você escolhe antes se os clipes vão junto ou não.",
        es: "Antes eliges si los clips se van con ella.",
    },
    "edit_category.move_one": {
        en: "Move the clip to another category",
        pt: "Mover o clipe para outra categoria",
        es: "Mover el clip a otra categoría",
    },
    "edit_category.move_many": {
        en: "Move the {n} clips to another category",
        pt: "Mover os {n} clipes para outra categoria",
        es: "Mover los {n} clips a otra categoría",
    },
    "edit_category.target": {
        en: "Choose the category",
        pt: "Escolha a categoria",
        es: "Elige la categoría",
    },
    "edit_category.delete": {
        en: "Delete category",
        pt: "Apagar categoria",
        es: "Eliminar categoría",
    },
    "edit_category.delete_hint": {
        en: "The clips stay in the library.",
        pt: "Os clipes continuam na biblioteca.",
        es: "Los clips siguen en la biblioteca.",
    },
    "delete.playlist_title": {
        en: "Delete the playlist {name}?",
        pt: "Apagar a playlist {name}?",
        es: "¿Eliminar la playlist {name}?",
    },
    "delete.category_title": {
        en: "Delete the category {name}?",
        pt: "Apagar a categoria {name}?",
        es: "¿Eliminar la categoría {name}?",
    },
    "delete.clips_legend": {
        en: "What happens to the clips",
        pt: "O que fazer com os clipes",
        es: "Qué hacer con los clips",
    },
    "delete.move_first": {
        en: "Move them to another playlist",
        pt: "Mover para outra playlist",
        es: "Moverlos a otra playlist",
    },
    "delete.with_playlist": {
        en: "They leave the library with the playlist",
        pt: "Saem da biblioteca junto com a playlist",
        es: "Salen de la biblioteca con la playlist",
    },
    "delete.folder": {
        en: "Also delete the folder from the computer",
        pt: "Apagar também a pasta do computador",
        es: "Borrar también la carpeta del ordenador",
    },
    "delete.move_category": {
        en: "Move them to another category",
        pt: "Mover para outra categoria",
        es: "Moverlos a otra categoría",
    },
    "delete.uncategorized": {
        en: "Leave them without a category",
        pt: "Deixar sem categoria",
        es: "Dejarlos sin categoría",
    },
    "msg.playlist_saved": {
        en: "Playlist updated.",
        pt: "Playlist atualizada.",
        es: "Playlist actualizada.",
    },
    "msg.cover_updated": {
        en: "New cover for {name}.",
        pt: "Capa nova em {name}.",
        es: "Portada nueva en {name}.",
    },
    "msg.cover_removed": {
        en: "Cover removed.",
        pt: "Capa removida.",
        es: "Portada quitada.",
    },
    "msg.moved": {
        en: "{n} clip(s) moved.",
        pt: "{n} clipe(s) movido(s).",
        es: "{n} clip(s) movido(s).",
    },
    "msg.playlist_deleted": {
        en: "Playlist deleted.",
        pt: "Playlist apagada.",
        es: "Playlist eliminada.",
    },
    "msg.playlist_moved_deleted": {
        en: "{n} clip(s) moved and the playlist deleted.",
        pt: "{n} clipe(s) movido(s) e playlist apagada.",
        es: "{n} clip(s) movido(s) y playlist eliminada.",
    },
    "msg.category_saved": {
        en: "Category renamed to {name}.",
        pt: "Categoria renomeada para {name}.",
        es: "Categoría renombrada a {name}.",
    },
    "msg.category_deleted": {
        en: "Category deleted.",
        pt: "Categoria apagada.",
        es: "Categoría eliminada.",
    },
    "msg.category_moved_deleted": {
        en: "{n} clip(s) moved and the category deleted.",
        pt: "{n} clipe(s) movido(s) e categoria apagada.",
        es: "{n} clip(s) movido(s) y categoría eliminada.",
    },
    "btn.download": {
        en: "Download",
        pt: "Baixar",
        es: "Descargar",
    },
    "lib.send_file": {
        en: "Upload file",
        pt: "Enviar arquivo",
        es: "Subir archivo",
    },
    "lib.more": {
        en: "More actions",
        pt: "Mais ações",
        es: "Más acciones",
    },
    "lib.link_label": {
        en: "Video link",
        pt: "Link do vídeo",
        es: "Enlace del video",
    },
    "lib.link_hint": {
        en: "Paste a link from 31+ sites or any public video page",
        pt: "Cole um link de 31+ sites ou qualquer página de vídeo",
        es: "Pega un enlace de 31+ sitios o cualquier página de video",
    },
    "lib.link_unknown": {
        en: "Use a valid public video, audio, or stream link starting with https://.",
        pt: "Use um link público válido de vídeo, áudio ou stream começando com https://.",
        es: "Usa un enlace público válido de video, audio o stream que empiece por https://.",
    },
    "lib.all": {
        en: "All",
        pt: "Todas",
        es: "Todas",
    },
    "lib.all_title": {
        en: "All playlists",
        pt: "Todas as playlists",
        es: "Todas las playlists",
    },
    "lib.clips_one": {
        en: "1 clip",
        pt: "1 clipe",
        es: "1 clip",
    },
    "lib.clips_many": {
        en: "{n} clips",
        pt: "{n} clipes",
        es: "{n} clips",
    },
    "lib.videos_one": {
        en: "1 video",
        pt: "1 vídeo",
        es: "1 video",
    },
    "lib.videos_many": {
        en: "{n} videos",
        pt: "{n} vídeos",
        es: "{n} videos",
    },
    "lib.audios_one": {
        en: "1 audio",
        pt: "1 áudio",
        es: "1 audio",
    },
    "lib.audios_many": {
        en: "{n} audios",
        pt: "{n} áudios",
        es: "{n} audios",
    },
    "lib.new_playlist": {
        en: "New playlist",
        pt: "Nova playlist",
        es: "Nueva playlist",
    },
    "lib.new_artist": {
        en: "New artist / folder",
        pt: "Novo artista / pasta",
        es: "Nuevo artista / carpeta",
    },
    "lib.new_playlist_in": {
        en: "New playlist inside",
        pt: "Nova playlist dentro",
        es: "Nueva playlist dentro",
    },
    "lib.export_zip": {
        en: "Download as .zip",
        pt: "Baixar em .zip",
        es: "Descargar en .zip",
    },
    "lib.export_rar": {
        en: "Download as .rar",
        pt: "Baixar em .rar",
        es: "Descargar en .rar",
    },
    "lib.exporting_archive": {
        en: "Preparing archive…",
        pt: "Preparando arquivo…",
        es: "Preparando archivo…",
    },
    "lib.exported_archive": {
        en: "Archive download started.",
        pt: "Download do arquivo iniciado.",
        es: "Descarga del archivo iniciada.",
    },
    "lib.export_failed": {
        en: "Could not export archive.",
        pt: "Não foi possível exportar o arquivo.",
        es: "No se pudo exportar el archivo.",
    },
    "lib.playlists_one": {
        en: "{n} playlist",
        pt: "{n} playlist",
        es: "{n} playlist",
    },
    "lib.playlists_many": {
        en: "{n} playlists",
        pt: "{n} playlists",
        es: "{n} playlists",
    },
    "lib.expand_folder": {
        en: "Show playlists",
        pt: "Mostrar playlists",
        es: "Mostrar playlists",
    },
    "lib.collapse_folder": {
        en: "Hide playlists",
        pt: "Ocultar playlists",
        es: "Ocultar playlists",
    },
    "lib.playlist_actions": {
        en: "Actions for the playlist {name}",
        pt: "Ações da playlist {name}",
        es: "Acciones de la playlist {name}",
    },
    "lib.categories": {
        en: "Categories",
        pt: "Categorias",
        es: "Categorías",
    },
    "lib.new_category": {
        en: "New category",
        pt: "Nova categoria",
        es: "Nueva categoría",
    },
    "lib.category_actions": {
        en: "Actions for the category {name}",
        pt: "Ações da categoria {name}",
        es: "Acciones de la categoría {name}",
    },
    "lib.edit_playlist": {
        en: "Edit playlist",
        pt: "Editar playlist",
        es: "Editar playlist",
    },
    "lib.edit_category": {
        en: "Edit category",
        pt: "Editar categoria",
        es: "Editar categoría",
    },
    "lib.delete_playlist": {
        en: "Delete playlist",
        pt: "Apagar playlist",
        es: "Eliminar playlist",
    },
    "lib.copy_folder": {
        en: "Copy folder path",
        pt: "Copiar o caminho da pasta",
        es: "Copiar la ruta de la carpeta",
    },
    "lib.free_space_one": {
        en: "1 clip can take less space",
        pt: "Libere espaço em 1 clipe",
        es: "Libera espacio en 1 clip",
    },
    "lib.free_space_many": {
        en: "{n} clips can take less space",
        pt: "Libere espaço em {n} clipes",
        es: "Libera espacio en {n} clips",
    },
    "lib.compress": {
        en: "Compress",
        pt: "Comprimir",
        es: "Comprimir",
    },
    "lib.compressing": {
        en: "Compressing…",
        pt: "Comprimindo…",
        es: "Comprimiendo…",
    },
    "lib.all_compressed": {
        en: "Every clip here is compressed",
        pt: "Todos os clipes daqui estão comprimidos",
        es: "Todos los clips de aquí están comprimidos",
    },
    "lib.play_all": {
        en: "Play all",
        pt: "Tocar tudo",
        es: "Reproducir todo",
    },
    "lib.search": {
        en: "Search by name",
        pt: "Buscar por nome",
        es: "Buscar por nombre",
    },
    "lib.format": {
        en: "Format",
        pt: "Formato",
        es: "Formato",
    },
    "lib.f_all": {
        en: "All",
        pt: "Tudo",
        es: "Todo",
    },
    "lib.f_video": {
        en: "Videos",
        pt: "Vídeos",
        es: "Videos",
    },
    "lib.f_audio": {
        en: "Audios",
        pt: "Áudios",
        es: "Audios",
    },
    "lib.clips": {
        en: "Clips",
        pt: "Clipes",
        es: "Clips",
    },
    "lib.col_name": {
        en: "Name",
        pt: "Nome",
        es: "Nombre",
    },
    "lib.col_origin": {
        en: "Source",
        pt: "Origem",
        es: "Origen",
    },
    "lib.col_category": {
        en: "Category",
        pt: "Categoria",
        es: "Categoría",
    },
    "lib.col_duration": {
        en: "Length",
        pt: "Duração",
        es: "Duración",
    },
    "lib.col_size": {
        en: "Size",
        pt: "Tamanho",
        es: "Tamaño",
    },
    "lib.col_quality": {
        en: "Quality",
        pt: "Qualidade",
        es: "Calidad",
    },
    "lib.col_actions": {
        en: "Actions",
        pt: "Ações",
        es: "Acciones",
    },
    "lib.empty": {
        en: "There are no clips here yet.",
        pt: "Ainda não há clipes aqui.",
        es: "Todavía no hay clips aquí.",
    },
    "lib.no_match": {
        en: "No clip matches this search and these filters.",
        pt: "Nenhum clipe combina com a busca e os filtros.",
        es: "Ningún clip coincide con la búsqueda y los filtros.",
    },
    "lib.clear_filters": {
        en: "Clear filters",
        pt: "Limpar filtros",
        es: "Quitar filtros",
    },
    "lib.filtered_category": {
        en: "Category: {name}",
        pt: "Categoria: {name}",
        es: "Categoría: {name}",
    },
    "lib.all_categories": {
        en: "Show every category",
        pt: "Mostrar todas as categorias",
        es: "Mostrar todas las categorías",
    },
    "lib.row_actions": {
        en: "Actions for {name}",
        pt: "Ações de {name}",
        es: "Acciones de {name}",
    },
    "lib.edit_video": {
        en: "Edit video",
        pt: "Editar vídeo",
        es: "Editar video",
    },
    "lib.cut60": {
        en: "Cut into 60 s",
        pt: "Cortar em 60 s",
        es: "Cortar en 60 s",
    },
    "lib.cut60_short": {
        en: "Only for videos longer than 60 seconds",
        pt: "Só para vídeos com mais de 60 segundos",
        es: "Solo para videos de más de 60 segundos",
    },
    "lib.save_mp3": {
        en: "Save MP3",
        pt: "Salvar MP3",
        es: "Guardar MP3",
    },
    "lib.rename": {
        en: "Rename or move",
        pt: "Renomear ou mover",
        es: "Renombrar o mover",
    },
    "lib.copy_path": {
        en: "Copy file path",
        pt: "Copiar o caminho do arquivo",
        es: "Copiar la ruta del archivo",
    },
    "lib.delete_clip": {
        en: "Delete clip",
        pt: "Apagar clipe",
        es: "Eliminar clip",
    },
    "lib.delete_clip_summary": {
        en: "The file is deleted from the computer. This cannot be undone.",
        pt: "O arquivo é apagado do computador. Não é possível desfazer.",
        es: "El archivo se borra del ordenador. No se puede deshacer.",
    },
    "lib.clip_details": {
        en: "Selected clip",
        pt: "Clipe selecionado",
        es: "Clip seleccionado",
    },
    "lib.panel_empty": {
        en: "Choose a clip to watch it here.",
        pt: "Escolha um clipe para ver aqui.",
        es: "Elige un clip para verlo aquí.",
    },
    "lib.added_today": {
        en: "added today at {time}",
        pt: "adicionado hoje às {time}",
        es: "añadido hoy a las {time}",
    },
    "lib.added_yesterday": {
        en: "added yesterday at {time}",
        pt: "adicionado ontem às {time}",
        es: "añadido ayer a las {time}",
    },
    "lib.added_on": {
        en: "added on {date}",
        pt: "adicionado em {date}",
        es: "añadido el {date}",
    },
    "lib.playlist": {
        en: "Playlist",
        pt: "Playlist",
        es: "Playlist",
    },
    "lib.category": {
        en: "Category",
        pt: "Categoria",
        es: "Categoría",
    },
    "lib.source": {
        en: "Source",
        pt: "Origem",
        es: "Origen",
    },
    "lib.file": {
        en: "File",
        pt: "Arquivo",
        es: "Archivo",
    },
    "lib.change_playlist": {
        en: "Move to another playlist",
        pt: "Mover para outra playlist",
        es: "Mover a otra playlist",
    },
    "lib.change_category": {
        en: "Change the category",
        pt: "Trocar a categoria",
        es: "Cambiar la categoría",
    },
    "lib.no_category": {
        en: "No category",
        pt: "Sem categoria",
        es: "Sin categoría",
    },
    "lib.copy_source": {
        en: "Copy the link",
        pt: "Copiar o link",
        es: "Copiar el enlace",
    },
    "origin.upload": {
        en: "Uploaded",
        pt: "Enviado",
        es: "Subido",
    },
    "origin.edit": {
        en: "Trim",
        pt: "Corte",
        es: "Recorte",
    },
    "origin.split": {
        en: "60 s cut",
        pt: "Corte 60 s",
        es: "Corte 60 s",
    },
    "upload.file": {
        en: "Video or audio file",
        pt: "Arquivo de vídeo ou áudio",
        es: "Archivo de video o audio",
    },
    "upload.file_hint": {
        en: "Up to 3 hours. It is compressed when saved.",
        pt: "Até 3 horas. Ele é comprimido ao salvar.",
        es: "Hasta 3 horas. Se comprime al guardar.",
    },
    "upload.pick": {
        en: "Choose a video or audio file first.",
        pt: "Escolha antes um arquivo de vídeo ou áudio.",
        es: "Elige antes un archivo de video o audio.",
    },
    "upload.submit": {
        en: "Add to library",
        pt: "Adicionar à biblioteca",
        es: "Añadir a la biblioteca",
    },
    "upload.busy": {
        en: "Uploading and compressing…",
        pt: "Enviando e comprimindo…",
        es: "Subiendo y comprimiendo…",
    },
    "upload.no_playlist": {
        en: "No playlist (goes to \"outros\")",
        pt: "Sem playlist (vai para \"outros\")",
        es: "Sin playlist (va a \"outros\")",
    },
    "form.name": {
        en: "Name",
        pt: "Nome",
        es: "Nombre",
    },
    "form.name_optional": {
        en: "Name (optional)",
        pt: "Nome (opcional)",
        es: "Nombre (opcional)",
    },
    "form.name_hint": {
        en: "4 to 128 characters. The file on your computer gets the same name.",
        pt: "De 4 a 128 caracteres. O arquivo no computador recebe o mesmo nome.",
        es: "De 4 a 128 caracteres. El archivo del ordenador recibe el mismo nombre.",
    },
    "form.description_optional": {
        en: "Description (optional)",
        pt: "Descrição (opcional)",
        es: "Descripción (opcional)",
    },
    "playlist.kind_artist": {
        en: "Artist / folder",
        pt: "Artista / pasta",
        es: "Artista / carpeta",
    },
    "playlist.kind_playlist": {
        en: "Playlist inside artist",
        pt: "Playlist dentro de artista",
        es: "Playlist dentro de artista",
    },
    "playlist.parent": {
        en: "Artist / parent folder",
        pt: "Artista / pasta pai",
        es: "Artista / carpeta padre",
    },
    "playlist.top": {
        en: "None (create as Artist / folder)",
        pt: "Nenhum (criar como Artista / pasta)",
        es: "Ninguno (crear como Artista / carpeta)",
    },
    "playlist.create_artist": {
        en: "Create artist",
        pt: "Criar artista",
        es: "Crear artista",
    },
    "playlist.folder": {
        en: "Folder on your computer: {path}",
        pt: "Pasta no computador: {path}",
        es: "Carpeta en el ordenador: {path}",
    },
    "playlist.name_hint": {
        en: "Lower-case letters, numbers and _",
        pt: "Letras minúsculas, números e _",
        es: "Letras minúsculas, números y _",
    },
    "playlist.name_needed": {
        en: "Use letters or numbers in the name.",
        pt: "Use letras ou números no nome.",
        es: "Usa letras o números en el nombre.",
    },
    "playlist.create": {
        en: "Create playlist",
        pt: "Criar playlist",
        es: "Crear playlist",
    },
    "category.title": {
        en: "New category ({n}/{max})",
        pt: "Nova categoria ({n}/{max})",
        es: "Nueva categoría ({n}/{max})",
    },
    "category.name_needed": {
        en: "Type a name for the category.",
        pt: "Digite um nome para a categoria.",
        es: "Escribe un nombre para la categoría.",
    },
    "category.create": {
        en: "Create category",
        pt: "Criar categoria",
        es: "Crear categoría",
    },
    "category.limit": {
        en: "You already have {max} categories, which is the limit.",
        pt: "Você já tem {max} categorias, o limite.",
        es: "Ya tienes {max} categorías, el límite.",
    },
    "btn.save_short": {
        en: "Save",
        pt: "Salvar",
        es: "Guardar",
    },
    "msg.path_copied": {
        en: "Path copied.",
        pt: "Caminho copiado.",
        es: "Ruta copiada.",
    },
    "msg.clipboard": {
        en: "The browser did not allow copying.",
        pt: "O navegador não permitiu copiar.",
        es: "El navegador no permitió copiar.",
    },
    "msg.mp3_saved": {
        en: "Audio saved as {name}.",
        pt: "Áudio salvo como {name}.",
        es: "Audio guardado como {name}.",
    },
    "msg.clip_deleted": {
        en: "Clip deleted.",
        pt: "Clipe apagado.",
        es: "Clip eliminado.",
    },
    "msg.clip_saved": {
        en: "Clip updated.",
        pt: "Clipe atualizado.",
        es: "Clip actualizado.",
    },
    "msg.playlist_created": {
        en: "Playlist {name} created.",
        pt: "Playlist {name} criada.",
        es: "Playlist {name} creada.",
    },
    "msg.category_created": {
        en: "Category {name} created.",
        pt: "Categoria {name} criada.",
        es: "Categoría {name} creada.",
    },
    "msg.uploaded": {
        en: "{name} added to the library.",
        pt: "{name} adicionado à biblioteca.",
        es: "{name} añadido a la biblioteca.",
    },
    "msg.compressed": {
        en: "{n} clip(s) compressed, {size} saved.",
        pt: "{n} clipe(s) comprimido(s), {size} a menos.",
        es: "{n} clip(s) comprimido(s), {size} menos.",
    },
    "player.speed_cycle": {
        en: "Change playback speed (0.5x to 2x)",
        pt: "Mudar a velocidade (0,5x a 2x)",
        es: "Cambiar la velocidad (0,5x a 2x)",
    },
    "player.restart": { en: "Restart", pt: "Voltar ao início", es: "Volver al inicio" },
    "player.playing": { en: "Playing", pt: "Tocando", es: "Reproduciendo" },
    "player.paused": { en: "Paused", pt: "Pausado", es: "En pausa" },
    "nav.download": { en: "Download", pt: "Baixar", es: "Descargar" },
    "shell.menu": { en: "Main menu", pt: "Menu principal", es: "Menú principal" },
    "shell.open_menu": { en: "Open the menu", pt: "Abrir o menu", es: "Abrir el menú" },
    "shell.close_menu": { en: "Close the menu", pt: "Fechar o menu", es: "Cerrar el menú" },
    "shell.collapse": { en: "Collapse the menu", pt: "Recolher o menu", es: "Contraer el menú" },
    "shell.expand": { en: "Expand the menu", pt: "Expandir o menu", es: "Expandir el menú" },
    "nav.library": { en: "Library", pt: "Biblioteca", es: "Biblioteca" },
    "nav.edit_video": { en: "Edit video", pt: "Editar vídeo", es: "Editar video" },
    "nav.split60": { en: "60 seconds", pt: "60 segundos", es: "60 segundos" },
    "nav.history": { en: "History", pt: "Histórico", es: "Historial" },
    "nav.settings": { en: "Settings", pt: "Configurações", es: "Configuración" },
    "login.username": { en: "Username", pt: "Usuário", es: "Usuario" },
    "login.password": { en: "Password", pt: "Senha", es: "Contraseña" },
    "login.submit": { en: "Sign In", pt: "Entrar", es: "Entrar" },
    "login.remember": {
        en: "Remember username",
        pt: "Lembrar usuário",
        es: "Recordar usuario",
    },
    "auth.2fa_title": {
        en: "Two-Factor Verification",
        pt: "Verificação em 2 Etapas (2FA)",
        es: "Verificación en 2 Pasos (2FA)",
    },
    "auth.2fa_prompt": {
        en: "Enter the 6-digit code from Google Authenticator (or a backup code).",
        pt: "Digite o código de 6 dígitos do Google Authenticator (ou um código de backup).",
        es: "Ingresa el código de 6 dígitos de Google Authenticator (o un código de respaldo).",
    },
    "auth.2fa_code_label": {
        en: "6-Digit Authenticator Code",
        pt: "Código de 6 dígitos (Authenticator)",
        es: "Código de 6 dígitos (Authenticator)",
    },
    "auth.2fa_verify": {
        en: "Verify & Sign In",
        pt: "Verificar e Entrar",
        es: "Verificar e Iniciar Sesión",
    },
    "auth.2fa_back": {
        en: "Back to sign in",
        pt: "Voltar para entrar",
        es: "Volver a entrar",
    },
    "cfg.password_hint": {
        en: "Changing it signs out every other browser.",
        pt: "Ao trocar, os outros navegadores conectados saem da conta.",
        es: "Al cambiarla, se cierra la sesión en los demás navegadores.",
    },
    "cfg.password_change": {
        en: "Change",
        pt: "Trocar",
        es: "Cambiar",
    },
    "cfg.password_save": {
        en: "Change password",
        pt: "Trocar senha",
        es: "Cambiar contraseña",
    },
    "cfg.current_password": {
        en: "Current password",
        pt: "Senha atual",
        es: "Contraseña actual",
    },
    "cfg.password_changed": {
        en: "Password changed. Other browsers were signed out.",
        pt: "Senha trocada. Os outros navegadores saíram da conta.",
        es: "Contraseña cambiada. Se cerró la sesión en los demás navegadores.",
    },
    "cfg.codes_title": {
        en: "Backup codes",
        pt: "Códigos de recuperação",
        es: "Códigos de recuperación",
    },
    "cfg.codes_hint": {
        en: "They get you back in if you forget the password or lose the phone.",
        pt: "Servem para entrar se você esquecer a senha ou perder o celular.",
        es: "Sirven para entrar si olvidas la contraseña o pierdes el móvil.",
    },
    "cfg.codes_new": {
        en: "New codes",
        pt: "Gerar novos",
        es: "Generar nuevos",
    },
    "cfg.codes_warning": {
        en: "The codes you have now will stop working.",
        pt: "Os códigos que você tem hoje deixam de valer.",
        es: "Los códigos que tienes ahora dejarán de funcionar.",
    },
    "cfg.codes_confirm": {
        en: "Replace the codes",
        pt: "Substituir os códigos",
        es: "Reemplazar los códigos",
    },
    "cfg.codes_once": {
        en: "Save these codes now. They are not shown again.",
        pt: "Guarde estes códigos agora. Eles não aparecem de novo.",
        es: "Guarda estos códigos ahora. No se vuelven a mostrar.",
    },
    "cfg.codes_saved": {
        en: "I saved them",
        pt: "Já guardei",
        es: "Ya los guardé",
    },
    "cfg.default_password_notice": {
        en: "Your password came with older versions of DoClip, so anyone can look it up.",
        pt: "Sua senha vinha nas versões antigas do DoClip, então qualquer pessoa pode descobri-la.",
        es: "Tu contraseña venía en las versiones antiguas de DoClip, así que cualquiera puede consultarla.",
    },
    "cfg.2fa_title": {
        en: "Two-step sign-in",
        pt: "Verificação em duas etapas",
        es: "Verificación en dos pasos",
    },
    "cfg.2fa_enabled": {
        en: "Enabled (Google Authenticator)",
        pt: "Ativo (Google Authenticator)",
        es: "Activo (Google Authenticator)",
    },
    "cfg.2fa_disabled": {
        en: "Disabled (default)",
        pt: "Desativado (padrão)",
        es: "Desactivado (predeterminado)",
    },
    "cfg.2fa_setup_btn": {
        en: "Turn on",
        pt: "Ativar",
        es: "Activar",
    },
    "cfg.2fa_manual_key": {
        en: "Or type this key in the phone app",
        pt: "Ou digite esta chave no app do celular",
        es: "O escribe esta clave en la app del móvil",
    },
    "cfg.2fa_confirm_btn": {
        en: "Confirm and turn on",
        pt: "Confirmar e ativar",
        es: "Confirmar y activar",
    },
    "cfg.2fa_disable_btn": {
        en: "Turn off",
        pt: "Desativar",
        es: "Desactivar",
    },
    "cfg.2fa_disable_hint": {
        en: "Enter your password or 6-digit code to disable 2FA",
        pt: "Digite sua senha ou código de 6 dígitos para desativar",
        es: "Ingresa tu contraseña o código de 6 dígitos para desactivar",
    },
    "theme.light": { en: "Light theme", pt: "Tema claro", es: "Tema claro" },
    "theme.dark": { en: "Dark theme", pt: "Tema escuro", es: "Tema oscuro" },
    "auth.logout": { en: "Logout", pt: "Sair", es: "Salir" },
    "cat.hint": {
        en: "UPPERCASE letters and numbers only, no special characters, max 20 categories.",
        pt: "Apenas letras e números em MAIÚSCULO, sem caracteres especiais (máx. 20 categorias).",
        es: "Solo letras y números en MAYÚSCULAS, sin caracteres especiales (máx. 20 categorías).",
    },
    "reddit.auth_title": {
        en: "Reddit / Platform Cookies (optional)",
        pt: "Autenticação Reddit / Cookies (opcional)",
        es: "Cookies de Reddit / Plataformas (opcional)",
    },
    "btn.edit": { en: "Edit", pt: "Editar", es: "Editar" },
    "btn.delete": {
        en: "Delete",
        pt: "Apagar",
        es: "Eliminar",
    },
    "btn.copy_path": { en: "Copy Path", pt: "Copiar Caminho", es: "Copiar Ruta" },
    "btn.copy_link": { en: "Copy Link", pt: "Copiar Link", es: "Copiar Enlace" },
    "history.link_copied": { en: "Download link copied.", pt: "Link do download copiado.", es: "Enlace de descarga copiado." },
    "btn.play": { en: "Play", pt: "Reproduzir", es: "Reproducir" },
    "btn.pause": { en: "Pause", pt: "Pausar", es: "Pausar" },
    "btn.cancel": { en: "Cancel", pt: "Cancelar", es: "Cancelar" },
    "btn.close": { en: "Close", pt: "Fechar", es: "Cerrar" },
    "dl.recent": {
        en: "Recently downloaded",
        pt: "Baixados recentemente",
        es: "Descargados recientemente",
    },
    "report.title": {
        en: "Error reports",
        pt: "Relatórios de erro",
        es: "Informes de error",
    },
    "report.desc": {
        en: "Errors become GitHub issues, without paths, links or cookies. Repeated errors become a comment.",
        pt: "Erros viram issues no GitHub, sem caminhos, links ou cookies. Erros repetidos viram um comentário.",
        es: "Los errores se convierten en issues de GitHub, sin rutas, enlaces ni cookies. Los repetidos se vuelven un comentario.",
    },
    "report.token_label": {
        en: "GitHub token (fine-grained, Issues only)",
        pt: "Token do GitHub (fine-grained, só Issues)",
        es: "Token de GitHub (fine-grained, solo Issues)",
    },
    "report.token_placeholder": { en: "Paste the token", pt: "Cole o token", es: "Pegue el token" },
    "report.token_saved": { en: "Token saved", pt: "Token salvo", es: "Token guardado" },
    "report.token_save": { en: "Save", pt: "Salvar", es: "Guardar" },
    "report.token_remove": { en: "Remove", pt: "Remover", es: "Quitar" },
    "report.token_test": { en: "Test", pt: "Testar", es: "Probar" },
    "report.token_ok": {
        en: "The token can read the repository.",
        pt: "O token consegue ler o repositório.",
        es: "El token puede leer el repositorio.",
    },
    "report.token_removed": { en: "Token removed.", pt: "Token removido.", es: "Token eliminado." },
    "report.token_missing": {
        en: "Paste a token first.",
        pt: "Cole um token antes.",
        es: "Pegue un token primero.",
    },
    "report.token_malformed": {
        en: "That does not look like a GitHub token.",
        pt: "Isso não parece um token do GitHub.",
        es: "Eso no parece un token de GitHub.",
    },
    "report.token_rejected": {
        en: "GitHub did not accept the token, or there is no connection.",
        pt: "O GitHub não aceitou o token, ou não há conexão.",
        es: "GitHub no aceptó el token, o no hay conexión.",
    },
    "report.token_storage": {
        en: "Could not write the token file.",
        pt: "Não foi possível gravar o arquivo do token.",
        es: "No se pudo escribir el archivo del token.",
    },
    "report.hint": {
        en: "Without a token, DoClip shows a Report button that opens the pre-filled issue in your browser.",
        pt: "Sem token, o app mostra o botão Reportar e abre a issue já preenchida no navegador.",
        es: "Sin token, la app muestra el botón Reportar y abre la issue ya rellenada en el navegador.",
    },
    "report.recent": { en: "Latest errors", pt: "Últimos erros", es: "Últimos errores" },
    "report.none": {
        en: "No errors recorded.",
        pt: "Nenhum erro registrado.",
        es: "No hay errores registrados.",
    },
    "report.action": { en: "Report", pt: "Reportar", es: "Reportar" },
    "report.view": { en: "Open issue", pt: "Abrir issue", es: "Abrir issue" },
    "report.prompt": {
        en: "Something failed. You can report it on GitHub.",
        pt: "Algo falhou. Você pode reportar no GitHub.",
        es: "Algo falló. Puede reportarlo en GitHub.",
    },
    "report.status_created": { en: "issue opened", pt: "issue aberta", es: "issue abierta" },
    "report.status_commented": {
        en: "comment added",
        pt: "comentário adicionado",
        es: "comentario añadido",
    },
    "report.status_manual": { en: "not sent", pt: "não enviado", es: "no enviado" },
    "report.status_failed": { en: "sending failed", pt: "envio falhou", es: "envío fallido" },
    "cfg.accent_title": {
        en: "Accent color",
        pt: "Cor de destaque",
        es: "Color de acento",
    },
    "cfg.accent_desc": {
        en: "Buttons, selection and player",
        pt: "Botões, seleção e player",
        es: "Botones, selección y reproductor",
    },
    "accent.green": { en: "Green (default)", pt: "Verde (padrão)", es: "Verde (predeterminado)" },
    "accent.blue": { en: "Blue", pt: "Azul", es: "Azul" },
    "accent.red": { en: "Red", pt: "Vermelho", es: "Rojo" },
    "accent.orange": { en: "Orange", pt: "Laranja", es: "Naranja" },
    "accent.mono": { en: "Black/white", pt: "Preto/branco", es: "Negro/blanco" },
    "accent.purple": { en: "Purple", pt: "Roxo", es: "Morado" },
    "cfg.lang_title": {
        en: "Language",
        pt: "Idioma",
        es: "Idioma",
    },
    "cfg.delete_title": {
        en: "Allow deleting clips",
        pt: "Permitir apagar clipes",
        es: "Permitir eliminar clips",
    },
    "cfg.appearance": {
        en: "Appearance",
        pt: "Aparência",
        es: "Apariencia",
    },
    "player.speed": { en: "Speed:", pt: "Velocidade:", es: "Velocidad:" },
    "player.timeline_hint": {
        en: "Click anywhere on the timeline to jump to that point",
        pt: "Clique em qualquer ponto da barra para pular no vídeo",
        es: "Haz clic en la barra de tiempo para saltar al punto exacto",
    },
    "player.volume": { en: "Volume", pt: "Volume", es: "Volumen" },
    "ui.player.repeat": { en: "Repeat", pt: "Repetir", es: "Repetir" },
    "player.mute": { en: "Mute", pt: "Silenciar", es: "Silenciar" },
    "player.mini": { en: "Mini player", pt: "Mini player", es: "Mini reproductor" },
    "player.previous": { en: "Previous", pt: "Anterior", es: "Anterior" },
    "player.next": { en: "Next", pt: "Próximo", es: "Siguiente" },
    "player.open": { en: "Open", pt: "Abrir", es: "Abrir" },
    "player.unmute": { en: "Unmute", pt: "Ativar som", es: "Activar sonido" },
    "player.fullscreen": { en: "Fullscreen", pt: "Tela cheia", es: "Pantalla completa" },
    "player.exit_fullscreen": {
        en: "Exit fullscreen",
        pt: "Sair da tela cheia",
        es: "Salir de pantalla completa",
    },
    "player.fullscreen_blocked": {
        en: "The browser blocked fullscreen.",
        pt: "O navegador bloqueou a tela cheia.",
        es: "El navegador bloqueó la pantalla completa.",
    },
    "err.network": {
        en: "DoClip did not answer. Check that it is still running and try again.",
        pt: "O DoClip não respondeu. Veja se ele ainda está aberto e tente de novo.",
        es: "DoClip no respondió. Comprueba que siga abierto e inténtalo de nuevo.",
    },
    "err.reply": {
        en: "DoClip had a problem and could not finish this. Try again.",
        pt: "O DoClip teve um problema e não conseguiu terminar. Tente de novo.",
        es: "DoClip tuvo un problema y no pudo terminar. Inténtalo de nuevo.",
    },
    "err.unexpected": {
        en: "Something went wrong. Reload the page and try again.",
        pt: "Algo deu errado. Recarregue a página e tente de novo.",
        es: "Algo salió mal. Recarga la página e inténtalo de nuevo.",
    },
    "edit.nothing_changed": {
        en: "Choose where to cut or a format first.",
        pt: "Escolha antes onde cortar ou um formato.",
        es: "Elige antes dónde cortar o un formato.",
    },
    "split.failed": {
        en: "{n} part(s) could not be saved.",
        pt: "{n} parte(s) não puderam ser salvas.",
        es: "{n} parte(s) no se pudieron guardar.",
    },
    "lib.playlists": { en: "Playlists", pt: "Playlists", es: "Playlists" },
    "lib.delete_locked_hint": {
        en: "Deleting is locked for this session. Unlock it in Settings.",
        pt: "Apagar está bloqueado nesta sessão. Libere em Configurações.",
        es: "Borrar está bloqueado en esta sesión. Desbloquéalo en Configuración.",
    },
    "lib.del_playlist_move": {
        en: "{n} clip(s) move to the playlist {target} first, then this one is deleted.",
        pt: "{n} clipe(s) vão antes para a playlist {target} e só então esta é apagada.",
        es: "{n} clip(s) pasan antes a la playlist {target} y después se elimina esta.",
    },
    "lib.del_playlist_clips": {
        en: "{n} clip(s) leave the library together with the playlist.",
        pt: "{n} clipe(s) saem da biblioteca junto com a playlist.",
        es: "{n} clip(s) salen de la biblioteca junto con la playlist.",
    },
    "lib.del_disk_yes": {
        en: "The folder and every file left in it are deleted from disk. This cannot be undone.",
        pt: "A pasta e todos os arquivos que restarem nela são apagados do disco. Não é possível desfazer.",
        es: "La carpeta y todos los archivos que queden en ella se borran del disco. No se puede deshacer.",
    },
    "lib.del_disk_no": {
        en: "The folder and its files stay on disk.",
        pt: "A pasta e os arquivos dela continuam no disco.",
        es: "La carpeta y sus archivos siguen en el disco.",
    },
    "lib.del_has_subfolders": {
        en: "This playlist still has playlists inside: {names}. Delete them first.",
        pt: "Esta playlist ainda tem playlists dentro: {names}. Apague-as primeiro.",
        es: "Esta playlist todavía tiene playlists dentro: {names}. Elimínalas primero.",
    },
    "lib.del_category_move": {
        en: "{n} clip(s) change to the category {target}.",
        pt: "{n} clipe(s) passam para a categoria {target}.",
        es: "{n} clip(s) pasan a la categoría {target}.",
    },
    "lib.del_category_uncategorize": {
        en: "{n} clip(s) stay in the library without a category.",
        pt: "{n} clipe(s) continuam na biblioteca, sem categoria.",
        es: "{n} clip(s) siguen en la biblioteca, sin categoría.",
    },
    "lib.del_no_files": {
        en: "No file is deleted from disk.",
        pt: "Nenhum arquivo é apagado do disco.",
        es: "No se borra ningún archivo del disco.",
    },
    "lib.cover_remove": {
        en: "Remove cover",
        pt: "Remover capa",
        es: "Quitar portada",
    },
    "lib.cover_hint": {
        en: "Recommended: square 1:1 (512×512 or 1024×1024 px), PNG/JPG/WebP, 256–4096 px, max 5 MB, ratio ≤ 1.5:1.",
        pt: "Recomendado: quadrado 1:1 (512×512 ou 1024×1024 px), PNG/JPG/WebP, 256–4096 px, máx. 5 MB, proporção ≤ 1.5:1.",
        es: "Recomendado: cuadrado 1:1 (512×512 o 1024×1024 px), PNG/JPG/WebP, 256–4096 px, máx. 5 MB, relación ≤ 1.5:1.",
    },
    "upd.available_title": {
        en: "Update Available",
        pt: "Atualização disponível",
        es: "Actualización disponible",
    },
    "upd.cta_to": {
        en: "Update to",
        pt: "Atualizar para",
        es: "Actualizar a",
    },
    "lbl.compressed": {
        en: "Compressed",
        pt: "Comprimido",
        es: "Comprimido",
    },
    "cfg.auto_logout_title": {
        en: "Sign out by itself",
        pt: "Sair sozinho",
        es: "Cerrar sesión solo",
    },
    "cfg.auto_logout_desc": {
        en: "After a while without use",
        pt: "Depois de um tempo sem uso",
        es: "Tras un rato sin uso",
    },
    "cfg.auto_logout_never": { en: "Never", pt: "Nunca", es: "Nunca" },
    "cfg.auto_logout_5m": { en: "5 minutes", pt: "5 minutos", es: "5 minutos" },
    "cfg.auto_logout_15m": { en: "15 minutes", pt: "15 minutos", es: "15 minutos" },
    "cfg.auto_logout_30m": { en: "30 minutes", pt: "30 minutos", es: "30 minutos" },
    "cfg.auto_logout_60m": { en: "1 hour", pt: "1 hora", es: "1 hora" },
    "auth.create_account": {
        en: "Create account",
        pt: "Criar conta",
        es: "Crear cuenta",
    },
    "auth.backup_codes_title": {
        en: "Save your recovery codes",
        pt: "Guarde seus códigos de recuperação",
        es: "Guarda tus códigos de recuperación",
    },
    "auth.backup_codes_hint": {
        en: "Each code works once, to choose a new password if you forget it. Keep them somewhere safe.",
        pt: "Cada código vale uma vez, para escolher uma nova senha se você esquecer a sua. Guarde em um lugar seguro.",
        es: "Cada código sirve una vez, para elegir una contraseña nueva si olvidas la tuya. Guárdalos en un lugar seguro.",
    },
    "split.intro": {
        en: "Split a long video into 1-minute parts for Reels, Shorts and TikTok",
        pt: "Divida um vídeo longo em partes de 1 minuto para Reels, Shorts e TikTok",
        es: "Divide un video largo en partes de 1 minuto para Reels, Shorts y TikTok",
    },
    "history.intro": {
        en: "Everything you downloaded, cut and organised.",
        pt: "Tudo que você baixou, cortou e organizou.",
        es: "Todo lo que descargaste, cortaste y organizaste.",
    },
    "picker.title": {
        en: "Your library",
        pt: "Sua biblioteca",
        es: "Tu biblioteca",
    },
    "picker.recent": {
        en: "Recent",
        pt: "Recentes",
        es: "Recientes",
    },
    "picker.all": {
        en: "All",
        pt: "Todas",
        es: "Todas",
    },
    "picker.only_long": {
        en: "Only videos longer than 1 minute",
        pt: "Só vídeos com mais de 1 minuto",
        es: "Solo videos de más de 1 minuto",
    },
    "picker.empty": {
        en: "No video found.",
        pt: "Nenhum vídeo encontrado.",
        es: "No se encontró ningún video.",
    },
    "picker.local": {
        en: "Local file",
        pt: "Arquivo local",
        es: "Archivo local",
    },
    "edit.format_original": {
        en: "Original",
        pt: "Original",
        es: "Original",
    },
    "edit.format_free": {
        en: "Free",
        pt: "Livre",
        es: "Libre",
    },
    "edit.start": {
        en: "Start",
        pt: "Início",
        es: "Inicio",
    },
    "edit.end": {
        en: "End",
        pt: "Fim",
        es: "Fin",
    },
    "edit.cut_duration": {
        en: "Part: {t}",
        pt: "Trecho: {t}",
        es: "Fragmento: {t}",
    },
    "edit.preview_cut": {
        en: "Watch only the part",
        pt: "Ver só o trecho",
        es: "Ver solo el fragmento",
    },
    "edit.pause_preview": {
        en: "Pause preview",
        pt: "Pausar pré-visualização",
        es: "Pausar previsualización",
    },
    "edit.drag_hint": {
        en: "Drag the handles to mark the part",
        pt: "Arraste as alças para marcar o trecho",
        es: "Arrastra los tiradores para marcar el fragmento",
    },
    "edit.trim_start": {
        en: "Cut start",
        pt: "Início do corte",
        es: "Inicio del corte",
    },
    "edit.trim_end": {
        en: "Cut end",
        pt: "Fim do corte",
        es: "Fin del corte",
    },
    "edit.pick_hint": {
        en: "Pick a video in your library or upload a file.",
        pt: "Escolha um vídeo da sua biblioteca ou envie um arquivo.",
        es: "Elige un video de tu biblioteca o sube un archivo.",
    },
    "edit.saved": {
        en: "Saved: {name}",
        pt: "Salvo: {name}",
        es: "Guardado: {name}",
    },
    "split.parts_title": {
        en: "Choose the parts",
        pt: "Escolha as partes",
        es: "Elige las partes",
    },
    "split.include": {
        en: "Include part {n}",
        pt: "Incluir a parte {n}",
        es: "Incluir la parte {n}",
    },
    "split.base_name": {
        en: "Base name",
        pt: "Nome base",
        es: "Nombre base",
    },
    "split.generate": {
        en: "Create {n} clips",
        pt: "Criar {n} clipes",
        es: "Crear {n} clips",
    },
    "split.generate_one": {
        en: "Create 1 clip",
        pt: "Criar 1 clipe",
        es: "Crear 1 clip",
    },
    "split.full_video": {
        en: "Watch the whole video",
        pt: "Ver o vídeo inteiro",
        es: "Ver el video completo",
    },
    "split.saved": {
        en: "{n} clips saved",
        pt: "{n} clipes salvos",
        es: "{n} clips guardados",
    },
    "split.pick_hint": {
        en: "Choose a video longer than 1 minute (up to 3 hours).",
        pt: "Escolha um vídeo com mais de 1 minuto (até 3 horas).",
        es: "Elige un video de más de 1 minuto (hasta 3 horas).",
    },
    "history.filter_title": {
        en: "Filter",
        pt: "Filtrar",
        es: "Filtrar",
    },
    "history.search": {
        en: "Search",
        pt: "Buscar",
        es: "Buscar",
    },
    "history.today": {
        en: "Today",
        pt: "Hoje",
        es: "Hoy",
    },
    "history.yesterday": {
        en: "Yesterday",
        pt: "Ontem",
        es: "Ayer",
    },
    "history.refresh": {
        en: "Refresh",
        pt: "Atualizar",
        es: "Actualizar",
    },
    "history.export": {
        en: "Export",
        pt: "Exportar",
        es: "Exportar",
    },
    "history.exported": {
        en: "History exported.",
        pt: "Histórico exportado.",
        es: "Historial exportado.",
    },
    "history.empty": {
        en: "No activity recorded yet.",
        pt: "Nenhuma atividade registrada.",
        es: "Aún no hay actividad.",
    },
    "history.no_match": {
        en: "Nothing matches this filter.",
        pt: "Nada encontrado com esse filtro.",
        es: "Nada coincide con este filtro.",
    },
    "history.pick_preview": {
        en: "Select an item to preview it.",
        pt: "Selecione um item para ver a prévia.",
        es: "Selecciona un elemento para previsualizarlo.",
    },
    "history.gone": {
        en: "This file is no longer in the library.",
        pt: "Este arquivo não está mais na biblioteca.",
        es: "Este archivo ya no está en la biblioteca.",
    },
    "history.f_all": {
        en: "All",
        pt: "Tudo",
        es: "Todo",
    },
    "history.f_downloads": {
        en: "Downloads",
        pt: "Downloads",
        es: "Descargas",
    },
    "history.f_edits": {
        en: "Edits",
        pt: "Edições",
        es: "Ediciones",
    },
    "history.f_splits": {
        en: "60 seconds",
        pt: "60 segundos",
        es: "60 segundos",
    },
    "history.f_audio": {
        en: "Audio",
        pt: "Áudios",
        es: "Audios",
    },
    "history.f_uploads": {
        en: "Sent files",
        pt: "Enviados",
        es: "Enviados",
    },
    "history.k_other": {
        en: "Activity",
        pt: "Atividade",
        es: "Actividad",
    },
    "nav.changelog": {
        en: "Changelog",
        pt: "Changelog",
        es: "Changelog",
    },
    "nav.learn": {
        en: "Learn",
        pt: "Learn",
        es: "Learn",
    },
    "sub.changelog": {
        en: "Every release and what changed in DoClip.",
        pt: "Todas as versões e o que mudou no DoClip.",
        es: "Todas las versiones y lo que cambió en DoClip.",
    },
    "changelog.current": {
        en: "Current",
        pt: "Atual",
        es: "Actual",
    },
    "changelog.added": {
        en: "Added",
        pt: "Adicionado",
        es: "Añadido",
    },
    "changelog.changed": {
        en: "Changed",
        pt: "Alterado",
        es: "Cambiado",
    },
    "changelog.fixed": {
        en: "Fixed",
        pt: "Corrigido",
        es: "Corregido",
    },
    "changelog.removed": {
        en: "Removed",
        pt: "Removido",
        es: "Eliminado",
    },
    "changelog.security": {
        en: "Security",
        pt: "Segurança",
        es: "Seguridad",
    },
    "changelog.releases_count": {
        en: "{n} releases",
        pt: "{n} versões",
        es: "{n} versiones",
    },
    "changelog.source_github": {
        en: "Official GitHub Releases",
        pt: "Releases oficiais do GitHub",
        es: "Releases oficiales de GitHub",
    },
    "changelog.open_github": {
        en: "Open on GitHub",
        pt: "Abrir no GitHub",
        es: "Abrir en GitHub",
    },
    "changelog.refresh": {
        en: "Refresh",
        pt: "Atualizar",
        es: "Actualizar",
    },
    "nav.convert": {
        en: "Convert",
        pt: "Converter",
        es: "Convertir",
    },
    "nav.transcribe": {
        en: "Transcribe",
        pt: "Transcrever",
        es: "Transcribir",
    },
    "nav.licenses": {
        en: "Licenses",
        pt: "Licenças",
        es: "Licencias",
    },
    "nav.report_bug": {
        en: "Report Bug",
        pt: "Reportar Bug",
        es: "Reportar Bug",
    },
    "nav.go_back": {
        en: "Go back",
        pt: "Voltar",
        es: "Volver",
    },
    "sub.convert": {
        en: "Convert video, convert or normalize audio (-16 LUFS), create two-pass GIFs, or compress locally.",
        pt: "Converta vídeo, converta ou normalize áudio (-16 LUFS), gere GIFs em 2 passos ou comprima localmente.",
        es: "Convierte video, convierte o normaliza audio (-16 LUFS), crea GIFs en 2 pasos o comprime localmente.",
    },
    "sub.transcribe": {
        en: "Offline speech-to-text with whisper.cpp. Export TXT, SRT or WebVTT and attach subtitles to clips.",
        pt: "Fala para texto offline com whisper.cpp. Exporte TXT, SRT ou WebVTT e anexe legendas aos clipes.",
        es: "Voz a texto sin conexión con whisper.cpp. Exporta TXT, SRT o WebVTT y adjunta subtítulos a los clips.",
    },
    "sub.licenses": {
        en: "Every open-source engine, library, and typeface DoClip relies on.",
        pt: "Todos os motores, bibliotecas e fontes open source usados pelo DoClip.",
        es: "Todos los motores, bibliotecas y fuentes de código abierto que usa DoClip.",
    },
    "licenses.open_source": {
        en: "GitHub repository",
        pt: "Repositório GitHub",
        es: "Repositorio GitHub",
    },
    "licenses.app_note": {
        en: "DoClip's own source code is published under the MIT License. External media engines run as separate subprocesses and keep their own licenses.",
        pt: "O código-fonte do DoClip é publicado sob a licença MIT. Os motores externos de mídia rodam como subprocessos independentes e mantêm suas próprias licenças.",
        es: "El código fuente de DoClip se publica bajo licencia MIT. Los motores externos de medios se ejecutan como subprocesos separados y conservan sus propias licencias.",
    },
    "licenses.copyleft_notice": {
        en: "Not for commercial use: the following engines carry GPL or AGPL obligations — {list}.",
        pt: "Uso não comercial: os motores abaixo possuem obrigações GPL ou AGPL — {list}.",
        es: "No apto para uso comercial: los siguientes motores tienen obligaciones GPL o AGPL — {list}.",
    },
    "licenses.components_heading": {
        en: "Open-source software & fonts",
        pt: "Softwares e fontes open source",
        es: "Software y fuentes open source",
    },
    "licenses.components_count": {
        en: "{n} projects",
        pt: "{n} projetos",
        es: "{n} proyectos",
    },
    "licenses.website": {
        en: "Project site",
        pt: "Site do projeto",
        es: "Sitio del proyecto",
    },
    "sub.report_bug": {
        en: "Inspect and copy sanitized local error logs, manage automatic reporting, or open GitHub Issues.",
        pt: "Veja e copie logs locais sanitizados, gerencie o envio automático ou abra uma issue no GitHub.",
        es: "Inspecciona y copia registros locales sanitizados, gestiona el envío automático o abre un issue en GitHub.",
    },
    "bug.open_github": {
        en: "Open GitHub Issues",
        pt: "Abrir GitHub Issues",
        es: "Abrir GitHub Issues",
    },
    "bug.copy_all_logs": {
        en: "Copy all error logs",
        pt: "Copiar todos os logs de erro",
        es: "Copiar todos los registros de error",
    },
    "bug.logs_copied": {
        en: "All sanitized error logs copied to clipboard",
        pt: "Todos os logs sanitizados copiados para a área de transferência",
        es: "Todos los registros sanitizados copiados al portapapeles",
    },
    "bug.no_logs": {
        en: "No local error logs recorded yet.",
        pt: "Nenhum log de erro local registrado ainda.",
        es: "Aún no hay registros de error locales.",
    },
};

export function t(lang: Lang, key: string): string {
    return DICT[key]?.[lang] ?? DICT[key]?.en ?? key;
}

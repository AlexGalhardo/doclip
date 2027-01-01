use serde::{Deserialize, Serialize};

/// Supported UI languages (English is the default per product specification).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    #[default]
    En,
    Pt,
    Es,
}

impl Lang {
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Pt => "pt",
            Self::Es => "es",
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Pt => "Português",
            Self::Es => "Español",
        }
    }

    #[must_use]
    pub fn from_code(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "pt" | "pt-br" | "pt_br" => Self::Pt,
            "es" | "es-es" | "es-la" => Self::Es,
            _ => Self::En,
        }
    }

    #[must_use]
    pub const fn all() -> &'static [Self] {
        &[Self::En, Self::Pt, Self::Es]
    }
}

/// Translates a UI key into English (default), Portuguese, or Spanish.
#[must_use]
pub fn tr(lang: Lang, key: &str) -> &'static str {
    match (lang, key) {
        // Navigation / Sidebar
        (Lang::En, "nav.home") => "Home",
        (Lang::Pt, "nav.home") => "Início",
        (Lang::Es, "nav.home") => "Inicio",

        (Lang::En, "nav.library") => "Library",
        (Lang::Pt, "nav.library") => "Biblioteca",
        (Lang::Es, "nav.library") => "Biblioteca",

        (Lang::En, "nav.edit_video") => "Edit Video",
        (Lang::Pt, "nav.edit_video") => "Editar Vídeo",
        (Lang::Es, "nav.edit_video") => "Editar Video",

        (Lang::En, "nav.split60") => "60 Seconds",
        (Lang::Pt, "nav.split60") => "60 Segundos",
        (Lang::Es, "nav.split60") => "60 Segundos",

        (Lang::En, "nav.history") => "History",
        (Lang::Pt, "nav.history") => "Histórico",
        (Lang::Es, "nav.history") => "Historial",

        (Lang::En, "nav.settings") => "Settings",
        (Lang::Pt, "nav.settings") => "Configurações",
        (Lang::Es, "nav.settings") => "Configuración",

        // Subtitles
        (Lang::En, "sub.home") => {
            "Manage folders in exports/, rename or move media, and watch previews."
        }
        (Lang::Pt, "sub.home") => {
            "Gerencie pastas em exports/, renomeie ou mova mídias e assista aos previews."
        }
        (Lang::Es, "sub.home") => {
            "Gestiona carpetas en exports/, renombra o mueve archivos y reproduce vistas previas."
        }

        (Lang::En, "sub.library") => {
            "Spotify-style playlists from exports/ folders for .mp4 videos and .mp3 audios."
        }
        (Lang::Pt, "sub.library") => {
            "Playlists no estilo Spotify das pastas em exports/ para vídeos .mp4 e áudios .mp3."
        }
        (Lang::Es, "sub.library") => {
            "Listas estilo Spotify desde carpetas de exports/ para videos .mp4 y audios .mp3."
        }

        (Lang::En, "sub.download") => {
            "Download videos (.mp4 or .mp3, max 2 h) directly into your Vault."
        }
        (Lang::Pt, "sub.download") => {
            "Baixe vídeos (.mp4 ou .mp3, máx. 2 h) diretamente para sua pasta Vault."
        }
        (Lang::Es, "sub.download") => {
            "Descarga videos (.mp4 o .mp3, máx. 2 h) directamente en tu carpeta Vault."
        }

        (Lang::En, "sub.edit_video") => {
            "Trim start/end timestamps and crop visually by dragging directly on the video preview."
        }
        (Lang::Pt, "sub.edit_video") => {
            "Corte início/fim e ajuste o crop visualmente arrastando o mouse direto no preview."
        }
        (Lang::Es, "sub.edit_video") => {
            "Recorta inicio/fin y ajusta el recorte visualmente arrastrando sobre la vista previa."
        }

        (Lang::En, "sub.split60") => {
            "Automatic 60-second splitting for Instagram Reels (1 click, max 2 h)."
        }
        (Lang::Pt, "sub.split60") => {
            "Corte automático em blocos de 60 segundos para Instagram Reels (1 clique, máx. 2 h)."
        }
        (Lang::Es, "sub.split60") => {
            "Corte automático en bloques de 60 segundos para Instagram Reels (1 clic, máx. 2 h)."
        }

        (Lang::En, "sub.history") => {
            "Complete audit log of folder creations, downloads, edits, splits, audio extractions, and deletions."
        }
        (Lang::Pt, "sub.history") => {
            "Histórico completo de criações, downloads, edições, cortes 60s, extrações de áudio e exclusões."
        }
        (Lang::Es, "sub.history") => {
            "Historial completo de creaciones, descargas, ediciones, cortes 60s, extracciones y eliminaciones."
        }

        (Lang::En, "sub.settings") => {
            "Language, session delete guard, auto-update, zoom, fullscreen, default folders and tools."
        }
        (Lang::Pt, "sub.settings") => {
            "Idioma, proteção de exclusão na sessão, auto-atualização, zoom, tela cheia, pastas padrão e ferramentas."
        }
        (Lang::Es, "sub.settings") => {
            "Idioma, protección contra borrado, auto-actualización, zoom, pantalla completa y carpetas."
        }

        // Login
        (Lang::En, "login.username") => "Username",
        (Lang::Pt, "login.username") => "Usuário",
        (Lang::Es, "login.username") => "Usuario",

        (Lang::En, "login.password") => "Password",
        (Lang::Pt, "login.password") => "Senha",
        (Lang::Es, "login.password") => "Contraseña",

        (Lang::En, "login.submit") => "Sign In",
        (Lang::Pt, "login.submit") => "Entrar",
        (Lang::Es, "login.submit") => "Entrar",

        (Lang::En, "login.invalid") => "Invalid username or password.",
        (Lang::Pt, "login.invalid") => "Usuário ou senha incorretos.",
        (Lang::Es, "login.invalid") => "Usuario o contraseña incorrectos.",

        // Sidebar footer & header
        (Lang::En, "theme.light") => "Light theme",
        (Lang::Pt, "theme.light") => "Tema claro",
        (Lang::Es, "theme.light") => "Tema claro",

        (Lang::En, "theme.dark") => "Dark theme",
        (Lang::Pt, "theme.dark") => "Tema escuro",
        (Lang::Es, "theme.dark") => "Tema oscuro",

        (Lang::En, "auth.user") => "User",
        (Lang::Pt, "auth.user") => "Usuário",
        (Lang::Es, "auth.user") => "Usuario",

        (Lang::En, "auth.logout") => "Logout",
        (Lang::Pt, "auth.logout") => "Sair",
        (Lang::Es, "auth.logout") => "Salir",

        (Lang::En, "header.limit") => "Max video length: 3 hours",
        (Lang::Pt, "header.limit") => "Limite por vídeo: 3 horas",
        (Lang::Es, "header.limit") => "Límite por video: 3 horas",

        // Common buttons & labels
        (Lang::En, "btn.create_folder") => "Create Folder",
        (Lang::Pt, "btn.create_folder") => "Criar Pasta",
        (Lang::Es, "btn.create_folder") => "Crear Carpeta",

        (Lang::En, "btn.create_category") => "Create Category",
        (Lang::Pt, "btn.create_category") => "Criar Categoria",
        (Lang::Es, "btn.create_category") => "Crear Categoría",

        (Lang::En, "vault.col_folders") => "Folders",
        (Lang::Pt, "vault.col_folders") => "Pastas",
        (Lang::Es, "vault.col_folders") => "Carpetas",

        (Lang::En, "vault.col_assets") => "Assets",
        (Lang::Pt, "vault.col_assets") => "Assets",
        (Lang::Es, "vault.col_assets") => "Archivos",

        (Lang::En, "vault.col_preview") => "Preview",
        (Lang::Pt, "vault.col_preview") => "Preview",
        (Lang::Es, "vault.col_preview") => "Vista Previa",

        (Lang::En, "cat.modal_title") => "Create Category",
        (Lang::Pt, "cat.modal_title") => "Criar Categoria",
        (Lang::Es, "cat.modal_title") => "Crear Categoría",

        (Lang::En, "cat.hint") => {
            "UPPERCASE letters and numbers only, no special characters, max 100 categories."
        }
        (Lang::Pt, "cat.hint") => {
            "Apenas letras e números em MAIÚSCULO, sem caracteres especiais (máx. 100 categorias)."
        }
        (Lang::Es, "cat.hint") => {
            "Solo letras y números en MAYÚSCULAS, sin caracteres especiales (máx. 100 categorías)."
        }

        (Lang::En, "reddit.auth_title") => "Account Cookies (optional)",
        (Lang::Pt, "reddit.auth_title") => "Cookies de Conta (opcional)",
        (Lang::Es, "reddit.auth_title") => "Cookies de Cuenta (opcional)",

        (Lang::En, "reddit.auth_hint") => {
            "Public links download without cookies. Pick a Netscape cookies.txt or browser only for private or restricted posts."
        }
        (Lang::Pt, "reddit.auth_hint") => {
            "Links públicos baixam sem cookies. Escolha um arquivo cookies.txt ou navegador apenas para posts privados ou restritos."
        }
        (Lang::Es, "reddit.auth_hint") => {
            "Los enlaces públicos se descargan sin cookies. Elige un archivo cookies.txt o navegador solo para publicaciones privadas o restringidas."
        }

        (Lang::En, "reddit.pick_cookies") => "Select cookies.txt",
        (Lang::Pt, "reddit.pick_cookies") => "Escolher cookies.txt",
        (Lang::Es, "reddit.pick_cookies") => "Elegir cookies.txt",

        (Lang::En, "vault.parent_folder") => {
            "Parent Folder (optional — max 2 levels: exports/parent/subfolder)"
        }
        (Lang::Pt, "vault.parent_folder") => {
            "Pasta Pai (opcional — máx. 2 níveis: exports/pasta/subpasta)"
        }
        (Lang::Es, "vault.parent_folder") => {
            "Carpeta Padre (opcional — máx. 2 niveles: exports/carpeta/subcarpeta)"
        }

        (Lang::En, "vault.root_exports") => "Root (exports/) — Level 1",
        (Lang::Pt, "vault.root_exports") => "Raiz (exports/) — Nível 1",
        (Lang::Es, "vault.root_exports") => "Raíz (exports/) — Nivel 1",

        (Lang::En, "vault.search_desc") => "Search by video/asset description or name...",
        (Lang::Pt, "vault.search_desc") => "Pesquisar pela descrição/nome do vídeo ou áudio...",
        (Lang::Es, "vault.search_desc") => "Buscar por descripción/nombre del video o audio...",

        (Lang::En, "btn.edit") => "Edit",
        (Lang::Pt, "btn.edit") => "Editar",
        (Lang::Es, "btn.edit") => "Editar",

        (Lang::En, "btn.rename_edit") => "Rename / Move",
        (Lang::Pt, "btn.rename_edit") => "Editar / Mover",
        (Lang::Es, "btn.rename_edit") => "Editar / Mover",

        (Lang::En, "btn.watch") => "Watch",
        (Lang::Pt, "btn.watch") => "Assistir",
        (Lang::Es, "btn.watch") => "Ver",

        (Lang::En, "btn.delete") => "Delete",
        (Lang::Pt, "btn.delete") => "Excluir",
        (Lang::Es, "btn.delete") => "Eliminar",

        (Lang::En, "btn.copy_path") => "Copy Path",
        (Lang::Pt, "btn.copy_path") => "Copiar Caminho",
        (Lang::Es, "btn.copy_path") => "Copiar Ruta",

        (Lang::En, "btn.open_folder") => "Open Folder",
        (Lang::Pt, "btn.open_folder") => "Abrir Pasta",
        (Lang::Es, "btn.open_folder") => "Abrir Carpeta",

        (Lang::En, "btn.copy_link") => "Copy Link",
        (Lang::Pt, "btn.copy_link") => "Copiar Link",
        (Lang::Es, "btn.copy_link") => "Copiar Enlace",

        (Lang::En, "btn.view_in_folder") => "View in Folder",
        (Lang::Pt, "btn.view_in_folder") => "Ver na Pasta",
        (Lang::Es, "btn.view_in_folder") => "Ver en Carpeta",

        (Lang::En, "history.source_link") => "Download link",
        (Lang::Pt, "history.source_link") => "Link do download",
        (Lang::Es, "history.source_link") => "Enlace de descarga",

        (Lang::En, "history.link_copied") => "Download link copied.",
        (Lang::Pt, "history.link_copied") => "Link do download copiado.",
        (Lang::Es, "history.link_copied") => "Enlace de descarga copiado.",

        (Lang::En, "btn.extract_mp3") => "Save Audio (.mp3)",
        (Lang::Pt, "btn.extract_mp3") => "Salvar Áudio (.mp3)",
        (Lang::Es, "btn.extract_mp3") => "Guardar Audio (.mp3)",

        (Lang::En, "btn.external_player") => "External Player (Audio)",
        (Lang::Pt, "btn.external_player") => "Player Externo (Áudio)",
        (Lang::Es, "btn.external_player") => "Reproductor Externo",

        (Lang::En, "btn.play") => "Play",
        (Lang::Pt, "btn.play") => "Reproduzir",
        (Lang::Es, "btn.play") => "Reproducir",

        (Lang::En, "btn.pause") => "Pause",
        (Lang::Pt, "btn.pause") => "Pausar",
        (Lang::Es, "btn.pause") => "Pausar",

        (Lang::En, "btn.cancel") => "Cancel",
        (Lang::Pt, "btn.cancel") => "Cancelar",
        (Lang::Es, "btn.cancel") => "Cancelar",

        (Lang::En, "btn.close") => "Close",
        (Lang::Pt, "btn.close") => "Fechar",
        (Lang::Es, "btn.close") => "Cerrar",

        (Lang::En, "btn.save") => "Save Changes",
        (Lang::Pt, "btn.save") => "Salvar Alterações",
        (Lang::Es, "btn.save") => "Guardar Cambios",

        (Lang::En, "btn.confirm_delete") => "Confirm Delete",
        (Lang::Pt, "btn.confirm_delete") => "Confirmar Exclusão",
        (Lang::Es, "btn.confirm_delete") => "Confirmar Eliminación",

        // Vault / Home
        (Lang::En, "vault.all_folders") => "All Folders",
        (Lang::Pt, "vault.all_folders") => "Todas as Pastas",
        (Lang::Es, "vault.all_folders") => "Todas las Carpetas",

        (Lang::En, "vault.all_categories") => "All Categories",
        (Lang::Pt, "vault.all_categories") => "Todas Categorias",
        (Lang::Es, "vault.all_categories") => "Todas Categorías",

        (Lang::En, "vault.created_at") => "Created",
        (Lang::Pt, "vault.created_at") => "Criado em",
        (Lang::Es, "vault.created_at") => "Creado",

        // Download
        (Lang::En, "dl.link_label") => "Video Link * (required)",
        (Lang::Pt, "dl.link_label") => "Link do Vídeo * (obrigatório)",
        (Lang::Es, "dl.link_label") => "Enlace del Video * (obligatorio)",

        (Lang::En, "dl.name_label") => "File Name",
        (Lang::Pt, "dl.name_label") => "Nome do Arquivo",
        (Lang::Es, "dl.name_label") => "Nombre del Archivo",

        (Lang::En, "dl.name_tooltip") => {
            "Required (4–128 chars, without extension). Used as both title and disk filename; must be unique across all folders."
        }
        (Lang::Pt, "dl.name_tooltip") => {
            "Obrigatório (4–128 caracteres, sem extensão). Usado como título e nome do arquivo no disco; único em todas as pastas."
        }
        (Lang::Es, "dl.name_tooltip") => {
            "Obligatorio (4–128 caracteres, sin extensión). Usado como título y nombre de archivo en disco; único en todas las carpetas."
        }

        (Lang::En, "dl.vault_label") => "Destination Folder",
        (Lang::Pt, "dl.vault_label") => "Pasta de Destino",
        (Lang::Es, "dl.vault_label") => "Carpeta de Destino",

        (Lang::En, "dl.dest_label") => "Full path where the file will be saved:",
        (Lang::Pt, "dl.dest_label") => "Caminho completo onde o arquivo será salvo:",
        (Lang::Es, "dl.dest_label") => "Ruta completa donde se guardará el archivo:",

        (Lang::En, "dl.recent") => "Recent downloads",
        (Lang::Pt, "dl.recent") => "Últimos downloads",
        (Lang::Es, "dl.recent") => "Descargas recientes",

        // Settings
        (Lang::En, "cfg.lang_title") => "Language",
        (Lang::Pt, "cfg.lang_title") => "Idioma",
        (Lang::Es, "cfg.lang_title") => "Idioma",

        (Lang::En, "cfg.delete_title") => "Allow deleting items in this session?",
        (Lang::Pt, "cfg.delete_title") => "Deletar itens nessa sessão?",
        (Lang::Es, "cfg.delete_title") => "¿Permitir eliminar elementos en esta sesión?",

        (Lang::En, "cfg.upgrade_title") => "Application Updates (Auto-upgrade)",
        (Lang::Pt, "cfg.upgrade_title") => "Atualizações do aplicativo (Auto-upgrade)",
        (Lang::Es, "cfg.upgrade_title") => "Actualizaciones de la aplicación (Auto-upgrade)",

        (Lang::En, "cfg.appearance") => "Appearance & Display",
        (Lang::Pt, "cfg.appearance") => "Aparência e tela",
        (Lang::Es, "cfg.appearance") => "Apariencia y pantalla",

        (Lang::En, "cfg.paths_title") => "Default Folders & Shared SQLite",
        (Lang::Pt, "cfg.paths_title") => "Pastas Padrão e SQLite Compartilhado",
        (Lang::Es, "cfg.paths_title") => "Carpetas Predeterminadas y SQLite Compartido",

        (Lang::En, "cfg.tools_title") => "Media Tools",
        (Lang::Pt, "cfg.tools_title") => "Ferramentas de Mídia",
        (Lang::Es, "cfg.tools_title") => "Herramientas Multimedia",

        // Edit Video & Visual Crop
        (Lang::En, "edit.visual_crop") => "Visual Crop (drag with mouse over preview)",
        (Lang::Pt, "edit.visual_crop") => "Crop Visual (arraste o mouse direto no preview)",
        (Lang::Es, "edit.visual_crop") => {
            "Recorte Visual (arrastra el ratón sobre la vista previa)"
        }

        (Lang::En, "edit.clear_crop") => "Clear Crop",
        (Lang::Pt, "edit.clear_crop") => "Limpar Crop",
        (Lang::Es, "edit.clear_crop") => "Limpiar Recorte",

        (Lang::En, "edit.apply") => "Apply Trim & Crop and Save",
        (Lang::Pt, "edit.apply") => "Aplicar Corte & Crop e Salvar",
        (Lang::Es, "edit.apply") => "Aplicar Corte y Recorte y Guardar",

        (Lang::En, "split.run") => "Auto-Split into 60 Seconds (1 Click)",
        (Lang::Pt, "split.run") => "Cortar Automaticamente em 60 Segundos (1 Botão)",
        (Lang::Es, "split.run") => "Dividir Automáticamente en 60 Segundos (1 Clic)",

        (Lang::En, "player.speed") => "Speed:",
        (Lang::Pt, "player.speed") => "Velocidade:",
        (Lang::Es, "player.speed") => "Velocidad:",

        (Lang::En, "player.volume") => "Volume",
        (Lang::Pt, "player.volume") => "Volume",
        (Lang::Es, "player.volume") => "Volumen",

        (Lang::En, "player.mute") => "Mute",
        (Lang::Pt, "player.mute") => "Silenciar",
        (Lang::Es, "player.mute") => "Silenciar",

        (Lang::En, "player.unmute") => "Unmute",
        (Lang::Pt, "player.unmute") => "Ativar som",
        (Lang::Es, "player.unmute") => "Activar sonido",

        (Lang::En, "player.open") => "Open",
        (Lang::Pt, "player.open") => "Abrir",
        (Lang::Es, "player.open") => "Abrir",

        (Lang::En, "player.fullscreen") => "Fullscreen",
        (Lang::Pt, "player.fullscreen") => "Tela cheia",
        (Lang::Es, "player.fullscreen") => "Pantalla completa",

        (Lang::En, "player.exit_fullscreen") => "Exit fullscreen",
        (Lang::Pt, "player.exit_fullscreen") => "Sair da tela cheia",
        (Lang::Es, "player.exit_fullscreen") => "Salir de pantalla completa",

        (Lang::En, "player.replay") => "Replay",
        (Lang::Pt, "player.replay") => "Repetir",
        (Lang::Es, "player.replay") => "Repetir",

        (Lang::En, "player.timeline_hint") => {
            "Click anywhere on the timeline to jump to that point"
        }
        (Lang::Pt, "player.timeline_hint") => {
            "Clique em qualquer ponto da barra para pular no vídeo"
        }
        (Lang::Es, "player.timeline_hint") => {
            "Haz clic en la barra de tiempo para saltar al punto exacto"
        }

        // Library (Spotify-style Playlists) & Manage Modal
        (Lang::En, "lib.playlists") => "Playlists",
        (Lang::Pt, "lib.playlists") => "Playlists",
        (Lang::Es, "lib.playlists") => "Playlists",

        (Lang::En, "lib.all_playlists") => "All Playlists",
        (Lang::Pt, "lib.all_playlists") => "Todas as Playlists",
        (Lang::Es, "lib.all_playlists") => "Todas las Listas",

        (Lang::En, "lib.videos_only") => "Videos (.mp4)",
        (Lang::Pt, "lib.videos_only") => "Vídeos (.mp4)",
        (Lang::Es, "lib.videos_only") => "Videos (.mp4)",

        (Lang::En, "lib.audios_only") => "Audios (.mp3)",
        (Lang::Pt, "lib.audios_only") => "Áudios (.mp3)",
        (Lang::Es, "lib.audios_only") => "Audios (.mp3)",

        (Lang::En, "lib.manage_btn") => "Manage Playlists & Categories",
        (Lang::Pt, "lib.manage_btn") => "Gerenciar Pastas & Categorias",
        (Lang::Es, "lib.manage_btn") => "Gestionar Listas y Categorías",

        (Lang::En, "lib.manage_title") => "Manage Playlists (Folders) & Categories",
        (Lang::Pt, "lib.manage_title") => "Gerenciar Playlists (Pastas) & Categorias",
        (Lang::Es, "lib.manage_title") => "Gestionar Playlists (Carpetas) y Categorías",

        (Lang::En, "lib.move_items_btn") => "Move Items Now",
        (Lang::Pt, "lib.move_items_btn") => "Mover Itens Agora",
        (Lang::Es, "lib.move_items_btn") => "Mover Elementos Ahora",

        (Lang::En, "lib.move_and_delete") => "Move Items & Delete",
        (Lang::Pt, "lib.move_and_delete") => "Mover Itens & Excluir",
        (Lang::Es, "lib.move_and_delete") => "Mover Elementos y Eliminar",

        (Lang::En, "lib.delete_locked_hint") => {
            "Deletion is locked for this session. Enable 'Allow deleting items in this session' in Settings to unlock delete controls."
        }
        (Lang::Pt, "lib.delete_locked_hint") => {
            "Exclusão bloqueada nesta sessão. Ative 'Deletar itens nessa sessão?' em Configurações para liberar os botões de exclusão."
        }
        (Lang::Es, "lib.delete_locked_hint") => {
            "Eliminación bloqueada en esta sesión. Activa '¿Permitir eliminar elementos en esta sesión?' en Configuración."
        }

        (Lang::En, "lib.cover_import") => "Import Cover",
        (Lang::Pt, "lib.cover_import") => "Importar Capa",
        (Lang::Es, "lib.cover_import") => "Importar Portada",

        (Lang::En, "lib.cover_remove") => "Remove Cover",
        (Lang::Pt, "lib.cover_remove") => "Remover Capa",
        (Lang::Es, "lib.cover_remove") => "Quitar Portada",

        (Lang::En, "lib.cover_hint") => {
            "Recommended: square 1:1 (512×512 or 1024×1024 px), PNG/JPG/WebP, 256–4096 px, max 5 MB, ratio ≤ 1.5:1."
        }
        (Lang::Pt, "lib.cover_hint") => {
            "Recomendado: quadrado 1:1 (512×512 ou 1024×1024 px), PNG/JPG/WebP, 256–4096 px, máx. 5 MB, proporção ≤ 1.5:1."
        }
        (Lang::Es, "lib.cover_hint") => {
            "Recomendado: cuadrado 1:1 (512×512 o 1024×1024 px), PNG/JPG/WebP, 256–4096 px, máx. 5 MB, relación ≤ 1.5:1."
        }

        (Lang::En, "upd.available_title") => "Update Available",
        (Lang::Pt, "upd.available_title") => "Atualização disponível",
        (Lang::Es, "upd.available_title") => "Actualización disponible",

        (Lang::En, "upd.available_body") => "A new DoClip release is ready on GitHub.",
        (Lang::Pt, "upd.available_body") => "Uma nova versão do DoClip está pronta no GitHub.",
        (Lang::Es, "upd.available_body") => "Hay una nueva versión de DoClip en GitHub.",

        (Lang::En, "upd.cta_to") => "Update to",
        (Lang::Pt, "upd.cta_to") => "Atualizar para",
        (Lang::Es, "upd.cta_to") => "Actualizar a",

        (Lang::En, "upd.restart") => "Restart to update",
        (Lang::Pt, "upd.restart") => "Reiniciar e atualizar",
        (Lang::Es, "upd.restart") => "Reiniciar y actualizar",

        (Lang::En, "upd.installing") => "Installing…",
        (Lang::Pt, "upd.installing") => "Instalando…",
        (Lang::Es, "upd.installing") => "Instalando…",

        (Lang::En, "upd.ready") => "Update downloaded. Restart when your job finishes.",
        (Lang::Pt, "upd.ready") => "Atualização baixada. Reinicie quando a tarefa terminar.",
        (Lang::Es, "upd.ready") => "Actualización descargada. Reinicia cuando termine la tarea.",

        (Lang::En, "upd.busy_warning") => {
            "A job is running and will be interrupted. Click again to restart anyway."
        }
        (Lang::Pt, "upd.busy_warning") => {
            "Há uma tarefa em andamento e ela será interrompida. Clique de novo para reiniciar."
        }
        (Lang::Es, "upd.busy_warning") => {
            "Hay una tarea en curso y se interrumpirá. Haz clic otra vez para reiniciar."
        }

        (Lang::En, "upd.failed") => "Update failed",
        (Lang::Pt, "upd.failed") => "Falha na atualização",
        (Lang::Es, "upd.failed") => "Falló la actualización",

        (Lang::En, "upd.release_page") => "Open release page",
        (Lang::Pt, "upd.release_page") => "Abrir página da versão",
        (Lang::Es, "upd.release_page") => "Abrir página de la versión",

        (Lang::En, "btn.upload_media") => "Upload Video/Audio",
        (Lang::Pt, "btn.upload_media") => "Upload Vídeo/Áudio",
        (Lang::Es, "btn.upload_media") => "Subir Video/Audio",

        (Lang::En, "btn.compress_media") => "Compress Videos",
        (Lang::Pt, "btn.compress_media") => "Comprimir Vídeos",
        (Lang::Es, "btn.compress_media") => "Comprimir Videos",

        (Lang::En, "lbl.compressed") => "Compressed",
        (Lang::Pt, "lbl.compressed") => "Comprimido",
        (Lang::Es, "lbl.compressed") => "Comprimido",

        (Lang::En, "lbl.no_playlist") => "No playlist (exports/outros/)",
        (Lang::Pt, "lbl.no_playlist") => "Sem playlist (exports/outros/)",
        (Lang::Es, "lbl.no_playlist") => "Sin playlist (exports/outros/)",

        (Lang::En, "cfg.auto_logout_title") => "Auto-logout",
        (Lang::Pt, "cfg.auto_logout_title") => "Auto-logout",
        (Lang::Es, "cfg.auto_logout_title") => "Cierre automático",

        (Lang::En, "cfg.auto_logout_never") => "Never",
        (Lang::Pt, "cfg.auto_logout_never") => "Nunca",
        (Lang::Es, "cfg.auto_logout_never") => "Nunca",

        (Lang::En, "cfg.auto_logout_5m") => "5 minutes",
        (Lang::Pt, "cfg.auto_logout_5m") => "5 minutos",
        (Lang::Es, "cfg.auto_logout_5m") => "5 minutos",

        (Lang::En, "cfg.auto_logout_15m") => "15 minutes",
        (Lang::Pt, "cfg.auto_logout_15m") => "15 minutos",
        (Lang::Es, "cfg.auto_logout_15m") => "15 minutos",

        (Lang::En, "cfg.auto_logout_30m") => "30 minutes",
        (Lang::Pt, "cfg.auto_logout_30m") => "30 minutos",
        (Lang::Es, "cfg.auto_logout_30m") => "30 minutos",

        (Lang::En, "cfg.auto_logout_60m") => "1 hour",
        (Lang::Pt, "cfg.auto_logout_60m") => "1 hora",
        (Lang::Es, "cfg.auto_logout_60m") => "1 hora",

        (Lang::En, "auth.create_account") => "Create Account",
        (Lang::Pt, "auth.create_account") => "Criar Conta",
        (Lang::Es, "auth.create_account") => "Crear Cuenta",

        (Lang::En, "auth.setup_title") => "First-Time Setup",
        (Lang::Pt, "auth.setup_title") => "Configuração Inicial",
        (Lang::Es, "auth.setup_title") => "Configuración Inicial",

        (Lang::En, "auth.back_to_login") => "Sign In to Existing Account",
        (Lang::Pt, "auth.back_to_login") => "Ir para Login",
        (Lang::Es, "auth.back_to_login") => "Ir a Iniciar Sesión",

        (Lang::En, "auth.forgot_backup") => "Recover with Backup Code",
        (Lang::Pt, "auth.forgot_backup") => "Recuperar com Código de Backup",
        (Lang::Es, "auth.forgot_backup") => "Recuperar con Código de Respaldo",

        (Lang::En, "auth.backup_codes_title") => "Save Your 5 Backup Codes",
        (Lang::Pt, "auth.backup_codes_title") => "Salve seus 5 Códigos de Backup",
        (Lang::Es, "auth.backup_codes_title") => "Guarda tus 5 Códigos de Respaldo",

        (Lang::En, "auth.backup_codes_hint") => {
            "Each code can be used once to reset your password if you forget it. Store them safely."
        }
        (Lang::Pt, "auth.backup_codes_hint") => {
            "Cada código pode ser usado uma vez para redefinir sua senha caso você esqueça. Guarde em local seguro."
        }
        (Lang::Es, "auth.backup_codes_hint") => {
            "Cada código se puede usar una vez para restablecer tu contraseña. Guárdalos en un lugar seguro."
        }

        (Lang::En, "cfg.display_profile") => "Auto Display Profile",
        (Lang::Pt, "cfg.display_profile") => "Perfil Automático de Tela",
        (Lang::Es, "cfg.display_profile") => "Perfil Automático de Pantalla",

        (Lang::En, "cfg.display_profile_desc") => {
            "Automatically detects your monitor resolution in the background and adapts sidebar, columns, and typography."
        }
        (Lang::Pt, "cfg.display_profile_desc") => {
            "Detecta automaticamente a resolução do seu monitor em segundo plano e adapta sidebar, colunas e fontes."
        }
        (Lang::Es, "cfg.display_profile_desc") => {
            "Detecta automáticamente la resolución de tu monitor en segundo plano y adapta barra lateral, columnas y fuentes."
        }

        (Lang::En, "lib.preview_always_on") => "PREVIEW · ALWAYS ON",
        (Lang::Pt, "lib.preview_always_on") => "PREVIEW · SEMPRE ATIVO",
        (Lang::Es, "lib.preview_always_on") => "VISTA PREVIA · SIEMPRE ACTIVA",

        (Lang::En, "report.title") => "Automatic error reports",
        (Lang::Pt, "report.title") => "Relatório automático de erros",
        (Lang::Es, "report.title") => "Informe automático de errores",

        (Lang::En, "report.desc") => {
            "Errors become GitHub issues, without paths, links or cookies. Repeated errors become a comment."
        }
        (Lang::Pt, "report.desc") => {
            "Erros viram issues no GitHub, sem caminhos, links ou cookies. Erros repetidos viram um comentário."
        }
        (Lang::Es, "report.desc") => {
            "Los errores se convierten en issues de GitHub, sin rutas, enlaces ni cookies. Los repetidos se vuelven un comentario."
        }

        (Lang::En, "report.on") => "On",
        (Lang::Pt, "report.on") => "Ligado",
        (Lang::Es, "report.on") => "Activado",

        (Lang::En, "report.off") => "Off",
        (Lang::Pt, "report.off") => "Desligado",
        (Lang::Es, "report.off") => "Desactivado",

        (Lang::En, "report.token_label") => "GitHub token (fine-grained, Issues only)",
        (Lang::Pt, "report.token_label") => "Token do GitHub (fine-grained, só Issues)",
        (Lang::Es, "report.token_label") => "Token de GitHub (fine-grained, solo Issues)",

        (Lang::En, "report.token_placeholder") => "Paste the token",
        (Lang::Pt, "report.token_placeholder") => "Cole o token",
        (Lang::Es, "report.token_placeholder") => "Pegue el token",

        (Lang::En, "report.token_saved") => "Token saved",
        (Lang::Pt, "report.token_saved") => "Token salvo",
        (Lang::Es, "report.token_saved") => "Token guardado",

        (Lang::En, "report.token_save") => "Save",
        (Lang::Pt, "report.token_save") => "Salvar",
        (Lang::Es, "report.token_save") => "Guardar",

        (Lang::En, "report.token_remove") => "Remove",
        (Lang::Pt, "report.token_remove") => "Remover",
        (Lang::Es, "report.token_remove") => "Quitar",

        (Lang::En, "report.token_test") => "Test",
        (Lang::Pt, "report.token_test") => "Testar",
        (Lang::Es, "report.token_test") => "Probar",

        (Lang::En, "report.token_ok") => "The token can read the repository.",
        (Lang::Pt, "report.token_ok") => "O token consegue ler o repositório.",
        (Lang::Es, "report.token_ok") => "El token puede leer el repositorio.",

        (Lang::En, "report.token_removed") => "Token removed.",
        (Lang::Pt, "report.token_removed") => "Token removido.",
        (Lang::Es, "report.token_removed") => "Token eliminado.",

        (Lang::En, "report.token_missing") => "Paste a token first.",
        (Lang::Pt, "report.token_missing") => "Cole um token antes.",
        (Lang::Es, "report.token_missing") => "Pegue un token primero.",

        (Lang::En, "report.token_malformed") => "That does not look like a GitHub token.",
        (Lang::Pt, "report.token_malformed") => "Isso não parece um token do GitHub.",
        (Lang::Es, "report.token_malformed") => "Eso no parece un token de GitHub.",

        (Lang::En, "report.token_rejected") => {
            "GitHub did not accept the token, or there is no connection."
        }
        (Lang::Pt, "report.token_rejected") => "O GitHub não aceitou o token, ou não há conexão.",
        (Lang::Es, "report.token_rejected") => "GitHub no aceptó el token, o no hay conexión.",

        (Lang::En, "report.token_storage") => "Could not write the token file.",
        (Lang::Pt, "report.token_storage") => "Não foi possível gravar o arquivo do token.",
        (Lang::Es, "report.token_storage") => "No se pudo escribir el archivo del token.",

        (Lang::En, "report.hint") => {
            "Without a token, DoClip shows a Report button that opens the pre-filled issue in your browser."
        }
        (Lang::Pt, "report.hint") => {
            "Sem token, o app mostra o botão Reportar e abre a issue já preenchida no navegador."
        }
        (Lang::Es, "report.hint") => {
            "Sin token, la app muestra el botón Reportar y abre la issue ya rellenada en el navegador."
        }

        (Lang::En, "report.recent") => "Latest errors",
        (Lang::Pt, "report.recent") => "Últimos erros",
        (Lang::Es, "report.recent") => "Últimos errores",

        (Lang::En, "report.none") => "No errors recorded.",
        (Lang::Pt, "report.none") => "Nenhum erro registrado.",
        (Lang::Es, "report.none") => "No hay errores registrados.",

        (Lang::En, "report.action") => "Report",
        (Lang::Pt, "report.action") => "Reportar",
        (Lang::Es, "report.action") => "Reportar",

        (Lang::En, "report.view") => "Open issue",
        (Lang::Pt, "report.view") => "Abrir issue",
        (Lang::Es, "report.view") => "Abrir issue",

        (Lang::En, "report.prompt") => "Something failed. You can report it on GitHub.",
        (Lang::Pt, "report.prompt") => "Algo falhou. Você pode reportar no GitHub.",
        (Lang::Es, "report.prompt") => "Algo falló. Puede reportarlo en GitHub.",

        (Lang::En, "report.status_created") => "issue opened",
        (Lang::Pt, "report.status_created") => "issue aberta",
        (Lang::Es, "report.status_created") => "issue abierta",

        (Lang::En, "report.status_commented") => "comment added",
        (Lang::Pt, "report.status_commented") => "comentário adicionado",
        (Lang::Es, "report.status_commented") => "comentario añadido",

        (Lang::En, "report.status_manual") => "not sent",
        (Lang::Pt, "report.status_manual") => "não enviado",
        (Lang::Es, "report.status_manual") => "no enviado",

        (Lang::En, "report.status_failed") => "sending failed",
        (Lang::Pt, "report.status_failed") => "envio falhou",
        (Lang::Es, "report.status_failed") => "envío fallido",

        (Lang::En, "cfg.accent_title") => "Player and highlight color",
        (Lang::Pt, "cfg.accent_title") => "Cor do player e destaques",
        (Lang::Es, "cfg.accent_title") => "Color del reproductor y destacados",

        (Lang::En, "cfg.accent_desc") => "Applies to the player, the Library and the badges",
        (Lang::Pt, "cfg.accent_desc") => "Vale para o player, a Biblioteca e os selos",
        (Lang::Es, "cfg.accent_desc") => "Se aplica al reproductor, la Biblioteca y las insignias",

        (Lang::En, "cfg.accent_active") => "Active",
        (Lang::Pt, "cfg.accent_active") => "Ativa",
        (Lang::Es, "cfg.accent_active") => "Activo",

        (Lang::En, "accent.green") => "Green (default)",
        (Lang::Pt, "accent.green") => "Verde (padrão)",
        (Lang::Es, "accent.green") => "Verde (predeterminado)",

        (Lang::En, "accent.blue") => "Blue",
        (Lang::Pt, "accent.blue") => "Azul",
        (Lang::Es, "accent.blue") => "Azul",

        (Lang::En, "accent.red") => "Red",
        (Lang::Pt, "accent.red") => "Vermelho",
        (Lang::Es, "accent.red") => "Rojo",

        (Lang::En, "accent.orange") => "Orange",
        (Lang::Pt, "accent.orange") => "Laranja",
        (Lang::Es, "accent.orange") => "Naranja",

        (Lang::En, "accent.mono") => "Black/white",
        (Lang::Pt, "accent.mono") => "Preto/branco",
        (Lang::Es, "accent.mono") => "Negro/blanco",

        (Lang::En, "accent.purple") => "Purple",
        (Lang::Pt, "accent.purple") => "Roxo",
        (Lang::Es, "accent.purple") => "Morado",

        (Lang::En, "dl.new_title") => "New download",
        (Lang::Pt, "dl.new_title") => "Novo download",
        (Lang::Es, "dl.new_title") => "Nueva descarga",

        (Lang::En, "dl.history_title") => "History",
        (Lang::Pt, "dl.history_title") => "Histórico",
        (Lang::Es, "dl.history_title") => "Historial",

        (Lang::En, "dl.download") => "Download",
        (Lang::Pt, "dl.download") => "Baixar",
        (Lang::Es, "dl.download") => "Descargar",

        // Edit Video, 60 Seconds and History studios
        (Lang::En, "edit.steps") => "1. Pick the video   2. Cut and frame   3. Export",
        (Lang::Pt, "edit.steps") => "1. Escolha o vídeo   2. Corte e enquadre   3. Exporte",
        (Lang::Es, "edit.steps") => "1. Elige el video   2. Corta y encuadra   3. Exporta",

        (Lang::En, "split.intro") => {
            "Split a long video into 1-minute parts for Reels, Shorts and TikTok"
        }
        (Lang::Pt, "split.intro") => {
            "Divida um vídeo longo em partes de 1 minuto para Reels, Shorts e TikTok"
        }
        (Lang::Es, "split.intro") => {
            "Divide un video largo en partes de 1 minuto para Reels, Shorts y TikTok"
        }

        (Lang::En, "history.intro") => "Everything you downloaded, cut and edited, ready to reopen",
        (Lang::Pt, "history.intro") => "Tudo que você baixou, cortou e editou, pronto para reabrir",
        (Lang::Es, "history.intro") => {
            "Todo lo que descargaste, cortaste y editaste, listo para reabrir"
        }

        (Lang::En, "picker.title") => "Your library",
        (Lang::Pt, "picker.title") => "Sua biblioteca",
        (Lang::Es, "picker.title") => "Tu biblioteca",

        (Lang::En, "picker.upload") => "+ Upload file",
        (Lang::Pt, "picker.upload") => "+ Enviar arquivo",
        (Lang::Es, "picker.upload") => "+ Subir archivo",

        (Lang::En, "picker.search") => "Search by name...",
        (Lang::Pt, "picker.search") => "Buscar por nome...",
        (Lang::Es, "picker.search") => "Buscar por nombre...",

        (Lang::En, "picker.recent") => "Recent",
        (Lang::Pt, "picker.recent") => "Recentes",
        (Lang::Es, "picker.recent") => "Recientes",

        (Lang::En, "picker.all") => "All",
        (Lang::Pt, "picker.all") => "Todas",
        (Lang::Es, "picker.all") => "Todas",

        (Lang::En, "picker.selected") => "Selected",
        (Lang::Pt, "picker.selected") => "Selecionado",
        (Lang::Es, "picker.selected") => "Seleccionado",

        (Lang::En, "picker.only_long") => "Only videos longer than 1 minute",
        (Lang::Pt, "picker.only_long") => "Só vídeos com mais de 1 minuto",
        (Lang::Es, "picker.only_long") => "Solo videos de más de 1 minuto",

        (Lang::En, "picker.empty") => "No video found.",
        (Lang::Pt, "picker.empty") => "Nenhum vídeo encontrado.",
        (Lang::Es, "picker.empty") => "No se encontró ningún video.",

        (Lang::En, "picker.more") => "+ {n} more · search to narrow down",
        (Lang::Pt, "picker.more") => "+ {n} vídeos · busque para filtrar",
        (Lang::Es, "picker.more") => "+ {n} más · busca para filtrar",

        (Lang::En, "picker.local") => "Local file",
        (Lang::Pt, "picker.local") => "Arquivo local",
        (Lang::Es, "picker.local") => "Archivo local",

        (Lang::En, "edit.export_title") => "Export cut",
        (Lang::Pt, "edit.export_title") => "Exportar corte",
        (Lang::Es, "edit.export_title") => "Exportar corte",

        (Lang::En, "edit.format") => "Format",
        (Lang::Pt, "edit.format") => "Formato",
        (Lang::Es, "edit.format") => "Formato",

        (Lang::En, "edit.format_original") => "Original",
        (Lang::Pt, "edit.format_original") => "Original",
        (Lang::Es, "edit.format_original") => "Original",

        (Lang::En, "edit.format_free") => "Free",
        (Lang::Pt, "edit.format_free") => "Livre",
        (Lang::Es, "edit.format_free") => "Libre",

        (Lang::En, "edit.start") => "Start",
        (Lang::Pt, "edit.start") => "Início",
        (Lang::Es, "edit.start") => "Inicio",

        (Lang::En, "edit.end") => "End",
        (Lang::Pt, "edit.end") => "Fim",
        (Lang::Es, "edit.end") => "Fin",

        (Lang::En, "edit.cut_duration") => "Cut duration: {t}",
        (Lang::Pt, "edit.cut_duration") => "Duração do corte: {t}",
        (Lang::Es, "edit.cut_duration") => "Duración del corte: {t}",

        (Lang::En, "edit.name") => "New video name",
        (Lang::Pt, "edit.name") => "Nome do novo vídeo",
        (Lang::Es, "edit.name") => "Nombre del nuevo video",

        (Lang::En, "edit.folder") => "Save to folder",
        (Lang::Pt, "edit.folder") => "Salvar na pasta",
        (Lang::Es, "edit.folder") => "Guardar en la carpeta",

        (Lang::En, "edit.category") => "Category",
        (Lang::Pt, "edit.category") => "Categoria",
        (Lang::Es, "edit.category") => "Categoría",

        (Lang::En, "edit.original_kept") => "The original is not changed.",
        (Lang::Pt, "edit.original_kept") => "O original não é alterado.",
        (Lang::Es, "edit.original_kept") => "El original no se modifica.",

        (Lang::En, "edit.preview_cut") => "Preview only the selection",
        (Lang::Pt, "edit.preview_cut") => "Pré-visualizar só o trecho",
        (Lang::Es, "edit.preview_cut") => "Previsualizar solo el tramo",

        (Lang::En, "edit.pause_preview") => "Pause preview",
        (Lang::Pt, "edit.pause_preview") => "Pausar pré-visualização",
        (Lang::Es, "edit.pause_preview") => "Pausar previsualización",

        (Lang::En, "edit.timeline") => "Timeline",
        (Lang::Pt, "edit.timeline") => "Linha do tempo",
        (Lang::Es, "edit.timeline") => "Línea de tiempo",

        (Lang::En, "edit.drag_hint") => "Drag the handles to cut",
        (Lang::Pt, "edit.drag_hint") => "Arraste as alças para cortar",
        (Lang::Es, "edit.drag_hint") => "Arrastra los tiradores para cortar",

        (Lang::En, "edit.pick_hint") => "Pick a video in your library or upload a file.",
        (Lang::Pt, "edit.pick_hint") => "Escolha um vídeo da sua biblioteca ou envie um arquivo.",
        (Lang::Es, "edit.pick_hint") => "Elige un video de tu biblioteca o sube un archivo.",

        (Lang::En, "edit.saved") => "Saved: {name}",
        (Lang::Pt, "edit.saved") => "Salvo: {name}",
        (Lang::Es, "edit.saved") => "Guardado: {name}",

        (Lang::En, "split.parts_title") => "Generated parts",
        (Lang::Pt, "split.parts_title") => "Partes geradas",
        (Lang::Es, "split.parts_title") => "Partes generadas",

        (Lang::En, "split.uncheck_hint") => "Uncheck what you don't want to generate",
        (Lang::Pt, "split.uncheck_hint") => "Desmarque o que não quiser gerar",
        (Lang::Es, "split.uncheck_hint") => "Desmarca lo que no quieras generar",

        (Lang::En, "split.view") => "View",
        (Lang::Pt, "split.view") => "Ver",
        (Lang::Es, "split.view") => "Ver",

        (Lang::En, "split.include") => "Generate part {n}",
        (Lang::Pt, "split.include") => "Gerar a parte {n}",
        (Lang::Es, "split.include") => "Generar la parte {n}",

        (Lang::En, "split.strip_title") => "Where the video will be split",
        (Lang::Pt, "split.strip_title") => "Onde o vídeo será dividido",
        (Lang::Es, "split.strip_title") => "Dónde se dividirá el video",

        (Lang::En, "split.summary_even") => "{n} parts of 60 s",
        (Lang::Pt, "split.summary_even") => "{n} partes de 60 s",
        (Lang::Es, "split.summary_even") => "{n} partes de 60 s",

        (Lang::En, "split.summary") => "{n} parts: {full} of 60 s and the last one of {last} s",
        (Lang::Pt, "split.summary") => "{n} partes: {full} de 60 s e a última com {last} s",
        (Lang::Es, "split.summary") => "{n} partes: {full} de 60 s y la última de {last} s",

        (Lang::En, "split.base_name") => "Base name",
        (Lang::Pt, "split.base_name") => "Nome base",
        (Lang::Es, "split.base_name") => "Nombre base",

        (Lang::En, "split.generate") => "Generate {n} clips",
        (Lang::Pt, "split.generate") => "Gerar {n} clipes",
        (Lang::Es, "split.generate") => "Generar {n} clips",

        (Lang::En, "split.generate_one") => "Generate 1 clip",
        (Lang::Pt, "split.generate_one") => "Gerar 1 clipe",
        (Lang::Es, "split.generate_one") => "Generar 1 clip",

        (Lang::En, "split.viewing") => "Showing part {n}",
        (Lang::Pt, "split.viewing") => "Mostrando a parte {n}",
        (Lang::Es, "split.viewing") => "Mostrando la parte {n}",

        (Lang::En, "split.full_video") => "Play full video",
        (Lang::Pt, "split.full_video") => "Ver vídeo completo",
        (Lang::Es, "split.full_video") => "Ver video completo",

        (Lang::En, "split.saved") => "{n} clips saved to the vault",
        (Lang::Pt, "split.saved") => "{n} clipes salvos no Vault",
        (Lang::Es, "split.saved") => "{n} clips guardados en el Vault",

        (Lang::En, "split.pick_hint") => "Pick a video longer than 1 minute (max 2 h).",
        (Lang::Pt, "split.pick_hint") => "Escolha um vídeo com mais de 1 minuto (máx. 2 h).",
        (Lang::Es, "split.pick_hint") => "Elige un video de más de 1 minuto (máx. 2 h).",

        (Lang::En, "history.filter_title") => "Filter",
        (Lang::Pt, "history.filter_title") => "Filtrar",
        (Lang::Es, "history.filter_title") => "Filtrar",

        (Lang::En, "history.search") => "Search history...",
        (Lang::Pt, "history.search") => "Buscar no histórico...",
        (Lang::Es, "history.search") => "Buscar en el historial...",

        (Lang::En, "history.today") => "Today",
        (Lang::Pt, "history.today") => "Hoje",
        (Lang::Es, "history.today") => "Hoy",

        (Lang::En, "history.yesterday") => "Yesterday",
        (Lang::Pt, "history.yesterday") => "Ontem",
        (Lang::Es, "history.yesterday") => "Ayer",

        (Lang::En, "history.refresh") => "Refresh",
        (Lang::Pt, "history.refresh") => "Atualizar",
        (Lang::Es, "history.refresh") => "Actualizar",

        (Lang::En, "history.edit_this") => "Edit this video",
        (Lang::Pt, "history.edit_this") => "Editar este vídeo",
        (Lang::Es, "history.edit_this") => "Editar este video",

        (Lang::En, "history.split_this") => "Split into 60 seconds",
        (Lang::Pt, "history.split_this") => "Dividir em 60 segundos",
        (Lang::Es, "history.split_this") => "Dividir en 60 segundos",

        (Lang::En, "history.cut60") => "Cut 60s",
        (Lang::Pt, "history.cut60") => "Cortar 60s",
        (Lang::Es, "history.cut60") => "Cortar 60s",

        (Lang::En, "history.extract_mp3") => "Extract MP3 audio",
        (Lang::Pt, "history.extract_mp3") => "Extrair áudio MP3",
        (Lang::Es, "history.extract_mp3") => "Extraer audio MP3",

        (Lang::En, "history.empty") => "No activity recorded yet.",
        (Lang::Pt, "history.empty") => "Nenhuma atividade registrada.",
        (Lang::Es, "history.empty") => "Aún no hay actividad.",

        (Lang::En, "history.no_match") => "Nothing matches this filter.",
        (Lang::Pt, "history.no_match") => "Nada encontrado com esse filtro.",
        (Lang::Es, "history.no_match") => "Nada coincide con este filtro.",

        (Lang::En, "history.pick_preview") => "Select an item to preview it.",
        (Lang::Pt, "history.pick_preview") => "Selecione um item para ver a prévia.",
        (Lang::Es, "history.pick_preview") => "Selecciona un elemento para previsualizarlo.",

        (Lang::En, "history.gone") => "This file is no longer in the library.",
        (Lang::Pt, "history.gone") => "Este arquivo não está mais na biblioteca.",
        (Lang::Es, "history.gone") => "Este archivo ya no está en la biblioteca.",

        (Lang::En, "history.f_all") => "All",
        (Lang::Pt, "history.f_all") => "Tudo",
        (Lang::Es, "history.f_all") => "Todo",

        (Lang::En, "history.f_downloads") => "Downloads",
        (Lang::Pt, "history.f_downloads") => "Downloads",
        (Lang::Es, "history.f_downloads") => "Descargas",

        (Lang::En, "history.f_edits") => "Edits",
        (Lang::Pt, "history.f_edits") => "Edições",
        (Lang::Es, "history.f_edits") => "Ediciones",

        (Lang::En, "history.f_splits") => "60s cuts",
        (Lang::Pt, "history.f_splits") => "Cortes 60s",
        (Lang::Es, "history.f_splits") => "Cortes 60s",

        (Lang::En, "history.f_audio") => "MP3 audio",
        (Lang::Pt, "history.f_audio") => "Áudios MP3",
        (Lang::Es, "history.f_audio") => "Audios MP3",

        (Lang::En, "history.f_uploads") => "Uploads",
        (Lang::Pt, "history.f_uploads") => "Uploads",
        (Lang::Es, "history.f_uploads") => "Subidas",

        (Lang::En, "history.f_folders") => "Folders",
        (Lang::Pt, "history.f_folders") => "Pastas",
        (Lang::Es, "history.f_folders") => "Carpetas",

        (Lang::En, "history.f_categories") => "Categories",
        (Lang::Pt, "history.f_categories") => "Categorias",
        (Lang::Es, "history.f_categories") => "Categorías",

        (Lang::En, "history.f_renames") => "Renames",
        (Lang::Pt, "history.f_renames") => "Renomeações",
        (Lang::Es, "history.f_renames") => "Cambios de nombre",

        (Lang::En, "history.f_moves") => "Moves",
        (Lang::Pt, "history.f_moves") => "Movimentações",
        (Lang::Es, "history.f_moves") => "Movimientos",

        (Lang::En, "history.f_deletions") => "Deletions",
        (Lang::Pt, "history.f_deletions") => "Exclusões",
        (Lang::Es, "history.f_deletions") => "Eliminaciones",

        (Lang::En, "history.k_download") => "Download",
        (Lang::Pt, "history.k_download") => "Download",
        (Lang::Es, "history.k_download") => "Descarga",

        (Lang::En, "history.k_edit") => "Edit",
        (Lang::Pt, "history.k_edit") => "Edição",
        (Lang::Es, "history.k_edit") => "Edición",

        (Lang::En, "history.k_split") => "60s cut",
        (Lang::Pt, "history.k_split") => "Corte 60s",
        (Lang::Es, "history.k_split") => "Corte 60s",

        (Lang::En, "history.k_audio") => "MP3 audio",
        (Lang::Pt, "history.k_audio") => "Áudio MP3",
        (Lang::Es, "history.k_audio") => "Audio MP3",

        (Lang::En, "history.k_upload") => "Upload",
        (Lang::Pt, "history.k_upload") => "Upload",
        (Lang::Es, "history.k_upload") => "Subida",

        (Lang::En, "history.k_other") => "Activity",
        (Lang::Pt, "history.k_other") => "Atividade",
        (Lang::Es, "history.k_other") => "Actividad",

        // Android redesigned screens and mini player (`{}` is filled in by the caller).
        (Lang::En, "mobile.edit_subtitle") => "Pick a video from your library",
        (Lang::Pt, "mobile.edit_subtitle") => "Escolha um vídeo da sua biblioteca",
        (Lang::Es, "mobile.edit_subtitle") => "Elige un video de tu biblioteca",
        (Lang::En, "mobile.split_subtitle") => "Split a long video into 1-minute parts",
        (Lang::Pt, "mobile.split_subtitle") => "Divida um vídeo longo em partes de 1 minuto",
        (Lang::Es, "mobile.split_subtitle") => "Divide un video largo en partes de 1 minuto",
        (Lang::En, "mobile.search") => "Search by name...",
        (Lang::Pt, "mobile.search") => "Buscar por nome...",
        (Lang::Es, "mobile.search") => "Buscar por nombre...",
        (Lang::En, "mobile.recent") => "Recent",
        (Lang::Pt, "mobile.recent") => "Recentes",
        (Lang::Es, "mobile.recent") => "Recientes",
        (Lang::En, "mobile.all") => "All",
        (Lang::Pt, "mobile.all") => "Todas",
        (Lang::Es, "mobile.all") => "Todas",
        (Lang::En, "mobile.only_long") => "Only videos longer than 1 minute",
        (Lang::Pt, "mobile.only_long") => "Só vídeos com mais de 1 minuto",
        (Lang::Es, "mobile.only_long") => "Solo videos de más de 1 minuto",
        (Lang::En, "mobile.empty") => "No video found.",
        (Lang::Pt, "mobile.empty") => "Nenhum vídeo encontrado.",
        (Lang::Es, "mobile.empty") => "No se encontró ningún video.",
        (Lang::En, "mobile.change") => "Change",
        (Lang::Pt, "mobile.change") => "Trocar",
        (Lang::Es, "mobile.change") => "Cambiar",
        (Lang::En, "mobile.start") => "Start",
        (Lang::Pt, "mobile.start") => "Início",
        (Lang::Es, "mobile.start") => "Inicio",
        (Lang::En, "mobile.end") => "End",
        (Lang::Pt, "mobile.end") => "Fim",
        (Lang::Es, "mobile.end") => "Fin",
        (Lang::En, "mobile.new_name") => "New video name",
        (Lang::Pt, "mobile.new_name") => "Nome do novo vídeo",
        (Lang::Es, "mobile.new_name") => "Nombre del nuevo video",
        (Lang::En, "mobile.export_clip") => "Save clip of {}",
        (Lang::Pt, "mobile.export_clip") => "Salvar clipe de {}",
        (Lang::Es, "mobile.export_clip") => "Guardar clip de {}",
        (Lang::En, "mobile.processing") => "Processing...",
        (Lang::Pt, "mobile.processing") => "Processando...",
        (Lang::Es, "mobile.processing") => "Procesando...",
        (Lang::En, "mobile.base_name") => "Base name",
        (Lang::Pt, "mobile.base_name") => "Nome base",
        (Lang::Es, "mobile.base_name") => "Nombre base",
        (Lang::En, "mobile.generate") => "Create {} clips",
        (Lang::Pt, "mobile.generate") => "Criar {} clipes",
        (Lang::Es, "mobile.generate") => "Crear {} clips",
        (Lang::En, "mobile.pick_first") => "Pick a video first.",
        (Lang::Pt, "mobile.pick_first") => "Escolha um vídeo primeiro.",
        (Lang::Es, "mobile.pick_first") => "Elige un video primero.",
        (Lang::En, "mobile.need_folder") => "Create a playlist first.",
        (Lang::Pt, "mobile.need_folder") => "Crie uma playlist primeiro.",
        (Lang::Es, "mobile.need_folder") => "Crea primero una playlist.",
        (Lang::En, "mobile.no_parts") => "Check at least one part.",
        (Lang::Pt, "mobile.no_parts") => "Marque pelo menos uma parte.",
        (Lang::Es, "mobile.no_parts") => "Marca al menos una parte.",
        (Lang::En, "mobile.name_taken") => "A video with this name already exists.",
        (Lang::Pt, "mobile.name_taken") => "Já existe um vídeo com esse nome.",
        (Lang::Es, "mobile.name_taken") => "Ya existe un video con ese nombre.",
        (Lang::En, "mobile.missing_file") => "The file of this video no longer exists.",
        (Lang::Pt, "mobile.missing_file") => "O arquivo deste vídeo não existe mais.",
        (Lang::Es, "mobile.missing_file") => "El archivo de este video ya no existe.",
        (Lang::En, "mobile.history_all") => "All",
        (Lang::Pt, "mobile.history_all") => "Tudo",
        (Lang::Es, "mobile.history_all") => "Todo",
        (Lang::En, "mobile.history_downloads") => "Downloads",
        (Lang::Pt, "mobile.history_downloads") => "Downloads",
        (Lang::Es, "mobile.history_downloads") => "Descargas",
        (Lang::En, "mobile.history_edits") => "Edits",
        (Lang::Pt, "mobile.history_edits") => "Edições",
        (Lang::Es, "mobile.history_edits") => "Ediciones",
        (Lang::En, "mobile.history_splits") => "60 seconds",
        (Lang::Pt, "mobile.history_splits") => "60 segundos",
        (Lang::Es, "mobile.history_splits") => "60 segundos",
        (Lang::En, "mobile.history_folders") => "Playlists",
        (Lang::Pt, "mobile.history_folders") => "Playlists",
        (Lang::Es, "mobile.history_folders") => "Playlists",
        (Lang::En, "mobile.history_deletions") => "Deletions",
        (Lang::Pt, "mobile.history_deletions") => "Exclusões",
        (Lang::Es, "mobile.history_deletions") => "Eliminaciones",
        (Lang::En, "mobile.history_empty") => "No activity recorded yet.",
        (Lang::Pt, "mobile.history_empty") => "Nenhuma atividade registrada ainda.",
        (Lang::Es, "mobile.history_empty") => "Aún no hay actividad registrada.",
        (Lang::En, "mobile.edit") => "Edit",
        (Lang::Pt, "mobile.edit") => "Editar",
        (Lang::Es, "mobile.edit") => "Editar",
        (Lang::En, "mobile.show_folder") => "Show the playlist",
        (Lang::Pt, "mobile.show_folder") => "Ver a playlist",
        (Lang::Es, "mobile.show_folder") => "Ver la playlist",
        (Lang::En, "mobile.refresh") => "Refresh",
        (Lang::Pt, "mobile.refresh") => "Atualizar",
        (Lang::Es, "mobile.refresh") => "Actualizar",
        (Lang::En, "mobile.minimize") => "Minimize",
        (Lang::Pt, "mobile.minimize") => "Minimizar",
        (Lang::Es, "mobile.minimize") => "Minimizar",
        (Lang::En, "mobile.expand_player") => "Expand player",
        (Lang::Pt, "mobile.expand_player") => "Expandir player",
        (Lang::Es, "mobile.expand_player") => "Expandir reproductor",
        (Lang::En, "mobile.stop_playback") => "Stop playback",
        (Lang::Pt, "mobile.stop_playback") => "Parar reprodução",
        (Lang::Es, "mobile.stop_playback") => "Detener reproducción",

        (Lang::En, "login.remember") => "Remember username & password",
        (Lang::Pt, "login.remember") => "Salvar usuário e senha",
        (Lang::Es, "login.remember") => "Guardar usuario y contraseña",

        (Lang::En, "auth.2fa_title") => "Two-Factor Verification",
        (Lang::Pt, "auth.2fa_title") => "Verificação em 2 Etapas (2FA)",
        (Lang::Es, "auth.2fa_title") => "Verificación en 2 Pasos (2FA)",

        (Lang::En, "auth.2fa_prompt") => {
            "Enter the 6-digit code from Google Authenticator (or a backup code)."
        }
        (Lang::Pt, "auth.2fa_prompt") => {
            "Digite o código de 6 dígitos do Google Authenticator (ou um código de backup)."
        }
        (Lang::Es, "auth.2fa_prompt") => {
            "Ingresa el código de 6 dígitos de Google Authenticator (o un código de respaldo)."
        }

        (Lang::En, "auth.2fa_code_label") => "6-Digit Authenticator Code",
        (Lang::Pt, "auth.2fa_code_label") => "Código de 6 dígitos (Authenticator)",
        (Lang::Es, "auth.2fa_code_label") => "Código de 6 dígitos (Authenticator)",

        (Lang::En, "auth.2fa_verify") => "Verify & Sign In",
        (Lang::Pt, "auth.2fa_verify") => "Verificar e Entrar",
        (Lang::Es, "auth.2fa_verify") => "Verificar e Iniciar Sesión",

        (Lang::En, "auth.2fa_invalid") => {
            "Invalid 2FA code. Check your authenticator app and try again."
        }
        (Lang::Pt, "auth.2fa_invalid") => {
            "Código 2FA inválido. Verifique o aplicativo autenticador e tente novamente."
        }
        (Lang::Es, "auth.2fa_invalid") => {
            "Código 2FA inválido. Revisa tu aplicación autenticadora e intenta de nuevo."
        }

        (Lang::En, "auth.2fa_back") => "Back to Login",
        (Lang::Pt, "auth.2fa_back") => "Voltar ao Login",
        (Lang::Es, "auth.2fa_back") => "Volver al Login",

        (Lang::En, "cfg.2fa_title") => "Two-Factor Authentication (2FA — Optional, 100% Offline)",
        (Lang::Pt, "cfg.2fa_title") => "Autenticação em 2 Etapas (2FA — Opcional, 100% Offline)",
        (Lang::Es, "cfg.2fa_title") => "Autenticación en 2 Pasos (2FA — Opcional, 100% Offline)",

        (Lang::En, "cfg.2fa_desc") => {
            "Optional extra security for your signed-in account (disabled by default). Works 100% offline with Google Authenticator, Aegis, or Authy."
        }
        (Lang::Pt, "cfg.2fa_desc") => {
            "Segurança extra opcional para sua conta logada (desativada por padrão). Funciona 100% offline com Google Authenticator, Aegis ou Authy."
        }
        (Lang::Es, "cfg.2fa_desc") => {
            "Seguridad adicional opcional para tu cuenta iniciada (desactivada por defecto). Funciona 100% sin conexión con Google Authenticator, Aegis o Authy."
        }

        (Lang::En, "cfg.2fa_enabled") => "Enabled (Google Authenticator)",
        (Lang::Pt, "cfg.2fa_enabled") => "Ativo (Google Authenticator)",
        (Lang::Es, "cfg.2fa_enabled") => "Activo (Google Authenticator)",

        (Lang::En, "cfg.2fa_disabled") => "Disabled (default)",
        (Lang::Pt, "cfg.2fa_disabled") => "Desativado (padrão)",
        (Lang::Es, "cfg.2fa_disabled") => "Desactivado (predeterminado)",

        (Lang::En, "cfg.2fa_setup_btn") => "Set Up 2FA (QR Code)",
        (Lang::Pt, "cfg.2fa_setup_btn") => "Configurar 2FA (QR Code)",
        (Lang::Es, "cfg.2fa_setup_btn") => "Configurar 2FA (Código QR)",

        (Lang::En, "cfg.2fa_manual_key") => "Manual setup key (Base32)",
        (Lang::Pt, "cfg.2fa_manual_key") => "Chave manual (Base32)",
        (Lang::Es, "cfg.2fa_manual_key") => "Clave manual (Base32)",

        (Lang::En, "cfg.2fa_confirm_btn") => "Verify & Enable 2FA",
        (Lang::Pt, "cfg.2fa_confirm_btn") => "Verificar e Ativar 2FA",
        (Lang::Es, "cfg.2fa_confirm_btn") => "Verificar y Activar 2FA",

        (Lang::En, "cfg.2fa_disable_btn") => "Disable 2FA",
        (Lang::Pt, "cfg.2fa_disable_btn") => "Desativar 2FA",
        (Lang::Es, "cfg.2fa_disable_btn") => "Desactivar 2FA",

        (Lang::En, "cfg.2fa_disable_hint") => "Enter your password or 6-digit code to disable 2FA",
        (Lang::Pt, "cfg.2fa_disable_hint") => {
            "Digite sua senha ou código de 6 dígitos para desativar"
        }
        (Lang::Es, "cfg.2fa_disable_hint") => {
            "Ingresa tu contraseña o código de 6 dígitos para desactivar"
        }

        // Desktop interface of design/v2.
        (Lang::En, "ui.nav.download") => "Download",
        (Lang::Pt, "ui.nav.download") => "Baixar",
        (Lang::Es, "ui.nav.download") => "Descargar",

        (Lang::En, "ui.nav.assistants") => "Agents",
        (Lang::Pt, "ui.nav.assistants") => "Agentes",
        (Lang::Es, "ui.nav.assistants") => "Agentes",

        (Lang::En, "ui.sub.download") => "Paste the link. DoClip recognises the site.",
        (Lang::Pt, "ui.sub.download") => "Cole o link. O DoClip reconhece o site.",
        (Lang::Es, "ui.sub.download") => "Pega el enlace. DoClip reconoce el sitio.",

        (Lang::En, "ui.sidebar.collapse") => "Collapse the side bar",
        (Lang::Pt, "ui.sidebar.collapse") => "Recolher a barra lateral",
        (Lang::Es, "ui.sidebar.collapse") => "Contraer la barra lateral",

        (Lang::En, "ui.sidebar.expand") => "Expand the side bar",
        (Lang::Pt, "ui.sidebar.expand") => "Abrir a barra lateral",
        (Lang::Es, "ui.sidebar.expand") => "Expandir la barra lateral",

        (Lang::En, "ui.download") => "Download",
        (Lang::Pt, "ui.download") => "Baixar",
        (Lang::Es, "ui.download") => "Descargar",

        (Lang::En, "ui.send_file") => "Send file",
        (Lang::Pt, "ui.send_file") => "Enviar arquivo",
        (Lang::Es, "ui.send_file") => "Enviar archivo",

        (Lang::En, "ui.more") => "More actions",
        (Lang::Pt, "ui.more") => "Mais ações",
        (Lang::Es, "ui.more") => "Más acciones",

        (Lang::En, "ui.link.hint") => "Paste a link from 31+ sites or any public video page",
        (Lang::Pt, "ui.link.hint") => "Cole um link de 31+ sites ou qualquer página de vídeo",
        (Lang::Es, "ui.link.hint") => "Pega un enlace de 31+ sitios o cualquier página de video",

        (Lang::En, "ui.link.unknown") => {
            "Paste a valid public video, audio, or stream link starting with https://."
        }
        (Lang::Pt, "ui.link.unknown") => {
            "Cole um link público válido de vídeo, áudio ou stream começando com https://."
        }
        (Lang::Es, "ui.link.unknown") => {
            "Pega un enlace público válido de video, audio o stream que empiece por https://."
        }

        (Lang::En, "ui.lib.all") => "All",
        (Lang::Pt, "ui.lib.all") => "Todas",
        (Lang::Es, "ui.lib.all") => "Todas",

        (Lang::En, "ui.lib.categories") => "Categories",
        (Lang::Pt, "ui.lib.categories") => "Categorias",
        (Lang::Es, "ui.lib.categories") => "Categorías",

        (Lang::En, "ui.lib.new_playlist") => "New playlist",
        (Lang::Pt, "ui.lib.new_playlist") => "Nova playlist",
        (Lang::Es, "ui.lib.new_playlist") => "Nueva lista",

        (Lang::En, "ui.lib.new_artist") => "New artist / folder",
        (Lang::Pt, "ui.lib.new_artist") => "Novo artista / pasta",
        (Lang::Es, "ui.lib.new_artist") => "Nuevo artista / carpeta",

        (Lang::En, "ui.lib.new_playlist_in") => "New playlist inside",
        (Lang::Pt, "ui.lib.new_playlist_in") => "Nova playlist dentro",
        (Lang::Es, "ui.lib.new_playlist_in") => "Nueva playlist dentro",

        (Lang::En, "ui.lib.export_zip") => "Download as .zip",
        (Lang::Pt, "ui.lib.export_zip") => "Baixar em .zip",
        (Lang::Es, "ui.lib.export_zip") => "Descargar en .zip",

        (Lang::En, "ui.lib.export_rar") => "Download as .rar",
        (Lang::Pt, "ui.lib.export_rar") => "Baixar em .rar",
        (Lang::Es, "ui.lib.export_rar") => "Descargar en .rar",

        (Lang::En, "ui.lib.exported_archive") => "Archive saved: {path}",
        (Lang::Pt, "ui.lib.exported_archive") => "Arquivo salvo: {path}",
        (Lang::Es, "ui.lib.exported_archive") => "Archivo guardado: {path}",

        (Lang::En, "ui.lib.playlists_one") => "{n} playlist",
        (Lang::Pt, "ui.lib.playlists_one") => "{n} playlist",
        (Lang::Es, "ui.lib.playlists_one") => "{n} playlist",

        (Lang::En, "ui.lib.playlists_many") => "{n} playlists",
        (Lang::Pt, "ui.lib.playlists_many") => "{n} playlists",
        (Lang::Es, "ui.lib.playlists_many") => "{n} playlists",

        (Lang::En, "ui.lib.expand_folder") => "Show playlists",
        (Lang::Pt, "ui.lib.expand_folder") => "Mostrar playlists",
        (Lang::Es, "ui.lib.expand_folder") => "Mostrar playlists",

        (Lang::En, "ui.lib.collapse_folder") => "Hide playlists",
        (Lang::Pt, "ui.lib.collapse_folder") => "Ocultar playlists",
        (Lang::Es, "ui.lib.collapse_folder") => "Ocultar playlists",

        (Lang::En, "ui.lib.new_category") => "New category",
        (Lang::Pt, "ui.lib.new_category") => "Nova categoria",
        (Lang::Es, "ui.lib.new_category") => "Nueva categoría",

        (Lang::En, "ui.lib.playlist_actions") => "Playlist actions",
        (Lang::Pt, "ui.lib.playlist_actions") => "Ações da playlist",
        (Lang::Es, "ui.lib.playlist_actions") => "Acciones de la lista",

        (Lang::En, "ui.lib.edit_playlist") => "Edit playlist",
        (Lang::Pt, "ui.lib.edit_playlist") => "Editar playlist",
        (Lang::Es, "ui.lib.edit_playlist") => "Editar lista",

        (Lang::En, "ui.lib.change_cover") => "Change cover",
        (Lang::Pt, "ui.lib.change_cover") => "Trocar capa",
        (Lang::Es, "ui.lib.change_cover") => "Cambiar portada",

        (Lang::En, "ui.lib.remove_cover") => "Remove cover",
        (Lang::Pt, "ui.lib.remove_cover") => "Remover capa",
        (Lang::Es, "ui.lib.remove_cover") => "Quitar portada",

        (Lang::En, "ui.lib.scan_folder") => "Import files added to the folder",
        (Lang::Pt, "ui.lib.scan_folder") => "Importar arquivos colocados na pasta",
        (Lang::Es, "ui.lib.scan_folder") => "Importar archivos añadidos a la carpeta",

        (Lang::En, "ui.lib.copy_folder_path") => "Copy folder path",
        (Lang::Pt, "ui.lib.copy_folder_path") => "Copiar caminho da pasta",
        (Lang::Es, "ui.lib.copy_folder_path") => "Copiar ruta de la carpeta",

        (Lang::En, "ui.lib.delete_playlist") => "Delete playlist",
        (Lang::Pt, "ui.lib.delete_playlist") => "Apagar playlist",
        (Lang::Es, "ui.lib.delete_playlist") => "Eliminar lista",

        (Lang::En, "ui.lib.manage_category") => "Rename or delete category",
        (Lang::Pt, "ui.lib.manage_category") => "Renomear ou apagar categoria",
        (Lang::Es, "ui.lib.manage_category") => "Renombrar o eliminar categoría",

        (Lang::En, "ui.lib.clips_one") => "{n} clip",
        (Lang::Pt, "ui.lib.clips_one") => "{n} clipe",
        (Lang::Es, "ui.lib.clips_one") => "{n} clip",

        (Lang::En, "ui.lib.clips_many") => "{n} clips",
        (Lang::Pt, "ui.lib.clips_many") => "{n} clipes",
        (Lang::Es, "ui.lib.clips_many") => "{n} clips",

        (Lang::En, "ui.lib.videos_one") => "{n} video",
        (Lang::Pt, "ui.lib.videos_one") => "{n} vídeo",
        (Lang::Es, "ui.lib.videos_one") => "{n} video",

        (Lang::En, "ui.lib.videos_many") => "{n} videos",
        (Lang::Pt, "ui.lib.videos_many") => "{n} vídeos",
        (Lang::Es, "ui.lib.videos_many") => "{n} videos",

        (Lang::En, "ui.lib.audios_one") => "{n} audio",
        (Lang::Pt, "ui.lib.audios_one") => "{n} áudio",
        (Lang::Es, "ui.lib.audios_one") => "{n} audio",

        (Lang::En, "ui.lib.audios_many") => "{n} audios",
        (Lang::Pt, "ui.lib.audios_many") => "{n} áudios",
        (Lang::Es, "ui.lib.audios_many") => "{n} audios",

        (Lang::En, "ui.lib.free_one") => "Free up space on {n} clip",
        (Lang::Pt, "ui.lib.free_one") => "Libere espaço em {n} clipe",
        (Lang::Es, "ui.lib.free_one") => "Libera espacio en {n} clip",

        (Lang::En, "ui.lib.free_many") => "Free up space on {n} clips",
        (Lang::Pt, "ui.lib.free_many") => "Libere espaço em {n} clipes",
        (Lang::Es, "ui.lib.free_many") => "Libera espacio en {n} clips",

        (Lang::En, "ui.lib.all_compressed") => "Every clip here is compressed",
        (Lang::Pt, "ui.lib.all_compressed") => "Todos os clipes daqui estão comprimidos",
        (Lang::Es, "ui.lib.all_compressed") => "Todos los clips de aquí están comprimidos",

        (Lang::En, "ui.lib.compress") => "Compress",
        (Lang::Pt, "ui.lib.compress") => "Comprimir",
        (Lang::Es, "ui.lib.compress") => "Comprimir",

        (Lang::En, "ui.lib.compressing") => "Compressing…",
        (Lang::Pt, "ui.lib.compressing") => "Comprimindo…",
        (Lang::Es, "ui.lib.compressing") => "Comprimiendo…",

        (Lang::En, "ui.lib.play") => "Play",
        (Lang::Pt, "ui.lib.play") => "Tocar",
        (Lang::Es, "ui.lib.play") => "Reproducir",

        (Lang::En, "ui.lib.pause") => "Pause",
        (Lang::Pt, "ui.lib.pause") => "Pausar",
        (Lang::Es, "ui.lib.pause") => "Pausar",

        (Lang::En, "ui.lib.search") => "Search by name",
        (Lang::Pt, "ui.lib.search") => "Buscar por nome",
        (Lang::Es, "ui.lib.search") => "Buscar por nombre",

        (Lang::En, "ui.lib.tab_all") => "All",
        (Lang::Pt, "ui.lib.tab_all") => "Tudo",
        (Lang::Es, "ui.lib.tab_all") => "Todo",

        (Lang::En, "ui.lib.tab_videos") => "Videos",
        (Lang::Pt, "ui.lib.tab_videos") => "Vídeos",
        (Lang::Es, "ui.lib.tab_videos") => "Videos",

        (Lang::En, "ui.lib.tab_audios") => "Audios",
        (Lang::Pt, "ui.lib.tab_audios") => "Áudios",
        (Lang::Es, "ui.lib.tab_audios") => "Audios",

        (Lang::En, "ui.lib.category_filter") => "Category: {name}",
        (Lang::Pt, "ui.lib.category_filter") => "Categoria: {name}",
        (Lang::Es, "ui.lib.category_filter") => "Categoría: {name}",

        (Lang::En, "ui.lib.clear_filter") => "Clear this filter",
        (Lang::Pt, "ui.lib.clear_filter") => "Tirar este filtro",
        (Lang::Es, "ui.lib.clear_filter") => "Quitar este filtro",

        (Lang::En, "ui.lib.empty") => "No clips yet",
        (Lang::Pt, "ui.lib.empty") => "Ainda não há clipes",
        (Lang::Es, "ui.lib.empty") => "Todavía no hay clips",

        (Lang::En, "ui.lib.empty_hint") => "Paste a link above or send a file.",
        (Lang::Pt, "ui.lib.empty_hint") => "Cole um link acima ou envie um arquivo.",
        (Lang::Es, "ui.lib.empty_hint") => "Pega un enlace arriba o envía un archivo.",

        (Lang::En, "ui.lib.empty_playlist") => "This playlist is empty",
        (Lang::Pt, "ui.lib.empty_playlist") => "Esta playlist está vazia",
        (Lang::Es, "ui.lib.empty_playlist") => "Esta lista está vacía",

        (Lang::En, "ui.lib.no_match") => "Nothing matches your search",
        (Lang::Pt, "ui.lib.no_match") => "Nada corresponde à sua busca",
        (Lang::Es, "ui.lib.no_match") => "Nada coincide con tu búsqueda",

        (Lang::En, "ui.lib.no_clip") => "Choose a clip to see it here",
        (Lang::Pt, "ui.lib.no_clip") => "Escolha um clipe para ver aqui",
        (Lang::Es, "ui.lib.no_clip") => "Elige un clip para verlo aquí",

        (Lang::En, "ui.col.name") => "Name",
        (Lang::Pt, "ui.col.name") => "Nome",
        (Lang::Es, "ui.col.name") => "Nombre",

        (Lang::En, "ui.col.source") => "Source",
        (Lang::Pt, "ui.col.source") => "Origem",
        (Lang::Es, "ui.col.source") => "Origen",

        (Lang::En, "ui.col.category") => "Category",
        (Lang::Pt, "ui.col.category") => "Categoria",
        (Lang::Es, "ui.col.category") => "Categoría",

        (Lang::En, "ui.col.duration") => "Length",
        (Lang::Pt, "ui.col.duration") => "Duração",
        (Lang::Es, "ui.col.duration") => "Duración",

        (Lang::En, "ui.col.size") => "Size",
        (Lang::Pt, "ui.col.size") => "Tamanho",
        (Lang::Es, "ui.col.size") => "Tamaño",

        (Lang::En, "ui.col.quality") => "Quality",
        (Lang::Pt, "ui.col.quality") => "Qualidade",
        (Lang::Es, "ui.col.quality") => "Calidad",

        (Lang::En, "ui.source.upload") => "File",
        (Lang::Pt, "ui.source.upload") => "Arquivo",
        (Lang::Es, "ui.source.upload") => "Archivo",

        (Lang::En, "ui.source.cut") => "Cut",
        (Lang::Pt, "ui.source.cut") => "Corte",
        (Lang::Es, "ui.source.cut") => "Corte",

        (Lang::En, "ui.source.split") => "60 s",
        (Lang::Pt, "ui.source.split") => "60 s",
        (Lang::Es, "ui.source.split") => "60 s",

        (Lang::En, "ui.source.audio") => "Audio",
        (Lang::Pt, "ui.source.audio") => "Áudio",
        (Lang::Es, "ui.source.audio") => "Audio",

        (Lang::En, "ui.clip.actions") => "Clip actions",
        (Lang::Pt, "ui.clip.actions") => "Ações do clipe",
        (Lang::Es, "ui.clip.actions") => "Acciones del clip",

        (Lang::En, "ui.clip.rename") => "Rename or move",
        (Lang::Pt, "ui.clip.rename") => "Renomear ou mover",
        (Lang::Es, "ui.clip.rename") => "Renombrar o mover",

        (Lang::En, "ui.clip.edit") => "Edit",
        (Lang::Pt, "ui.clip.edit") => "Editar",
        (Lang::Es, "ui.clip.edit") => "Editar",

        (Lang::En, "ui.clip.edit_video") => "Edit video",
        (Lang::Pt, "ui.clip.edit_video") => "Editar vídeo",
        (Lang::Es, "ui.clip.edit_video") => "Editar video",

        (Lang::En, "ui.clip.split") => "Cut into 60 s",
        (Lang::Pt, "ui.clip.split") => "Cortar em 60 s",
        (Lang::Es, "ui.clip.split") => "Cortar en 60 s",

        (Lang::En, "ui.clip.save_mp3") => "Save MP3",
        (Lang::Pt, "ui.clip.save_mp3") => "Salvar MP3",
        (Lang::Es, "ui.clip.save_mp3") => "Guardar MP3",

        (Lang::En, "ui.clip.saving_mp3") => "Saving MP3…",
        (Lang::Pt, "ui.clip.saving_mp3") => "Salvando MP3…",
        (Lang::Es, "ui.clip.saving_mp3") => "Guardando MP3…",

        (Lang::En, "ui.clip.open_folder") => "Open folder",
        (Lang::Pt, "ui.clip.open_folder") => "Abrir pasta",
        (Lang::Es, "ui.clip.open_folder") => "Abrir carpeta",

        (Lang::En, "ui.clip.copy_path") => "Copy file path",
        (Lang::Pt, "ui.clip.copy_path") => "Copiar caminho do arquivo",
        (Lang::Es, "ui.clip.copy_path") => "Copiar ruta del archivo",

        (Lang::En, "ui.clip.copy_link") => "Copy link",
        (Lang::Pt, "ui.clip.copy_link") => "Copiar link",
        (Lang::Es, "ui.clip.copy_link") => "Copiar enlace",

        (Lang::En, "ui.clip.path_copied") => "Path copied.",
        (Lang::Pt, "ui.clip.path_copied") => "Caminho copiado.",
        (Lang::Es, "ui.clip.path_copied") => "Ruta copiada.",

        (Lang::En, "ui.clip.link_copied") => "Link copied.",
        (Lang::Pt, "ui.clip.link_copied") => "Link copiado.",
        (Lang::Es, "ui.clip.link_copied") => "Enlace copiado.",

        (Lang::En, "ui.clip.delete") => "Delete clip",
        (Lang::Pt, "ui.clip.delete") => "Apagar clipe",
        (Lang::Es, "ui.clip.delete") => "Eliminar clip",

        (Lang::En, "ui.clip.added") => "added {date}",
        (Lang::Pt, "ui.clip.added") => "adicionado em {date}",
        (Lang::Es, "ui.clip.added") => "añadido el {date}",

        (Lang::En, "ui.clip.playlist") => "Playlist",
        (Lang::Pt, "ui.clip.playlist") => "Playlist",
        (Lang::Es, "ui.clip.playlist") => "Lista",

        (Lang::En, "ui.clip.file") => "File",
        (Lang::Pt, "ui.clip.file") => "Arquivo",
        (Lang::Es, "ui.clip.file") => "Archivo",

        (Lang::En, "ui.clip.move_playlist") => "Move to another playlist",
        (Lang::Pt, "ui.clip.move_playlist") => "Mover para outra playlist",
        (Lang::Es, "ui.clip.move_playlist") => "Mover a otra lista",

        (Lang::En, "ui.clip.change_category") => "Change category",
        (Lang::Pt, "ui.clip.change_category") => "Trocar categoria",
        (Lang::Es, "ui.clip.change_category") => "Cambiar categoría",

        (Lang::En, "ui.clip.moved") => "Clip moved.",
        (Lang::Pt, "ui.clip.moved") => "Clipe movido.",
        (Lang::Es, "ui.clip.moved") => "Clip movido.",

        (Lang::En, "ui.clip.compressed") => "Compressed",
        (Lang::Pt, "ui.clip.compressed") => "Comprimido",
        (Lang::Es, "ui.clip.compressed") => "Comprimido",

        (Lang::En, "ui.player.previous") => "Previous clip",
        (Lang::Pt, "ui.player.previous") => "Clipe anterior",
        (Lang::Es, "ui.player.previous") => "Clip anterior",

        (Lang::En, "ui.player.next") => "Next clip",
        (Lang::Pt, "ui.player.next") => "Próximo clipe",
        (Lang::Es, "ui.player.next") => "Clip siguiente",

        (Lang::En, "ui.player.restart") => "Start again",
        (Lang::Pt, "ui.player.restart") => "Voltar ao início",
        (Lang::Es, "ui.player.restart") => "Volver al inicio",

        (Lang::En, "ui.player.speed") => "Playback speed",
        (Lang::Pt, "ui.player.speed") => "Velocidade",
        (Lang::Es, "ui.player.speed") => "Velocidad",

        (Lang::En, "ui.player.external") => "Open in another player",
        (Lang::Pt, "ui.player.external") => "Abrir em outro player",
        (Lang::Es, "ui.player.external") => "Abrir en otro reproductor",

        (Lang::En, "ui.pick.cover") => "Choose a cover (square, 512×512 is best)",
        (Lang::Pt, "ui.pick.cover") => "Escolha a capa (quadrada, de preferência 512×512)",
        (Lang::Es, "ui.pick.cover") => "Elige la portada (cuadrada, mejor 512×512)",

        (Lang::En, "ui.pick.media") => "Choose a video or audio file (up to 3 hours)",
        (Lang::Pt, "ui.pick.media") => "Escolha um vídeo ou áudio (até 3 horas)",
        (Lang::Es, "ui.pick.media") => "Elige un video o audio (hasta 3 horas)",

        (Lang::En, "ui.toast.cover_saved") => "Cover updated.",
        (Lang::Pt, "ui.toast.cover_saved") => "Capa atualizada.",
        (Lang::Es, "ui.toast.cover_saved") => "Portada actualizada.",

        (Lang::En, "ui.toast.cover_removed") => "Cover removed.",
        (Lang::Pt, "ui.toast.cover_removed") => "Capa removida.",
        (Lang::Es, "ui.toast.cover_removed") => "Portada eliminada.",

        (Lang::En, "ui.toast.upload_running") => "A file is already being sent.",
        (Lang::Pt, "ui.toast.upload_running") => "Já há um arquivo sendo enviado.",
        (Lang::Es, "ui.toast.upload_running") => "Ya se está enviando un archivo.",

        (Lang::En, "ui.toast.uploading") => "Sending and compressing in the background…",
        (Lang::Pt, "ui.toast.uploading") => "Enviando e comprimindo em segundo plano…",
        (Lang::Es, "ui.toast.uploading") => "Enviando y comprimiendo en segundo plano…",

        (Lang::En, "ui.toast.uploaded") => "{name} saved in {playlist} ({size}).",
        (Lang::Pt, "ui.toast.uploaded") => "{name} salvo em {playlist} ({size}).",
        (Lang::Es, "ui.toast.uploaded") => "{name} guardado en {playlist} ({size}).",

        (Lang::En, "ui.toast.compress_running") => "Compression is already running.",
        (Lang::Pt, "ui.toast.compress_running") => "A compressão já está em andamento.",
        (Lang::Es, "ui.toast.compress_running") => "La compresión ya está en curso.",

        (Lang::En, "ui.toast.compress_one") => "Compressing {n} clip…",
        (Lang::Pt, "ui.toast.compress_one") => "Comprimindo {n} clipe…",
        (Lang::Es, "ui.toast.compress_one") => "Comprimiendo {n} clip…",

        (Lang::En, "ui.toast.compress_many") => "Compressing {n} clips…",
        (Lang::Pt, "ui.toast.compress_many") => "Comprimindo {n} clipes…",
        (Lang::Es, "ui.toast.compress_many") => "Comprimiendo {n} clips…",

        (Lang::En, "ui.toast.compressed") => "Compressed: {n}. Space saved: {size}.",
        (Lang::Pt, "ui.toast.compressed") => "Comprimidos: {n}. Espaço liberado: {size}.",
        (Lang::Es, "ui.toast.compressed") => "Comprimidos: {n}. Espacio liberado: {size}.",

        (Lang::En, "ui.sub.edit") => {
            "Choose the part, adjust the framing and save a new clip. The original does not change."
        }
        (Lang::Pt, "ui.sub.edit") => {
            "Escolha o trecho, ajuste o enquadramento e salve um clipe novo. O original não muda."
        }
        (Lang::Es, "ui.sub.edit") => {
            "Elige el fragmento, ajusta el encuadre y guarda un clip nuevo. El original no cambia."
        }

        (Lang::En, "ui.sub.split") => {
            "Split a long video into 1-minute parts for Reels, Shorts and TikTok"
        }
        (Lang::Pt, "ui.sub.split") => {
            "Divida um vídeo longo em partes de 1 minuto para Reels, Shorts e TikTok"
        }
        (Lang::Es, "ui.sub.split") => {
            "Divide un video largo en partes de 1 minuto para Reels, Shorts y TikTok"
        }

        (Lang::En, "ui.sub.history") => "Everything you downloaded, cut and organised.",
        (Lang::Pt, "ui.sub.history") => "Tudo que você baixou, cortou e organizou.",
        (Lang::Es, "ui.sub.history") => "Todo lo que descargaste, cortaste y organizaste.",

        (Lang::En, "ui.dl.clear") => "Clear",
        (Lang::Pt, "ui.dl.clear") => "Limpar",
        (Lang::Es, "ui.dl.clear") => "Limpiar",

        (Lang::En, "ui.dl.also") => {
            "Also works with {sites}, +26 more sites and any video page (up to 3 hours)"
        }
        (Lang::Pt, "ui.dl.also") => {
            "Também funciona com {sites}, +26 sites e qualquer página com vídeo (até 3 horas)"
        }
        (Lang::Es, "ui.dl.also") => {
            "También funciona con {sites}, +26 sitios y cualquier página con video (hasta 3 horas)"
        }

        (Lang::En, "ui.dl.works") => {
            "Works with {sites}, +26 more sites and any video page (up to 3 hours)"
        }
        (Lang::Pt, "ui.dl.works") => {
            "Funciona com {sites}, +26 sites e qualquer página com vídeo (até 3 horas)"
        }
        (Lang::Es, "ui.dl.works") => {
            "Funciona con {sites}, +26 sitios y cualquier página con video (hasta 3 horas)"
        }

        (Lang::En, "ui.dl.unknown") => "Link not recognised",
        (Lang::Pt, "ui.dl.unknown") => "Link não reconhecido",
        (Lang::Es, "ui.dl.unknown") => "Enlace no reconocido",

        (Lang::En, "ui.dl.reading") => "Reading the link…",
        (Lang::Pt, "ui.dl.reading") => "Lendo o link…",
        (Lang::Es, "ui.dl.reading") => "Leyendo el enlace…",

        (Lang::En, "ui.dl.retry") => "Try again",
        (Lang::Pt, "ui.dl.retry") => "Tentar de novo",
        (Lang::Es, "ui.dl.retry") => "Reintentar",

        (Lang::En, "ui.dl.video") => "MP4 video",
        (Lang::Pt, "ui.dl.video") => "Vídeo MP4",
        (Lang::Es, "ui.dl.video") => "Video MP4",

        (Lang::En, "ui.dl.audio") => "MP3 audio",
        (Lang::Pt, "ui.dl.audio") => "Áudio MP3",
        (Lang::Es, "ui.dl.audio") => "Audio MP3",

        (Lang::En, "ui.dl.download_video") => "Download video",
        (Lang::Pt, "ui.dl.download_video") => "Baixar vídeo",
        (Lang::Es, "ui.dl.download_video") => "Descargar video",

        (Lang::En, "ui.dl.download_audio") => "Download audio",
        (Lang::Pt, "ui.dl.download_audio") => "Baixar áudio",
        (Lang::Es, "ui.dl.download_audio") => "Descargar audio",

        (Lang::En, "ui.dl.goes_to") => "Goes to {path}",
        (Lang::Pt, "ui.dl.goes_to") => "Vai para {path}",
        (Lang::Es, "ui.dl.goes_to") => "Va a {path}",

        (Lang::En, "ui.dl.progress") => "Downloading {percent}%",
        (Lang::Pt, "ui.dl.progress") => "Baixando {percent}%",
        (Lang::Es, "ui.dl.progress") => "Descargando {percent}%",

        (Lang::En, "ui.dl.empty") => "The video and its form show up here when you paste a link",
        (Lang::Pt, "ui.dl.empty") => {
            "O vídeo e o formulário aparecem aqui quando você colar um link"
        }
        (Lang::Es, "ui.dl.empty") => "El video y el formulario aparecen aquí al pegar un enlace",

        (Lang::En, "ui.dl.none_recent") => "Nothing downloaded yet.",
        (Lang::Pt, "ui.dl.none_recent") => "Nada baixado ainda.",
        (Lang::Es, "ui.dl.none_recent") => "Todavía no hay descargas.",

        (Lang::En, "ui.dl.play") => "Play {name}",
        (Lang::Pt, "ui.dl.play") => "Tocar {name}",
        (Lang::Es, "ui.dl.play") => "Reproducir {name}",

        (Lang::En, "ui.dl.no_playlists") => "Create a playlist in the library before downloading.",
        (Lang::Pt, "ui.dl.no_playlists") => "Crie uma playlist na biblioteca antes de baixar.",
        (Lang::Es, "ui.dl.no_playlists") => {
            "Crea una playlist en la biblioteca antes de descargar."
        }

        (Lang::En, "ui.dl.show_in_library") => "Show in the library",
        (Lang::Pt, "ui.dl.show_in_library") => "Ver na biblioteca",
        (Lang::Es, "ui.dl.show_in_library") => "Ver en la biblioteca",

        (Lang::En, "ui.form.name") => "Name",
        (Lang::Pt, "ui.form.name") => "Nome",
        (Lang::Es, "ui.form.name") => "Nombre",

        (Lang::En, "ui.form.name_hint") => {
            "4 to 128 characters. The file on your computer gets the same name."
        }
        (Lang::Pt, "ui.form.name_hint") => {
            "De 4 a 128 caracteres. O arquivo no computador recebe o mesmo nome."
        }
        (Lang::Es, "ui.form.name_hint") => {
            "De 4 a 128 caracteres. El archivo del ordenador recibe el mismo nombre."
        }

        (Lang::En, "ui.form.category") => "Category",
        (Lang::Pt, "ui.form.category") => "Categoria",
        (Lang::Es, "ui.form.category") => "Categoría",

        (Lang::En, "ui.form.no_category") => "No category",
        (Lang::Pt, "ui.form.no_category") => "Sem categoria",
        (Lang::Es, "ui.form.no_category") => "Sin categoría",

        (Lang::En, "ui.cookies.help") => {
            "Public links work without cookies. Only pick a browser or a cookies.txt file if a private or restricted post asks for an account; DoClip tries without cookies first."
        }
        (Lang::Pt, "ui.cookies.help") => {
            "Links públicos funcionam sem cookies. Escolha um navegador ou arquivo cookies.txt apenas se um post privado ou restrito pedir conta; o DoClip tenta sem cookies primeiro."
        }
        (Lang::Es, "ui.cookies.help") => {
            "Los enlaces públicos funcionan sin cookies. Elige un navegador o archivo cookies.txt solo si una publicación privada o restringida pide cuenta; DoClip intenta sin cookies primero."
        }

        (Lang::En, "ui.cookies.none") => "None",
        (Lang::Pt, "ui.cookies.none") => "Nenhum",
        (Lang::Es, "ui.cookies.none") => "Ninguno",

        (Lang::En, "ui.picker.recent") => "Recent",
        (Lang::Pt, "ui.picker.recent") => "Recentes",
        (Lang::Es, "ui.picker.recent") => "Recientes",

        (Lang::En, "ui.picker.only_long") => "Only videos longer than 1 minute",
        (Lang::Pt, "ui.picker.only_long") => "Só vídeos com mais de 1 minuto",
        (Lang::Es, "ui.picker.only_long") => "Solo videos de más de 1 minuto",

        (Lang::En, "ui.picker.empty") => "No video found.",
        (Lang::Pt, "ui.picker.empty") => "Nenhum vídeo encontrado.",
        (Lang::Es, "ui.picker.empty") => "No se encontró ningún video.",

        (Lang::En, "ui.picker.local") => "Local file",
        (Lang::Pt, "ui.picker.local") => "Arquivo local",
        (Lang::Es, "ui.picker.local") => "Archivo local",

        (Lang::En, "ui.studio.change") => "Change video",
        (Lang::Pt, "ui.studio.change") => "Trocar vídeo",
        (Lang::Es, "ui.studio.change") => "Cambiar video",

        (Lang::En, "ui.studio.actions") => "More actions",
        (Lang::Pt, "ui.studio.actions") => "Mais ações",
        (Lang::Es, "ui.studio.actions") => "Más acciones",

        (Lang::En, "ui.edit.new_clip") => "New clip",
        (Lang::Pt, "ui.edit.new_clip") => "Novo clipe",
        (Lang::Es, "ui.edit.new_clip") => "Nuevo clip",

        (Lang::En, "ui.edit.framing") => "Framing",
        (Lang::Pt, "ui.edit.framing") => "Enquadramento",
        (Lang::Es, "ui.edit.framing") => "Encuadre",

        (Lang::En, "ui.edit.start") => "Start",
        (Lang::Pt, "ui.edit.start") => "Início",
        (Lang::Es, "ui.edit.start") => "Inicio",

        (Lang::En, "ui.edit.end") => "End",
        (Lang::Pt, "ui.edit.end") => "Fim",
        (Lang::Es, "ui.edit.end") => "Fin",

        (Lang::En, "ui.edit.mark_start") => "Start here",
        (Lang::Pt, "ui.edit.mark_start") => "Começar aqui",
        (Lang::Es, "ui.edit.mark_start") => "Empezar aquí",

        (Lang::En, "ui.edit.mark_end") => "End here",
        (Lang::Pt, "ui.edit.mark_end") => "Terminar aqui",
        (Lang::Es, "ui.edit.mark_end") => "Terminar aquí",

        (Lang::En, "ui.edit.drag_hint") => "Drag the handles to mark the part",
        (Lang::Pt, "ui.edit.drag_hint") => "Arraste as alças para marcar o trecho",
        (Lang::Es, "ui.edit.drag_hint") => "Arrastra los tiradores para marcar el fragmento",

        (Lang::En, "ui.edit.part") => "Part: {t}",
        (Lang::Pt, "ui.edit.part") => "Trecho: {t}",
        (Lang::Es, "ui.edit.part") => "Fragmento: {t}",

        (Lang::En, "ui.edit.preview_cut") => "Watch only the part",
        (Lang::Pt, "ui.edit.preview_cut") => "Ver só o trecho",
        (Lang::Es, "ui.edit.preview_cut") => "Ver solo el fragmento",

        (Lang::En, "ui.edit.pause_preview") => "Pause preview",
        (Lang::Pt, "ui.edit.pause_preview") => "Pausar pré-visualização",
        (Lang::Es, "ui.edit.pause_preview") => "Pausar previsualización",

        (Lang::En, "ui.edit.save") => "Save clip of {t}",
        (Lang::Pt, "ui.edit.save") => "Salvar clipe de {t}",
        (Lang::Es, "ui.edit.save") => "Guardar clip de {t}",

        (Lang::En, "ui.edit.save_clip") => "Save clip",
        (Lang::Pt, "ui.edit.save_clip") => "Salvar clipe",
        (Lang::Es, "ui.edit.save_clip") => "Guardar clip",

        (Lang::En, "ui.edit.saving") => "Saving…",
        (Lang::Pt, "ui.edit.saving") => "Salvando…",
        (Lang::Es, "ui.edit.saving") => "Guardando…",

        (Lang::En, "ui.edit.saved") => "Saved: {name}",
        (Lang::Pt, "ui.edit.saved") => "Salvo: {name}",
        (Lang::Es, "ui.edit.saved") => "Guardado: {name}",

        (Lang::En, "ui.split.marked") => "{n} of {total} selected",
        (Lang::Pt, "ui.split.marked") => "{n} de {total} marcadas",
        (Lang::Es, "ui.split.marked") => "{n} de {total} marcadas",

        (Lang::En, "ui.split.none") => "Uncheck all",
        (Lang::Pt, "ui.split.none") => "Desmarcar todas",
        (Lang::Es, "ui.split.none") => "Desmarcar todas",

        (Lang::En, "ui.split.all") => "Check all",
        (Lang::Pt, "ui.split.all") => "Marcar todas",
        (Lang::Es, "ui.split.all") => "Marcar todas",

        (Lang::En, "ui.split.part") => "Part {n}",
        (Lang::Pt, "ui.split.part") => "Parte {n}",
        (Lang::Es, "ui.split.part") => "Parte {n}",

        (Lang::En, "ui.split.gives") => "makes {n} parts",
        (Lang::Pt, "ui.split.gives") => "dá {n} partes",
        (Lang::Es, "ui.split.gives") => "da {n} partes",

        (Lang::En, "ui.split.new_clips") => "New clips",
        (Lang::Pt, "ui.split.new_clips") => "Novos clipes",
        (Lang::Es, "ui.split.new_clips") => "Nuevos clips",

        (Lang::En, "ui.split.new_list") => "Clips just created",
        (Lang::Pt, "ui.split.new_list") => "Clipes recém-criados",
        (Lang::Es, "ui.split.new_list") => "Clips recién creados",

        (Lang::En, "ui.split.last_short") => "The last part has {n} seconds",
        (Lang::Pt, "ui.split.last_short") => "A última parte tem {n} segundos",
        (Lang::Es, "ui.split.last_short") => "La última parte tiene {n} segundos",

        (Lang::En, "ui.split.splitting") => "Splitting…",
        (Lang::Pt, "ui.split.splitting") => "Cortando…",
        (Lang::Es, "ui.split.splitting") => "Dividiendo…",

        (Lang::En, "ui.split.parts_title") => "Choose the parts",
        (Lang::Pt, "ui.split.parts_title") => "Escolha as partes",
        (Lang::Es, "ui.split.parts_title") => "Elige las partes",

        (Lang::En, "ui.split.include") => "Include part {n}",
        (Lang::Pt, "ui.split.include") => "Incluir a parte {n}",
        (Lang::Es, "ui.split.include") => "Incluir la parte {n}",

        (Lang::En, "ui.split.base_name") => "Base name",
        (Lang::Pt, "ui.split.base_name") => "Nome base",
        (Lang::Es, "ui.split.base_name") => "Nombre base",

        (Lang::En, "ui.split.generate") => "Create {n} clips",
        (Lang::Pt, "ui.split.generate") => "Criar {n} clipes",
        (Lang::Es, "ui.split.generate") => "Crear {n} clips",

        (Lang::En, "ui.split.generate_one") => "Create 1 clip",
        (Lang::Pt, "ui.split.generate_one") => "Criar 1 clipe",
        (Lang::Es, "ui.split.generate_one") => "Crear 1 clip",

        (Lang::En, "ui.split.full_video") => "Watch the whole video",
        (Lang::Pt, "ui.split.full_video") => "Ver o vídeo inteiro",
        (Lang::Es, "ui.split.full_video") => "Ver el video completo",

        (Lang::En, "ui.split.saved") => "{n} clips saved",
        (Lang::Pt, "ui.split.saved") => "{n} clipes salvos",
        (Lang::Es, "ui.split.saved") => "{n} clips guardados",

        (Lang::En, "ui.dl.size_preview") => "Estimated file size: ~{size} ({spec})",
        (Lang::Pt, "ui.dl.size_preview") => "Tamanho estimado do arquivo: ~{size} ({spec})",
        (Lang::Es, "ui.dl.size_preview") => "Tamaño estimado del archivo: ~{size} ({spec})",
        (Lang::En, "ui.dl.size_preview_audio") => "Estimated audio size: ~{size} ({format})",
        (Lang::Pt, "ui.dl.size_preview_audio") => "Tamanho estimado do áudio: ~{size} ({format})",
        (Lang::Es, "ui.dl.size_preview_audio") => "Tamaño estimado del audio: ~{size} ({format})",
        (Lang::En, "ui.split.pick_hint") => "Choose a video longer than 1 minute (up to 3 hours).",
        (Lang::Pt, "ui.split.pick_hint") => "Escolha um vídeo com mais de 1 minuto (até 3 horas).",
        (Lang::Es, "ui.split.pick_hint") => "Elige un video de más de 1 minuto (hasta 3 horas).",

        (Lang::En, "ui.history.all") => "All",
        (Lang::Pt, "ui.history.all") => "Tudo",
        (Lang::Es, "ui.history.all") => "Todo",

        (Lang::En, "ui.history.downloads") => "Downloads",
        (Lang::Pt, "ui.history.downloads") => "Downloads",
        (Lang::Es, "ui.history.downloads") => "Descargas",

        (Lang::En, "ui.history.edits") => "Edits",
        (Lang::Pt, "ui.history.edits") => "Edições",
        (Lang::Es, "ui.history.edits") => "Ediciones",

        (Lang::En, "ui.history.splits") => "60 seconds",
        (Lang::Pt, "ui.history.splits") => "60 segundos",
        (Lang::Es, "ui.history.splits") => "60 segundos",

        (Lang::En, "ui.history.audio") => "Audio",
        (Lang::Pt, "ui.history.audio") => "Áudios",
        (Lang::Es, "ui.history.audio") => "Audios",

        (Lang::En, "ui.history.uploads") => "Sent files",
        (Lang::Pt, "ui.history.uploads") => "Enviados",
        (Lang::Es, "ui.history.uploads") => "Enviados",

        (Lang::En, "ui.history.organisation") => "Organisation",
        (Lang::Pt, "ui.history.organisation") => "Organização",
        (Lang::Es, "ui.history.organisation") => "Organización",

        (Lang::En, "ui.history.today") => "Today",
        (Lang::Pt, "ui.history.today") => "Hoje",
        (Lang::Es, "ui.history.today") => "Hoy",

        (Lang::En, "ui.history.yesterday") => "Yesterday",
        (Lang::Pt, "ui.history.yesterday") => "Ontem",
        (Lang::Es, "ui.history.yesterday") => "Ayer",

        (Lang::En, "ui.history.refresh") => "Refresh",
        (Lang::Pt, "ui.history.refresh") => "Atualizar",
        (Lang::Es, "ui.history.refresh") => "Actualizar",

        (Lang::En, "ui.history.export") => "Export",
        (Lang::Pt, "ui.history.export") => "Exportar",
        (Lang::Es, "ui.history.export") => "Exportar",

        (Lang::En, "ui.history.exported") => "History exported: {path}",
        (Lang::Pt, "ui.history.exported") => "Histórico exportado: {path}",
        (Lang::Es, "ui.history.exported") => "Historial exportado: {path}",

        (Lang::En, "ui.history.empty") => "No activity recorded yet.",
        (Lang::Pt, "ui.history.empty") => "Nenhuma atividade registrada.",
        (Lang::Es, "ui.history.empty") => "Aún no hay actividad.",

        (Lang::En, "ui.history.no_match") => "Nothing matches this filter.",
        (Lang::Pt, "ui.history.no_match") => "Nada encontrado com esse filtro.",
        (Lang::Es, "ui.history.no_match") => "Nada coincide con este filtro.",

        (Lang::En, "ui.history.pick_preview") => "Select an item to preview it.",
        (Lang::Pt, "ui.history.pick_preview") => "Selecione um item para ver a prévia.",
        (Lang::Es, "ui.history.pick_preview") => "Selecciona un elemento para previsualizarlo.",

        (Lang::En, "ui.history.gone") => "This file is no longer in the library.",
        (Lang::Pt, "ui.history.gone") => "Este arquivo não está mais na biblioteca.",
        (Lang::Es, "ui.history.gone") => "Este archivo ya no está en la biblioteca.",

        (Lang::En, "ui.history.gone_short") => "no longer in the library",
        (Lang::Pt, "ui.history.gone_short") => "não está mais na biblioteca",
        (Lang::Es, "ui.history.gone_short") => "ya no está en la biblioteca",

        (Lang::En, "ui.history.more") => "More actions for {name}",
        (Lang::Pt, "ui.history.more") => "Mais ações para {name}",
        (Lang::Es, "ui.history.more") => "Más acciones para {name}",

        (Lang::En, "ui.history.from_site") => "Downloaded from {site}",
        (Lang::Pt, "ui.history.from_site") => "Baixado do {site}",
        (Lang::Es, "ui.history.from_site") => "Descargado de {site}",

        (Lang::En, "ui.history.r_download") => "Downloaded",
        (Lang::Pt, "ui.history.r_download") => "Baixado",
        (Lang::Es, "ui.history.r_download") => "Descargado",

        (Lang::En, "ui.history.r_cut") => "Cut of {time}",
        (Lang::Pt, "ui.history.r_cut") => "Corte de {time}",
        (Lang::Es, "ui.history.r_cut") => "Corte de {time}",

        (Lang::En, "ui.history.r_edit") => "Edited video",
        (Lang::Pt, "ui.history.r_edit") => "Vídeo editado",
        (Lang::Es, "ui.history.r_edit") => "Video editado",

        (Lang::En, "ui.history.r_split") => "60-second part",
        (Lang::Pt, "ui.history.r_split") => "Parte de 60 segundos",
        (Lang::Es, "ui.history.r_split") => "Parte de 60 segundos",

        (Lang::En, "ui.history.r_audio") => "MP3 audio",
        (Lang::Pt, "ui.history.r_audio") => "Áudio MP3",
        (Lang::Es, "ui.history.r_audio") => "Audio MP3",

        (Lang::En, "ui.history.r_upload") => "Sent from your computer",
        (Lang::Pt, "ui.history.r_upload") => "Enviado do computador",
        (Lang::Es, "ui.history.r_upload") => "Enviado desde el equipo",

        (Lang::En, "ui.history.e_vault_cover_updated_many") => {
            "{n} playlists got a new cover: {names}"
        }
        (Lang::Pt, "ui.history.e_vault_cover_updated_many") => {
            "{n} playlists com capa nova: {names}"
        }
        (Lang::Es, "ui.history.e_vault_cover_updated_many") => {
            "{n} playlists con portada nueva: {names}"
        }

        (Lang::En, "ui.history.e_vault_created") => "Playlist {name} created",
        (Lang::Pt, "ui.history.e_vault_created") => "Playlist {name} criada",
        (Lang::Es, "ui.history.e_vault_created") => "Playlist {name} creada",

        (Lang::En, "ui.history.e_vault_created_many") => "{n} playlists created: {names}",
        (Lang::Pt, "ui.history.e_vault_created_many") => "{n} playlists criadas: {names}",
        (Lang::Es, "ui.history.e_vault_created_many") => "{n} playlists creadas: {names}",

        (Lang::En, "ui.history.e_vault_updated") => "Playlist {name} changed",
        (Lang::Pt, "ui.history.e_vault_updated") => "Playlist {name} alterada",
        (Lang::Es, "ui.history.e_vault_updated") => "Playlist {name} modificada",

        (Lang::En, "ui.history.e_vault_deleted") => "Playlist {name} deleted",
        (Lang::Pt, "ui.history.e_vault_deleted") => "Playlist {name} apagada",
        (Lang::Es, "ui.history.e_vault_deleted") => "Playlist {name} eliminada",

        (Lang::En, "ui.history.e_vault_cover_updated") => "New cover for the playlist {name}",
        (Lang::Pt, "ui.history.e_vault_cover_updated") => "Nova capa na playlist {name}",
        (Lang::Es, "ui.history.e_vault_cover_updated") => "Nueva portada en la playlist {name}",

        (Lang::En, "ui.history.e_vault_cover_removed") => "Cover of the playlist {name} removed",
        (Lang::Pt, "ui.history.e_vault_cover_removed") => "Capa da playlist {name} removida",
        (Lang::Es, "ui.history.e_vault_cover_removed") => "Portada de la playlist {name} quitada",

        (Lang::En, "ui.history.e_vault_assets_moved") => "Clips moved out of the playlist {name}",
        (Lang::Pt, "ui.history.e_vault_assets_moved") => "Clipes saíram da playlist {name}",
        (Lang::Es, "ui.history.e_vault_assets_moved") => "Los clips salieron de la playlist {name}",

        (Lang::En, "ui.history.e_category_created") => "Category {name} created",
        (Lang::Pt, "ui.history.e_category_created") => "Categoria {name} criada",
        (Lang::Es, "ui.history.e_category_created") => "Categoría {name} creada",

        (Lang::En, "ui.history.e_category_created_many") => "{n} categories created: {names}",
        (Lang::Pt, "ui.history.e_category_created_many") => "{n} categorias criadas: {names}",
        (Lang::Es, "ui.history.e_category_created_many") => "{n} categorías creadas: {names}",

        (Lang::En, "ui.history.e_category_updated") => "Category {name} changed",
        (Lang::Pt, "ui.history.e_category_updated") => "Categoria {name} alterada",
        (Lang::Es, "ui.history.e_category_updated") => "Categoría {name} modificada",

        (Lang::En, "ui.history.e_category_deleted") => "Category {name} deleted",
        (Lang::Pt, "ui.history.e_category_deleted") => "Categoria {name} apagada",
        (Lang::Es, "ui.history.e_category_deleted") => "Categoría {name} eliminada",

        (Lang::En, "ui.history.e_category_assets_moved") => {
            "Clips moved out of the category {name}"
        }
        (Lang::Pt, "ui.history.e_category_assets_moved") => "Clipes saíram da categoria {name}",
        (Lang::Es, "ui.history.e_category_assets_moved") => {
            "Los clips salieron de la categoría {name}"
        }

        (Lang::En, "ui.history.e_asset_moved") => "{name} went to the playlist {playlist}",
        (Lang::Pt, "ui.history.e_asset_moved") => "{name} foi para a playlist {playlist}",
        (Lang::Es, "ui.history.e_asset_moved") => "{name} pasó a la playlist {playlist}",

        (Lang::En, "ui.history.e_asset_renamed") => "A clip was renamed to {name}",
        (Lang::Pt, "ui.history.e_asset_renamed") => "Um clipe passou a se chamar {name}",
        (Lang::Es, "ui.history.e_asset_renamed") => "Un clip pasó a llamarse {name}",

        (Lang::En, "ui.history.e_asset_deleted") => "{name} deleted",
        (Lang::Pt, "ui.history.e_asset_deleted") => "{name} apagado",
        (Lang::Es, "ui.history.e_asset_deleted") => "{name} eliminado",

        (Lang::En, "ui.history.e_media_compressed") => "{name} made smaller",
        (Lang::Pt, "ui.history.e_media_compressed") => "{name} ficou menor",
        (Lang::Es, "ui.history.e_media_compressed") => "{name} quedó más pequeño",

        (Lang::En, "ui.history.e_user_registered") => "Account {name} created",
        (Lang::Pt, "ui.history.e_user_registered") => "Conta {name} criada",
        (Lang::Es, "ui.history.e_user_registered") => "Cuenta {name} creada",

        (Lang::En, "ui.history.e_password_reset_backup_code") => {
            "Password of {name} changed with a backup code"
        }
        (Lang::Pt, "ui.history.e_password_reset_backup_code") => {
            "Senha de {name} trocada com um código reserva"
        }
        (Lang::Es, "ui.history.e_password_reset_backup_code") => {
            "Contraseña de {name} cambiada con un código de respaldo"
        }

        (Lang::En, "ui.history.e_totp_enabled") => "Two-step sign-in turned on for {name}",
        (Lang::Pt, "ui.history.e_totp_enabled") => "Verificação em duas etapas ligada para {name}",
        (Lang::Es, "ui.history.e_totp_enabled") => "Verificación en dos pasos activada para {name}",

        (Lang::En, "ui.history.e_totp_disabled") => "Two-step sign-in turned off for {name}",
        (Lang::Pt, "ui.history.e_totp_disabled") => {
            "Verificação em duas etapas desligada para {name}"
        }
        (Lang::Es, "ui.history.e_totp_disabled") => {
            "Verificación en dos pasos desactivada para {name}"
        }

        (Lang::En, "ui.cfg.account") => "Account and security",
        (Lang::Pt, "ui.cfg.account") => "Conta e segurança",
        (Lang::Es, "ui.cfg.account") => "Cuenta y seguridad",

        (Lang::En, "ui.cfg.folders") => "Folders and tools",
        (Lang::Pt, "ui.cfg.folders") => "Pastas e ferramentas",
        (Lang::Es, "ui.cfg.folders") => "Carpetas y herramientas",

        (Lang::En, "ui.cfg.updates") => "Updates",
        (Lang::Pt, "ui.cfg.updates") => "Atualizações",
        (Lang::Es, "ui.cfg.updates") => "Actualizaciones",

        (Lang::En, "ui.cfg.signed_in_as") => "Signed in as {name}",
        (Lang::Pt, "ui.cfg.signed_in_as") => "Conectado como {name}",
        (Lang::Es, "ui.cfg.signed_in_as") => "Conectado como {name}",

        (Lang::En, "ui.cfg.theme") => "Theme",
        (Lang::Pt, "ui.cfg.theme") => "Tema",
        (Lang::Es, "ui.cfg.theme") => "Tema",

        (Lang::En, "ui.cfg.theme_hint") => "Also at the bottom of the sidebar",
        (Lang::Pt, "ui.cfg.theme_hint") => "Também dá para trocar no rodapé da barra lateral",
        (Lang::Es, "ui.cfg.theme_hint") => "También está al pie de la barra lateral",

        (Lang::En, "ui.cfg.dark") => "Dark",
        (Lang::Pt, "ui.cfg.dark") => "Escuro",
        (Lang::Es, "ui.cfg.dark") => "Oscuro",

        (Lang::En, "ui.cfg.light") => "Light",
        (Lang::Pt, "ui.cfg.light") => "Claro",
        (Lang::Es, "ui.cfg.light") => "Claro",

        (Lang::En, "ui.cfg.text_size") => "Text size",
        (Lang::Pt, "ui.cfg.text_size") => "Tamanho do texto",
        (Lang::Es, "ui.cfg.text_size") => "Tamaño del texto",

        (Lang::En, "ui.cfg.text_size_hint") => "DoClip already fits your screen ({screen})",
        (Lang::Pt, "ui.cfg.text_size_hint") => "O DoClip já se ajusta à sua tela ({screen})",
        (Lang::Es, "ui.cfg.text_size_hint") => "DoClip ya se adapta a tu pantalla ({screen})",

        (Lang::En, "ui.cfg.lang_hint") => "For the whole app",
        (Lang::Pt, "ui.cfg.lang_hint") => "Vale para o app inteiro",
        (Lang::Es, "ui.cfg.lang_hint") => "Para toda la aplicación",

        (Lang::En, "ui.cfg.fullscreen") => "Full screen",
        (Lang::Pt, "ui.cfg.fullscreen") => "Tela cheia",
        (Lang::Es, "ui.cfg.fullscreen") => "Pantalla completa",

        (Lang::En, "ui.cfg.fullscreen_hint") => "DoClip takes the whole screen",
        (Lang::Pt, "ui.cfg.fullscreen_hint") => "O DoClip ocupa a tela toda",
        (Lang::Es, "ui.cfg.fullscreen_hint") => "DoClip ocupa toda la pantalla",

        (Lang::En, "ui.cfg.accent_hint") => "Buttons, selection and player",
        (Lang::Pt, "ui.cfg.accent_hint") => "Botões, seleção e player",
        (Lang::Es, "ui.cfg.accent_hint") => "Botones, selección y reproductor",

        (Lang::En, "ui.cfg.on_2fa_hint") => "On. A code from your phone is asked when you sign in",
        (Lang::Pt, "ui.cfg.on_2fa_hint") => "Ligada. Um código do celular é pedido ao entrar",
        (Lang::Es, "ui.cfg.on_2fa_hint") => "Activada. Al entrar se pide un código del móvil",

        (Lang::En, "ui.cfg.off_2fa_hint") => "Off. Ask for a code from your phone when signing in",
        (Lang::Pt, "ui.cfg.off_2fa_hint") => "Desligada. Peça um código do celular ao entrar",
        (Lang::Es, "ui.cfg.off_2fa_hint") => "Desactivada. Pide un código del móvil al entrar",

        (Lang::En, "ui.cfg.copy_key") => "Copy the key",
        (Lang::Pt, "ui.cfg.copy_key") => "Copiar a chave",
        (Lang::Es, "ui.cfg.copy_key") => "Copiar la clave",

        (Lang::En, "ui.cfg.delete_title") => "Allow deleting clips",
        (Lang::Pt, "ui.cfg.delete_title") => "Permitir apagar clipes",
        (Lang::Es, "ui.cfg.delete_title") => "Permitir eliminar clips",

        (Lang::En, "ui.cfg.clips_folder") => "Folder of your clips",
        (Lang::Pt, "ui.cfg.clips_folder") => "Pasta dos clipes",
        (Lang::Es, "ui.cfg.clips_folder") => "Carpeta de los clips",

        (Lang::En, "ui.cfg.uploads_folder") => "Folder of sent files",
        (Lang::Pt, "ui.cfg.uploads_folder") => "Pasta dos arquivos enviados",
        (Lang::Es, "ui.cfg.uploads_folder") => "Carpeta de los archivos enviados",

        (Lang::En, "ui.cfg.library_file") => "Library file",
        (Lang::Pt, "ui.cfg.library_file") => "Arquivo da biblioteca",
        (Lang::Es, "ui.cfg.library_file") => "Archivo de la biblioteca",

        (Lang::En, "ui.cfg.check_again") => "Check again",
        (Lang::Pt, "ui.cfg.check_again") => "Verificar",
        (Lang::Es, "ui.cfg.check_again") => "Comprobar",

        (Lang::En, "ui.cfg.tool_ready") => "Found",
        (Lang::Pt, "ui.cfg.tool_ready") => "Encontrado",
        (Lang::Es, "ui.cfg.tool_ready") => "Encontrado",

        (Lang::En, "ui.cfg.tool_missing") => "Missing",
        (Lang::Pt, "ui.cfg.tool_missing") => "Faltando",
        (Lang::Es, "ui.cfg.tool_missing") => "Falta",

        (Lang::En, "ui.cfg.tool_missing_hint") => "Not found on this computer",
        (Lang::Pt, "ui.cfg.tool_missing_hint") => "Não encontrado neste computador",
        (Lang::Es, "ui.cfg.tool_missing_hint") => "No se encontró en este equipo",

        (Lang::En, "ui.cfg.install") => "Install",
        (Lang::Pt, "ui.cfg.install") => "Instalar",
        (Lang::Es, "ui.cfg.install") => "Instalar",

        (Lang::En, "ui.cfg.installing") => "Installing…",
        (Lang::Pt, "ui.cfg.installing") => "Instalando…",
        (Lang::Es, "ui.cfg.installing") => "Instalando…",

        (Lang::En, "ui.cfg.auto_upgrade") => "Automatic updates",
        (Lang::Pt, "ui.cfg.auto_upgrade") => "Atualizações automáticas",
        (Lang::Es, "ui.cfg.auto_upgrade") => "Actualizaciones automáticas",

        (Lang::En, "ui.cfg.auto_upgrade_hint") => {
            "Looks for a new version when you sign in and every hour"
        }
        (Lang::Pt, "ui.cfg.auto_upgrade_hint") => "Procura uma versão nova ao entrar e a cada hora",
        (Lang::Es, "ui.cfg.auto_upgrade_hint") => "Busca una versión nueva al entrar y cada hora",

        (Lang::En, "ui.cfg.version") => "Version {version}",
        (Lang::Pt, "ui.cfg.version") => "Versão {version}",
        (Lang::Es, "ui.cfg.version") => "Versión {version}",

        (Lang::En, "ui.cfg.check_updates") => "Check now",
        (Lang::Pt, "ui.cfg.check_updates") => "Procurar",
        (Lang::Es, "ui.cfg.check_updates") => "Buscar",

        (Lang::En, "ui.auth.sign_in_title") => "Login",
        (Lang::Pt, "ui.auth.sign_in_title") => "Login",
        (Lang::Es, "ui.auth.sign_in_title") => "Login",

        (Lang::En, "ui.auth.create_title") => "Create your account",
        (Lang::Pt, "ui.auth.create_title") => "Crie sua conta",
        (Lang::Es, "ui.auth.create_title") => "Crea tu cuenta",

        (Lang::En, "ui.auth.recover_title") => "Recover your account",
        (Lang::Pt, "ui.auth.recover_title") => "Recupere sua conta",
        (Lang::Es, "ui.auth.recover_title") => "Recupera tu cuenta",

        (Lang::En, "ui.auth.recover_note") => {
            "Use one of your recovery codes to choose a new password."
        }
        (Lang::Pt, "ui.auth.recover_note") => {
            "Use um dos seus códigos de recuperação para escolher uma nova senha."
        }
        (Lang::Es, "ui.auth.recover_note") => {
            "Usa uno de tus códigos de recuperación para elegir una contraseña nueva."
        }

        (Lang::En, "ui.auth.forgot") => "Forgot the password",
        (Lang::Pt, "ui.auth.forgot") => "Esqueci a senha",
        (Lang::Es, "ui.auth.forgot") => "Olvidé la contraseña",

        (Lang::En, "ui.auth.new_password") => "New password",
        (Lang::Pt, "ui.auth.new_password") => "Nova senha",
        (Lang::Es, "ui.auth.new_password") => "Nueva contraseña",

        (Lang::En, "ui.auth.backup_code") => "Recovery code",
        (Lang::Pt, "ui.auth.backup_code") => "Código de recuperação",
        (Lang::Es, "ui.auth.backup_code") => "Código de recuperación",

        (Lang::En, "ui.auth.copy_codes") => "Copy the codes",
        (Lang::Pt, "ui.auth.copy_codes") => "Copiar os códigos",
        (Lang::Es, "ui.auth.copy_codes") => "Copiar los códigos",

        (Lang::En, "ui.auth.enter") => "Enter DoClip",
        (Lang::Pt, "ui.auth.enter") => "Entrar no DoClip",
        (Lang::Es, "ui.auth.enter") => "Entrar en DoClip",

        (Lang::En, "ui.auth.username_hint") => "{min} to {max} lowercase letters",
        (Lang::Pt, "ui.auth.username_hint") => "De {min} a {max} letras minúsculas",
        (Lang::Es, "ui.auth.username_hint") => "De {min} a {max} letras minúsculas",

        (Lang::En, "ui.auth.rule_length") => "At least 8 characters",
        (Lang::Pt, "ui.auth.rule_length") => "Pelo menos 8 caracteres",
        (Lang::Es, "ui.auth.rule_length") => "Al menos 8 caracteres",

        (Lang::En, "ui.auth.rule_upper") => "One capital letter",
        (Lang::Pt, "ui.auth.rule_upper") => "Uma letra maiúscula",
        (Lang::Es, "ui.auth.rule_upper") => "Una letra mayúscula",

        (Lang::En, "ui.auth.rule_lower") => "One small letter",
        (Lang::Pt, "ui.auth.rule_lower") => "Uma letra minúscula",
        (Lang::Es, "ui.auth.rule_lower") => "Una letra minúscula",

        (Lang::En, "ui.auth.rule_digit") => "One number",
        (Lang::Pt, "ui.auth.rule_digit") => "Um número",
        (Lang::Es, "ui.auth.rule_digit") => "Un número",

        (Lang::En, "ui.auth.rule_special") => "One symbol, like ! @ # $",
        (Lang::Pt, "ui.auth.rule_special") => "Um símbolo, como ! @ # $",
        (Lang::Es, "ui.auth.rule_special") => "Un símbolo, como ! @ # $",

        (Lang::En, "ui.auth.codes_title") => "Save your recovery codes",
        (Lang::Pt, "ui.auth.codes_title") => "Guarde seus códigos de recuperação",
        (Lang::Es, "ui.auth.codes_title") => "Guarda tus códigos de recuperación",

        (Lang::En, "ui.auth.codes_hint") => {
            "Each code works once, to choose a new password if you forget it. Keep them somewhere safe."
        }
        (Lang::Pt, "ui.auth.codes_hint") => {
            "Cada código vale uma vez, para escolher uma nova senha se você esquecer a sua. Guarde em um lugar seguro."
        }
        (Lang::Es, "ui.auth.codes_hint") => {
            "Cada código sirve una vez, para elegir una contraseña nueva si olvidas la tuya. Guárdalos en un lugar seguro."
        }

        (Lang::En, "ui.dlg.edit_playlist") => "Edit playlist",
        (Lang::Pt, "ui.dlg.edit_playlist") => "Editar playlist",
        (Lang::Es, "ui.dlg.edit_playlist") => "Editar playlist",

        (Lang::En, "ui.dlg.change_cover") => "Change cover",
        (Lang::Pt, "ui.dlg.change_cover") => "Trocar capa",
        (Lang::Es, "ui.dlg.change_cover") => "Cambiar portada",

        (Lang::En, "ui.dlg.name_hint") => "The folder on your computer changes with it.",
        (Lang::Pt, "ui.dlg.name_hint") => "A pasta no computador muda junto.",
        (Lang::Es, "ui.dlg.name_hint") => "La carpeta del ordenador cambia con él.",

        (Lang::En, "ui.dlg.move_one") => "Move the clip to another playlist",
        (Lang::Pt, "ui.dlg.move_one") => "Mover o clipe para outra playlist",
        (Lang::Es, "ui.dlg.move_one") => "Mover el clip a otra playlist",

        (Lang::En, "ui.dlg.move_many") => "Move the {n} clips to another playlist",
        (Lang::Pt, "ui.dlg.move_many") => "Mover os {n} clipes para outra playlist",
        (Lang::Es, "ui.dlg.move_many") => "Mover los {n} clips a otra playlist",

        (Lang::En, "ui.dlg.target") => "Choose the playlist",
        (Lang::Pt, "ui.dlg.target") => "Escolha a playlist",
        (Lang::Es, "ui.dlg.target") => "Elige la playlist",

        (Lang::En, "ui.dlg.move") => "Move",
        (Lang::Pt, "ui.dlg.move") => "Mover",
        (Lang::Es, "ui.dlg.move") => "Mover",

        (Lang::En, "ui.dlg.delete_hint") => "You first choose whether the clips go with it.",
        (Lang::Pt, "ui.dlg.delete_hint") => "Você escolhe antes se os clipes vão junto ou não.",
        (Lang::Es, "ui.dlg.delete_hint") => "Antes eliges si los clips se van con ella.",

        (Lang::En, "ui.dlg.edit_category") => "Edit category",
        (Lang::Pt, "ui.dlg.edit_category") => "Editar categoria",
        (Lang::Es, "ui.dlg.edit_category") => "Editar categoría",

        (Lang::En, "ui.dlg.delete_playlist") => "Delete playlist",
        (Lang::Pt, "ui.dlg.delete_playlist") => "Apagar playlist",
        (Lang::Es, "ui.dlg.delete_playlist") => "Eliminar playlist",

        (Lang::En, "ui.dlg.delete_clip_summary") => {
            "The file is deleted from the computer. This cannot be undone."
        }
        (Lang::Pt, "ui.dlg.delete_clip_summary") => {
            "O arquivo é apagado do computador. Não é possível desfazer."
        }
        (Lang::Es, "ui.dlg.delete_clip_summary") => {
            "El archivo se borra del ordenador. No se puede deshacer."
        }

        (Lang::En, "ui.dlg.cover_hint") => {
            "Recommended: square 1:1 (512×512 or 1024×1024 px), PNG/JPG/WebP, 256–4096 px, max 5 MB, ratio ≤ 1.5:1."
        }
        (Lang::Pt, "ui.dlg.cover_hint") => {
            "Recomendado: quadrado 1:1 (512×512 ou 1024×1024 px), PNG/JPG/WebP, 256–4096 px, máx. 5 MB, proporção ≤ 1.5:1."
        }
        (Lang::Es, "ui.dlg.cover_hint") => {
            "Recomendado: cuadrado 1:1 (512×512 o 1024×1024 px), PNG/JPG/WebP, 256–4096 px, máx. 5 MB, relación ≤ 1.5:1."
        }

        (Lang::En, "ui.dlg.cover_remove") => "Remove cover",
        (Lang::Pt, "ui.dlg.cover_remove") => "Remover capa",
        (Lang::Es, "ui.dlg.cover_remove") => "Quitar portada",

        (Lang::En, "ui.dlg.del_playlist_move") => {
            "{n} clip(s) move to the playlist {target} first, then this one is deleted."
        }
        (Lang::Pt, "ui.dlg.del_playlist_move") => {
            "{n} clipe(s) vão antes para a playlist {target} e só então esta é apagada."
        }
        (Lang::Es, "ui.dlg.del_playlist_move") => {
            "{n} clip(s) pasan antes a la playlist {target} y después se elimina esta."
        }

        (Lang::En, "ui.dlg.del_playlist_clips") => {
            "{n} clip(s) leave the library together with the playlist."
        }
        (Lang::Pt, "ui.dlg.del_playlist_clips") => {
            "{n} clipe(s) saem da biblioteca junto com a playlist."
        }
        (Lang::Es, "ui.dlg.del_playlist_clips") => {
            "{n} clip(s) salen de la biblioteca junto con la playlist."
        }

        (Lang::En, "ui.dlg.del_disk_yes") => {
            "The folder and every file left in it are deleted from disk. This cannot be undone."
        }
        (Lang::Pt, "ui.dlg.del_disk_yes") => {
            "A pasta e todos os arquivos que restarem nela são apagados do disco. Não é possível desfazer."
        }
        (Lang::Es, "ui.dlg.del_disk_yes") => {
            "La carpeta y todos los archivos que queden en ella se borran del disco. No se puede deshacer."
        }

        (Lang::En, "ui.dlg.del_disk_no") => "The folder and its files stay on disk.",
        (Lang::Pt, "ui.dlg.del_disk_no") => "A pasta e os arquivos dela continuam no disco.",
        (Lang::Es, "ui.dlg.del_disk_no") => "La carpeta y sus archivos siguen en el disco.",

        (Lang::En, "ui.dlg.del_has_subfolders") => {
            "This playlist still has playlists inside: {names}. Delete them first."
        }
        (Lang::Pt, "ui.dlg.del_has_subfolders") => {
            "Esta playlist ainda tem playlists dentro: {names}. Apague-as primeiro."
        }
        (Lang::Es, "ui.dlg.del_has_subfolders") => {
            "Esta playlist todavía tiene playlists dentro: {names}. Elimínalas primero."
        }

        (Lang::En, "ui.dlg.del_category_move") => "{n} clip(s) change to the category {target}.",
        (Lang::Pt, "ui.dlg.del_category_move") => "{n} clipe(s) passam para a categoria {target}.",
        (Lang::Es, "ui.dlg.del_category_move") => "{n} clip(s) pasan a la categoría {target}.",

        (Lang::En, "ui.dlg.del_category_uncategorize") => {
            "{n} clip(s) stay in the library without a category."
        }
        (Lang::Pt, "ui.dlg.del_category_uncategorize") => {
            "{n} clipe(s) continuam na biblioteca, sem categoria."
        }
        (Lang::Es, "ui.dlg.del_category_uncategorize") => {
            "{n} clip(s) siguen en la biblioteca, sin categoría."
        }

        (Lang::En, "ui.dlg.del_no_files") => "No file is deleted from disk.",
        (Lang::Pt, "ui.dlg.del_no_files") => "Nenhum arquivo é apagado do disco.",
        (Lang::Es, "ui.dlg.del_no_files") => "No se borra ningún archivo del disco.",

        (Lang::En, "ui.dlg.cat_move_one") => "Move the clip to another category",
        (Lang::Pt, "ui.dlg.cat_move_one") => "Mover o clipe para outra categoria",
        (Lang::Es, "ui.dlg.cat_move_one") => "Mover el clip a otra categoría",

        (Lang::En, "ui.dlg.cat_move_many") => "Move the {n} clips to another category",
        (Lang::Pt, "ui.dlg.cat_move_many") => "Mover os {n} clipes para outra categoria",
        (Lang::Es, "ui.dlg.cat_move_many") => "Mover los {n} clips a otra categoría",

        (Lang::En, "ui.dlg.cat_target") => "Choose the category",
        (Lang::Pt, "ui.dlg.cat_target") => "Escolha a categoria",
        (Lang::Es, "ui.dlg.cat_target") => "Elige la categoría",

        (Lang::En, "ui.dlg.delete_category") => "Delete category",
        (Lang::Pt, "ui.dlg.delete_category") => "Apagar categoria",
        (Lang::Es, "ui.dlg.delete_category") => "Eliminar categoría",

        (Lang::En, "ui.dlg.cat_delete_hint") => "The clips stay in the library.",
        (Lang::Pt, "ui.dlg.cat_delete_hint") => "Os clipes continuam na biblioteca.",
        (Lang::Es, "ui.dlg.cat_delete_hint") => "Los clips siguen en la biblioteca.",

        (Lang::En, "ui.dlg.playlist_title") => "Delete the playlist {name}?",
        (Lang::Pt, "ui.dlg.playlist_title") => "Apagar a playlist {name}?",
        (Lang::Es, "ui.dlg.playlist_title") => "¿Eliminar la playlist {name}?",

        (Lang::En, "ui.dlg.delete_category_title") => "Delete the category {name}?",
        (Lang::Pt, "ui.dlg.delete_category_title") => "Apagar a categoria {name}?",
        (Lang::Es, "ui.dlg.delete_category_title") => "¿Eliminar la categoría {name}?",

        (Lang::En, "ui.dlg.clips_legend") => "What happens to the clips",
        (Lang::Pt, "ui.dlg.clips_legend") => "O que fazer com os clipes",
        (Lang::Es, "ui.dlg.clips_legend") => "Qué hacer con los clips",

        (Lang::En, "ui.dlg.move_first") => "Move them to another playlist",
        (Lang::Pt, "ui.dlg.move_first") => "Mover para outra playlist",
        (Lang::Es, "ui.dlg.move_first") => "Moverlos a otra playlist",

        (Lang::En, "ui.dlg.with_playlist") => "They leave the library with the playlist",
        (Lang::Pt, "ui.dlg.with_playlist") => "Saem da biblioteca junto com a playlist",
        (Lang::Es, "ui.dlg.with_playlist") => "Salen de la biblioteca con la playlist",

        (Lang::En, "ui.dlg.folder") => "Also delete the folder from the computer",
        (Lang::Pt, "ui.dlg.folder") => "Apagar também a pasta do computador",
        (Lang::Es, "ui.dlg.folder") => "Borrar también la carpeta del ordenador",

        (Lang::En, "ui.dlg.move_category") => "Move them to another category",
        (Lang::Pt, "ui.dlg.move_category") => "Mover para outra categoria",
        (Lang::Es, "ui.dlg.move_category") => "Moverlos a otra categoría",

        (Lang::En, "ui.dlg.uncategorized") => "Leave them without a category",
        (Lang::Pt, "ui.dlg.uncategorized") => "Deixar sem categoria",
        (Lang::Es, "ui.dlg.uncategorized") => "Dejarlos sin categoría",

        (Lang::En, "ui.dlg.delete_clip_title") => "Delete the clip {name}?",
        (Lang::Pt, "ui.dlg.delete_clip_title") => "Apagar o clipe {name}?",
        (Lang::Es, "ui.dlg.delete_clip_title") => "¿Eliminar el clip {name}?",

        (Lang::En, "ui.dlg.new_playlist") => "New playlist",
        (Lang::Pt, "ui.dlg.new_playlist") => "Nova playlist",
        (Lang::Es, "ui.dlg.new_playlist") => "Nueva playlist",

        (Lang::En, "ui.dlg.new_artist") => "New artist / folder",
        (Lang::Pt, "ui.dlg.new_artist") => "Novo artista / pasta",
        (Lang::Es, "ui.dlg.new_artist") => "Nuevo artista / carpeta",

        (Lang::En, "ui.dlg.kind_artist") => "Artist / folder",
        (Lang::Pt, "ui.dlg.kind_artist") => "Artista / pasta",
        (Lang::Es, "ui.dlg.kind_artist") => "Artista / carpeta",

        (Lang::En, "ui.dlg.kind_playlist") => "Playlist inside artist",
        (Lang::Pt, "ui.dlg.kind_playlist") => "Playlist dentro de artista",
        (Lang::Es, "ui.dlg.kind_playlist") => "Playlist dentro de artista",

        (Lang::En, "ui.dlg.parent") => "Artist / parent folder",
        (Lang::Pt, "ui.dlg.parent") => "Artista / pasta pai",
        (Lang::Es, "ui.dlg.parent") => "Artista / carpeta padre",

        (Lang::En, "ui.dlg.top") => "None (create as Artist / folder)",
        (Lang::Pt, "ui.dlg.top") => "Nenhum (criar como Artista / pasta)",
        (Lang::Es, "ui.dlg.top") => "Ninguno (crear como Artista / carpeta)",

        (Lang::En, "ui.dlg.create_artist") => "Create artist",
        (Lang::Pt, "ui.dlg.create_artist") => "Criar artista",
        (Lang::Es, "ui.dlg.create_artist") => "Crear artista",

        (Lang::En, "ui.dlg.folder_path") => "Folder on your computer: {path}",
        (Lang::Pt, "ui.dlg.folder_path") => "Pasta no computador: {path}",
        (Lang::Es, "ui.dlg.folder_path") => "Carpeta en el ordenador: {path}",

        (Lang::En, "ui.dlg.playlist_hint") => "Lower-case letters, numbers and _",
        (Lang::Pt, "ui.dlg.playlist_hint") => "Letras minúsculas, números e _",
        (Lang::Es, "ui.dlg.playlist_hint") => "Letras minúsculas, números y _",

        (Lang::En, "ui.dlg.create_playlist") => "Create playlist",
        (Lang::Pt, "ui.dlg.create_playlist") => "Criar playlist",
        (Lang::Es, "ui.dlg.create_playlist") => "Crear playlist",

        (Lang::En, "ui.dlg.name_needed") => "Use letters or numbers in the name.",
        (Lang::Pt, "ui.dlg.name_needed") => "Use letras ou números no nome.",
        (Lang::Es, "ui.dlg.name_needed") => "Usa letras o números en el nombre.",

        (Lang::En, "ui.dlg.new_category") => "New category ({n}/{max})",
        (Lang::Pt, "ui.dlg.new_category") => "Nova categoria ({n}/{max})",
        (Lang::Es, "ui.dlg.new_category") => "Nueva categoría ({n}/{max})",

        (Lang::En, "ui.dlg.category_needed") => "Type a name for the category.",
        (Lang::Pt, "ui.dlg.category_needed") => "Digite um nome para a categoria.",
        (Lang::Es, "ui.dlg.category_needed") => "Escribe un nombre para la categoría.",

        (Lang::En, "ui.dlg.create_category") => "Create category",
        (Lang::Pt, "ui.dlg.create_category") => "Criar categoria",
        (Lang::Es, "ui.dlg.create_category") => "Crear categoría",

        (Lang::En, "ui.msg.playlist_saved") => "Playlist updated.",
        (Lang::Pt, "ui.msg.playlist_saved") => "Playlist atualizada.",
        (Lang::Es, "ui.msg.playlist_saved") => "Playlist actualizada.",

        (Lang::En, "ui.msg.playlist_created") => "Playlist {name} created.",
        (Lang::Pt, "ui.msg.playlist_created") => "Playlist {name} criada.",
        (Lang::Es, "ui.msg.playlist_created") => "Playlist {name} creada.",

        (Lang::En, "ui.msg.category_created") => "Category {name} created.",
        (Lang::Pt, "ui.msg.category_created") => "Categoria {name} criada.",
        (Lang::Es, "ui.msg.category_created") => "Categoría {name} creada.",

        (Lang::En, "ui.msg.category_saved") => "Category renamed to {name}.",
        (Lang::Pt, "ui.msg.category_saved") => "Categoria renomeada para {name}.",
        (Lang::Es, "ui.msg.category_saved") => "Categoría renombrada a {name}.",

        (Lang::En, "ui.msg.moved") => "{n} clip(s) moved.",
        (Lang::Pt, "ui.msg.moved") => "{n} clipe(s) movido(s).",
        (Lang::Es, "ui.msg.moved") => "{n} clip(s) movido(s).",

        (Lang::En, "ui.msg.playlist_deleted") => "Playlist deleted.",
        (Lang::Pt, "ui.msg.playlist_deleted") => "Playlist apagada.",
        (Lang::Es, "ui.msg.playlist_deleted") => "Playlist eliminada.",

        (Lang::En, "ui.msg.playlist_moved_deleted") => {
            "{n} clip(s) moved and the playlist deleted."
        }
        (Lang::Pt, "ui.msg.playlist_moved_deleted") => "{n} clipe(s) movido(s) e playlist apagada.",
        (Lang::Es, "ui.msg.playlist_moved_deleted") => {
            "{n} clip(s) movido(s) y playlist eliminada."
        }

        (Lang::En, "ui.msg.category_deleted") => "Category deleted.",
        (Lang::Pt, "ui.msg.category_deleted") => "Categoria apagada.",
        (Lang::Es, "ui.msg.category_deleted") => "Categoría eliminada.",

        (Lang::En, "ui.msg.category_moved_deleted") => {
            "{n} clip(s) moved and the category deleted."
        }
        (Lang::Pt, "ui.msg.category_moved_deleted") => {
            "{n} clipe(s) movido(s) e categoria apagada."
        }
        (Lang::Es, "ui.msg.category_moved_deleted") => {
            "{n} clip(s) movido(s) y categoría eliminada."
        }

        (Lang::En, "ui.msg.clip_deleted") => "Clip deleted.",
        (Lang::Pt, "ui.msg.clip_deleted") => "Clipe apagado.",
        (Lang::Es, "ui.msg.clip_deleted") => "Clip eliminado.",

        (Lang::En, "ui.msg.clip_saved") => "Clip updated.",
        (Lang::Pt, "ui.msg.clip_saved") => "Clipe atualizado.",
        (Lang::Es, "ui.msg.clip_saved") => "Clip actualizado.",

        (Lang::En, "ui.msg.ytdlp_installed") => "yt-dlp installed.",
        (Lang::Pt, "ui.msg.ytdlp_installed") => "yt-dlp instalado.",
        (Lang::Es, "ui.msg.ytdlp_installed") => "yt-dlp instalado.",

        (Lang::En, "ui.msg.key_copied") => "Key copied.",
        (Lang::Pt, "ui.msg.key_copied") => "Chave copiada.",
        (Lang::Es, "ui.msg.key_copied") => "Clave copiada.",

        (Lang::En, "ui.msg.cookies_saved") => "Cookie settings saved.",
        (Lang::Pt, "ui.msg.cookies_saved") => "Configuração de cookies salva.",
        (Lang::Es, "ui.msg.cookies_saved") => "Configuración de cookies guardada.",

        (Lang::En, "ui.msg.downloaded") => "{name} saved ({size}).",
        (Lang::Pt, "ui.msg.downloaded") => "{name} salvo ({size}).",
        (Lang::Es, "ui.msg.downloaded") => "{name} guardado ({size}).",

        (Lang::En, "ui.msg.mp3_saved") => "Audio saved as {name}.",
        (Lang::Pt, "ui.msg.mp3_saved") => "Áudio salvo como {name}.",
        (Lang::Es, "ui.msg.mp3_saved") => "Audio guardado como {name}.",

        (Lang::En, "ui.msg.up_to_date") => "You have the newest version ({version}).",
        (Lang::Pt, "ui.msg.up_to_date") => "Você está na versão mais nova ({version}).",
        (Lang::Es, "ui.msg.up_to_date") => "Tienes la versión más reciente ({version}).",

        (Lang::En, "cfg.auto_logout_desc") => "After a while without use",
        (Lang::Pt, "cfg.auto_logout_desc") => "Depois de um tempo sem uso",
        (Lang::Es, "cfg.auto_logout_desc") => "Tras un rato sin uso",

        (Lang::En, "ui.sub.assistants") => {
            "Ask in one sentence and your AI assistant downloads, cuts and organises the clips."
        }
        (Lang::Pt, "ui.sub.assistants") => {
            "Peça em uma frase e o seu assistente de IA baixa, corta e organiza os clipes."
        }
        (Lang::Es, "ui.sub.assistants") => {
            "Pide en una frase y tu asistente de IA descarga, corta y organiza los clips."
        }

        (Lang::En, "ui.dl.recent") => "Recently downloaded",
        (Lang::Pt, "ui.dl.recent") => "Baixados recentemente",
        (Lang::Es, "ui.dl.recent") => "Descargados recientemente",

        (Lang::En, "ui.form.playlist") => "Playlist",
        (Lang::Pt, "ui.form.playlist") => "Playlist",
        (Lang::Es, "ui.form.playlist") => "Playlist",

        (Lang::En, "ui.form.description") => "Description",
        (Lang::Pt, "ui.form.description") => "Descrição",
        (Lang::Es, "ui.form.description") => "Descripción",

        (Lang::En, "ui.cookies.title") => "Account cookies",
        (Lang::Pt, "ui.cookies.title") => "Cookies de conta",
        (Lang::Es, "ui.cookies.title") => "Cookies de cuenta",

        (Lang::En, "ui.pick.cookies") => "Choose the cookies.txt file",
        (Lang::Pt, "ui.pick.cookies") => "Escolha o arquivo cookies.txt",
        (Lang::Es, "ui.pick.cookies") => "Elige el archivo cookies.txt",

        (Lang::En, "ui.pick.video") => "Choose a video (up to 3 hours)",
        (Lang::Pt, "ui.pick.video") => "Escolha um vídeo (até 3 horas)",
        (Lang::Es, "ui.pick.video") => "Elige un video (hasta 3 horas)",

        (Lang::En, "ui.edit.back_to_source") => "Back to the original",
        (Lang::Pt, "ui.edit.back_to_source") => "Voltar ao original",
        (Lang::Es, "ui.edit.back_to_source") => "Volver al original",

        (Lang::En, "ui.split.names") => "{a}, {b}…",
        (Lang::Pt, "ui.split.names") => "{a}, {b}…",
        (Lang::Es, "ui.split.names") => "{a}, {b}…",

        (Lang::En, "ui.split.short") => "This video is 1 minute or shorter. Choose a longer one.",
        (Lang::Pt, "ui.split.short") => "Este vídeo tem 1 minuto ou menos. Escolha um mais longo.",
        (Lang::Es, "ui.split.short") => "Este video dura 1 minuto o menos. Elige uno más largo.",

        (Lang::En, "ui.mcp.choose") => "1. Choose your assistant",
        (Lang::Pt, "ui.mcp.choose") => "1. Escolha o seu assistente",
        (Lang::Es, "ui.mcp.choose") => "1. Elige tu asistente",

        (Lang::En, "ui.mcp.copy_config") => "2. Copy the setup",
        (Lang::Pt, "ui.mcp.copy_config") => "2. Copie a configuração",
        (Lang::Es, "ui.mcp.copy_config") => "2. Copia la configuración",

        (Lang::En, "ui.mcp.restart") => "3. Restart the assistant and ask for something",
        (Lang::Pt, "ui.mcp.restart") => "3. Reinicie o assistente e faça um pedido",
        (Lang::Es, "ui.mcp.restart") => "3. Reinicia el asistente y pide algo",

        (Lang::En, "ui.mcp.works_closed") => "Works even with DoClip closed",
        (Lang::Pt, "ui.mcp.works_closed") => "Funciona mesmo com o DoClip fechado",
        (Lang::Es, "ui.mcp.works_closed") => "Funciona incluso con DoClip cerrado",

        (Lang::En, "ui.mcp.other") => "Other",
        (Lang::Pt, "ui.mcp.other") => "Outro",
        (Lang::Es, "ui.mcp.other") => "Otro",

        (Lang::En, "ui.mcp.copy") => "Copy",
        (Lang::Pt, "ui.mcp.copy") => "Copiar",
        (Lang::Es, "ui.mcp.copy") => "Copiar",

        (Lang::En, "ui.mcp.copied") => "Setup copied.",
        (Lang::Pt, "ui.mcp.copied") => "Configuração copiada.",
        (Lang::Es, "ui.mcp.copied") => "Configuración copiada.",

        (Lang::En, "ui.mcp.where_claude_desktop") => {
            "Paste it in Settings, Developer, Edit Config."
        }
        (Lang::Pt, "ui.mcp.where_claude_desktop") => {
            "Cole em Configurações, Desenvolvedor, Editar configuração."
        }
        (Lang::Es, "ui.mcp.where_claude_desktop") => {
            "Pégalo en Configuración, Desarrollador, Editar configuración."
        }

        (Lang::En, "ui.mcp.where_claude_code") => "Run this command in a terminal.",
        (Lang::Pt, "ui.mcp.where_claude_code") => "Rode este comando em um terminal.",
        (Lang::Es, "ui.mcp.where_claude_code") => "Ejecuta este comando en una terminal.",

        (Lang::En, "ui.mcp.where_cursor") => "Paste it in the file .cursor/mcp.json.",
        (Lang::Pt, "ui.mcp.where_cursor") => "Cole no arquivo .cursor/mcp.json.",
        (Lang::Es, "ui.mcp.where_cursor") => "Pégalo en el archivo .cursor/mcp.json.",

        (Lang::En, "ui.mcp.where_vscode") => "Paste it in the file mcp.json of VS Code.",
        (Lang::Pt, "ui.mcp.where_vscode") => "Cole no arquivo mcp.json do VS Code.",
        (Lang::Es, "ui.mcp.where_vscode") => "Pégalo en el archivo mcp.json de VS Code.",

        (Lang::En, "ui.mcp.where_other") => "Paste it where your assistant keeps its MCP servers.",
        (Lang::Pt, "ui.mcp.where_other") => "Cole onde o seu assistente guarda os servidores MCP.",
        (Lang::Es, "ui.mcp.where_other") => "Pégalo donde tu asistente guarda los servidores MCP.",

        (Lang::En, "ui.mcp.try") => "Try asking",
        (Lang::Pt, "ui.mcp.try") => "Experimente pedir",
        (Lang::Es, "ui.mcp.try") => "Prueba a pedir",

        (Lang::En, "ui.mcp.ask_download") => "Download this link into the shorts playlist",
        (Lang::Pt, "ui.mcp.ask_download") => "Baixe este link na playlist shorts",
        (Lang::Es, "ui.mcp.ask_download") => "Descarga este enlace en la playlist shorts",

        (Lang::En, "ui.mcp.ask_cut") => "Cut from 0:36 to 1:00 in 9:16",
        (Lang::Pt, "ui.mcp.ask_cut") => "Corte de 0:36 a 1:00 em 9:16",
        (Lang::Es, "ui.mcp.ask_cut") => "Corta de 0:36 a 1:00 en 9:16",

        (Lang::En, "ui.mcp.ask_split") => "Split the last video into 60 s",
        (Lang::Pt, "ui.mcp.ask_split") => "Divida o último vídeo em 60 s",
        (Lang::Es, "ui.mcp.ask_split") => "Divide el último video en 60 s",

        (Lang::En, "ui.mcp.ask_rename") => "Rename the clips without a category",
        (Lang::Pt, "ui.mcp.ask_rename") => "Renomeie os clipes sem categoria",
        (Lang::Es, "ui.mcp.ask_rename") => "Renombra los clips sin categoría",

        (Lang::En, "ui.mcp.ask_playlists") => "Download every playlist of this channel as MP3",
        (Lang::Pt, "ui.mcp.ask_playlists") => "Baixe todas as playlists deste canal em MP3",
        (Lang::Es, "ui.mcp.ask_playlists") => "Descarga todas las playlists de este canal en MP3",

        (Lang::En, "ui.mcp.copy_ask") => "Copy this request",
        (Lang::Pt, "ui.mcp.copy_ask") => "Copiar este pedido",
        (Lang::Es, "ui.mcp.copy_ask") => "Copiar esta petición",

        (Lang::En, "ui.mcp.ask_copied") => "Request copied.",
        (Lang::Pt, "ui.mcp.ask_copied") => "Pedido copiado.",
        (Lang::Es, "ui.mcp.ask_copied") => "Petición copiada.",

        (Lang::En, "ui.mcp.http") => "Access over HTTP",
        (Lang::Pt, "ui.mcp.http") => "Acesso por HTTP",
        (Lang::Es, "ui.mcp.http") => "Acceso por HTTP",

        (Lang::En, "ui.mcp.http_hint") => {
            "Only for assistants that cannot open programs. It works on this computer only and stops when DoClip closes."
        }
        (Lang::Pt, "ui.mcp.http_hint") => {
            "Só para assistentes que não abrem programas. Vale apenas neste computador e desliga quando o DoClip fecha."
        }
        (Lang::Es, "ui.mcp.http_hint") => {
            "Solo para asistentes que no abren programas. Funciona solo en este equipo y se apaga al cerrar DoClip."
        }

        (Lang::En, "ui.mcp.address") => "Address",
        (Lang::Pt, "ui.mcp.address") => "Endereço",
        (Lang::Es, "ui.mcp.address") => "Dirección",

        (Lang::En, "ui.mcp.copy_address") => "Copy the address",
        (Lang::Pt, "ui.mcp.copy_address") => "Copiar o endereço",
        (Lang::Es, "ui.mcp.copy_address") => "Copiar la dirección",

        (Lang::En, "ui.mcp.address_copied") => "Address copied.",
        (Lang::Pt, "ui.mcp.address_copied") => "Endereço copiado.",
        (Lang::Es, "ui.mcp.address_copied") => "Dirección copiada.",

        (Lang::En, "ui.mcp.health") => "Test address",
        (Lang::Pt, "ui.mcp.health") => "Endereço de teste",
        (Lang::Es, "ui.mcp.health") => "Dirección de prueba",

        (Lang::En, "ui.mcp.tools") => "What the assistant can do ({n})",
        (Lang::Pt, "ui.mcp.tools") => "O que o assistente consegue fazer ({n})",
        (Lang::Es, "ui.mcp.tools") => "Lo que puede hacer el asistente ({n})",

        (Lang::En, "ui.mcp.resources") => "What it can read",
        (Lang::Pt, "ui.mcp.resources") => "O que ele consegue consultar",
        (Lang::Es, "ui.mcp.resources") => "Lo que puede consultar",

        (Lang::En, "ui.mcp.show") => "Show",
        (Lang::Pt, "ui.mcp.show") => "Mostrar",
        (Lang::Es, "ui.mcp.show") => "Mostrar",

        (Lang::En, "ui.mcp.hide") => "Hide",
        (Lang::Pt, "ui.mcp.hide") => "Esconder",
        (Lang::Es, "ui.mcp.hide") => "Ocultar",

        (Lang::En, "ui.cfg.delete_hint") => "Blocked again when DoClip closes",
        (Lang::Pt, "ui.cfg.delete_hint") => "Volta a ficar bloqueado quando o DoClip fecha",
        (Lang::Es, "ui.cfg.delete_hint") => "Vuelve a bloquearse al cerrar DoClip",

        (Lang::En, "ui.cfg.open") => "Open",
        (Lang::Pt, "ui.cfg.open") => "Abrir",
        (Lang::Es, "ui.cfg.open") => "Abrir",

        (Lang::En, "ui.cfg.new_build") => "A new local build is ready: {build}",
        (Lang::Pt, "ui.cfg.new_build") => "Há uma compilação local nova: {build}",
        (Lang::Es, "ui.cfg.new_build") => "Hay una compilación local nueva: {build}",

        (Lang::En, "ui.cfg.update_restart") => "Update and restart",
        (Lang::Pt, "ui.cfg.update_restart") => "Atualizar e reiniciar",
        (Lang::Es, "ui.cfg.update_restart") => "Actualizar y reiniciar",

        (Lang::En, "ui.cfg.github_off") => "Updates from GitHub are turned off in this build.",
        (Lang::Pt, "ui.cfg.github_off") => {
            "As atualizações pelo GitHub estão desligadas nesta compilação."
        }
        (Lang::Es, "ui.cfg.github_off") => {
            "Las actualizaciones desde GitHub están desactivadas en esta compilación."
        }

        (Lang::En, "ui.cfg.watched_folder") => {
            "Build {build}. Local builds are looked for in {path}."
        }
        (Lang::Pt, "ui.cfg.watched_folder") => {
            "Compilação {build}. Compilações locais são procuradas em {path}."
        }
        (Lang::Es, "ui.cfg.watched_folder") => {
            "Compilación {build}. Las compilaciones locales se buscan en {path}."
        }

        (Lang::En, "ui.auth.create") => "Create account",
        (Lang::Pt, "ui.auth.create") => "Criar conta",
        (Lang::Es, "ui.auth.create") => "Crear cuenta",

        (Lang::En, "ui.auth.sign_in") => "Sign in",
        (Lang::Pt, "ui.auth.sign_in") => "Entrar",
        (Lang::Es, "ui.auth.sign_in") => "Entrar",

        (Lang::En, "ui.auth.back") => "Back to sign in",
        (Lang::Pt, "ui.auth.back") => "Voltar para entrar",
        (Lang::Es, "ui.auth.back") => "Volver a entrar",

        (Lang::En, "ui.auth.recover") => "Recover account",
        (Lang::Pt, "ui.auth.recover") => "Recuperar conta",
        (Lang::Es, "ui.auth.recover") => "Recuperar cuenta",

        (Lang::En, "ui.dlg.delete_locked") => {
            "Deleting is blocked. Allow it in Settings to continue."
        }
        (Lang::Pt, "ui.dlg.delete_locked") => {
            "Apagar está bloqueado. Libere em Configurações para continuar."
        }
        (Lang::Es, "ui.dlg.delete_locked") => {
            "Borrar está bloqueado. Permítelo en Configuración para continuar."
        }

        (Lang::En, "ui.dlg.edit_clip") => "Rename or move",
        (Lang::Pt, "ui.dlg.edit_clip") => "Renomear ou mover",
        (Lang::Es, "ui.dlg.edit_clip") => "Renombrar o mover",

        (Lang::En, "ui.msg.mcp_stopped") => "HTTP access turned off.",
        (Lang::Pt, "ui.msg.mcp_stopped") => "Acesso por HTTP desligado.",
        (Lang::Es, "ui.msg.mcp_stopped") => "Acceso por HTTP desactivado.",

        (Lang::En, "ui.msg.mcp_running") => "HTTP access on at {url}",
        (Lang::Pt, "ui.msg.mcp_running") => "Acesso por HTTP ligado em {url}",
        (Lang::Es, "ui.msg.mcp_running") => "Acceso por HTTP activo en {url}",

        (Lang::En, "ui.msg.language") => "Language: {name}",
        (Lang::Pt, "ui.msg.language") => "Idioma: {name}",
        (Lang::Es, "ui.msg.language") => "Idioma: {name}",

        (Lang::En, "ui.msg.category_limit") => "You already have {max} categories, the limit.",
        (Lang::Pt, "ui.msg.category_limit") => "Você já tem {max} categorias, o limite.",
        (Lang::Es, "ui.msg.category_limit") => "Ya tienes {max} categorías, el límite.",

        (Lang::En, "ui.msg.cookies_cleared") => "Cookies removed.",
        (Lang::Pt, "ui.msg.cookies_cleared") => "Cookies removidos.",
        (Lang::Es, "ui.msg.cookies_cleared") => "Cookies eliminadas.",

        (Lang::En, "ui.msg.delete_on") => "You can delete clips until DoClip closes.",
        (Lang::Pt, "ui.msg.delete_on") => "Você pode apagar clipes até fechar o DoClip.",
        (Lang::Es, "ui.msg.delete_on") => "Puedes borrar clips hasta cerrar DoClip.",

        (Lang::En, "ui.msg.delete_off") => "Deleting is blocked again.",
        (Lang::Pt, "ui.msg.delete_off") => "Apagar está bloqueado de novo.",
        (Lang::Es, "ui.msg.delete_off") => "Borrar vuelve a estar bloqueado.",

        (Lang::En, "ui.msg.upgrade_on") => "Automatic updates are on.",
        (Lang::Pt, "ui.msg.upgrade_on") => "Atualizações automáticas ligadas.",
        (Lang::Es, "ui.msg.upgrade_on") => "Actualizaciones automáticas activadas.",

        (Lang::En, "ui.msg.upgrade_off") => "Automatic updates are off.",
        (Lang::Pt, "ui.msg.upgrade_off") => "Atualizações automáticas desligadas.",
        (Lang::Es, "ui.msg.upgrade_off") => "Actualizaciones automáticas desactivadas.",

        (Lang::En, "ui.msg.release") => "A new version is available: {version}.",
        (Lang::Pt, "ui.msg.release") => "Há uma versão nova: {version}.",
        (Lang::Es, "ui.msg.release") => "Hay una versión nueva: {version}.",

        (Lang::En, "ui.msg.cleaned") => "Old program files removed: {n}.",
        (Lang::Pt, "ui.msg.cleaned") => "Arquivos antigos do programa removidos: {n}.",
        (Lang::Es, "ui.msg.cleaned") => "Archivos antiguos del programa eliminados: {n}.",

        (Lang::En, "ui.msg.local_build") => "A new local build was found: {build}.",
        (Lang::Pt, "ui.msg.local_build") => "Uma compilação local nova foi encontrada: {build}.",
        (Lang::Es, "ui.msg.local_build") => "Se encontró una compilación local nueva: {build}.",

        (Lang::En, "ui.msg.check_failed") => "Could not check for updates: {error}",
        (Lang::Pt, "ui.msg.check_failed") => "Não foi possível procurar atualizações: {error}",
        (Lang::Es, "ui.msg.check_failed") => "No se pudieron buscar actualizaciones: {error}",

        (Lang::En, "ui.msg.upgrade_failed") => "Could not update: {error}",
        (Lang::Pt, "ui.msg.upgrade_failed") => "Não foi possível atualizar: {error}",
        (Lang::Es, "ui.msg.upgrade_failed") => "No se pudo actualizar: {error}",

        (Lang::En, "ui.msg.scanned") => "New files added from the folder: {n}.",
        (Lang::Pt, "ui.msg.scanned") => "Arquivos novos adicionados da pasta: {n}.",
        (Lang::Es, "ui.msg.scanned") => "Archivos nuevos añadidos desde la carpeta: {n}.",

        (Lang::En, "ui.msg.zoom") => "Text size: {n}%.",
        (Lang::Pt, "ui.msg.zoom") => "Tamanho do texto: {n}%.",
        (Lang::Es, "ui.msg.zoom") => "Tamaño del texto: {n}%.",

        (Lang::En, "ui.msg.clip_gone") => "This clip is no longer in the library.",
        (Lang::Pt, "ui.msg.clip_gone") => "Este clipe não está mais na biblioteca.",
        (Lang::Es, "ui.msg.clip_gone") => "Este clip ya no está en la biblioteca.",

        (Lang::En, "ui.msg.file_gone") => "The file is no longer on the computer.",
        (Lang::Pt, "ui.msg.file_gone") => "O arquivo não está mais no computador.",
        (Lang::Es, "ui.msg.file_gone") => "El archivo ya no está en el equipo.",

        (Lang::En, "ui.msg.no_ffmpeg_audio") => "FFmpeg is needed to play audio here.",
        (Lang::Pt, "ui.msg.no_ffmpeg_audio") => "O FFmpeg é necessário para tocar áudio aqui.",
        (Lang::Es, "ui.msg.no_ffmpeg_audio") => "Se necesita FFmpeg para reproducir audio aquí.",

        (Lang::En, "ui.msg.no_ffmpeg_video") => "FFmpeg is needed to play video here.",
        (Lang::Pt, "ui.msg.no_ffmpeg_video") => "O FFmpeg é necessário para tocar vídeo aqui.",
        (Lang::Es, "ui.msg.no_ffmpeg_video") => "Se necesita FFmpeg para reproducir video aquí.",

        (Lang::En, "ui.msg.unplayable") => {
            "This video could not be played. The file may be damaged or in a format FFmpeg does not support."
        }
        (Lang::Pt, "ui.msg.unplayable") => {
            "Não foi possível tocar este vídeo. O arquivo pode estar danificado ou em um formato que o FFmpeg não aceita."
        }
        (Lang::Es, "ui.msg.unplayable") => {
            "No se pudo reproducir este video. El archivo puede estar dañado o en un formato que FFmpeg no admite."
        }

        (Lang::En, "ui.msg.ytdlp_downloading") => "Downloading yt-dlp…",
        (Lang::Pt, "ui.msg.ytdlp_downloading") => "Baixando o yt-dlp…",
        (Lang::Es, "ui.msg.ytdlp_downloading") => "Descargando yt-dlp…",

        (Lang::En, "ui.msg.choose_video") => "Choose a video first.",
        (Lang::Pt, "ui.msg.choose_video") => "Escolha um vídeo antes.",
        (Lang::Es, "ui.msg.choose_video") => "Elige un video antes.",

        (Lang::En, "ui.msg.totp_sign_in") => {
            "Sign in with an account before turning on two-step verification."
        }
        (Lang::Pt, "ui.msg.totp_sign_in") => {
            "Entre com uma conta antes de ligar a verificação em duas etapas."
        }
        (Lang::Es, "ui.msg.totp_sign_in") => {
            "Entra con una cuenta antes de activar la verificación en dos pasos."
        }

        (Lang::En, "ui.msg.totp_on") => "Two-step verification is on.",
        (Lang::Pt, "ui.msg.totp_on") => "Verificação em duas etapas ligada.",
        (Lang::Es, "ui.msg.totp_on") => "Verificación en dos pasos activada.",

        (Lang::En, "ui.msg.totp_off") => "Two-step verification is off.",
        (Lang::Pt, "ui.msg.totp_off") => "Verificação em duas etapas desligada.",
        (Lang::Es, "ui.msg.totp_off") => "Verificación en dos pasos desactivada.",

        (Lang::En, "ui.msg.no_app_path") => "Cannot locate the app: {error}",
        (Lang::Pt, "ui.msg.no_app_path") => "Não foi possível localizar o aplicativo: {error}",
        (Lang::Es, "ui.msg.no_app_path") => "No se pudo localizar la aplicación: {error}",

        (Lang::En, "ui.msg.opening_releases") => "Opening the download page of the latest version…",
        (Lang::Pt, "ui.msg.opening_releases") => {
            "Abrindo a página de download da versão mais recente…"
        }
        (Lang::Es, "ui.msg.opening_releases") => {
            "Abriendo la página de descarga de la versión más reciente…"
        }

        (Lang::En, "ui.msg.download_stopped") => "The download stopped.",
        (Lang::Pt, "ui.msg.download_stopped") => "O download parou.",
        (Lang::Es, "ui.msg.download_stopped") => "La descarga se detuvo.",

        (Lang::En, "ui.split.viewing") => "Watching part {n}",
        (Lang::Pt, "ui.split.viewing") => "Vendo a parte {n}",
        (Lang::Es, "ui.split.viewing") => "Viendo la parte {n}",

        (Lang::En, "ui.cfg.2fa_title") => "Two-step verification",
        (Lang::Pt, "ui.cfg.2fa_title") => "Verificação em duas etapas",
        (Lang::Es, "ui.cfg.2fa_title") => "Verificación en dos pasos",

        (Lang::En, "ui.cfg.2fa_enable") => "Turn on",
        (Lang::Pt, "ui.cfg.2fa_enable") => "Ativar",
        (Lang::Es, "ui.cfg.2fa_enable") => "Activar",

        (Lang::En, "ui.cfg.2fa_disable") => "Turn off",
        (Lang::Pt, "ui.cfg.2fa_disable") => "Desativar",
        (Lang::Es, "ui.cfg.2fa_disable") => "Desactivar",

        (Lang::En, "ui.cfg.2fa_disable_placeholder") => "Password or 6-digit code",
        (Lang::Pt, "ui.cfg.2fa_disable_placeholder") => "Senha ou código de 6 dígitos",
        (Lang::Es, "ui.cfg.2fa_disable_placeholder") => "Contraseña o código de 6 dígitos",

        (Lang::En, "ui.mcp.copy_http") => "Copy HTTP setup",
        (Lang::Pt, "ui.mcp.copy_http") => "Copiar configuração HTTP",
        (Lang::Es, "ui.mcp.copy_http") => "Copiar configuración HTTP",

        (Lang::En, "ui.auth.copied_codes") => "Copied all 5 codes",
        (Lang::Pt, "ui.auth.copied_codes") => "Os 5 códigos foram copiados",
        (Lang::Es, "ui.auth.copied_codes") => "Los 5 códigos se copiaron",

        (Lang::En, "ui.dlg.save") => "Save",
        (Lang::Pt, "ui.dlg.save") => "Salvar",
        (Lang::Es, "ui.dlg.save") => "Guardar",

        (Lang::En, "ui.msg.need_playlist") => "Create a playlist first.",
        (Lang::Pt, "ui.msg.need_playlist") => "Crie uma playlist antes.",
        (Lang::Es, "ui.msg.need_playlist") => "Crea una playlist antes.",

        (Lang::En, "ui.form.format") => "Format",
        (Lang::Pt, "ui.form.format") => "Formato",
        (Lang::Es, "ui.form.format") => "Formato",

        (Lang::En, "ui.auth.password_rules") => "The password does not meet all the rules below.",
        (Lang::Pt, "ui.auth.password_rules") => "A senha não atende a todas as regras abaixo.",
        (Lang::Es, "ui.auth.password_rules") => {
            "La contraseña no cumple todas las reglas de abajo."
        }

        (Lang::En, "ui.auth.name_taken") => "This username is already taken.",
        (Lang::Pt, "ui.auth.name_taken") => "Este usuário já existe.",
        (Lang::Es, "ui.auth.name_taken") => "Este usuario ya existe.",

        (Lang::En, "ui.auth.recover_failed") => "The username or the backup code is wrong.",
        (Lang::Pt, "ui.auth.recover_failed") => "Usuário ou código de recuperação incorreto.",
        (Lang::Es, "ui.auth.recover_failed") => {
            "El usuario o el código de respaldo no es correcto."
        }

        (Lang::En, "ui.dlg.exists") => "A playlist or category with this name already exists.",
        (Lang::Pt, "ui.dlg.exists") => "Já existe uma playlist ou categoria com esse nome.",
        (Lang::Es, "ui.dlg.exists") => "Ya existe una playlist o categoría con ese nombre.",

        (Lang::En, "ui.dlg.file_in_use") => {
            "A file is open in another program. Close it and try again."
        }
        (Lang::Pt, "ui.dlg.file_in_use") => {
            "Um arquivo está aberto em outro programa. Feche e tente de novo."
        }
        (Lang::Es, "ui.dlg.file_in_use") => {
            "Un archivo está abierto en otro programa. Ciérralo e inténtalo de nuevo."
        }

        (Lang::En, "ui.clip.delete_short") => "Delete",
        (Lang::Pt, "ui.clip.delete_short") => "Apagar",
        (Lang::Es, "ui.clip.delete_short") => "Borrar",

        // Mobile interface of design/v2.
        (Lang::En, "mobile.tab_download") => "Download",
        (Lang::Pt, "mobile.tab_download") => "Baixar",
        (Lang::Es, "mobile.tab_download") => "Descargar",
        (Lang::En, "mobile.tab_edit") => "Edit",
        (Lang::Pt, "mobile.tab_edit") => "Editar",
        (Lang::Es, "mobile.tab_edit") => "Editar",
        (Lang::En, "mobile.tab_split") => "60 s",
        (Lang::Pt, "mobile.tab_split") => "60 s",
        (Lang::Es, "mobile.tab_split") => "60 s",
        (Lang::En, "mobile.download_sources") => "31+ sites and any public video page",
        (Lang::Pt, "mobile.download_sources") => "31+ sites e qualquer página de vídeo",
        (Lang::Es, "mobile.download_sources") => "31+ sitios y cualquier página de video",
        (Lang::En, "mobile.back") => "Back",
        (Lang::Pt, "mobile.back") => "Voltar",
        (Lang::Es, "mobile.back") => "Volver",
        (Lang::En, "mobile.add") => "Add",
        (Lang::Pt, "mobile.add") => "Adicionar",
        (Lang::Es, "mobile.add") => "Añadir",
        (Lang::En, "mobile.add_file") => "Add a file from the phone",
        (Lang::Pt, "mobile.add_file") => "Adicionar arquivo do celular",
        (Lang::Es, "mobile.add_file") => "Añadir un archivo del teléfono",
        (Lang::En, "mobile.new_playlist") => "New playlist",
        (Lang::Pt, "mobile.new_playlist") => "Nova playlist",
        (Lang::Es, "mobile.new_playlist") => "Nueva lista",
        (Lang::En, "mobile.new_category") => "New category",
        (Lang::Pt, "mobile.new_category") => "Nova categoria",
        (Lang::Es, "mobile.new_category") => "Nueva categoría",
        (Lang::En, "mobile.name") => "Name",
        (Lang::Pt, "mobile.name") => "Nome",
        (Lang::Es, "mobile.name") => "Nombre",
        (Lang::En, "mobile.playlist") => "Playlist",
        (Lang::Pt, "mobile.playlist") => "Playlist",
        (Lang::Es, "mobile.playlist") => "Lista",
        (Lang::En, "mobile.category") => "Category",
        (Lang::Pt, "mobile.category") => "Categoria",
        (Lang::Es, "mobile.category") => "Categoría",
        (Lang::En, "mobile.create") => "Create",
        (Lang::Pt, "mobile.create") => "Criar",
        (Lang::Es, "mobile.create") => "Crear",
        (Lang::En, "mobile.save") => "Save",
        (Lang::Pt, "mobile.save") => "Salvar",
        (Lang::Es, "mobile.save") => "Guardar",
        (Lang::En, "mobile.delete") => "Delete",
        (Lang::Pt, "mobile.delete") => "Apagar",
        (Lang::Es, "mobile.delete") => "Borrar",
        (Lang::En, "mobile.inside_selected") => "Inside the selected playlist",
        (Lang::Pt, "mobile.inside_selected") => "Dentro da playlist selecionada",
        (Lang::Es, "mobile.inside_selected") => "Dentro de la lista seleccionada",
        (Lang::En, "mobile.playlist_hint") => "Lowercase letters, numbers and _",
        (Lang::Pt, "mobile.playlist_hint") => "Letras minúsculas, números e _",
        (Lang::Es, "mobile.playlist_hint") => "Letras minúsculas, números y _",
        (Lang::En, "mobile.category_hint") => "Letters, numbers and spaces. Up to 100 categories.",
        (Lang::Pt, "mobile.category_hint") => "Letras, números e espaços. Até 100 categorias.",
        (Lang::Es, "mobile.category_hint") => "Letras, números y espacios. Hasta 100 categorías.",
        (Lang::En, "mobile.name_hint") => "4 to 128 characters. No two clips with the same name.",
        (Lang::Pt, "mobile.name_hint") => {
            "De 4 a 128 caracteres. Sem dois clipes com o mesmo nome."
        }
        (Lang::Es, "mobile.name_hint") => {
            "De 4 a 128 caracteres. Sin dos clips con el mismo nombre."
        }
        (Lang::En, "mobile.listen") => "Listen",
        (Lang::Pt, "mobile.listen") => "Ouvir",
        (Lang::Es, "mobile.listen") => "Escuchar",
        (Lang::En, "mobile.split_action") => "Split into 60-second parts",
        (Lang::Pt, "mobile.split_action") => "Dividir em 60 segundos",
        (Lang::Es, "mobile.split_action") => "Dividir en 60 segundos",
        (Lang::En, "mobile.rename_move") => "Rename or move",
        (Lang::Pt, "mobile.rename_move") => "Renomear ou mover",
        (Lang::Es, "mobile.rename_move") => "Renombrar o mover",
        (Lang::En, "mobile.change_category") => "Change category",
        (Lang::Pt, "mobile.change_category") => "Mudar categoria",
        (Lang::Es, "mobile.change_category") => "Cambiar categoría",
        (Lang::En, "mobile.copy_source") => "Copy source link",
        (Lang::Pt, "mobile.copy_source") => "Copiar link de origem",
        (Lang::Es, "mobile.copy_source") => "Copiar enlace de origen",
        (Lang::En, "mobile.clip_actions") => "Actions",
        (Lang::Pt, "mobile.clip_actions") => "Ações",
        (Lang::Es, "mobile.clip_actions") => "Acciones",
        (Lang::En, "mobile.delete_clip_title") => "Delete this clip?",
        (Lang::Pt, "mobile.delete_clip_title") => "Apagar este clipe?",
        (Lang::Es, "mobile.delete_clip_title") => "¿Borrar este clip?",
        (Lang::En, "mobile.delete_clip_body") => {
            "The file is removed from the phone. This cannot be undone."
        }
        (Lang::Pt, "mobile.delete_clip_body") => {
            "O arquivo é apagado do celular. Não dá para desfazer."
        }
        (Lang::Es, "mobile.delete_clip_body") => {
            "El archivo se borra del teléfono. No se puede deshacer."
        }
        (Lang::En, "mobile.delete_playlist_title") => "Delete this playlist?",
        (Lang::Pt, "mobile.delete_playlist_title") => "Apagar esta playlist?",
        (Lang::Es, "mobile.delete_playlist_title") => "¿Borrar esta lista?",
        (Lang::En, "mobile.delete_playlist_body") => {
            "The playlist and the files in it are removed from the phone. This cannot be undone."
        }
        (Lang::Pt, "mobile.delete_playlist_body") => {
            "A playlist e os arquivos dentro dela são apagados do celular. Não dá para desfazer."
        }
        (Lang::Es, "mobile.delete_playlist_body") => {
            "La lista y sus archivos se borran del teléfono. No se puede deshacer."
        }
        (Lang::En, "mobile.clip_count_one") => "1 clip",
        (Lang::Pt, "mobile.clip_count_one") => "1 clipe",
        (Lang::Es, "mobile.clip_count_one") => "1 clip",
        (Lang::En, "mobile.clip_count") => "{} clips",
        (Lang::Pt, "mobile.clip_count") => "{} clipes",
        (Lang::Es, "mobile.clip_count") => "{} clips",
        (Lang::En, "mobile.kind_all") => "All",
        (Lang::Pt, "mobile.kind_all") => "Tudo",
        (Lang::Es, "mobile.kind_all") => "Todo",
        (Lang::En, "mobile.kind_videos") => "Videos",
        (Lang::Pt, "mobile.kind_videos") => "Vídeos",
        (Lang::Es, "mobile.kind_videos") => "Videos",
        (Lang::En, "mobile.kind_audios") => "Audio",
        (Lang::Pt, "mobile.kind_audios") => "Áudios",
        (Lang::Es, "mobile.kind_audios") => "Audios",
        (Lang::En, "mobile.empty_title") => "No clips here yet",
        (Lang::Pt, "mobile.empty_title") => "Nenhum clipe aqui ainda",
        (Lang::Es, "mobile.empty_title") => "Aún no hay clips aquí",
        (Lang::En, "mobile.empty_body") => {
            "Add a file from the phone with the + button, or download one."
        }
        (Lang::Pt, "mobile.empty_body") => {
            "Adicione um arquivo do celular pelo botão +, ou baixe um."
        }
        (Lang::Es, "mobile.empty_body") => {
            "Añade un archivo del teléfono con el botón + o descarga uno."
        }
        (Lang::En, "mobile.delete_on") => "Deleting is on until you close the app",
        (Lang::Pt, "mobile.delete_on") => "Apagar está liberado até fechar o app",
        (Lang::Es, "mobile.delete_on") => "Borrar está activado hasta cerrar la app",
        (Lang::En, "mobile.library_options") => "Library options",
        (Lang::Pt, "mobile.library_options") => "Opções da biblioteca",
        (Lang::Es, "mobile.library_options") => "Opciones de la biblioteca",
        (Lang::En, "mobile.cover_change") => "Change cover image",
        (Lang::Pt, "mobile.cover_change") => "Trocar a capa",
        (Lang::Es, "mobile.cover_change") => "Cambiar la portada",
        (Lang::En, "mobile.cover_remove") => "Remove cover image",
        (Lang::Pt, "mobile.cover_remove") => "Remover a capa",
        (Lang::Es, "mobile.cover_remove") => "Quitar la portada",
        (Lang::En, "mobile.cover_hint") => "PNG, JPG or WebP, 256 to 4096 pixels, up to 5 MB",
        (Lang::Pt, "mobile.cover_hint") => "PNG, JPG ou WebP, de 256 a 4096 pixels, até 5 MB",
        (Lang::Es, "mobile.cover_hint") => "PNG, JPG o WebP, de 256 a 4096 píxeles, hasta 5 MB",
        (Lang::En, "mobile.edit_playlists") => "Edit playlists",
        (Lang::Pt, "mobile.edit_playlists") => "Editar playlists",
        (Lang::Es, "mobile.edit_playlists") => "Editar listas",
        (Lang::En, "mobile.edit_categories") => "Edit categories",
        (Lang::Pt, "mobile.edit_categories") => "Editar categorias",
        (Lang::Es, "mobile.edit_categories") => "Editar categorías",
        (Lang::En, "mobile.delete_playlist") => "Delete playlist",
        (Lang::Pt, "mobile.delete_playlist") => "Apagar playlist",
        (Lang::Es, "mobile.delete_playlist") => "Borrar lista",
        (Lang::En, "mobile.compress") => "Compress files ({})",
        (Lang::Pt, "mobile.compress") => "Comprimir arquivos ({})",
        (Lang::Es, "mobile.compress") => "Comprimir archivos ({})",
        (Lang::En, "mobile.compress_done") => "All files are compressed",
        (Lang::Pt, "mobile.compress_done") => "Todos os arquivos já estão comprimidos",
        (Lang::Es, "mobile.compress_done") => "Todos los archivos ya están comprimidos",
        (Lang::En, "mobile.manage_title") => "Playlists and categories",
        (Lang::Pt, "mobile.manage_title") => "Playlists e categorias",
        (Lang::Es, "mobile.manage_title") => "Listas y categorías",
        (Lang::En, "mobile.playlists") => "Playlists",
        (Lang::Pt, "mobile.playlists") => "Playlists",
        (Lang::Es, "mobile.playlists") => "Listas",
        (Lang::En, "mobile.categories") => "Categories",
        (Lang::Pt, "mobile.categories") => "Categorias",
        (Lang::Es, "mobile.categories") => "Categorías",
        (Lang::En, "mobile.next_playlist") => "Tap to choose another playlist",
        (Lang::Pt, "mobile.next_playlist") => "Toque para escolher outra playlist",
        (Lang::Es, "mobile.next_playlist") => "Toca para elegir otra lista",
        (Lang::En, "mobile.next_category") => "Tap to choose another category",
        (Lang::Pt, "mobile.next_category") => "Toque para escolher outra categoria",
        (Lang::Es, "mobile.next_category") => "Toca para elegir otra categoría",
        (Lang::En, "mobile.destination") => "Destination",
        (Lang::Pt, "mobile.destination") => "Destino",
        (Lang::Es, "mobile.destination") => "Destino",
        (Lang::En, "mobile.move_all") => "Move everything to the destination",
        (Lang::Pt, "mobile.move_all") => "Mover tudo para o destino",
        (Lang::Es, "mobile.move_all") => "Mover todo al destino",
        (Lang::En, "mobile.move_delete") => "Move and delete",
        (Lang::Pt, "mobile.move_delete") => "Mover e apagar",
        (Lang::Es, "mobile.move_delete") => "Mover y borrar",
        (Lang::En, "mobile.moved_to") => "Moved to {}.",
        (Lang::Pt, "mobile.moved_to") => "Movido para {}.",
        (Lang::Es, "mobile.moved_to") => "Movido a {}.",
        (Lang::En, "mobile.category_set") => "Category: {}",
        (Lang::Pt, "mobile.category_set") => "Categoria: {}",
        (Lang::Es, "mobile.category_set") => "Categoría: {}",
        (Lang::En, "mobile.clip_saved") => "Clip updated.",
        (Lang::Pt, "mobile.clip_saved") => "Clipe atualizado.",
        (Lang::Es, "mobile.clip_saved") => "Clip actualizado.",
        (Lang::En, "mobile.clip_deleted") => "Clip deleted.",
        (Lang::Pt, "mobile.clip_deleted") => "Clipe apagado.",
        (Lang::Es, "mobile.clip_deleted") => "Clip borrado.",
        (Lang::En, "mobile.playlist_created") => "Playlist {} created.",
        (Lang::Pt, "mobile.playlist_created") => "Playlist {} criada.",
        (Lang::Es, "mobile.playlist_created") => "Lista {} creada.",
        (Lang::En, "mobile.playlist_deleted") => "Playlist deleted.",
        (Lang::Pt, "mobile.playlist_deleted") => "Playlist apagada.",
        (Lang::Es, "mobile.playlist_deleted") => "Lista borrada.",
        (Lang::En, "mobile.playlist_renamed") => "Playlist renamed.",
        (Lang::Pt, "mobile.playlist_renamed") => "Playlist renomeada.",
        (Lang::Es, "mobile.playlist_renamed") => "Lista renombrada.",
        (Lang::En, "mobile.category_created") => "Category {} created.",
        (Lang::Pt, "mobile.category_created") => "Categoria {} criada.",
        (Lang::Es, "mobile.category_created") => "Categoría {} creada.",
        (Lang::En, "mobile.category_renamed") => "Category renamed to {}.",
        (Lang::Pt, "mobile.category_renamed") => "Categoria renomeada para {}.",
        (Lang::Es, "mobile.category_renamed") => "Categoría renombrada a {}.",
        (Lang::En, "mobile.category_deleted") => "Category deleted.",
        (Lang::Pt, "mobile.category_deleted") => "Categoria apagada.",
        (Lang::Es, "mobile.category_deleted") => "Categoría borrada.",
        (Lang::En, "mobile.items_moved") => "Clips moved: {}.",
        (Lang::Pt, "mobile.items_moved") => "Clipes movidos: {}.",
        (Lang::Es, "mobile.items_moved") => "Clips movidos: {}.",
        (Lang::En, "mobile.cover_updated") => "Cover of {} updated.",
        (Lang::Pt, "mobile.cover_updated") => "Capa de {} atualizada.",
        (Lang::Es, "mobile.cover_updated") => "Portada de {} actualizada.",
        (Lang::En, "mobile.cover_removed") => "Cover removed.",
        (Lang::Pt, "mobile.cover_removed") => "Capa removida.",
        (Lang::Es, "mobile.cover_removed") => "Portada quitada.",
        (Lang::En, "mobile.link_copied") => "Link copied.",
        (Lang::Pt, "mobile.link_copied") => "Link copiado.",
        (Lang::Es, "mobile.link_copied") => "Enlace copiado.",
        (Lang::En, "mobile.showing_playlist") => "Showing playlist {}.",
        (Lang::Pt, "mobile.showing_playlist") => "Mostrando a playlist {}.",
        (Lang::Es, "mobile.showing_playlist") => "Mostrando la lista {}.",
        (Lang::En, "mobile.compress_none") => "All files are already compressed.",
        (Lang::Pt, "mobile.compress_none") => "Todos os arquivos já estão comprimidos.",
        (Lang::Es, "mobile.compress_none") => "Todos los archivos ya están comprimidos.",
        (Lang::En, "mobile.compress_summary") => {
            "Files compressed: {done}. Space saved: {saved}. Already done: {skipped}."
        }
        (Lang::Pt, "mobile.compress_summary") => {
            "Arquivos comprimidos: {done}. Espaço liberado: {saved}. Já estavam prontos: {skipped}."
        }
        (Lang::Es, "mobile.compress_summary") => {
            "Archivos comprimidos: {done}. Espacio liberado: {saved}. Ya estaban listos: {skipped}."
        }
        (Lang::En, "mobile.compress_failed") => "Files that could not be compressed: {}.",
        (Lang::Pt, "mobile.compress_failed") => "Arquivos que não puderam ser comprimidos: {}.",
        (Lang::Es, "mobile.compress_failed") => "Archivos que no se pudieron comprimir: {}.",
        (Lang::En, "mobile.delete_off") => "Deleting is off. Turn it on in Settings.",
        (Lang::Pt, "mobile.delete_off") => "Apagar está desligado. Ative nas Configurações.",
        (Lang::Es, "mobile.delete_off") => "Borrar está desactivado. Actívalo en Configuración.",

        (Lang::En, "mobile.paste_link") => "Paste the link",
        (Lang::Pt, "mobile.paste_link") => "Cole o link",
        (Lang::Es, "mobile.paste_link") => "Pega el enlace",
        (Lang::En, "mobile.video_link") => "Video link",
        (Lang::Pt, "mobile.video_link") => "Link do vídeo",
        (Lang::Es, "mobile.video_link") => "Enlace del video",
        (Lang::En, "mobile.link_unknown") => "Link not recognised",
        (Lang::Pt, "mobile.link_unknown") => "Link não reconhecido",
        (Lang::Es, "mobile.link_unknown") => "Enlace no reconocido",
        (Lang::En, "mobile.link_empty") => "Paste the link first.",
        (Lang::Pt, "mobile.link_empty") => "Cole o link primeiro.",
        (Lang::Es, "mobile.link_empty") => "Pega primero el enlace.",
        (Lang::En, "mobile.download_video") => "Download video",
        (Lang::Pt, "mobile.download_video") => "Baixar vídeo",
        (Lang::Es, "mobile.download_video") => "Descargar video",
        (Lang::En, "mobile.download_audio") => "Download audio",
        (Lang::Pt, "mobile.download_audio") => "Baixar áudio",
        (Lang::Es, "mobile.download_audio") => "Descargar audio",
        (Lang::En, "mobile.video_mp4") => "MP4 video",
        (Lang::Pt, "mobile.video_mp4") => "Vídeo MP4",
        (Lang::Es, "mobile.video_mp4") => "Video MP4",
        (Lang::En, "mobile.audio_mp3") => "MP3 audio",
        (Lang::Pt, "mobile.audio_mp3") => "Áudio MP3",
        (Lang::Es, "mobile.audio_mp3") => "Audio MP3",
        (Lang::En, "mobile.reading_link") => "Reading the link…",
        (Lang::Pt, "mobile.reading_link") => "Lendo o link…",
        (Lang::Es, "mobile.reading_link") => "Leyendo el enlace…",
        (Lang::En, "mobile.downloading") => "Downloading",
        (Lang::Pt, "mobile.downloading") => "Baixando",
        (Lang::Es, "mobile.downloading") => "Descargando",
        (Lang::En, "mobile.keep_open") => "Keep DoClip open until it finishes",
        (Lang::Pt, "mobile.keep_open") => "Mantenha o DoClip aberto até terminar",
        (Lang::Es, "mobile.keep_open") => "Deja DoClip abierto hasta que termine",
        (Lang::En, "mobile.continues_here") => {
            "You can switch screens. The download continues here."
        }
        (Lang::Pt, "mobile.continues_here") => "Pode trocar de tela. O download continua aqui.",
        (Lang::Es, "mobile.continues_here") => {
            "Puedes cambiar de pantalla. La descarga sigue aquí."
        }
        (Lang::En, "mobile.try_again") => "Try again",
        (Lang::Pt, "mobile.try_again") => "Tentar de novo",
        (Lang::Es, "mobile.try_again") => "Reintentar",
        (Lang::En, "mobile.recent_downloads") => "Recently downloaded",
        (Lang::Pt, "mobile.recent_downloads") => "Baixados recentemente",
        (Lang::Es, "mobile.recent_downloads") => "Descargados recientemente",
        (Lang::En, "mobile.need_playlist") => {
            "Create a playlist in the library before downloading."
        }
        (Lang::Pt, "mobile.need_playlist") => "Crie uma playlist na biblioteca antes de baixar.",
        (Lang::Es, "mobile.need_playlist") => {
            "Crea una playlist en la biblioteca antes de descargar."
        }
        (Lang::En, "mobile.download_running") => "Wait for the current download to finish.",
        (Lang::Pt, "mobile.download_running") => "Espere o download atual terminar.",
        (Lang::Es, "mobile.download_running") => "Espera a que termine la descarga actual.",
        (Lang::En, "mobile.download_failed") => "The download did not finish",
        (Lang::Pt, "mobile.download_failed") => "O download não terminou",
        (Lang::Es, "mobile.download_failed") => "La descarga no terminó",
        (Lang::En, "mobile.downloaded") => "{name} saved ({size}).",
        (Lang::Pt, "mobile.downloaded") => "{name} salvo ({size}).",
        (Lang::Es, "mobile.downloaded") => "{name} guardado ({size}).",
        (Lang::En, "mobile.shared_link") => "Link received. Tap Download.",
        (Lang::Pt, "mobile.shared_link") => "Link recebido. Toque em Baixar.",
        (Lang::Es, "mobile.shared_link") => "Enlace recibido. Toca Descargar.",
        (Lang::En, "mobile.name_rule") => "Names need 4 to 128 characters.",
        (Lang::Pt, "mobile.name_rule") => "O nome precisa ter de 4 a 128 caracteres.",
        (Lang::Es, "mobile.name_rule") => "El nombre necesita de 4 a 128 caracteres.",
        (Lang::En, "mobile.drag_hint") => "Drag the handles",
        (Lang::Pt, "mobile.drag_hint") => "Arraste as alças",
        (Lang::Es, "mobile.drag_hint") => "Arrastra los tiradores",
        (Lang::En, "mobile.trim_start") => "Cut start",
        (Lang::Pt, "mobile.trim_start") => "Início do corte",
        (Lang::Es, "mobile.trim_start") => "Inicio del corte",
        (Lang::En, "mobile.trim_end") => "Cut end",
        (Lang::Pt, "mobile.trim_end") => "Fim do corte",
        (Lang::Es, "mobile.trim_end") => "Fin del corte",
        (Lang::En, "mobile.saving") => "Saving…",
        (Lang::Pt, "mobile.saving") => "Salvando…",
        (Lang::Es, "mobile.saving") => "Guardando…",
        (Lang::En, "mobile.splitting") => "Splitting…",
        (Lang::Pt, "mobile.splitting") => "Cortando…",
        (Lang::Es, "mobile.splitting") => "Dividiendo…",
        (Lang::En, "mobile.saved_clip") => "Saved: {}",
        (Lang::Pt, "mobile.saved_clip") => "Salvo: {}",
        (Lang::Es, "mobile.saved_clip") => "Guardado: {}",
        (Lang::En, "mobile.split_saved") => "{} clips saved",
        (Lang::Pt, "mobile.split_saved") => "{} clipes salvos",
        (Lang::Es, "mobile.split_saved") => "{} clips guardados",
        (Lang::En, "mobile.imported") => "{} added to the library.",
        (Lang::Pt, "mobile.imported") => "{} adicionado à biblioteca.",
        (Lang::Es, "mobile.imported") => "{} añadido a la biblioteca.",
        (Lang::En, "mobile.check_all") => "Check all",
        (Lang::Pt, "mobile.check_all") => "Marcar todas",
        (Lang::Es, "mobile.check_all") => "Marcar todas",
        (Lang::En, "mobile.uncheck_all") => "Uncheck all",
        (Lang::Pt, "mobile.uncheck_all") => "Desmarcar todas",
        (Lang::Es, "mobile.uncheck_all") => "Desmarcar todas",
        (Lang::En, "mobile.part") => "Part",
        (Lang::Pt, "mobile.part") => "Parte",
        (Lang::Es, "mobile.part") => "Parte",
        (Lang::En, "mobile.selected_count") => "{n} of {total} selected",
        (Lang::Pt, "mobile.selected_count") => "{n} de {total} marcadas",
        (Lang::Es, "mobile.selected_count") => "{n} de {total} marcadas",
        (Lang::En, "mobile.create_one") => "Create 1 clip",
        (Lang::Pt, "mobile.create_one") => "Criar 1 clipe",
        (Lang::Es, "mobile.create_one") => "Crear 1 clip",
        (Lang::En, "mobile.today") => "Today",
        (Lang::Pt, "mobile.today") => "Hoje",
        (Lang::Es, "mobile.today") => "Hoy",
        (Lang::En, "mobile.yesterday") => "Yesterday",
        (Lang::Pt, "mobile.yesterday") => "Ontem",
        (Lang::Es, "mobile.yesterday") => "Ayer",
        (Lang::En, "mobile.h_download") => "Downloaded at {}",
        (Lang::Pt, "mobile.h_download") => "Baixado às {}",
        (Lang::Es, "mobile.h_download") => "Descargado a las {}",
        (Lang::En, "mobile.h_edit") => "Cut at {}",
        (Lang::Pt, "mobile.h_edit") => "Corte às {}",
        (Lang::Es, "mobile.h_edit") => "Recorte a las {}",
        (Lang::En, "mobile.h_split") => "60-second part at {}",
        (Lang::Pt, "mobile.h_split") => "Parte de 60 segundos às {}",
        (Lang::Es, "mobile.h_split") => "Parte de 60 segundos a las {}",
        (Lang::En, "mobile.h_audio") => "MP3 audio at {}",
        (Lang::Pt, "mobile.h_audio") => "Áudio MP3 às {}",
        (Lang::Es, "mobile.h_audio") => "Audio MP3 a las {}",
        (Lang::En, "mobile.h_upload") => "Added at {}",
        (Lang::Pt, "mobile.h_upload") => "Adicionado às {}",
        (Lang::Es, "mobile.h_upload") => "Añadido a las {}",
        (Lang::En, "mobile.h_renamed") => "Renamed at {}",
        (Lang::Pt, "mobile.h_renamed") => "Renomeado às {}",
        (Lang::Es, "mobile.h_renamed") => "Renombrado a las {}",
        (Lang::En, "mobile.h_moved") => "Moved at {}",
        (Lang::Pt, "mobile.h_moved") => "Movido às {}",
        (Lang::Es, "mobile.h_moved") => "Movido a las {}",
        (Lang::En, "mobile.h_deleted") => "Deleted at {}",
        (Lang::Pt, "mobile.h_deleted") => "Apagado às {}",
        (Lang::Es, "mobile.h_deleted") => "Eliminado a las {}",
        (Lang::En, "mobile.h_compressed") => "Made smaller at {}",
        (Lang::Pt, "mobile.h_compressed") => "Comprimido às {}",
        (Lang::Es, "mobile.h_compressed") => "Comprimido a las {}",
        (Lang::En, "mobile.h_other") => "Activity at {}",
        (Lang::Pt, "mobile.h_other") => "Atividade às {}",
        (Lang::Es, "mobile.h_other") => "Actividad a las {}",
        (Lang::En, "mobile.h_vault_created") => "Playlist {} created",
        (Lang::Pt, "mobile.h_vault_created") => "Playlist {} criada",
        (Lang::Es, "mobile.h_vault_created") => "Playlist {} creada",
        (Lang::En, "mobile.h_vault_updated") => "Playlist {} changed",
        (Lang::Pt, "mobile.h_vault_updated") => "Playlist {} alterada",
        (Lang::Es, "mobile.h_vault_updated") => "Playlist {} modificada",
        (Lang::En, "mobile.h_vault_deleted") => "Playlist {} deleted",
        (Lang::Pt, "mobile.h_vault_deleted") => "Playlist {} apagada",
        (Lang::Es, "mobile.h_vault_deleted") => "Playlist {} eliminada",
        (Lang::En, "mobile.h_vault_cover_updated") => "New cover for the playlist {}",
        (Lang::Pt, "mobile.h_vault_cover_updated") => "Nova capa na playlist {}",
        (Lang::Es, "mobile.h_vault_cover_updated") => "Nueva portada en la playlist {}",
        (Lang::En, "mobile.h_vault_cover_removed") => "Cover of the playlist {} removed",
        (Lang::Pt, "mobile.h_vault_cover_removed") => "Capa da playlist {} removida",
        (Lang::Es, "mobile.h_vault_cover_removed") => "Portada de la playlist {} quitada",
        (Lang::En, "mobile.h_vault_assets_moved") => "Clips moved out of the playlist {}",
        (Lang::Pt, "mobile.h_vault_assets_moved") => "Clipes saíram da playlist {}",
        (Lang::Es, "mobile.h_vault_assets_moved") => "Los clips salieron de la playlist {}",
        (Lang::En, "mobile.h_category_created") => "Category {} created",
        (Lang::Pt, "mobile.h_category_created") => "Categoria {} criada",
        (Lang::Es, "mobile.h_category_created") => "Categoría {} creada",
        (Lang::En, "mobile.h_category_updated") => "Category {} changed",
        (Lang::Pt, "mobile.h_category_updated") => "Categoria {} alterada",
        (Lang::Es, "mobile.h_category_updated") => "Categoría {} modificada",
        (Lang::En, "mobile.h_category_deleted") => "Category {} deleted",
        (Lang::Pt, "mobile.h_category_deleted") => "Categoria {} apagada",
        (Lang::Es, "mobile.h_category_deleted") => "Categoría {} eliminada",
        (Lang::En, "mobile.h_category_assets_moved") => "Clips moved out of the category {}",
        (Lang::Pt, "mobile.h_category_assets_moved") => "Clipes saíram da categoria {}",
        (Lang::Es, "mobile.h_category_assets_moved") => "Los clips salieron de la categoría {}",
        (Lang::En, "mobile.h_user_registered") => "Account {} created",
        (Lang::Pt, "mobile.h_user_registered") => "Conta {} criada",
        (Lang::Es, "mobile.h_user_registered") => "Cuenta {} creada",
        (Lang::En, "mobile.h_password_reset") => "Password of {} changed with a recovery code",
        (Lang::Pt, "mobile.h_password_reset") => "Senha de {} trocada com um código de recuperação",
        (Lang::Es, "mobile.h_password_reset") => {
            "Contraseña de {} cambiada con un código de recuperación"
        }
        (Lang::En, "mobile.h_totp_enabled") => "Two-step sign-in turned on for {}",
        (Lang::Pt, "mobile.h_totp_enabled") => "Verificação em duas etapas ligada para {}",
        (Lang::Es, "mobile.h_totp_enabled") => "Verificación en dos pasos activada para {}",
        (Lang::En, "mobile.h_totp_disabled") => "Two-step sign-in turned off for {}",
        (Lang::Pt, "mobile.h_totp_disabled") => "Verificação em duas etapas desligada para {}",
        (Lang::Es, "mobile.h_totp_disabled") => "Verificación en dos pasos desactivada para {}",
        (Lang::En, "mobile.auto_logout_desc") => "After a while without use",
        (Lang::Pt, "mobile.auto_logout_desc") => "Depois de um tempo sem uso",
        (Lang::Es, "mobile.auto_logout_desc") => "Tras un rato sin uso",
        (Lang::En, "mobile.delete_hint") => "Locks again when you close the app",
        (Lang::Pt, "mobile.delete_hint") => "Volta a ficar bloqueado ao fechar o app",
        (Lang::Es, "mobile.delete_hint") => "Se bloquea de nuevo al cerrar la app",
        (Lang::En, "mobile.program") => "Program",
        (Lang::Pt, "mobile.program") => "Programa",
        (Lang::Es, "mobile.program") => "Programa",
        (Lang::En, "mobile.update_downloader") => "Update the downloader",
        (Lang::Pt, "mobile.update_downloader") => "Atualizar baixador",
        (Lang::Es, "mobile.update_downloader") => "Actualizar el descargador",
        (Lang::En, "mobile.update_downloader_hint") => "Fixes links that stopped opening",
        (Lang::Pt, "mobile.update_downloader_hint") => "Resolve links que pararam de abrir",
        (Lang::Es, "mobile.update_downloader_hint") => "Arregla enlaces que dejaron de abrirse",
        (Lang::En, "mobile.password_or_code") => "Password or 6-digit code",
        (Lang::Pt, "mobile.password_or_code") => "Senha ou código de 6 dígitos",
        (Lang::Es, "mobile.password_or_code") => "Contraseña o código de 6 dígitos",
        (Lang::En, "mobile.language_set") => "Language: {}",
        (Lang::Pt, "mobile.language_set") => "Idioma: {}",
        (Lang::Es, "mobile.language_set") => "Idioma: {}",
        (Lang::En, "mobile.delete_now_on") => "You can delete clips until you close the app.",
        (Lang::Pt, "mobile.delete_now_on") => "Você pode apagar clipes até fechar o app.",
        (Lang::Es, "mobile.delete_now_on") => "Puedes eliminar clips hasta cerrar la app.",
        (Lang::En, "mobile.delete_now_off") => "Deleting is locked again.",
        (Lang::Pt, "mobile.delete_now_off") => "Apagar está bloqueado de novo.",
        (Lang::Es, "mobile.delete_now_off") => "Eliminar vuelve a estar bloqueado.",
        (Lang::En, "mobile.upgrade_on") => "Automatic updates are on.",
        (Lang::Pt, "mobile.upgrade_on") => "Atualizações automáticas ligadas.",
        (Lang::Es, "mobile.upgrade_on") => "Actualizaciones automáticas activadas.",
        (Lang::En, "mobile.upgrade_off") => "Automatic updates are off.",
        (Lang::Pt, "mobile.upgrade_off") => "Atualizações automáticas desligadas.",
        (Lang::Es, "mobile.upgrade_off") => "Actualizaciones automáticas desactivadas.",
        (Lang::En, "mobile.auto_logout_set") => "Sign out by itself: {}",
        (Lang::Pt, "mobile.auto_logout_set") => "Sair sozinho: {}",
        (Lang::Es, "mobile.auto_logout_set") => "Cerrar sesión solo: {}",
        (Lang::En, "mobile.key_copied") => "Key copied.",
        (Lang::Pt, "mobile.key_copied") => "Chave copiada.",
        (Lang::Es, "mobile.key_copied") => "Clave copiada.",
        (Lang::En, "mobile.two_step_enabled") => "Two-step sign-in is on.",
        (Lang::Pt, "mobile.two_step_enabled") => "Verificação em duas etapas ligada.",
        (Lang::Es, "mobile.two_step_enabled") => "Verificación en dos pasos activada.",
        (Lang::En, "mobile.two_step_disabled") => "Two-step sign-in is off.",
        (Lang::Pt, "mobile.two_step_disabled") => "Verificação em duas etapas desligada.",
        (Lang::Es, "mobile.two_step_disabled") => "Verificación en dos pasos desactivada.",
        (Lang::En, "mobile.sign_in_first") => "Sign in with an account before turning this on.",
        (Lang::Pt, "mobile.sign_in_first") => "Entre com uma conta antes de ativar.",
        (Lang::Es, "mobile.sign_in_first") => "Entra con una cuenta antes de activarlo.",
        (Lang::En, "mobile.all_categories") => "All categories",
        (Lang::Pt, "mobile.all_categories") => "Todas as categorias",
        (Lang::Es, "mobile.all_categories") => "Todas las categorías",
        (Lang::En, "mobile.username_hint") => "4 to 16 lowercase letters",
        (Lang::Pt, "mobile.username_hint") => "De 4 a 16 letras minúsculas",
        (Lang::Es, "mobile.username_hint") => "De 4 a 16 letras minúsculas",
        (Lang::En, "mobile.wrong_login") => "Wrong username or password.",
        (Lang::Pt, "mobile.wrong_login") => "Usuário ou senha incorretos.",
        (Lang::Es, "mobile.wrong_login") => "Usuario o contraseña incorrectos.",
        (Lang::En, "mobile.codes_copied") => "Codes copied.",
        (Lang::Pt, "mobile.codes_copied") => "Códigos copiados.",
        (Lang::Es, "mobile.codes_copied") => "Códigos copiados.",
        (Lang::En, "mobile.codes_header") => "DoClip recovery codes (@{}):",
        (Lang::Pt, "mobile.codes_header") => "Códigos de recuperação do DoClip (@{}):",
        (Lang::Es, "mobile.codes_header") => "Códigos de recuperación de DoClip (@{}):",
        (Lang::En, "mobile.now_playing") => "Now playing",
        (Lang::Pt, "mobile.now_playing") => "Tocando agora",
        (Lang::Es, "mobile.now_playing") => "Reproduciendo",
        (Lang::En, "mobile.seek") => "Position",
        (Lang::Pt, "mobile.seek") => "Posição",
        (Lang::Es, "mobile.seek") => "Posición",
        (Lang::En, "mobile.speed") => "Playback speed",
        (Lang::Pt, "mobile.speed") => "Velocidade",
        (Lang::Es, "mobile.speed") => "Velocidad",
        (Lang::En, "mobile.err_picker") => "The video picker did not open.",
        (Lang::Pt, "mobile.err_picker") => "Não foi possível abrir o seletor de vídeos.",
        (Lang::Es, "mobile.err_picker") => "No se pudo abrir el selector de videos.",
        (Lang::En, "mobile.err_image_picker") => "The image picker did not open.",
        (Lang::Pt, "mobile.err_image_picker") => "Não foi possível abrir o seletor de imagens.",
        (Lang::Es, "mobile.err_image_picker") => "No se pudo abrir el selector de imágenes.",
        (Lang::En, "mobile.err_cover_too_large") => "The cover image is over 5 MB.",
        (Lang::Pt, "mobile.err_cover_too_large") => "A imagem da capa passa de 5 MB.",
        (Lang::Es, "mobile.err_cover_too_large") => "La imagen de portada supera los 5 MB.",
        (Lang::En, "mobile.err_cover_import") => "The cover image could not be added.",
        (Lang::Pt, "mobile.err_cover_import") => "Não foi possível adicionar a capa.",
        (Lang::Es, "mobile.err_cover_import") => "No se pudo añadir la portada.",
        (Lang::En, "mobile.err_too_long") => "This video is longer than 3 hours.",
        (Lang::Pt, "mobile.err_too_long") => "Este vídeo tem mais de 3 horas.",
        (Lang::Es, "mobile.err_too_long") => "Este video dura más de 3 horas.",
        (Lang::En, "mobile.err_not_video") => {
            "Only videos and MP3 audio can be added to the library."
        }
        (Lang::Pt, "mobile.err_not_video") => "Só vídeos e áudios MP3 entram na biblioteca.",
        (Lang::Es, "mobile.err_not_video") => "Solo entran en la biblioteca videos y audios MP3.",
        (Lang::En, "mobile.err_needs_video") => "This file has no video.",
        (Lang::Pt, "mobile.err_needs_video") => "Este arquivo não tem vídeo.",
        (Lang::Es, "mobile.err_needs_video") => "Este archivo no tiene video.",
        (Lang::En, "mobile.err_import") => "The file could not be added.",
        (Lang::Pt, "mobile.err_import") => "Não foi possível adicionar o arquivo.",
        (Lang::Es, "mobile.err_import") => "No se pudo añadir el archivo.",
        (Lang::En, "mobile.err_cut") => "The clip could not be saved.",
        (Lang::Pt, "mobile.err_cut") => "Não foi possível salvar o clipe.",
        (Lang::Es, "mobile.err_cut") => "No se pudo guardar el clip.",
        (Lang::En, "mobile.err_split") => "The parts could not be saved.",
        (Lang::Pt, "mobile.err_split") => "Não foi possível salvar as partes.",
        (Lang::Es, "mobile.err_split") => "No se pudieron guardar las partes.",
        (Lang::En, "mobile.err_split_length") => {
            "Choose a video longer than 1 minute, up to 3 hours."
        }
        (Lang::Pt, "mobile.err_split_length") => {
            "Escolha um vídeo com mais de 1 minuto, até 3 horas."
        }
        (Lang::Es, "mobile.err_split_length") => {
            "Elige un video de más de 1 minuto, hasta 3 horas."
        }
        (Lang::En, "mobile.err_playback") => "This file could not be played.",
        (Lang::Pt, "mobile.err_playback") => "Não foi possível tocar este arquivo.",
        (Lang::Es, "mobile.err_playback") => "No se pudo reproducir este archivo.",
        (Lang::En, "mobile.err_speed") => "The speed could not be changed.",
        (Lang::Pt, "mobile.err_speed") => "Não foi possível mudar a velocidade.",
        (Lang::Es, "mobile.err_speed") => "No se pudo cambiar la velocidad.",
        (Lang::En, "mobile.err_open_link") => "The release page did not open.",
        (Lang::Pt, "mobile.err_open_link") => "Não foi possível abrir a página da versão.",
        (Lang::Es, "mobile.err_open_link") => "No se pudo abrir la página de la versión.",
        (Lang::En, "mobile.downloader_updating") => "Updating the downloader…",
        (Lang::Pt, "mobile.downloader_updating") => "Atualizando o baixador…",
        (Lang::Es, "mobile.downloader_updating") => "Actualizando el descargador…",
        (Lang::En, "mobile.downloader_updated") => "Downloader updated to {}.",
        (Lang::Pt, "mobile.downloader_updated") => "Baixador atualizado para {}.",
        (Lang::Es, "mobile.downloader_updated") => "Descargador actualizado a {}.",
        (Lang::En, "mobile.downloader_failed") => "The downloader could not be updated.",
        (Lang::Pt, "mobile.downloader_failed") => "Não foi possível atualizar o baixador.",
        (Lang::Es, "mobile.downloader_failed") => "No se pudo actualizar el descargador.",

        (Lang::En, "mobile.auto_upgrade") => "Automatic updates",
        (Lang::Pt, "mobile.auto_upgrade") => "Atualizações automáticas",
        (Lang::Es, "mobile.auto_upgrade") => "Actualizaciones automáticas",
        (Lang::En, "mobile.auto_upgrade_hint") => {
            "Looks for a new version when you sign in and every hour"
        }
        (Lang::Pt, "mobile.auto_upgrade_hint") => "Procura uma versão nova ao entrar e a cada hora",
        (Lang::Es, "mobile.auto_upgrade_hint") => "Busca una versión nueva al entrar y cada hora",
        (Lang::En, "mobile.account_security") => "Account and security",
        (Lang::Pt, "mobile.account_security") => "Conta e segurança",
        (Lang::Es, "mobile.account_security") => "Cuenta y seguridad",
        (Lang::En, "mobile.two_step_on_hint") => {
            "On. A code from your phone is asked when you sign in"
        }
        (Lang::Pt, "mobile.two_step_on_hint") => "Ligada. Um código do celular é pedido ao entrar",
        (Lang::Es, "mobile.two_step_on_hint") => "Activada. Al entrar se pide un código del móvil",
        (Lang::En, "mobile.two_step_off_hint") => {
            "Off. Ask for a code from your phone when signing in"
        }
        (Lang::Pt, "mobile.two_step_off_hint") => "Desligada. Peça um código do celular ao entrar",
        (Lang::Es, "mobile.two_step_off_hint") => "Desactivada. Pide un código del móvil al entrar",
        (Lang::En, "mobile.copy_key") => "Copy the key",
        (Lang::Pt, "mobile.copy_key") => "Copiar a chave",
        (Lang::Es, "mobile.copy_key") => "Copiar la clave",
        (Lang::En, "mobile.sign_in_title") => "Login",
        (Lang::Pt, "mobile.sign_in_title") => "Login",
        (Lang::Es, "mobile.sign_in_title") => "Login",
        (Lang::En, "mobile.create_title") => "Create your account",
        (Lang::Pt, "mobile.create_title") => "Crie sua conta",
        (Lang::Es, "mobile.create_title") => "Crea tu cuenta",
        (Lang::En, "mobile.recover_title") => "Recover your account",
        (Lang::Pt, "mobile.recover_title") => "Recupere sua conta",
        (Lang::Es, "mobile.recover_title") => "Recupera tu cuenta",
        (Lang::En, "mobile.recover_note") => {
            "Use one of your recovery codes to choose a new password."
        }
        (Lang::Pt, "mobile.recover_note") => {
            "Use um dos seus códigos de recuperação para escolher uma nova senha."
        }
        (Lang::Es, "mobile.recover_note") => {
            "Usa uno de tus códigos de recuperación para elegir una contraseña nueva."
        }
        (Lang::En, "mobile.recovery_code") => "Recovery code",
        (Lang::Pt, "mobile.recovery_code") => "Código de recuperação",
        (Lang::Es, "mobile.recovery_code") => "Código de recuperación",
        (Lang::En, "mobile.new_password") => "New password",
        (Lang::Pt, "mobile.new_password") => "Nova senha",
        (Lang::Es, "mobile.new_password") => "Nueva contraseña",
        (Lang::En, "mobile.recover_submit") => "Recover account",
        (Lang::Pt, "mobile.recover_submit") => "Recuperar conta",
        (Lang::Es, "mobile.recover_submit") => "Recuperar cuenta",
        (Lang::En, "mobile.copy_codes") => "Copy the codes",
        (Lang::Pt, "mobile.copy_codes") => "Copiar os códigos",
        (Lang::Es, "mobile.copy_codes") => "Copiar los códigos",
        (Lang::En, "mobile.enter_app") => "Enter DoClip",
        (Lang::Pt, "mobile.enter_app") => "Entrar no DoClip",
        (Lang::Es, "mobile.enter_app") => "Entrar en DoClip",
        (Lang::En, "mobile.show_password") => "Show the password",
        (Lang::Pt, "mobile.show_password") => "Mostrar a senha",
        (Lang::Es, "mobile.show_password") => "Mostrar la contraseña",
        (Lang::En, "mobile.hide_password") => "Hide the password",
        (Lang::Pt, "mobile.hide_password") => "Esconder a senha",
        (Lang::Es, "mobile.hide_password") => "Ocultar la contraseña",
        (Lang::En, "mobile.forgot") => "Forgot the password",
        (Lang::Pt, "mobile.forgot") => "Esqueci a senha",
        (Lang::Es, "mobile.forgot") => "Olvidé la contraseña",
        (Lang::En, "mobile.rule_length") => "At least 8 characters",
        (Lang::Pt, "mobile.rule_length") => "Pelo menos 8 caracteres",
        (Lang::Es, "mobile.rule_length") => "Al menos 8 caracteres",
        (Lang::En, "mobile.rule_upper") => "One capital letter",
        (Lang::Pt, "mobile.rule_upper") => "Uma letra maiúscula",
        (Lang::Es, "mobile.rule_upper") => "Una letra mayúscula",
        (Lang::En, "mobile.rule_lower") => "One small letter",
        (Lang::Pt, "mobile.rule_lower") => "Uma letra minúscula",
        (Lang::Es, "mobile.rule_lower") => "Una letra minúscula",
        (Lang::En, "mobile.rule_digit") => "One number",
        (Lang::Pt, "mobile.rule_digit") => "Um número",
        (Lang::Es, "mobile.rule_digit") => "Un número",
        (Lang::En, "mobile.rule_special") => "One symbol, like ! @ # $",
        (Lang::Pt, "mobile.rule_special") => "Um símbolo, como ! @ # $",
        (Lang::Es, "mobile.rule_special") => "Un símbolo, como ! @ # $",

        (Lang::En, "mobile.language") => "Language",
        (Lang::Pt, "mobile.language") => "Idioma",
        (Lang::Es, "mobile.language") => "Idioma",
        (Lang::En, "mobile.appearance") => "Appearance",
        (Lang::Pt, "mobile.appearance") => "Aparência",
        (Lang::Es, "mobile.appearance") => "Apariencia",
        (Lang::En, "mobile.accent") => "Accent color",
        (Lang::Pt, "mobile.accent") => "Cor de destaque",
        (Lang::Es, "mobile.accent") => "Color de acento",
        (Lang::En, "mobile.allow_delete") => "Allow deleting clips",
        (Lang::Pt, "mobile.allow_delete") => "Permitir apagar clipes",
        (Lang::Es, "mobile.allow_delete") => "Permitir eliminar clips",
        (Lang::En, "mobile.two_step") => "Two-step sign-in",
        (Lang::Pt, "mobile.two_step") => "Verificação em duas etapas",
        (Lang::Es, "mobile.two_step") => "Verificación en dos pasos",
        (Lang::En, "mobile.auto_logout") => "Sign out by itself",
        (Lang::Pt, "mobile.auto_logout") => "Sair sozinho",
        (Lang::Es, "mobile.auto_logout") => "Cerrar sesión solo",
        (Lang::En, "mobile.codes_title") => "Save your recovery codes",
        (Lang::Pt, "mobile.codes_title") => "Guarde seus códigos de recuperação",
        (Lang::Es, "mobile.codes_title") => "Guarda tus códigos de recuperación",
        (Lang::En, "mobile.codes_hint") => {
            "Each code works once, to choose a new password if you forget it. Keep them somewhere safe."
        }
        (Lang::Pt, "mobile.codes_hint") => {
            "Cada código vale uma vez, para escolher uma nova senha se você esquecer a sua. Guarde em um lugar seguro."
        }
        (Lang::Es, "mobile.codes_hint") => {
            "Cada código sirve una vez, para elegir una contraseña nueva si olvidas la tuya. Guárdalos en un lugar seguro."
        }

        // Plain-language download & site error messages (Plan 034)
        (Lang::En, "err.media.removed_or_private") => {
            "This post or video was removed, is private, or is no longer available."
        }
        (Lang::Pt, "err.media.removed_or_private") => {
            "Este post ou vídeo foi removido, é privado ou não está mais disponível."
        }
        (Lang::Es, "err.media.removed_or_private") => {
            "Esta publicación o video fue eliminada, es privada o ya no está disponible."
        }

        (Lang::En, "err.media.geo_blocked") => {
            "This video is blocked in your country or region by the site."
        }
        (Lang::Pt, "err.media.geo_blocked") => {
            "Este vídeo está bloqueado no seu país ou região pelo site."
        }
        (Lang::Es, "err.media.geo_blocked") => {
            "Este video está bloqueado en tu país o región por el sitio."
        }

        (Lang::En, "err.media.needs_account") => {
            "This link needs an account to view. Select a cookies.txt file or browser in Settings if you have access."
        }
        (Lang::Pt, "err.media.needs_account") => {
            "Este link exige uma conta para acessar. Selecione um arquivo cookies.txt ou navegador nas Configurações se você tiver acesso."
        }
        (Lang::Es, "err.media.needs_account") => {
            "Este enlace requiere una cuenta para acceder. Selecciona un archivo cookies.txt o navegador en Configuración si tienes acceso."
        }

        (Lang::En, "err.media.site_unreachable") => {
            "Could not reach the site. Check your internet connection and try again."
        }
        (Lang::Pt, "err.media.site_unreachable") => {
            "Não foi possível alcançar o site. Verifique sua conexão com a internet e tente novamente."
        }
        (Lang::Es, "err.media.site_unreachable") => {
            "No se pudo conectar con el sitio. Comprueba tu conexión a internet e inténtalo de nuevo."
        }

        (Lang::En, "err.media.rate_limited") => {
            "The site asked to slow down (too many requests). Wait a few minutes and try again."
        }
        (Lang::Pt, "err.media.rate_limited") => {
            "O site pediu para esperar: foram muitas requisições seguidas. Aguarde alguns minutos e tente de novo."
        }
        (Lang::Es, "err.media.rate_limited") => {
            "El sitio pidió esperar (demasiadas solicitudes). Espera unos minutos e inténtalo de nuevo."
        }

        (Lang::En, "err.media.forbidden_403") => {
            "The site refused access (HTTP 403 Forbidden) after 5 attempts. Wait a few minutes or update yt-dlp in Settings."
        }
        (Lang::Pt, "err.media.forbidden_403") => {
            "O site recusou o acesso (HTTP 403 Forbidden) em 5 tentativas seguidas. Aguarde alguns minutos ou atualize o yt-dlp nas Configurações."
        }
        (Lang::Es, "err.media.forbidden_403") => {
            "El sitio rechazó el acceso (HTTP 403 Forbidden) tras 5 intentos seguidos. Espera unos minutos o actualiza yt-dlp en Configuración."
        }

        (Lang::En, "err.media.cookie_db_locked") => {
            "Brave, Chrome, and Edge lock their live cookie database on Windows. Export a cookies.txt file and select it in Settings, or use Firefox."
        }
        (Lang::Pt, "err.media.cookie_db_locked") => {
            "Brave, Chrome e Edge bloqueiam o banco de cookies em uso no Windows. Exporte um arquivo cookies.txt e selecione nas Configurações, ou use o Firefox."
        }
        (Lang::Es, "err.media.cookie_db_locked") => {
            "Brave, Chrome y Edge bloquean su base de cookies activa en Windows. Exporta un archivo cookies.txt y selecciónalo en Configuración, o usa Firefox."
        }

        (Lang::En, "err.media.reddit_no_video") => "This Reddit post does not contain a video.",
        (Lang::Pt, "err.media.reddit_no_video") => "Este post do Reddit não contém um vídeo.",
        (Lang::Es, "err.media.reddit_no_video") => {
            "Esta publicación de Reddit no contiene un video."
        }

        (Lang::En, "err.media.reddit_not_post") => {
            "Paste a link to a specific Reddit post or v.redd.it video."
        }
        (Lang::Pt, "err.media.reddit_not_post") => {
            "Cole o link de um post específico do Reddit ou de um vídeo v.redd.it."
        }
        (Lang::Es, "err.media.reddit_not_post") => {
            "Pega el enlace de una publicación específica de Reddit o de un video v.redd.it."
        }

        (Lang::En, "err.media.reddit_page_too_large") => {
            "Reddit returned an unexpectedly large page (over 4 MB)."
        }
        (Lang::Pt, "err.media.reddit_page_too_large") => {
            "O Reddit retornou uma página grande demais (acima de 4 MB)."
        }
        (Lang::Es, "err.media.reddit_page_too_large") => {
            "Reddit devolvió una página demasiado grande (más de 4 MB)."
        }

        (Lang::En, "err.media.reddit_unsafe_redirect") => {
            "The Reddit share link redirected outside Reddit over an untrusted address and was refused."
        }
        (Lang::Pt, "err.media.reddit_unsafe_redirect") => {
            "O link curto do Reddit redirecionou para fora do Reddit ou para um endereço inseguro e foi recusado."
        }
        (Lang::Es, "err.media.reddit_unsafe_redirect") => {
            "El enlace corto de Reddit redirigió fuera de Reddit o a una dirección no segura y fue rechazado."
        }

        (Lang::En, "err.media.external_failed") => {
            "This Reddit post links to {site}, and loading it from {site} failed: {detail}"
        }
        (Lang::Pt, "err.media.external_failed") => {
            "Este post do Reddit aponta para {site}, e carregar no {site} falhou: {detail}"
        }
        (Lang::Es, "err.media.external_failed") => {
            "Esta publicación de Reddit apunta a {site}, y cargarlo desde {site} falló: {detail}"
        }

        (Lang::En, "err.media.query_failed") => "Could not read this video: {detail}",
        (Lang::Pt, "err.media.query_failed") => "Não foi possível consultar o vídeo: {detail}",
        (Lang::Es, "err.media.query_failed") => "No se pudo consultar este video: {detail}",

        // Accessibility labels & input placeholders
        (Lang::En, "ui.name") => "Name",
        (Lang::Pt, "ui.name") => "Nome",
        (Lang::Es, "ui.name") => "Nombre",
        (Lang::En, "ui.split.base") => "Base name",
        (Lang::Pt, "ui.split.base") => "Nome base",
        (Lang::Es, "ui.split.base") => "Nombre base",
        (Lang::En, "player.play") => "Play",
        (Lang::Pt, "player.play") => "Reproduzir",
        (Lang::Es, "player.play") => "Reproducir",
        (Lang::En, "player.pause") => "Pause",
        (Lang::Pt, "player.pause") => "Pausar",
        (Lang::Es, "player.pause") => "Pausar",
        (Lang::En, "player.prev") => "Previous",
        (Lang::Pt, "player.prev") => "Anterior",
        (Lang::Es, "player.prev") => "Anterior",
        (Lang::En, "player.next") => "Next",
        (Lang::Pt, "player.next") => "Próximo",
        (Lang::Es, "player.next") => "Siguiente",
        (Lang::En, "player.close") => "Close",
        (Lang::Pt, "player.close") => "Fechar",
        (Lang::Es, "player.close") => "Cerrar",

        // Plans 036-038: cancel download, video quality, expanded formats, streaming and subtitles
        (Lang::En, "ui.dl.cancel") => "Cancel download",
        (Lang::Pt, "ui.dl.cancel") => "Cancelar download",
        (Lang::Es, "ui.dl.cancel") => "Cancelar descarga",
        (Lang::En, "ui.dl.cancelling") => "Cancelling...",
        (Lang::Pt, "ui.dl.cancelling") => "Cancelando...",
        (Lang::Es, "ui.dl.cancelling") => "Cancelando...",
        (Lang::En, "ui.dl.cancelled") => "Download cancelled.",
        (Lang::Pt, "ui.dl.cancelled") => "Download cancelado.",
        (Lang::Es, "ui.dl.cancelled") => "Descarga cancelada.",
        (Lang::En, "ui.dl.quality") => "Quality",
        (Lang::Pt, "ui.dl.quality") => "Qualidade",
        (Lang::Es, "ui.dl.quality") => "Calidad",
        (Lang::En, "ui.dl.quality_auto") => "Best available",
        (Lang::Pt, "ui.dl.quality_auto") => "Melhor disponível",
        (Lang::Es, "ui.dl.quality_auto") => "Mejor disponible",
        (Lang::En, "ui.dl.video_formats") => "Video",
        (Lang::Pt, "ui.dl.video_formats") => "Vídeo",
        (Lang::Es, "ui.dl.video_formats") => "Video",
        (Lang::En, "ui.dl.audio_formats") => "Audio",
        (Lang::Pt, "ui.dl.audio_formats") => "Áudio",
        (Lang::Es, "ui.dl.audio_formats") => "Audio",
        (Lang::En, "ui.dl.subtitles") => "Subtitles",
        (Lang::Pt, "ui.dl.subtitles") => "Legendas",
        (Lang::Es, "ui.dl.subtitles") => "Subtítulos",
        (Lang::En, "ui.dl.subtitles_none") => "No subtitles",
        (Lang::Pt, "ui.dl.subtitles_none") => "Sem legendas",
        (Lang::Es, "ui.dl.subtitles_none") => "Sin subtítulos",
        (Lang::En, "ui.dl.subtitles_only") => "Subtitles only",
        (Lang::Pt, "ui.dl.subtitles_only") => "Só legenda",
        (Lang::Es, "ui.dl.subtitles_only") => "Solo subtítulos",
        (Lang::En, "ui.dl.subtitle_format") => "Subtitle format",
        (Lang::Pt, "ui.dl.subtitle_format") => "Formato da legenda",
        (Lang::Es, "ui.dl.subtitle_format") => "Formato de subtítulo",
        (Lang::En, "ui.dl.subtitles_saved") => "Subtitles saved: {name}",
        (Lang::Pt, "ui.dl.subtitles_saved") => "Legenda salva: {name}",
        (Lang::Es, "ui.dl.subtitles_saved") => "Subtítulos guardados: {name}",
        (Lang::En, "ui.clip.subtitles") => "Subtitles",
        (Lang::Pt, "ui.clip.subtitles") => "Legendas",
        (Lang::Es, "ui.clip.subtitles") => "Subtítulos",
        (Lang::En, "err.media.drm_protected") => {
            "This stream is DRM-protected and cannot be downloaded."
        }
        (Lang::Pt, "err.media.drm_protected") => {
            "Este stream tem proteção DRM e não pode ser baixado."
        }
        (Lang::Es, "err.media.drm_protected") => {
            "Este stream tiene protección DRM y no se puede descargar."
        }
        (Lang::En, "err.media.no_subtitles") => "No subtitles were found for the chosen language.",
        (Lang::Pt, "err.media.no_subtitles") => {
            "Nenhuma legenda foi encontrada para o idioma escolhido."
        }
        (Lang::Es, "err.media.no_subtitles") => {
            "No se encontraron subtítulos para el idioma elegido."
        }

        // In-app Changelog screen (sidebar footer + release history)
        (Lang::En, "ui.nav.changelog") => "Changelog",
        (Lang::Pt, "ui.nav.changelog") => "Changelog",
        (Lang::Es, "ui.nav.changelog") => "Changelog",
        (Lang::En, "ui.nav.learn") => "Learn",
        (Lang::Pt, "ui.nav.learn") => "Learn",
        (Lang::Es, "ui.nav.learn") => "Learn",
        (Lang::En, "ui.player.repeat") => "Repeat",
        (Lang::Pt, "ui.player.repeat") => "Repetir",
        (Lang::Es, "ui.player.repeat") => "Repetir",
        (Lang::En, "ui.sub.changelog") => "Every release and what changed in DoClip.",
        (Lang::Pt, "ui.sub.changelog") => "Todas as versões e o que mudou no DoClip.",
        (Lang::Es, "ui.sub.changelog") => "Todas las versiones y lo que cambió en DoClip.",
        (Lang::En, "ui.changelog.current") => "Current",
        (Lang::Pt, "ui.changelog.current") => "Atual",
        (Lang::Es, "ui.changelog.current") => "Actual",
        (Lang::En, "ui.changelog.added") => "Added",
        (Lang::Pt, "ui.changelog.added") => "Adicionado",
        (Lang::Es, "ui.changelog.added") => "Añadido",
        (Lang::En, "ui.changelog.changed") => "Changed",
        (Lang::Pt, "ui.changelog.changed") => "Alterado",
        (Lang::Es, "ui.changelog.changed") => "Cambiado",
        (Lang::En, "ui.changelog.fixed") => "Fixed",
        (Lang::Pt, "ui.changelog.fixed") => "Corrigido",
        (Lang::Es, "ui.changelog.fixed") => "Corregido",
        (Lang::En, "ui.changelog.removed") => "Removed",
        (Lang::Pt, "ui.changelog.removed") => "Removido",
        (Lang::Es, "ui.changelog.removed") => "Eliminado",
        (Lang::En, "ui.changelog.security") => "Security",
        (Lang::Pt, "ui.changelog.security") => "Segurança",
        (Lang::Es, "ui.changelog.security") => "Seguridad",
        (Lang::En, "ui.changelog.releases_count") => "{n} releases",
        (Lang::Pt, "ui.changelog.releases_count") => "{n} versões",
        (Lang::Es, "ui.changelog.releases_count") => "{n} versiones",
        (Lang::En, "ui.changelog.source_github") => "Official GitHub Releases",
        (Lang::Pt, "ui.changelog.source_github") => "Releases oficiais do GitHub",
        (Lang::Es, "ui.changelog.source_github") => "Releases oficiales de GitHub",
        (Lang::En, "ui.changelog.open_github") => "Open on GitHub",
        (Lang::Pt, "ui.changelog.open_github") => "Abrir no GitHub",
        (Lang::Es, "ui.changelog.open_github") => "Abrir en GitHub",
        (Lang::En, "ui.changelog.refresh") => "Refresh",
        (Lang::Pt, "ui.changelog.refresh") => "Atualizar",
        (Lang::Es, "ui.changelog.refresh") => "Actualizar",

        // Unified Navigation, Convert, Transcribe, Licenses, Report Bug, Go Back
        (Lang::En, "nav.convert") => "Convert",
        (Lang::Pt, "nav.convert") => "Converter",
        (Lang::Es, "nav.convert") => "Convertir",
        (Lang::En, "nav.transcribe") => "Transcribe",
        (Lang::Pt, "nav.transcribe") => "Transcrever",
        (Lang::Es, "nav.transcribe") => "Transcribir",
        (Lang::En, "nav.licenses") => "Licenses",
        (Lang::Pt, "nav.licenses") => "Licenças",
        (Lang::Es, "nav.licenses") => "Licencias",
        (Lang::En, "nav.report_bug") => "Report Bug",
        (Lang::Pt, "nav.report_bug") => "Reportar Bug",
        (Lang::Es, "nav.report_bug") => "Reportar Bug",
        (Lang::En, "nav.go_back") => "Go back",
        (Lang::Pt, "nav.go_back") => "Voltar",
        (Lang::Es, "nav.go_back") => "Volver",
        (Lang::En, "sub.convert") => {
            "Convert video, convert or normalize audio (-16 LUFS), build two-pass GIFs, or compress locally."
        }
        (Lang::Pt, "sub.convert") => {
            "Converta vídeo, converta ou normalize áudio (-16 LUFS), crie GIFs em 2 passos ou comprima localmente."
        }
        (Lang::Es, "sub.convert") => {
            "Convierte video, convierte o normaliza audio (-16 LUFS), crea GIFs en 2 pasos o comprime localmente."
        }
        (Lang::En, "sub.transcribe") => {
            "Offline speech-to-text with whisper.cpp. Export TXT, SRT or WebVTT and attach subtitles to clips."
        }
        (Lang::Pt, "sub.transcribe") => {
            "Fala para texto offline com whisper.cpp. Exporte TXT, SRT ou WebVTT e anexe legendas aos clipes."
        }
        (Lang::Es, "sub.transcribe") => {
            "Voz a texto sin conexión con whisper.cpp. Exporta TXT, SRT o WebVTT y adjunta subtítulos a los clips."
        }
        (Lang::En, "sub.licenses") => {
            "Every open-source engine, library, and typeface DoClip relies on."
        }
        (Lang::Pt, "sub.licenses") => {
            "Todos os motores, bibliotecas e fontes open source usados pelo DoClip."
        }
        (Lang::Es, "sub.licenses") => {
            "Todos los motores, bibliotecas y fuentes de código abierto que usa DoClip."
        }
        (Lang::En, "sub.report_bug") => {
            "Inspect and copy sanitized local error logs, manage automatic reporting, or open GitHub Issues."
        }
        (Lang::Pt, "sub.report_bug") => {
            "Veja e copie logs locais sanitizados, gerencie o envio automático ou abra uma issue no GitHub."
        }
        (Lang::Es, "sub.report_bug") => {
            "Inspecciona y copia registros locales sanitizados, gestiona el envío automático o abre un issue en GitHub."
        }
        (Lang::En, "bug.open_github") => "Open GitHub Issues",
        (Lang::Pt, "bug.open_github") => "Abrir GitHub Issues",
        (Lang::Es, "bug.open_github") => "Abrir GitHub Issues",
        (Lang::En, "bug.copy_all_logs") => "Copy all error logs",
        (Lang::Pt, "bug.copy_all_logs") => "Copiar todos os logs de erro",
        (Lang::Es, "bug.copy_all_logs") => "Copiar todos los registros de error",
        (Lang::En, "bug.logs_copied") => "All sanitized error logs copied to clipboard",
        (Lang::Pt, "bug.logs_copied") => {
            "Todos os logs sanitizados copiados para a área de transferência"
        }
        (Lang::Es, "bug.logs_copied") => "Todos los registros sanitizados copiados al portapapeles",
        (Lang::En, "bug.no_logs") => "No local error logs recorded yet.",
        (Lang::Pt, "bug.no_logs") => "Nenhum log de erro local registrado ainda.",
        (Lang::Es, "bug.no_logs") => "Aún no hay registros de error locales.",
        (Lang::En, "convert.run") => "Convert & save",
        (Lang::Pt, "convert.run") => "Converter e salvar",
        (Lang::Es, "convert.run") => "Convertir y guardar",
        (Lang::En, "transcribe.run") => "Transcribe now",
        (Lang::Pt, "transcribe.run") => "Transcrever agora",
        (Lang::Es, "transcribe.run") => "Transcribir ahora",
        (Lang::En, "transcribe.download_model") => "Download model",
        (Lang::Pt, "transcribe.download_model") => "Baixar modelo",
        (Lang::Es, "transcribe.download_model") => "Descargar modelo",
        (Lang::En, "transcribe.installed") => "Installed",
        (Lang::Pt, "transcribe.installed") => "Instalado",
        (Lang::Es, "transcribe.installed") => "Instalado",
        (Lang::En, "convert.mode_video") => "Video",
        (Lang::Pt, "convert.mode_video") => "Vídeo",
        (Lang::Es, "convert.mode_video") => "Video",
        (Lang::En, "convert.mode_audio") => "Audio (-16 LUFS)",
        (Lang::Pt, "convert.mode_audio") => "Áudio (-16 LUFS)",
        (Lang::Es, "convert.mode_audio") => "Audio (-16 LUFS)",
        (Lang::En, "convert.mode_gif") => "Video to GIF",
        (Lang::Pt, "convert.mode_gif") => "Vídeo para GIF",
        (Lang::Es, "convert.mode_gif") => "Video a GIF",
        (Lang::En, "convert.mode_compress") => "Compress",
        (Lang::Pt, "convert.mode_compress") => "Comprimir",
        (Lang::Es, "convert.mode_compress") => "Comprimir",
        (Lang::En, "convert.source_clip") => "Source clip",
        (Lang::Pt, "convert.source_clip") => "Clipe de origem",
        (Lang::Es, "convert.source_clip") => "Clip de origen",
        (Lang::En, "convert.no_clips") => "Add or download a clip in the Library first.",
        (Lang::Pt, "convert.no_clips") => "Adicione ou baixe um clipe na Biblioteca primeiro.",
        (Lang::Es, "convert.no_clips") => "Añade o descarga un clip en la Biblioteca primero.",
        (Lang::En, "convert.format") => "Output format",
        (Lang::Pt, "convert.format") => "Formato de saída",
        (Lang::Es, "convert.format") => "Formato de salida",
        (Lang::En, "convert.video_codec") => "Video codec",
        (Lang::Pt, "convert.video_codec") => "Codec de vídeo",
        (Lang::Es, "convert.video_codec") => "Códec de video",
        (Lang::En, "convert.audio_codec") => "Audio codec",
        (Lang::Pt, "convert.audio_codec") => "Codec de áudio",
        (Lang::Es, "convert.audio_codec") => "Códec de audio",
        (Lang::En, "convert.resolution") => "Max resolution",
        (Lang::Pt, "convert.resolution") => "Resolução máxima",
        (Lang::Es, "convert.resolution") => "Resolución máxima",
        (Lang::En, "convert.original") => "Original",
        (Lang::Pt, "convert.original") => "Original",
        (Lang::Es, "convert.original") => "Original",
        (Lang::En, "convert.loudness") => "Loudness normalization",
        (Lang::Pt, "convert.loudness") => "Normalização de volume",
        (Lang::Es, "convert.loudness") => "Normalización de volumen",
        (Lang::En, "convert.loudness_off") => "Off",
        (Lang::Pt, "convert.loudness_off") => "Desligada",
        (Lang::Es, "convert.loudness_off") => "Desactivada",
        (Lang::En, "convert.loudness_1pass") => "1-pass (-16 LUFS)",
        (Lang::Pt, "convert.loudness_1pass") => "1 passo (-16 LUFS)",
        (Lang::Es, "convert.loudness_1pass") => "1 paso (-16 LUFS)",
        (Lang::En, "convert.loudness_2pass") => "2-pass linear (-16 LUFS)",
        (Lang::Pt, "convert.loudness_2pass") => "2 passos linear (-16 LUFS)",
        (Lang::Es, "convert.loudness_2pass") => "2 pasos lineal (-16 LUFS)",
        (Lang::En, "convert.channels") => "Channels",
        (Lang::Pt, "convert.channels") => "Canais",
        (Lang::Es, "convert.channels") => "Canales",
        (Lang::En, "convert.channels_mono") => "Mono",
        (Lang::Pt, "convert.channels_mono") => "Mono",
        (Lang::Es, "convert.channels_mono") => "Mono",
        (Lang::En, "convert.channels_stereo") => "Stereo",
        (Lang::Pt, "convert.channels_stereo") => "Estéreo",
        (Lang::Es, "convert.channels_stereo") => "Estéreo",
        (Lang::En, "convert.gif_fps") => "GIF frame rate",
        (Lang::Pt, "convert.gif_fps") => "FPS do GIF",
        (Lang::Es, "convert.gif_fps") => "FPS del GIF",
        (Lang::En, "convert.gif_width") => "GIF width",
        (Lang::Pt, "convert.gif_width") => "Largura do GIF",
        (Lang::Es, "convert.gif_width") => "Ancho del GIF",
        (Lang::En, "convert.gif_duration") => "Clip duration",
        (Lang::Pt, "convert.gif_duration") => "Duração do GIF",
        (Lang::Es, "convert.gif_duration") => "Duración del GIF",
        (Lang::En, "convert.gif_dither") => "Palette dithering",
        (Lang::Pt, "convert.gif_dither") => "Dithering da paleta",
        (Lang::Es, "convert.gif_dither") => "Tramado de paleta",
        (Lang::En, "convert.preset") => "Compression preset",
        (Lang::Pt, "convert.preset") => "Perfil de compressão",
        (Lang::Es, "convert.preset") => "Perfil de compresión",
        (Lang::En, "convert.preset_balanced") => "Balanced (1080p · CRF 26)",
        (Lang::Pt, "convert.preset_balanced") => "Equilibrado (1080p · CRF 26)",
        (Lang::Es, "convert.preset_balanced") => "Equilibrado (1080p · CRF 26)",
        (Lang::En, "convert.preset_compact") => "Compact (720p · CRF 30)",
        (Lang::Pt, "convert.preset_compact") => "Compacto (720p · CRF 30)",
        (Lang::Es, "convert.preset_compact") => "Compacto (720p · CRF 30)",
        (Lang::En, "convert.preset_hq") => "High quality (Original · CRF 21)",
        (Lang::Pt, "convert.preset_hq") => "Alta qualidade (Original · CRF 21)",
        (Lang::Es, "convert.preset_hq") => "Alta calidad (Original · CRF 21)",
        (Lang::En, "convert.running") => "Converting…",
        (Lang::Pt, "convert.running") => "Convertendo…",
        (Lang::Es, "convert.running") => "Convirtiendo…",
        (Lang::En, "convert.done") => "Converted: {name} ({size})",
        (Lang::Pt, "convert.done") => "Convertido: {name} ({size})",
        (Lang::Es, "convert.done") => "Convertido: {name} ({size})",
        (Lang::En, "convert.open_output") => "Open output folder",
        (Lang::Pt, "convert.open_output") => "Abrir pasta de saída",
        (Lang::Es, "convert.open_output") => "Abrir carpeta de salida",
        (Lang::En, "convert.last_output") => "Last conversion",
        (Lang::Pt, "convert.last_output") => "Última conversão",
        (Lang::Es, "convert.last_output") => "Última conversión",
        (Lang::En, "transcribe.select_clip") => "Clip to transcribe",
        (Lang::Pt, "transcribe.select_clip") => "Clipe para transcrever",
        (Lang::Es, "transcribe.select_clip") => "Clip para transcribir",
        (Lang::En, "transcribe.model") => "Whisper GGML model",
        (Lang::Pt, "transcribe.model") => "Modelo Whisper GGML",
        (Lang::Es, "transcribe.model") => "Modelo Whisper GGML",
        (Lang::En, "transcribe.language") => "Spoken language",
        (Lang::Pt, "transcribe.language") => "Idioma falado",
        (Lang::Es, "transcribe.language") => "Idioma hablado",
        (Lang::En, "transcribe.lang_auto") => "Auto-detect",
        (Lang::Pt, "transcribe.lang_auto") => "Detectar automaticamente",
        (Lang::Es, "transcribe.lang_auto") => "Detectar automáticamente",
        (Lang::En, "transcribe.attach_sub") => "Attach subtitle to clip",
        (Lang::Pt, "transcribe.attach_sub") => "Anexar legenda ao clipe",
        (Lang::Es, "transcribe.attach_sub") => "Adjuntar subtítulo al clip",
        (Lang::En, "transcribe.attach_none") => "Do not attach",
        (Lang::Pt, "transcribe.attach_none") => "Não anexar",
        (Lang::Es, "transcribe.attach_none") => "No adjuntar",
        (Lang::En, "transcribe.running") => "Transcribing…",
        (Lang::Pt, "transcribe.running") => "Transcrevendo…",
        (Lang::Es, "transcribe.running") => "Transcribiendo…",
        (Lang::En, "transcribe.downloading") => "Downloading…",
        (Lang::Pt, "transcribe.downloading") => "Baixando…",
        (Lang::Es, "transcribe.downloading") => "Descargando…",
        (Lang::En, "transcribe.delete_model") => "Remove",
        (Lang::Pt, "transcribe.delete_model") => "Remover",
        (Lang::Es, "transcribe.delete_model") => "Eliminar",
        (Lang::En, "transcribe.model_ready") => "Model ready: {name}",
        (Lang::Pt, "transcribe.model_ready") => "Modelo pronto: {name}",
        (Lang::Es, "transcribe.model_ready") => "Modelo listo: {name}",
        (Lang::En, "transcribe.model_deleted") => "Model removed: {name}",
        (Lang::Pt, "transcribe.model_deleted") => "Modelo removido: {name}",
        (Lang::Es, "transcribe.model_deleted") => "Modelo eliminado: {name}",
        (Lang::En, "transcribe.whisper_missing") => {
            "whisper-cli is not installed yet. Install it in 1 click (or it will download automatically when you transcribe)."
        }
        (Lang::Pt, "transcribe.whisper_missing") => {
            "whisper-cli ainda não está instalado. Instale em 1 clique (ou ele será baixado automaticamente ao transcrever)."
        }
        (Lang::Es, "transcribe.whisper_missing") => {
            "whisper-cli aún no está instalado. Instálalo en 1 clic (o se descargará automáticamente al transcribir)."
        }
        (Lang::En, "transcribe.install_cli") => "Install whisper-cli",
        (Lang::Pt, "transcribe.install_cli") => "Instalar whisper-cli",
        (Lang::Es, "transcribe.install_cli") => "Instalar whisper-cli",
        (Lang::En, "transcribe.installing_cli") => "Installing whisper-cli…",
        (Lang::Pt, "transcribe.installing_cli") => "Instalando whisper-cli…",
        (Lang::Es, "transcribe.installing_cli") => "Instalando whisper-cli…",
        (Lang::En, "transcribe.cli_ready") => "whisper-cli installed and verified (SHA-256).",
        (Lang::Pt, "transcribe.cli_ready") => "whisper-cli instalado e verificado (SHA-256).",
        (Lang::Es, "transcribe.cli_ready") => "whisper-cli instalado y verificado (SHA-256).",
        (Lang::En, "transcribe.copy_txt") => "Copy TXT",
        (Lang::Pt, "transcribe.copy_txt") => "Copiar TXT",
        (Lang::Es, "transcribe.copy_txt") => "Copiar TXT",
        (Lang::En, "transcribe.copy_srt") => "Copy SRT",
        (Lang::Pt, "transcribe.copy_srt") => "Copiar SRT",
        (Lang::Es, "transcribe.copy_srt") => "Copiar SRT",
        (Lang::En, "transcribe.copy_vtt") => "Copy VTT",
        (Lang::Pt, "transcribe.copy_vtt") => "Copiar VTT",
        (Lang::Es, "transcribe.copy_vtt") => "Copiar VTT",
        (Lang::En, "transcribe.copied") => "Transcript copied to clipboard",
        (Lang::Pt, "transcribe.copied") => "Transcrição copiada para a área de transferência",
        (Lang::Es, "transcribe.copied") => "Transcripción copiada al portapapeles",
        (Lang::En, "transcribe.result_title") => "Transcript output",
        (Lang::Pt, "transcribe.result_title") => "Resultado da transcrição",
        (Lang::Es, "transcribe.result_title") => "Resultado de la transcripción",
        (Lang::En, "transcribe.empty_result") => {
            "Choose a clip and an installed model, then run offline transcription."
        }
        (Lang::Pt, "transcribe.empty_result") => {
            "Escolha um clipe e um modelo instalado para iniciar a transcrição offline."
        }
        (Lang::Es, "transcribe.empty_result") => {
            "Elige un clip y un modelo instalado para iniciar la transcripción sin conexión."
        }
        (Lang::En, "transcribe.done") => "Transcription finished ({n} segments)",
        (Lang::Pt, "transcribe.done") => "Transcrição concluída ({n} segmentos)",
        (Lang::Es, "transcribe.done") => "Transcripción completada ({n} segmentos)",
        (Lang::En, "transcribe.models_title") => "Local models (SHA-256 verified)",
        (Lang::Pt, "transcribe.models_title") => "Modelos locais (verificados por SHA-256)",
        (Lang::Es, "transcribe.models_title") => "Modelos locales (verificados por SHA-256)",
        (Lang::En, "licenses.notice_title") => "Open-source & copyleft notice",
        (Lang::Pt, "licenses.notice_title") => "Aviso open source e copyleft",
        (Lang::Es, "licenses.notice_title") => "Aviso de código abierto y copyleft",
        (Lang::En, "licenses.open_project") => "Open project",
        (Lang::Pt, "licenses.open_project") => "Abrir projeto",
        (Lang::Es, "licenses.open_project") => "Abrir proyecto",
        (Lang::En, "licenses.open_source") => "GitHub repository",
        (Lang::Pt, "licenses.open_source") => "Repositório GitHub",
        (Lang::Es, "licenses.open_source") => "Repositorio GitHub",
        (Lang::En, "licenses.app_note") => {
            "DoClip's own source code is published under the MIT License. External media engines run as separate subprocesses and keep their own licenses."
        }
        (Lang::Pt, "licenses.app_note") => {
            "O código-fonte do DoClip é publicado sob a licença MIT. Os motores externos de mídia rodam como subprocessos independentes e mantêm suas próprias licenças."
        }
        (Lang::Es, "licenses.app_note") => {
            "El código fuente de DoClip se publica bajo licencia MIT. Los motores externos de medios se ejecutan como subprocesos separados y conservan sus propias licencias."
        }
        (Lang::En, "licenses.copyleft_notice") => {
            "Not for commercial use: the following engines carry GPL or AGPL obligations — {list}."
        }
        (Lang::Pt, "licenses.copyleft_notice") => {
            "Uso não comercial: os motores abaixo possuem obrigações GPL ou AGPL — {list}."
        }
        (Lang::Es, "licenses.copyleft_notice") => {
            "No apto para uso comercial: los siguientes motores tienen obligaciones GPL o AGPL — {list}."
        }
        (Lang::En, "licenses.components_heading") => "Open-source software & fonts",
        (Lang::Pt, "licenses.components_heading") => "Softwares e fontes open source",
        (Lang::Es, "licenses.components_heading") => "Software y fuentes open source",
        (Lang::En, "licenses.components_count") => "{n} projects",
        (Lang::Pt, "licenses.components_count") => "{n} projetos",
        (Lang::Es, "licenses.components_count") => "{n} proyectos",
        (Lang::En, "licenses.website") => "Project site",
        (Lang::Pt, "licenses.website") => "Site do projeto",
        (Lang::Es, "licenses.website") => "Sitio del proyecto",
        (Lang::En, "bug.github_section") => "Report an issue on GitHub",
        (Lang::Pt, "bug.github_section") => "Reportar um problema no GitHub",
        (Lang::Es, "bug.github_section") => "Reportar un problema en GitHub",
        (Lang::En, "bug.github_desc") => {
            "Copy your sanitized local logs below and paste them directly into a new GitHub Issue."
        }
        (Lang::Pt, "bug.github_desc") => {
            "Copie os logs locais sanitizados abaixo e cole diretamente em uma nova issue no GitHub."
        }
        (Lang::Es, "bug.github_desc") => {
            "Copia los registros locales sanitizados abajo y pégalos directamente en un nuevo issue de GitHub."
        }
        (Lang::En, "bug.ecosystem") => "Ecosystem",
        (Lang::Pt, "bug.ecosystem") => "Ecossistema",
        (Lang::Es, "bug.ecosystem") => "Ecosistema",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_desktop_interface_is_translated_into_every_language() {
        for key in [
            "ui.nav.download",
            "ui.nav.assistants",
            "ui.nav.learn",
            "ui.player.repeat",
            "ui.sub.download",
            "ui.sidebar.collapse",
            "ui.sidebar.expand",
            "ui.download",
            "ui.send_file",
            "ui.more",
            "ui.link.hint",
            "ui.link.unknown",
            "ui.lib.all",
            "ui.lib.categories",
            "ui.lib.new_playlist",
            "ui.lib.new_artist",
            "ui.lib.new_playlist_in",
            "ui.lib.export_zip",
            "ui.lib.export_rar",
            "ui.lib.exported_archive",
            "ui.history.export",
            "ui.history.exported",
            "ui.lib.playlists_one",
            "ui.lib.playlists_many",
            "ui.lib.expand_folder",
            "ui.lib.collapse_folder",
            "ui.dlg.new_artist",
            "ui.dlg.kind_artist",
            "ui.dlg.kind_playlist",
            "ui.dlg.create_artist",
            "ui.lib.new_category",
            "ui.lib.playlist_actions",
            "ui.lib.edit_playlist",
            "ui.lib.change_cover",
            "ui.lib.remove_cover",
            "ui.lib.scan_folder",
            "ui.lib.copy_folder_path",
            "ui.lib.delete_playlist",
            "ui.lib.manage_category",
            "ui.lib.clips_one",
            "ui.lib.clips_many",
            "ui.lib.videos_one",
            "ui.lib.videos_many",
            "ui.lib.audios_one",
            "ui.lib.audios_many",
            "ui.lib.free_one",
            "ui.lib.free_many",
            "ui.lib.all_compressed",
            "ui.lib.compress",
            "ui.lib.compressing",
            "ui.lib.play",
            "ui.lib.pause",
            "ui.lib.search",
            "ui.lib.tab_all",
            "ui.lib.tab_videos",
            "ui.lib.tab_audios",
            "ui.lib.category_filter",
            "ui.lib.clear_filter",
            "ui.lib.empty",
            "ui.lib.empty_hint",
            "ui.lib.empty_playlist",
            "ui.lib.no_match",
            "ui.lib.no_clip",
            "ui.col.name",
            "ui.col.source",
            "ui.col.category",
            "ui.col.duration",
            "ui.col.size",
            "ui.col.quality",
            "ui.source.upload",
            "ui.source.cut",
            "ui.source.split",
            "ui.source.audio",
            "ui.clip.actions",
            "ui.clip.rename",
            "ui.clip.edit",
            "ui.clip.edit_video",
            "ui.clip.split",
            "ui.clip.save_mp3",
            "ui.clip.saving_mp3",
            "ui.clip.open_folder",
            "ui.clip.copy_path",
            "ui.clip.copy_link",
            "ui.clip.path_copied",
            "ui.clip.link_copied",
            "ui.clip.delete",
            "ui.clip.added",
            "ui.clip.playlist",
            "ui.clip.file",
            "ui.clip.move_playlist",
            "ui.clip.change_category",
            "ui.clip.moved",
            "ui.clip.compressed",
            "ui.player.previous",
            "ui.player.next",
            "ui.player.restart",
            "ui.player.speed",
            "ui.player.external",
            "ui.pick.cover",
            "ui.pick.media",
            "ui.toast.cover_saved",
            "ui.toast.cover_removed",
            "ui.toast.upload_running",
            "ui.toast.uploading",
            "ui.toast.uploaded",
            "ui.toast.compress_running",
            "ui.toast.compress_one",
            "ui.toast.compress_many",
            "ui.toast.compressed",
        ] {
            for &lang in Lang::all() {
                assert!(!tr(lang, key).is_empty(), "{lang:?} {key}");
            }
        }
    }

    #[test]
    fn defaults_to_english_and_translates_all_three_languages() {
        assert_eq!(Lang::default(), Lang::En);
        assert_eq!(Lang::from_code(""), Lang::En);
        assert_eq!(Lang::from_code("pt"), Lang::Pt);
        assert_eq!(Lang::from_code("es"), Lang::Es);
        assert_eq!(tr(Lang::En, "nav.home"), "Home");
        assert_eq!(tr(Lang::Pt, "nav.home"), "Início");
        assert_eq!(tr(Lang::Es, "nav.home"), "Inicio");
        assert_eq!(tr(Lang::Pt, "nav.edit_video"), "Editar Vídeo");
        assert_eq!(tr(Lang::Pt, "nav.split60"), "60 Segundos");
        assert_eq!(tr(Lang::Pt, "login.submit"), "Entrar");
        assert_eq!(tr(Lang::En, "login.submit"), "Sign In");
    }
}

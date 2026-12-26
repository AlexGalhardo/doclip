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
            Self::En => "English (Default)",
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

        (Lang::En, "nav.mcp") => "MCP",
        (Lang::Pt, "nav.mcp") => "MCP",
        (Lang::Es, "nav.mcp") => "MCP",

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

        (Lang::En, "sub.mcp") => {
            "Built-in Model Context Protocol (MCP) server & documentation for autonomous AI agents."
        }
        (Lang::Pt, "sub.mcp") => {
            "Servidor MCP (Model Context Protocol) integrado e documentação para agentes de I.A autônomos."
        }
        (Lang::Es, "sub.mcp") => {
            "Servidor MCP (Model Context Protocol) integrado y documentación para agentes de IA."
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

        (Lang::En, "login.invalid") => "Invalid username or password. (Default: alex / alex123)",
        (Lang::Pt, "login.invalid") => "Usuário ou senha incorretos. (Padrão: alex / alex123)",
        (Lang::Es, "login.invalid") => {
            "Usuario o contraseña incorrectos. (Predeterminado: alex / alex123)"
        }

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

        (Lang::En, "header.limit") => "Max video length: 2 hours",
        (Lang::Pt, "header.limit") => "Limite por vídeo: 2 horas",
        (Lang::Es, "header.limit") => "Límite por video: 2 horas",

        // Common buttons & labels
        (Lang::En, "btn.create_folder") => "Create Folder",
        (Lang::Pt, "btn.create_folder") => "Criar Pasta",
        (Lang::Es, "btn.create_folder") => "Crear Carpeta",

        (Lang::En, "btn.create_category") => "Create Category",
        (Lang::Pt, "btn.create_category") => "Criar Categoria",
        (Lang::Es, "btn.create_category") => "Crear Categoría",

        (Lang::En, "sidebar.collapse") => "Collapse sidebar",
        (Lang::Pt, "sidebar.collapse") => "Minimizar menu",
        (Lang::Es, "sidebar.collapse") => "Minimizar menú",

        (Lang::En, "sidebar.expand") => "Expand sidebar",
        (Lang::Pt, "sidebar.expand") => "Expandir menu",
        (Lang::Es, "sidebar.expand") => "Expandir menú",

        (Lang::En, "vault.col_folders") => "Folders",
        (Lang::Pt, "vault.col_folders") => "Pastas",
        (Lang::Es, "vault.col_folders") => "Carpetas",

        (Lang::En, "vault.col_assets") => "Assets",
        (Lang::Pt, "vault.col_assets") => "Assets",
        (Lang::Es, "vault.col_assets") => "Archivos",

        (Lang::En, "vault.col_preview") => "Preview",
        (Lang::Pt, "vault.col_preview") => "Preview",
        (Lang::Es, "vault.col_preview") => "Vista Previa",

        (Lang::En, "vault.select_preview") => {
            "Select a video or audio asset to play its preview here."
        }
        (Lang::Pt, "vault.select_preview") => {
            "Selecione um vídeo ou áudio na coluna do meio para reproduzir aqui."
        }
        (Lang::Es, "vault.select_preview") => {
            "Selecciona un video o audio en la columna central para reproducirlo aquí."
        }

        (Lang::En, "cat.modal_title") => "Create Category",
        (Lang::Pt, "cat.modal_title") => "Criar Categoria",
        (Lang::Es, "cat.modal_title") => "Crear Categoría",

        (Lang::En, "cat.hint") => {
            "UPPERCASE letters and numbers only, no special characters, max 20 categories."
        }
        (Lang::Pt, "cat.hint") => {
            "Apenas letras e números em MAIÚSCULO, sem caracteres especiais (máx. 20 categorias)."
        }
        (Lang::Es, "cat.hint") => {
            "Solo letras y números en MAYÚSCULAS, sin caracteres especiales (máx. 20 categorías)."
        }

        (Lang::En, "reddit.auth_title") => "Reddit / Platform Cookies (optional)",
        (Lang::Pt, "reddit.auth_title") => "Autenticação Reddit / Cookies (opcional)",
        (Lang::Es, "reddit.auth_title") => "Cookies de Reddit / Plataformas (opcional)",

        (Lang::En, "reddit.auth_hint") => {
            "Reddit requires cookies for reddit.com post URLs. Pick a Netscape cookies.txt or browser (or paste a v.redd.it link)."
        }
        (Lang::Pt, "reddit.auth_hint") => {
            "O Reddit exige cookies para links reddit.com/r/... Escolha um arquivo cookies.txt ou navegador (ou use link direto v.redd.it)."
        }
        (Lang::Es, "reddit.auth_hint") => {
            "Reddit requiere cookies para enlaces reddit.com/r/... Selecciona cookies.txt o navegador (o usa enlace v.redd.it)."
        }

        (Lang::En, "reddit.pick_cookies") => "Select cookies.txt",
        (Lang::Pt, "reddit.pick_cookies") => "Escolher cookies.txt",
        (Lang::Es, "reddit.pick_cookies") => "Elegir cookies.txt",

        (Lang::En, "reddit.clear_cookies") => "Clear",
        (Lang::Pt, "reddit.clear_cookies") => "Limpar",
        (Lang::Es, "reddit.clear_cookies") => "Limpiar",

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

        (Lang::En, "dl.vault_label_short") => "Destination Folder",
        (Lang::Pt, "dl.vault_label_short") => "Pasta de Destino",
        (Lang::Es, "dl.vault_label_short") => "Carpeta de Destino",

        (Lang::En, "proc.editing") => "Processing video edit in background (FFmpeg)...",
        (Lang::Pt, "proc.editing") => "Editando vídeo em segundo plano (FFmpeg)...",
        (Lang::Es, "proc.editing") => "Editando video en segundo plano (FFmpeg)...",

        (Lang::En, "proc.splitting") => {
            "Splitting video into 60-second Reels in background (FFmpeg)..."
        }
        (Lang::Pt, "proc.splitting") => {
            "Cortando vídeo em blocos de 60 segundos em segundo plano (FFmpeg)..."
        }
        (Lang::Es, "proc.splitting") => {
            "Dividiendo video en bloques de 60 segundos en segundo plano (FFmpeg)..."
        }

        (Lang::En, "btn.scan") => "Scan",
        (Lang::Pt, "btn.scan") => "Escanear",
        (Lang::Es, "btn.scan") => "Escanear",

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

        (Lang::En, "dl.select_folder") => "Select folder",
        (Lang::Pt, "dl.select_folder") => "Selecionar pasta",
        (Lang::Es, "dl.select_folder") => "Seleccionar carpeta",

        (Lang::En, "dl.select_category") => "Select category",
        (Lang::Pt, "dl.select_category") => "Selecionar categoria",
        (Lang::Es, "dl.select_category") => "Seleccionar categoría",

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

        (Lang::En, "vault.all_formats") => "All",
        (Lang::Pt, "vault.all_formats") => "Todos",
        (Lang::Es, "vault.all_formats") => "Todos",

        (Lang::En, "vault.folders_title") => "Vault Folders (exports/)",
        (Lang::Pt, "vault.folders_title") => "Pastas do Vault (exports/)",
        (Lang::Es, "vault.folders_title") => "Carpetas Vault (exports/)",

        (Lang::En, "vault.created_at") => "Created",
        (Lang::Pt, "vault.created_at") => "Criado em",
        (Lang::Es, "vault.created_at") => "Creado",

        (Lang::En, "vault.empty") => {
            "No media in this view yet. Download from YouTube, X.com, Reddit, Instagram, TikTok or scan a folder."
        }
        (Lang::Pt, "vault.empty") => {
            "Nenhum asset nesta visualização. Baixe pelas abas YouTube, X.com, Reddit, Instagram, TikTok ou escaneie uma pasta."
        }
        (Lang::Es, "vault.empty") => {
            "Aún no hay archivos aquí. Descarga desde YouTube, X.com, Reddit, Instagram, TikTok o escanea una carpeta."
        }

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

        (Lang::En, "dl.format_label") => "Format",
        (Lang::Pt, "dl.format_label") => "Formato",
        (Lang::Es, "dl.format_label") => "Formato",

        (Lang::En, "dl.vault_label") => "Destination Folder",
        (Lang::Pt, "dl.vault_label") => "Pasta de Destino",
        (Lang::Es, "dl.vault_label") => "Carpeta de Destino",

        (Lang::En, "dl.dest_label") => "Full path where the file will be saved:",
        (Lang::Pt, "dl.dest_label") => "Caminho completo onde o arquivo será salvo:",
        (Lang::Es, "dl.dest_label") => "Ruta completa donde se guardará el archivo:",

        (Lang::En, "dl.category_label") => "Category",
        (Lang::Pt, "dl.category_label") => "Categoria",
        (Lang::Es, "dl.category_label") => "Categoría",

        (Lang::En, "dl.recent") => "Recent downloads",
        (Lang::Pt, "dl.recent") => "Últimos downloads",
        (Lang::Es, "dl.recent") => "Descargas recientes",

        // Settings
        (Lang::En, "cfg.lang_title") => "Language (i18n)",
        (Lang::Pt, "cfg.lang_title") => "Idioma (i18n)",
        (Lang::Es, "cfg.lang_title") => "Idioma (i18n)",

        (Lang::En, "cfg.lang_desc") => {
            "Choose the application language (English default, Portuguese, or Spanish)."
        }
        (Lang::Pt, "cfg.lang_desc") => {
            "Escolha o idioma da interface (Inglês padrão, Português ou Espanhol)."
        }
        (Lang::Es, "cfg.lang_desc") => {
            "Elige el idioma de la interfaz (Inglés predeterminado, Portugués o Español)."
        }

        (Lang::En, "cfg.delete_title") => "Allow deleting items in this session?",
        (Lang::Pt, "cfg.delete_title") => "Deletar itens nessa sessão?",
        (Lang::Es, "cfg.delete_title") => "¿Permitir eliminar elementos en esta sesión?",

        (Lang::En, "cfg.delete_desc") => {
            "Disabled by default at startup to prevent accidental deletion of videos, audio, or vaults."
        }
        (Lang::Pt, "cfg.delete_desc") => {
            "Desativado por padrão ao iniciar o programa para evitar exclusões acidentais de vídeos, áudios ou pastas."
        }
        (Lang::Es, "cfg.delete_desc") => {
            "Desactivado por defecto al iniciar para evitar eliminaciones accidentales de videos o carpetas."
        }

        (Lang::En, "cfg.delete_on") => "Enabled · Deletion unlocked",
        (Lang::Pt, "cfg.delete_on") => "Enabled · Exclusão liberada",
        (Lang::Es, "cfg.delete_on") => "Activado · Eliminación libre",

        (Lang::En, "cfg.delete_off") => "Disabled · Protected",
        (Lang::Pt, "cfg.delete_off") => "Disabled · Protegido",
        (Lang::Es, "cfg.delete_off") => "Desactivado · Protegido",

        (Lang::En, "cfg.delete_btn_off") => "Disable deletion in this session",
        (Lang::Pt, "cfg.delete_btn_off") => "Desativar exclusão nesta sessão",
        (Lang::Es, "cfg.delete_btn_off") => "Desactivar eliminación en esta sesión",

        (Lang::En, "cfg.delete_btn_on") => "Enable deletion in this session",
        (Lang::Pt, "cfg.delete_btn_on") => "Ativar exclusão nesta sessão",
        (Lang::Es, "cfg.delete_btn_on") => "Activar eliminación en esta sesión",

        (Lang::En, "cfg.upgrade_title") => "Application Updates (Auto-upgrade)",
        (Lang::Pt, "cfg.upgrade_title") => "Atualizações do aplicativo (Auto-upgrade)",
        (Lang::Es, "cfg.upgrade_title") => "Actualizaciones de la aplicación (Auto-upgrade)",

        (Lang::En, "cfg.upgrade_check") => "Check for updates",
        (Lang::Pt, "cfg.upgrade_check") => "Verificar atualizações",
        (Lang::Es, "cfg.upgrade_check") => "Buscar actualizaciones",

        (Lang::En, "cfg.appearance") => "Appearance & Display",
        (Lang::Pt, "cfg.appearance") => "Aparência e tela",
        (Lang::Es, "cfg.appearance") => "Apariencia y pantalla",

        (Lang::En, "cfg.fullscreen_on") => "Exit fullscreen (F11)",
        (Lang::Pt, "cfg.fullscreen_on") => "Sair da tela cheia (F11)",
        (Lang::Es, "cfg.fullscreen_on") => "Salir de pantalla completa (F11)",

        (Lang::En, "cfg.fullscreen_off") => "Enter fullscreen (F11)",
        (Lang::Pt, "cfg.fullscreen_off") => "Entrar em tela cheia (F11)",
        (Lang::Es, "cfg.fullscreen_off") => "Pantalla completa (F11)",

        (Lang::En, "cfg.fullscreen_shortcut") => {
            "Shortcut: press F11 anytime to enter or exit fullscreen mode."
        }
        (Lang::Pt, "cfg.fullscreen_shortcut") => {
            "Atalho: pressione F11 a qualquer momento para entrar ou sair do modo tela cheia."
        }
        (Lang::Es, "cfg.fullscreen_shortcut") => {
            "Atajo: presiona F11 en cualquier momento para entrar o salir de pantalla completa."
        }

        (Lang::En, "cfg.zoom_title") => "Interface Zoom",
        (Lang::Pt, "cfg.zoom_title") => "Zoom geral da interface",
        (Lang::Es, "cfg.zoom_title") => "Zoom general de la interfaz",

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

        (Lang::En, "edit.back_to_source") => "Back to the original",
        (Lang::Pt, "edit.back_to_source") => "Voltar ao original",
        (Lang::Es, "edit.back_to_source") => "Volver al original",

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
        (Lang::En, "mobile.upload") => "+ Upload a file from the phone",
        (Lang::Pt, "mobile.upload") => "+ Enviar arquivo do celular",
        (Lang::Es, "mobile.upload") => "+ Subir archivo del celular",
        (Lang::En, "mobile.only_long") => "Only videos longer than 1 minute",
        (Lang::Pt, "mobile.only_long") => "Só vídeos com mais de 1 minuto",
        (Lang::Es, "mobile.only_long") => "Solo videos de más de 1 minuto",
        (Lang::En, "mobile.empty") => "No videos here yet.",
        (Lang::Pt, "mobile.empty") => "Nenhum vídeo aqui ainda.",
        (Lang::Es, "mobile.empty") => "Aún no hay videos aquí.",
        (Lang::En, "mobile.trim_title") => "Trim",
        (Lang::Pt, "mobile.trim_title") => "Cortar",
        (Lang::Es, "mobile.trim_title") => "Recortar",
        (Lang::En, "mobile.change") => "Change",
        (Lang::Pt, "mobile.change") => "Trocar",
        (Lang::Es, "mobile.change") => "Cambiar",
        (Lang::En, "mobile.start") => "Start",
        (Lang::Pt, "mobile.start") => "Início",
        (Lang::Es, "mobile.start") => "Inicio",
        (Lang::En, "mobile.end") => "End",
        (Lang::Pt, "mobile.end") => "Fim",
        (Lang::Es, "mobile.end") => "Fin",
        (Lang::En, "mobile.original") => "Original",
        (Lang::Pt, "mobile.original") => "Original",
        (Lang::Es, "mobile.original") => "Original",
        (Lang::En, "mobile.crop_note") => {
            "Framing is a preview only: the export keeps the original frame."
        }
        (Lang::Pt, "mobile.crop_note") => {
            "O enquadramento é só prévia: a exportação mantém o quadro original."
        }
        (Lang::Es, "mobile.crop_note") => {
            "El encuadre es solo vista previa: la exportación mantiene el cuadro original."
        }
        (Lang::En, "mobile.new_name") => "New video name",
        (Lang::Pt, "mobile.new_name") => "Nome do novo vídeo",
        (Lang::Es, "mobile.new_name") => "Nombre del nuevo video",
        (Lang::En, "mobile.save_to") => "Save to folder",
        (Lang::Pt, "mobile.save_to") => "Salvar na pasta",
        (Lang::Es, "mobile.save_to") => "Guardar en la carpeta",
        (Lang::En, "mobile.export_clip") => "Export {} clip",
        (Lang::Pt, "mobile.export_clip") => "Exportar corte de {}",
        (Lang::Es, "mobile.export_clip") => "Exportar recorte de {}",
        (Lang::En, "mobile.processing") => "Processing...",
        (Lang::Pt, "mobile.processing") => "Processando...",
        (Lang::Es, "mobile.processing") => "Procesando...",
        (Lang::En, "mobile.base_name") => "Base name",
        (Lang::Pt, "mobile.base_name") => "Nome base",
        (Lang::Es, "mobile.base_name") => "Nombre base",
        (Lang::En, "mobile.parts_title") => "Generated parts",
        (Lang::Pt, "mobile.parts_title") => "Partes geradas",
        (Lang::Es, "mobile.parts_title") => "Partes generadas",
        (Lang::En, "mobile.parts_hint") => "Uncheck what you do not want to generate",
        (Lang::Pt, "mobile.parts_hint") => "Desmarque o que não quiser gerar",
        (Lang::Es, "mobile.parts_hint") => "Desmarca lo que no quieras generar",
        (Lang::En, "mobile.parts_summary") => "{} parts of up to 60 s",
        (Lang::Pt, "mobile.parts_summary") => "{} partes de até 60 s",
        (Lang::Es, "mobile.parts_summary") => "{} partes de hasta 60 s",
        (Lang::En, "mobile.generate") => "Generate {} clips",
        (Lang::Pt, "mobile.generate") => "Gerar {} clipes",
        (Lang::Es, "mobile.generate") => "Generar {} clips",
        (Lang::En, "mobile.pick_first") => "Pick a video first.",
        (Lang::Pt, "mobile.pick_first") => "Escolha um vídeo primeiro.",
        (Lang::Es, "mobile.pick_first") => "Elige un video primero.",
        (Lang::En, "mobile.need_folder") => "Create a folder first.",
        (Lang::Pt, "mobile.need_folder") => "Crie uma pasta primeiro.",
        (Lang::Es, "mobile.need_folder") => "Crea una carpeta primero.",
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
        (Lang::En, "mobile.history_splits") => "60s",
        (Lang::Pt, "mobile.history_splits") => "60s",
        (Lang::Es, "mobile.history_splits") => "60s",
        (Lang::En, "mobile.history_folders") => "Folders",
        (Lang::Pt, "mobile.history_folders") => "Pastas",
        (Lang::Es, "mobile.history_folders") => "Carpetas",
        (Lang::En, "mobile.history_deletions") => "Deletions",
        (Lang::Pt, "mobile.history_deletions") => "Exclusões",
        (Lang::Es, "mobile.history_deletions") => "Eliminaciones",
        (Lang::En, "mobile.history_empty") => "No activity recorded yet.",
        (Lang::Pt, "mobile.history_empty") => "Nenhuma atividade registrada ainda.",
        (Lang::Es, "mobile.history_empty") => "Aún no hay actividad registrada.",
        (Lang::En, "mobile.edit") => "Edit",
        (Lang::Pt, "mobile.edit") => "Editar",
        (Lang::Es, "mobile.edit") => "Editar",
        (Lang::En, "mobile.cut60") => "Cut 60s",
        (Lang::Pt, "mobile.cut60") => "Cortar 60s",
        (Lang::Es, "mobile.cut60") => "Cortar 60s",
        (Lang::En, "mobile.view") => "View",
        (Lang::Pt, "mobile.view") => "Ver",
        (Lang::Es, "mobile.view") => "Ver",
        (Lang::En, "mobile.copy_link") => "Copy link",
        (Lang::Pt, "mobile.copy_link") => "Copiar link",
        (Lang::Es, "mobile.copy_link") => "Copiar enlace",
        (Lang::En, "mobile.show_folder") => "Show in folder",
        (Lang::Pt, "mobile.show_folder") => "Ver na pasta",
        (Lang::Es, "mobile.show_folder") => "Ver en la carpeta",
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

        (Lang::En, "ui.nav.assistants") => "Assistants",
        (Lang::Pt, "ui.nav.assistants") => "Assistentes",
        (Lang::Es, "ui.nav.assistants") => "Asistentes",

        (Lang::En, "ui.sub.download") => "Paste the link. DoClip recognises the site.",
        (Lang::Pt, "ui.sub.download") => "Cole o link. O DoClip reconhece o site.",
        (Lang::Es, "ui.sub.download") => "Pega el enlace. DoClip reconoce el sitio.",

        (Lang::En, "ui.user_menu") => "Account menu",
        (Lang::Pt, "ui.user_menu") => "Menu da conta",
        (Lang::Es, "ui.user_menu") => "Menú de la cuenta",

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

        (Lang::En, "ui.link.hint") => "Paste a link from YouTube, X, Reddit, Instagram or TikTok",
        (Lang::Pt, "ui.link.hint") => "Cole um link do YouTube, X, Reddit, Instagram ou TikTok",
        (Lang::Es, "ui.link.hint") => "Pega un enlace de YouTube, X, Reddit, Instagram o TikTok",

        (Lang::En, "ui.link.unknown") => {
            "This link is not from YouTube, X, Reddit, Instagram or TikTok."
        }
        (Lang::Pt, "ui.link.unknown") => {
            "Este link não é do YouTube, X, Reddit, Instagram nem TikTok."
        }
        (Lang::Es, "ui.link.unknown") => {
            "Este enlace no es de YouTube, X, Reddit, Instagram ni TikTok."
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

        (Lang::En, "ui.lib.new_category") => "New category",
        (Lang::Pt, "ui.lib.new_category") => "Nova categoria",
        (Lang::Es, "ui.lib.new_category") => "Nueva categoría",

        (Lang::En, "ui.lib.manage") => "Manage playlists and categories",
        (Lang::Pt, "ui.lib.manage") => "Organizar playlists e categorias",
        (Lang::Es, "ui.lib.manage") => "Organizar listas y categorías",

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

        (Lang::En, "ui.lib.move_or_delete") => "Move clips or delete",
        (Lang::Pt, "ui.lib.move_or_delete") => "Mover clipes ou apagar",
        (Lang::Es, "ui.lib.move_or_delete") => "Mover clips o eliminar",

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

        (Lang::En, "ui.pick.media") => "Choose a video or audio file (up to 2 hours)",
        (Lang::Pt, "ui.pick.media") => "Escolha um vídeo ou áudio (até 2 horas)",
        (Lang::Es, "ui.pick.media") => "Elige un video o audio (hasta 2 horas)",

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
            "ui.sub.download",
            "ui.user_menu",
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
            "ui.lib.new_category",
            "ui.lib.manage",
            "ui.lib.playlist_actions",
            "ui.lib.edit_playlist",
            "ui.lib.change_cover",
            "ui.lib.remove_cover",
            "ui.lib.scan_folder",
            "ui.lib.copy_folder_path",
            "ui.lib.move_or_delete",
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

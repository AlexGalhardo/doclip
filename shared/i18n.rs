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
        (Lang::En, "mobile.empty") => "No video found.",
        (Lang::Pt, "mobile.empty") => "Nenhum vídeo encontrado.",
        (Lang::Es, "mobile.empty") => "No se encontró ningún video.",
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
        (Lang::En, "mobile.export_clip") => "Save clip of {}",
        (Lang::Pt, "mobile.export_clip") => "Salvar clipe de {}",
        (Lang::Es, "mobile.export_clip") => "Guardar clip de {}",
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
        (Lang::En, "mobile.cut60") => "Cut 60s",
        (Lang::Pt, "mobile.cut60") => "Cortar 60s",
        (Lang::Es, "mobile.cut60") => "Cortar 60s",
        (Lang::En, "mobile.view") => "View",
        (Lang::Pt, "mobile.view") => "Ver",
        (Lang::Es, "mobile.view") => "Ver",
        (Lang::En, "mobile.copy_link") => "Copy link",
        (Lang::Pt, "mobile.copy_link") => "Copiar link",
        (Lang::Es, "mobile.copy_link") => "Copiar enlace",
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

        (Lang::En, "mobile.tab_download") => "Download",
        (Lang::Pt, "mobile.tab_download") => "Baixar",
        (Lang::Es, "mobile.tab_download") => "Descargar",
        (Lang::En, "mobile.tab_edit") => "Edit",
        (Lang::Pt, "mobile.tab_edit") => "Editar",
        (Lang::Es, "mobile.tab_edit") => "Editar",
        (Lang::En, "mobile.tab_split") => "60 s",
        (Lang::Pt, "mobile.tab_split") => "60 s",
        (Lang::Es, "mobile.tab_split") => "60 s",
        (Lang::En, "mobile.download_sources") => "YouTube, X, Reddit, Instagram and TikTok",
        (Lang::Pt, "mobile.download_sources") => "YouTube, X, Reddit, Instagram e TikTok",
        (Lang::Es, "mobile.download_sources") => "YouTube, X, Reddit, Instagram y TikTok",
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
        (Lang::En, "mobile.category_hint") => "Letters, numbers and spaces. Up to 20 categories.",
        (Lang::Pt, "mobile.category_hint") => "Letras, números e espaços. Até 20 categorias.",
        (Lang::Es, "mobile.category_hint") => "Letras, números y espacios. Hasta 20 categorías.",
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
        (Lang::En, "mobile.account") => "Account",
        (Lang::Pt, "mobile.account") => "Conta",
        (Lang::Es, "mobile.account") => "Cuenta",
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
        (Lang::En, "mobile.cut_part") => "Part: {}",
        (Lang::Pt, "mobile.cut_part") => "Trecho: {}",
        (Lang::Es, "mobile.cut_part") => "Fragmento: {}",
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
        (Lang::En, "mobile.stills_credit") => {
            "Stills on the sign-in screen: Blender Foundation, CC BY"
        }
        (Lang::Pt, "mobile.stills_credit") => {
            "Imagens da tela de entrada: Blender Foundation, CC BY"
        }
        (Lang::Es, "mobile.stills_credit") => {
            "Imágenes de la pantalla de entrada: Blender Foundation, CC BY"
        }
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
        (Lang::En, "mobile.sign_in_note") => "Your videos stay on this phone.",
        (Lang::Pt, "mobile.sign_in_note") => "Seus vídeos ficam só neste celular.",
        (Lang::Es, "mobile.sign_in_note") => "Tus videos se quedan solo en este teléfono.",
        (Lang::En, "mobile.create_note") => "The account stays on this phone.",
        (Lang::Pt, "mobile.create_note") => "A conta fica só neste celular.",
        (Lang::Es, "mobile.create_note") => "La cuenta se queda solo en este teléfono.",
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
        (Lang::En, "mobile.err_too_long") => "This video is longer than 2 hours.",
        (Lang::Pt, "mobile.err_too_long") => "Este vídeo tem mais de 2 horas.",
        (Lang::Es, "mobile.err_too_long") => "Este video dura más de 2 horas.",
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
            "Choose a video longer than 1 minute, up to 2 hours."
        }
        (Lang::Pt, "mobile.err_split_length") => {
            "Escolha um vídeo com mais de 1 minuto, até 2 horas."
        }
        (Lang::Es, "mobile.err_split_length") => {
            "Elige un video de más de 1 minuto, hasta 2 horas."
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
        (Lang::En, "mobile.sign_in_title") => "Sign in to your library",
        (Lang::Pt, "mobile.sign_in_title") => "Entre na sua biblioteca",
        (Lang::Es, "mobile.sign_in_title") => "Entra en tu biblioteca",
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

        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

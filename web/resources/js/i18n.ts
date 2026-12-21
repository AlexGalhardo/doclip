export type Lang = "en" | "pt" | "es";

export function normalizeLang(raw?: string | null): Lang {
    const v = (raw || "").trim().toLowerCase();
    if (v === "pt" || v === "pt-br") return "pt";
    if (v === "es" || v === "es-es") return "es";
    return "en";
}

export const LANG_OPTIONS: { code: Lang; label: string }[] = [
    { code: "en", label: "English (Default)" },
    { code: "pt", label: "Português" },
    { code: "es", label: "Español" },
];

const DICT: Record<string, Record<Lang, string>> = {
    "nav.home": { en: "Home", pt: "Início", es: "Inicio" },
    "nav.library": { en: "Library", pt: "Biblioteca", es: "Biblioteca" },
    "nav.edit_video": { en: "Edit Video", pt: "Editar Vídeo", es: "Editar Video" },
    "nav.split60": { en: "60 Seconds", pt: "60 Segundos", es: "60 Segundos" },
    "nav.history": { en: "History", pt: "Histórico", es: "Historial" },
    "nav.settings": { en: "Settings", pt: "Configurações", es: "Configuración" },
    "sub.home": {
        en: "Manage snake_case folders inside exports/, rename or move media, and watch previews.",
        pt: "Gerencie pastas em exports/, renomeie ou mova mídias e assista aos previews.",
        es: "Gestiona carpetas en exports/, renombra o mueve archivos y reproduce vistas previas.",
    },
    "sub.library": {
        en: "Spotify-style playlists from exports/ folders for .mp4 videos and .mp3 audios.",
        pt: "Playlists no estilo Spotify das pastas em exports/ para vídeos .mp4 e áudios .mp3.",
        es: "Listas estilo Spotify desde carpetas de exports/ para videos .mp4 y audios .mp3.",
    },
    "sub.download": {
        en: "Download short videos (.mp4 or .mp3, max 10 min) directly into your Vault.",
        pt: "Baixe vídeos curtos (.mp4 ou .mp3, máx. 10 min) diretamente para sua pasta Vault.",
        es: "Descarga videos cortos (.mp4 o .mp3, máx. 10 min) en tu carpeta Vault.",
    },
    "sub.edit_video": {
        en: "Trim start/end timestamps and crop visually by dragging directly on the video preview.",
        pt: "Corte início/fim e ajuste o crop visualmente arrastando o mouse direto no preview.",
        es: "Recorta inicio/fin y ajusta el recorte visualmente arrastrando sobre la vista previa.",
    },
    "sub.split60": {
        en: "Automatic 60-second splitting for Instagram Reels (1 click, max 10 min).",
        pt: "Corte automático em blocos de 60 segundos para Instagram Reels (1 clique, máx. 10 min).",
        es: "Corte automático en bloques de 60 segundos para Instagram Reels (1 clic, máx. 10 min).",
    },
    "sub.history": {
        en: "Audit log of folder creations, downloads, video edits, 60s splits, MP3 extractions, renames, and deletions.",
        pt: "Registro completo de criação de pastas, downloads, edições, cortes de 60s, extrações MP3, renomeações e exclusões.",
        es: "Registro completo de carpetas, descargas, ediciones, cortes de 60s, extracciones MP3 y eliminaciones.",
    },
    "sub.settings": {
        en: "Language, session delete guard, auto-upgrade, zoom, fullscreen, default folders and tools.",
        pt: "Idioma, proteção de exclusão, auto-atualização, zoom, tela cheia, pastas padrão e ferramentas.",
        es: "Idioma, protección contra borrado, auto-actualización, zoom, pantalla completa y carpetas.",
    },
    "login.username": { en: "Username", pt: "Usuário", es: "Usuario" },
    "login.password": { en: "Password", pt: "Senha", es: "Contraseña" },
    "login.submit": { en: "Sign In", pt: "Entrar", es: "Entrar" },
    "theme.light": { en: "Light theme", pt: "Tema claro", es: "Tema claro" },
    "theme.dark": { en: "Dark theme", pt: "Tema escuro", es: "Tema oscuro" },
    "auth.user": { en: "User", pt: "Usuário", es: "Usuario" },
    "auth.logout": { en: "Logout", pt: "Sair", es: "Salir" },
    "header.limit": { en: "Max video length:", pt: "Limite por vídeo:", es: "Límite por video:" },
    "header.minutes": { en: "10 minutes", pt: "10 minutos", es: "10 minutos" },
    "btn.create_folder": { en: "Create Folder", pt: "Criar Pasta", es: "Crear Carpeta" },
    "btn.create_category": { en: "Create Category", pt: "Criar Categoria", es: "Crear Categoría" },
    "vault.col_folders": { en: "Folders", pt: "Pastas", es: "Carpetas" },
    "vault.col_assets": { en: "Assets", pt: "Assets", es: "Archivos" },
    "vault.col_preview": { en: "Preview", pt: "Preview", es: "Vista Previa" },
    "cat.modal_title": { en: "Create Category", pt: "Criar Categoria", es: "Crear Categoría" },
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
    "reddit.auth_hint": {
        en: "Reddit requires cookies for reddit.com post URLs. Provide a Netscape cookies.txt path or choose a browser (or paste a direct v.redd.it link).",
        pt: "O Reddit exige cookies para links reddit.com/r/... Informe o caminho de um cookies.txt ou escolha um navegador (ou use link v.redd.it).",
        es: "Reddit requiere cookies para enlaces reddit.com/r/... Indica cookies.txt o elige un navegador (o usa v.redd.it).",
    },
    "btn.edit": { en: "Edit", pt: "Editar", es: "Editar" },
    "btn.rename_edit": { en: "Rename / Move", pt: "Editar / Mover", es: "Editar / Mover" },
    "btn.watch": { en: "Watch", pt: "Assistir", es: "Ver" },
    "btn.delete": { en: "Delete", pt: "Excluir", es: "Eliminar" },
    "btn.copy_path": { en: "Copy Path", pt: "Copiar Caminho", es: "Copiar Ruta" },
    "btn.copy_link": { en: "Copy Link", pt: "Copiar Link", es: "Copiar Enlace" },
    "btn.view_in_folder": { en: "View in Folder", pt: "Ver na Pasta", es: "Ver en Carpeta" },
    "history.source_link": { en: "Download link", pt: "Link do download", es: "Enlace de descarga" },
    "history.link_copied": { en: "Download link copied.", pt: "Link do download copiado.", es: "Enlace de descarga copiado." },
    "btn.extract_mp3": { en: "Save Audio (.mp3)", pt: "Salvar Áudio (.mp3)", es: "Guardar Audio (.mp3)" },
    "btn.play": { en: "Play", pt: "Reproduzir", es: "Reproducir" },
    "btn.pause": { en: "Pause", pt: "Pausar", es: "Pausar" },
    "btn.cancel": { en: "Cancel", pt: "Cancelar", es: "Cancelar" },
    "btn.close": { en: "Close", pt: "Fechar", es: "Cerrar" },
    "btn.save": { en: "Save Changes", pt: "Salvar Alterações", es: "Guardar Cambios" },
    "btn.confirm_delete": { en: "Confirm Delete", pt: "Confirmar Exclusão", es: "Confirmar Eliminación" },
    "vault.all_folders": { en: "All Folders", pt: "Todas as Pastas", es: "Todas las Carpetas" },
    "vault.all_categories": { en: "All Categories", pt: "Todas Categorias", es: "Todas Categorías" },
    "vault.parent_folder": {
        en: "Parent Folder (max 2 levels: 0. exports/ -> 1. folder -> 2. subfolder)",
        pt: "Pasta Pai (máx. 2 níveis: 0. exports/ -> 1. pasta -> 2. subpasta)",
        es: "Carpeta Padre (máx. 2 niveles: 0. exports/ -> 1. carpeta -> 2. subcarpeta)",
    },
    "vault.root_exports": { en: "Root (exports/)", pt: "Raiz (exports/)", es: "Raíz (exports/)" },
    "vault.search_desc": {
        en: "Search by asset name / description...",
        pt: "Pesquisar por nome / descrição do asset...",
        es: "Buscar por nombre / descripción del archivo...",
    },
    "vault.created_at": { en: "Created", pt: "Criado em", es: "Creado" },
    "dl.link_label": { en: "Video Link * (required)", pt: "Link do Vídeo * (obrigatório)", es: "Enlace del Video * (obligatorio)" },
    "dl.name_label": { en: "File Name", pt: "Nome do Arquivo", es: "Nombre del Archivo" },
    "dl.name_tooltip": {
        en: "Required (4–128 chars, without extension). Used as both title and disk filename; must be unique across all folders.",
        pt: "Obrigatório (4–128 caracteres, sem extensão). Usado como título e nome do arquivo no disco; único em todas as pastas.",
        es: "Obligatorio (4–128 caracteres, sin extensión). Usado como título y nombre de archivo en disco; único en todas las carpetas.",
    },
    "dl.vault_label": { en: "Destination Folder", pt: "Pasta de Destino", es: "Carpeta de Destino" },
    "dl.dest_label": { en: "Full path where the file will be saved:", pt: "Caminho completo onde o arquivo será salvo:", es: "Ruta completa donde se guardará el archivo:" },
    "dl.recent": { en: "Recent downloads", pt: "Últimos downloads", es: "Descargas recientes" },
    "edit.visual_crop": { en: "Visual Crop (drag with mouse over video preview)", pt: "Crop Visual (arraste o mouse direto no preview do vídeo)", es: "Recorte Visual (arrastra el ratón sobre la vista previa)" },
    "edit.clear_crop": { en: "Clear Crop", pt: "Limpar Crop", es: "Limpiar Recorte" },
    "edit.apply": { en: "Apply Trim & Crop and Save", pt: "Aplicar Corte & Crop e Salvar", es: "Aplicar Corte y Recorte y Guardar" },
    "split.run": { en: "Auto-Split into 60 Seconds (1 Click)", pt: "Cortar Automaticamente em 60 Segundos (1 Clique)", es: "Dividir Automáticamente en 60 Segundos (1 Clic)" },
    "cfg.lang_title": { en: "Language (i18n)", pt: "Idioma (i18n)", es: "Idioma (i18n)" },
    "cfg.delete_title": { en: "Allow deleting items in this session?", pt: "Deletar itens nessa sessão?", es: "¿Permitir eliminar elementos en esta sesión?" },
    "cfg.upgrade_title": { en: "Application Updates (Auto-upgrade)", pt: "Atualizações do aplicativo (Auto-upgrade)", es: "Actualizaciones (Auto-upgrade)" },
    "cfg.appearance": { en: "Appearance & Display", pt: "Aparência e tela", es: "Apariencia y pantalla" },
    "cfg.paths_title": { en: "Default Folders & Shared SQLite", pt: "Pastas Padrão e SQLite Compartilhado", es: "Carpetas Predeterminadas y SQLite Compartido" },
    "cfg.tools_title": { en: "Media Tools", pt: "Ferramentas de Mídia", es: "Herramientas Multimedia" },
    "player.speed": { en: "Speed:", pt: "Velocidade:", es: "Velocidad:" },
    "lib.playlists": { en: "Playlists", pt: "Playlists", es: "Playlists" },
    "lib.all_playlists": { en: "All Playlists", pt: "Todas as Playlists", es: "Todas las Listas" },
    "lib.videos_only": { en: "Videos (.mp4)", pt: "Vídeos (.mp4)", es: "Videos (.mp4)" },
    "lib.audios_only": { en: "Audios (.mp3)", pt: "Áudios (.mp3)", es: "Audios (.mp3)" },
    "lib.manage_btn": {
        en: "Manage Playlists & Categories",
        pt: "Gerenciar Pastas & Categorias",
        es: "Gestionar Listas y Categorías",
    },
    "lib.manage_title": {
        en: "Manage Playlists (Folders) & Categories",
        pt: "Gerenciar Playlists (Pastas) & Categorias",
        es: "Gestionar Playlists (Carpetas) y Categorías",
    },
    "lib.move_items_btn": {
        en: "Move Items Now",
        pt: "Mover Itens Agora",
        es: "Mover Elementos Ahora",
    },
    "lib.move_and_delete": {
        en: "Move Items & Delete",
        pt: "Mover Itens & Excluir",
        es: "Mover Elementos y Eliminar",
    },
    "lib.delete_locked_hint": {
        en: "Deletion is locked for this session. Enable 'Allow deleting items in this session' in Settings to unlock delete controls.",
        pt: "Exclusão bloqueada nesta sessão. Ative 'Deletar itens nessa sessão?' em Configurações para liberar os botões de exclusão.",
        es: "Eliminación bloqueada en esta sesión. Activa '¿Permitir eliminar elementos en esta sesión?' en Configuración.",
    },
    "lib.cover_import": {
        en: "Import Cover",
        pt: "Importar Capa",
        es: "Importar Portada",
    },
    "lib.cover_remove": {
        en: "Remove Cover",
        pt: "Remover Capa",
        es: "Quitar Portada",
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
    "upd.available_body": {
        en: "A new DoClip release is ready on GitHub.",
        pt: "Uma nova versão do DoClip está pronta no GitHub.",
        es: "Hay una nueva versión de DoClip en GitHub.",
    },
    "upd.cta": {
        en: "Update",
        pt: "Atualizar",
        es: "Actualizar",
    },
    "btn.upload_media": {
        en: "Upload Video/Audio",
        pt: "Upload Vídeo/Áudio",
        es: "Subir Video/Audio",
    },
    "btn.compress_media": {
        en: "Compress Videos",
        pt: "Comprimir Vídeos",
        es: "Comprimir Videos",
    },
    "lbl.compressed": {
        en: "Compressed",
        pt: "Comprimido",
        es: "Comprimido",
    },
    "lbl.no_playlist": {
        en: "No playlist (exports/outros/)",
        pt: "Sem playlist (exports/outros/)",
        es: "Sin playlist (exports/outros/)",
    },
    "cfg.auto_logout_title": {
        en: "Auto-logout",
        pt: "Auto-logout",
        es: "Cierre automático",
    },
    "cfg.auto_logout_never": { en: "Never", pt: "Nunca", es: "Nunca" },
    "cfg.auto_logout_5m": { en: "5 minutes", pt: "5 minutos", es: "5 minutos" },
    "cfg.auto_logout_15m": { en: "15 minutes", pt: "15 minutos", es: "15 minutos" },
    "cfg.auto_logout_30m": { en: "30 minutes", pt: "30 minutos", es: "30 minutos" },
    "cfg.auto_logout_60m": { en: "1 hour", pt: "1 hora", es: "1 hora" },
    "auth.create_account": { en: "Create Account", pt: "Criar Conta", es: "Crear Cuenta" },
    "auth.setup_title": {
        en: "First-Time Setup",
        pt: "Configuração Inicial",
        es: "Configuración Inicial",
    },
    "auth.back_to_login": {
        en: "Sign In to Existing Account",
        pt: "Ir para Login",
        es: "Ir a Iniciar Sesión",
    },
    "auth.forgot_backup": {
        en: "Recover with Backup Code",
        pt: "Recuperar com Código de Backup",
        es: "Recuperar con Código de Respaldo",
    },
    "auth.backup_codes_title": {
        en: "Save Your 5 Backup Codes",
        pt: "Salve seus 5 Códigos de Backup",
        es: "Guarda tus 5 Códigos de Respaldo",
    },
    "auth.backup_codes_hint": {
        en: "Each code can be used once to reset your password if you forget it. Store them safely.",
        pt: "Cada código pode ser usado uma vez para redefinir sua senha caso você esqueça. Guarde em local seguro.",
        es: "Cada código se puede usar una vez para restablecer tu contraseña. Guárdalos en un lugar seguro.",
    },
    "cfg.display_profile": {
        en: "Auto Display Profile",
        pt: "Perfil Automático de Tela",
        es: "Perfil Automático de Pantalla",
    },
    "cfg.display_profile_desc": {
        en: "Automatically detects your monitor resolution in the background and adapts sidebar, columns, and typography.",
        pt: "Detecta automaticamente a resolução do seu monitor em segundo plano e adapta sidebar, colunas e fontes.",
        es: "Detecta automáticamente la resolución de tu monitor en segundo plano y adapta barra lateral, columnas y fuentes.",
    },
    "lib.preview_always_on": {
        en: "PREVIEW · ALWAYS ON",
        pt: "PREVIEW · SEMPRE ATIVO",
        es: "VISTA PREVIA · SIEMPRE ACTIVA",
    },
};

export function t(lang: Lang, key: string): string {
    return DICT[key]?.[lang] ?? DICT[key]?.en ?? key;
}

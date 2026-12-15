# Domínio e Requisitos do MemeVault

## Propósito
Centralizar downloads, organização em pastas, visualização completa e edição rápida de vídeos curtos e memes para criação de conteúdo (Reels, Shorts, Stories, TikTok, WhatsApp e Telegram).

## Navegação Principal (8 Links da Sidebar)
1. **Vault:** gerenciamento de pastas (criar, editar, excluir, escanear), mover assets entre pastas, trocar categoria, ver espaço ocupado em disco por vault e por vídeo individual, e preview completo do vídeo.
2. **YouTube:** download de YouTube / YouTube Shorts (`.mp4` ou `.mp3`), nome customizado, pasta, categoria e preview.
3. **X.com:** download de vídeos do X/Twitter (`.mp4` ou `.mp3`), nome customizado, pasta, categoria e preview.
4. **Reddit:** download de vídeos do Reddit (`.mp4` ou `.mp3`), nome customizado, pasta, categoria e preview.
5. **Instagram:** download de Instagram Reels (`.mp4` ou `.mp3`), nome customizado, pasta, categoria e preview.
6. **TikTok:** download de vídeos curtos do TikTok (`.mp4` ou `.mp3`), nome customizado, pasta, categoria e preview.
7. **Edit Video:** selecionar vídeo do Vault ou fazer upload local, cortar tempo (`start`..`end`) e fazer crop de dimensões (`x`, `y`, `width`, `height`) com preview completo.
8. **60 seconds:** selecionar vídeo do Vault ou fazer upload (> 60s e <= 600s) e gerar automaticamente blocos de 60 segundos com 1 clique (ex.: 2m25s → 60s + 60s + 25s).

## Restrições de Domínio
- **Duração máxima:** `600` segundos (10 minutos). Vídeos maiores são recusados antes do download, importação ou processamento.
- **Autenticação inicial:** `alex` / `alex123`.
- **Categorias iniciais:** `Risadas`, `Danças`, `Não Acredito`, `Games`, `Filmes`, `Chorando`.

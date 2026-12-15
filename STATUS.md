# STATUS — MemeVault

**Atualizado em:** 15/12/2026 14:15 BRT (`America/Sao_Paulo`)
**Versão:** `v1.2.0`
**Branch:** `main`

## Resumo da Entrega (`v1.2.0`)

Todas as 18 tarefas do `TODO.md` + a suíte E2E completa com links reais das 5 plataformas foram implementadas com paridade nos 3 alvos (`desktop/`, `web/` e `mobile/`):

- **Notificações Toast flutuantes** no canto superior direito (zero banners inline fixos).
- **Vaults exclusivamente em `exports/`** com 7 pastas padrão `snake_case` (`games`, `risadas`, `dancando`, `comemoracao`, `filmes`, `outros`, `nao_acredito`), subpastas `video/` e `audio/`, criação/renomeação estrita em `snake_case`, botão **Save Audio (.mp3)** no preview e seletor de Vault nas telas de download.
- **Timeline clicável** no player de vídeo + **crop visual por arraste com o mouse** diretamente sobre o preview (sem inputs numéricos de X/Y/W/H).
- **i18n completo** em Configurações: **English (Default)**, **Português** e **Español**, com sidebar atualizada (`Home`/`Início`, `Edit Video`/`Editar Vídeo`, `60 Seconds`/`60 Segundos`).
- **Login flat** sem card e sem subtexto (`Sign In` / `Entrar`), **rodapé da sidebar** no padrão `patrimonio/` (sem info de Build), **data de criação** nos vídeos, **Copiar Caminho**, **Renomear + Mover** entre vaults, **texto preto puro** no tema claro e SQLite unificado em `shared/memevault.sqlite`.

## Qualidade e Testes Validados

| Alvo / Suíte | Verificação | Resultado |
| :--- | :--- | :--- |
| `web/` (frontend) | `bun run build` (React + Inertia + Tailwind v4) | OK (`app.css` 37.55 kB, `app.js` 560.49 kB) |
| `web/` (Rust) | `cargo fmt` + `cargo clippy -j 1 --all-targets -- -D warnings` + `cargo test -j 1` | OK (0 warnings, 9 testes) |
| `desktop/` (Rust) | `cargo fmt` + `cargo clippy -j 1 --all-targets -- -D warnings` + `cargo test -j 1` | OK (0 warnings, 14 testes + 1 E2E local) |
| `mobile/` (Rust + Slint) | `cargo fmt` + `cargo clippy -j 1 --all-targets -- -D warnings` + `cargo test -j 1` | OK (0 warnings, 8 testes) |
| **E2E Real (5 plataformas)** | `desktop/tests/e2e_platforms_test.rs` (`--ignored --nocapture`) | OK (45.76s): YouTube (533 KB), X.com (8.56 MB), Reddit (2.37 MB), Instagram (1.02 MB), TikTok (1.54 MB), Direct MP3 (331 KB), MP4→MP3 (163 KB), Trim+Crop (235 KB), Rename+Move |

## Próximo Passo Imediato

- Compilar e publicar a release sincronizada `v1.2.0` (`Build DD-MM-YYYY HH:mm`) no GitHub Releases via `build-all-release.bat --publish`.

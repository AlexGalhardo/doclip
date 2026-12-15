---
description: Regras de dominio obrigatorias do MemeVault (login, categorias, limite de 10 minutos, espaco em disco, cortes 60s e previews).
---

# Regra: Dominio MemeVault

1. **Autenticacao:** usuario inicial semeado no SQLite: `alex` / `alex123` (PBKDF2-HMAC-SHA256).
2. **Categorias iniciais obrigatorias (6):** `Risadas`, `Danças`, `Não Acredito`, `Games`, `Filmes`, `Chorando`.
3. **Navegacao principal (8 itens na sidebar):** `Vault`, `YouTube`, `X.com`, `Reddit`, `Instagram`, `TikTok`, `Edit Video`, `60 seconds`.
4. **Limite maximo de duracao:** rejeitar videos maiores de **10 minutos (`600` segundos)** em downloads, importacoes, edicoes e cortes de 60 segundos.
5. **Cortes de 60 segundos:** dividir automaticamente em blocos consecutivos de ate 60 segundos (ex.: 2m25s = 3 videos de 60s, 60s e 25s) com 1 clique.
6. **Espaco em disco:** calcular e exibir o tamanho ocupado em disco de cada pasta (vault) e de cada video/audio individual.
7. **Preview completo de video:** oferecer preview para assistir o video completo no Vault, nos Downloads, no Edit Video e no 60 seconds.

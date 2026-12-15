# Projeto MemeVault

## Contexto

Vamos criar um projeto chamado MemeVault, onde o objetivo principal é criar um hub para eu salvar assets, 
principalmente vídeos, para eu usar em redes sociais, reels, stories, shorts, videos curtos, grupos de mensagem como whatsapp
e telegram etc.

A ideia principal é eu passar links dos videos curtos dos sites: YouTube Shorts, Reddit, X.com, Instagram, TikTok -> e a aplicação
salvar automaticamente esses videos em pastas pré criadas por mim, de forma organizada, para eu usar na edição de videos e compartilhar na internet

A tecnologia principal será o https://github.com/ytdl-org/youtube-dl como esperado.

## Requisitos técnicos e funcionais

- Git privado para salvar o trabalho: https://github.com/AlexGalhardo/meme-vault

- Usar rust como linguagem principal
- Usar laravel-rust como framework principal e sqlite como banco principal
- Usar https://gpui-kit.com/ no frontend
- Usar a estrutura desse outro projeto meu que estou desenvolvendo em paralelo: https://github.com/AlexGalhardo/patrimonio como scaffold desse novo projet
	- Precisa ter README.md
	- .editorconfig
	- .githooks/
	- .agents/
		- usar mesmas skills do beautfiullrust e adaptar as outras skills, assim como o rules/ e os workflows/
	- versão desktop/ mobile/ e web/
	- seguir o mesmo fluxo de release com changelog e semver e conventional commits
	- criar os arquivos AGENTS, CLAUDE e GEMINI.md também
	- pasta docs/ para documentação geral do projeto, para agentes de i.a
	- Na versão web, usar laravel rust também com reactjs e inertia no frontend, além do tailwindcss v4

- Ter login igual com nome e senha -> crie como usuário default ja no seed inicial username 'alex' e senha 'alex123'

- Categorias iniciais dos assets que eu posso escolher para classificar cada asset individualmente:
	- Risadas
	- Danças
	- Não Acredito
	- Games
	- Filmes
	- Chorando

- Nos links principais da sidebar deve ter 6 links principais:
	- 1. Vault -> vai mostrar as principais pastas do meu PC onde os assets são gerados -> aqui eu consigo criar, editar, excluir pastas, além de mover os itens de uma pasta para a outra
	- 2. YouTube -> baixar videos do youtube, escolher nome do arquivo .mp4 ou .mp3, escolher pasta onde será salvo, categoria, etc
	- 3. X.com -> baixar videos do x.com, escolher nome do arquivo .mp4 ou .mp3, escolher pasta onde será salvo, categoria, etc
	- 4. Reddit -> baixar videos do reddit, escolher nome do arquivo .mp4 ou .mp3, escolher pasta onde será salvo, categoria, etc
	- 5. Instagram -> baixar videos dos reels do instagram, escolher nome do arquivo .mp4 ou .mp3, escolher pasta onde será salvo, categoria, etc
	- 6. TikTok -> baixar videos curtos do tiktok, escolher nome do arquivo .mp4 ou .mp3, escolher pasta onde será salvo, categoria, etc
	- 7. Edit Video -> eu escolho algum video do meu vault ou faço upload e posso cortar o video de minuto x até minuto y e fazer crop das dimensões (x, y) do video também
	- 8. 60 seconds -> faço upload do video com mais de 1 minuto -> e clicando em apenas 1 botão, é feito automaticamente os cortes de 60 segundos do video e salvo em alguma pasta pré-selecionada
		- Exemplo: video tem 2minutos e 25 segundos -> será cortados os primeiros 60 segundos, depois a segunda parte do segundo 61 até 120 e o terceiro video com 25 segundos -> 3 videos
		- Reels do instagram aceitam videos de até 1 minuto no máximo
	- Por questões práticas, não aceite vídeos maiores de 10 minutos agora no sistema.
    - Coloque informação de quanto cada vault (pasta) e quanto cada video individual está ocupando de espaço atualmente no PC também
    - Nos preview dos videos, coloque um preview para eu poder assistir o video completo também, seja na edição, nos download ou ver os assets individuais também

## grill-me

- Se você tiver dúvidas técnicas, de produto, sugestões, perguntas etc -> use a skill https://github.com/mattpocock/skills/blob/main/docs/productivity/grill-me.md e me faça essas perguntas para vc não ter nenhuma dúvida



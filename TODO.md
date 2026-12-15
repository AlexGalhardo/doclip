# Tarefas

1. Crie essas novas pastas em exports/ ->  musicas, memes, tech, animais, engraçado;
2. Quando o deletar itens nessa sessão estiver desativado nas configurações -> não mostrar os botões de excluir (hidden) na interface do usuário;
3. Colocar botão para minimizar/maximizar sidebar;
4. Na tela de inicio, faça os ajustes:
	a. Coloque o botão 'Criar Pasta' na primeira linha, ali na extrema direita da row 'Inicio'
		- Do lado direito do botão 'Criar Pasta' coloque um novo botão chamado 'Criar Categoria' 
		- Deixe criar no máximo 20 categorias
		- Apenas letras e numeros
		- Sem caracteres especiais e sem nome de categoria igual
		- Padrão tudo uppercase para salvar categoria e durante a digitação;
	b. Remova o texto 'Pastas do vault...' e seu subtexto 'exports/...'
	c. Coloque o filtro de pesquisa no topo da section, debaixo da primeira row do inicio, no conteudo principal da página
	d. Separe em 3 colunas, com mesma width, os dados:
		- Primeira coluna: Os cards de cada pasta;
		- Segunda coluna: Os assets individuais;
		- Terceira coluna: o preview executavel do asset (video/audio)
	- Para melhorar a UX do usuário
	- Mantenha mesmo padrao nos cards das 3 colunas: width, spacing, padding, margin, etc
5. O title e o file name on disk, devem sempre ser o mesmo, para facilitar identificação dos assets;
6. As categorias devem ser sempre interligadas com os nomes das pastas, exemplo:
	- Pasta nao_acredito foi criada -> Nova categoria criada automaticamente "Não Acredito"
	- Pasta já existente games -> Criar categoria padrão "Games"
7. Bloqueie a ação de salvar o mesmo audio 2x em audio .mp3 e também salvar 2 assets com nomes iguais, mesmo que estejam em pastas diferentes ou categorias diferentes;
	- No minimo 4 characteres e no máximo 128 para nome dos videos

8. Retire ali dos select de pasta destino o tamanho total da pasta em bytes nas paginas de download, isso deve ficar na tela de inicio apenas;
9. No Formato -> deixe apenas .mp4 e .mp3 para selecionar sem o videos/ e audio/
10. Resolva esse problema de login do reddit -> C:\dev\vault\erro_reddit_download.png
11. Use esse novo icone oficial para o projeto -> C:\dev\vault\icon.png -> tanto na sidebar, no favicon do site e dos apps desktop e mobile
12. Transforme esse projeto em padrão open source, seguindo esse modelo de README.md -> https://github.com/AlexGalhardo/vukem-tools/blob/main/LICENSE.md
	- Também crie os 4 arquivos open source adicional -> LICENSE.md, SECURITY.md, CONTRIBUTING.md e CODE_OF_CONDUCT.md
	- Deixe o README.md, todos as skills, rules, workflows, docs/ etc em ingles;
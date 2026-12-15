# Tarefas

1. Use toast no canto superior direito para mostrar ações sucess/error/warning e remova os alertas fixos na UI;
2. A pasta padrão onde serão salvos todos os assets e videos é dentro da pasta exports/ apenas -> ajeite para remover a pasta antiga;
3. No download do video, coloque opção para escolher qual pasta vault será salvo aquele video;
4. O nome das pastas deve seguir o padrão -> snake_case e lowercase apenas, sem espaços e caracteres especiais;
	- aproveite e já crie as pastas padrões dentro do exports/:
		- games
		- risadas
		- dançando
		- comemoracao
		- filmes
		- outros
		- nao_acredito
	- para cada pasta acima, crie as 2 subpastas também: video/ e audio/
	- quando eu salvar um video, coloque opção no preview do video para salvar apenas o audio .mp3 daquele video e salvar direto na pasta audio/ também;
5. Nos videos individuais, no histórico etc da tela Vault etc -> sempre mostrar data que foi criado aquele video;
6. Nos videos individuais, criar botão de edição para eu conseguir mudar nome do video/asset e poder mudar de pasta;
7. Colocar botão para eu poder copiar o caminho completo daquela pasta no sistema windows;
8. Player preview de video -> não consigo clicar na timeline rodando para escolher o ponto exato do video igual o youtube, ajeite isso também se possível;
9. No edit Video -> Mude o nome para 'Editar Video' e também -> no crop video, deve ser manual e visual o crop do video, eu mecho com o mouse direto no preview do video, sem inserir as dimensões com inputs;
10. Na sidebar, mude de '60 Seconds' para '60 Segundos'
11. Na sidebar, mude de 'Vault' para 'Inicio'
12. Nas configurações, coloque uma opção de i8n para poder traduzir a aplicação para inglês e espanhol também -> deixe inglês como default, e traduza toda a interface para as 2 linguas adicionais também, além do português.
13. No login, remova a cor do card do formulario, deixando tudo flat com o background, igual o projeto patrimonio/
14. Remova o subtexto 'Hub de vídeos curtos...' do login também
15. Mude o texto do botão de 'Entrar no MemeVault' para 'Entrar' apenas
16. Na sidebar footer, deixe no mesmo padrão do patrimonio/, menos a informação do build; coloque um <hr/> no sidebar footer e coloque o link de configurações lá também;
17. O lugar padrão do sqlite deve ficar em algum lugar dentro da pasta do projeto, para ficar fácil encontrar ele, ajeite isso; talvez dentro da pasta shared, para o sqlite ser compartilhado nas 3 frentes: desktop, web e mobile
18. Na versão light theme -> foque em deixar todas as letras com cor preta, para ficar fácil a leitura




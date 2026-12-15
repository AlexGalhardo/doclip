# Tarefas

1. Coloque botões redondos em cor vermelho para excluir assets;
2. Coloque nas configurações o mesmo padrão do projeto patrimonio para -> enable/disabled excluir assets na sessão atual (disabled default);
3. Crie a tela configurações também com link na sidebar, no mesmo padrão do projeto patrimonio -> aumentar/diminuir zoom, colocar em modo tela inteira, etc;
4. O player de video preview do video não está funcionando, o video não roda, fica em freeze eterno -> implemente esse video player completo, para poder ver o video, pausar, e aumentar velocidade em até 2x, igual youtube;
5. No download dos videos -> coloque barra de loading em 2 etapas -> pegando o video da url e mostrando o preview dele e depois o loading com % de 0 a 100% do video sendo baixado;
6. Deixe os icones de edição também com botões com a palavra explicita: Renomear, Editar, etc -> use modais para edição, criação e deleção dos assets -> na exclusão, o modal deve pedir para o usuário confirmar deleção do asset;
7. Inputs de link e nome do arquivo devem ser obrigatórios ali nas telas de download;
	- Deixar explicito também o caminho completa da pasta onde aquele video será salvado nessas telas de download;
8. Por padrão, crie a pasta uploads/ na raiz aqui do projeto que serão onde ficarão os uploads dos arquivos e exports/ onde ficarão salvos os videos do vault;
	- coloque no .gitignore para ignorar os arquivos do tipo video e mp3, mas salve as 2 pastas para serem salvas no github em assets dentro;
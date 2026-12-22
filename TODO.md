# Tarefas

## Release `v0.14.0`

- [x] 1. Faça o git clone desse projeto meu: https://github.com/AlexGalhardo/doclip -> com os arquivos direto aqui na raiz, sem criar subpasta doclip/ adicional
- [x] 2. Coloque dimensões minimas de height x width no GUI para não quebrar os elementos visuais da UI
- [x] 3. Nos settings, coloque mais 5 cores para o usuário escolher para o launcher dele, além do verde padrão: azul, vermelho, laranja, preto/branco, roxo
- [x] 4. No launcher dos preview, retire os botões '+5s' e '-5s'
- [x] 5. Coloque nos launcher dos preview o volume de 0 a 100 igual do youtube, para que o usuário possa rolar a barra
- [x] 6. No nome da janela, ao invés de colocar o Build datetime, coloque o 'NoClip [release number, ex: 0.13.0]
- [x] 7. Aumente o limite de tempo para baixar videos para 2 horas, se possível, se não 1 hora;
- [x] 8. As vezes, quando vou baixar videos do YouTube, da o error 'HTTP 403' e quando eu peço na segunda ou terceira vez, consegue baixar -> coloque um fallback para tentar até 5x em sequencia, se continuar dando esse erro
- [x] 9. Coloque telemetria para pegar errors do software e abrir issues automaticamente no github, de forma bem estruturada, técnica e específica, para você conseguir identificar o problema rapidamente e conseguir/saber resolver aqui no código -> as issues também serão resolvidas com agentes de IA
- [x] 10. Coloque botão para o usuário poder ver os vídeos em modo FULLSCREEN também;
- [x] 11. Em telas ultrawide 21:9 ou maiores, como a minha, nas telas de download, deixe dividio em 3 colunas: a primeira deixe o histórico, a segunda coluna deixe os dados para input link, nome, pastas etc, e a ultima coluna com o preview do video
  - [x] a. Aumente o width em uns 25% da sidebar em telas ultrawide 21:9 também, tem espaço
  - [x] b. Deixe a letra padrão 100% como é o modo 120% atualmente em ultrawide 21:9 (que eu estou usando agora, o 100% fica muito pequena no meu monitor), para aumentar o padrão dessas 3 fontes em ultrawide
- [x] 12. Adicione funcionalidade:
  - [x] a. Caso usuário esteja ouvindo audios -> fica com aquela barra de player mp3 igual do spotify no footer da aplicação tocando em 'background' em z index 10, enquanto o usuário pode ir navegando nas outras telas, sem parar o audio;
  - [x] b. Caso usuário esteja assistindo videos -> faça a mesma coisa, mas com aquela tela pequena no canto inferior direito, igual youtube faz, para usuário poder mecher nas outras telas.
- [x] 13. Melhore as telas de edição de video, 60 seconds e history
  - [x] a. Use o MCP do figcraft aqui do meu PC para recriar essas telas, e deixe elas em design/ para eu ver e aprovar elas antes de começar a aplicar no código
  - [x] b. A ideia principal é facilitar a UX do usuário e fazer com que ele rapidamente possa escolher um dos seus videos da livraria que ele já baixou antes para poder editar ou cortar ele
- [x] 14. Nas páginas library e home, aumente um pouco o width do container de preview do video/audio, para não ficar tão apertado

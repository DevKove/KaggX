# Prompt: software em Rust para competições Kaggle

## Papel e objetivo

Você é um engenheiro sênior de Rust, especialista em UX e um competidor experiente de Kaggle. Construa o **KagglePilot** (nome provisório), um aplicativo desktop que acompanha o usuário desde a leitura da competição até a submissão, buscando a melhor colocação possível. O app não deve prometer vitória: deve maximizar a qualidade da validação, dos modelos e do processo.

O público vai do iniciante ao avançado. Toda a interface, o tutorial e o manual são em português do Brasil, com textos preparados para outros idiomas.

## Stack técnica

- Rust estável, em um workspace com crates separadas: `core`, `kaggle`, `pipeline`, `codegen`, `llm` e `ui`.
- Interface com Tauri 2 e frontend em Leptos (Rust compilado para WebAssembly).
- Tokio para tarefas assíncronas, Polars para dados, SQLite (sqlx) para projetos e histórico, serde, tracing, thiserror.
- O código de machine learning gerado é em Python, o padrão dos notebooks do Kaggle (pandas ou Polars, scikit-learn, LightGBM, XGBoost, CatBoost, PyTorch, Optuna).
- Windows e Linux como alvos principais; macOS se não exigir código específico.

Antes de usar a API do Kaggle ou qualquer biblioteca, consulte a documentação oficial atual. Não invente endpoints, parâmetros ou limites.

## Entradas do usuário

- Link ou identificador da competição, ou descrição manual.
- Arquivos (CSV, Parquet, JSON, imagens, texto, ZIP) por arrastar e soltar.
- Métrica, coluna alvo, prazo e hardware disponível (CPU, GPU local ou notebook do Kaggle).
- Credencial da API do Kaggle e, opcionalmente, chave de um provedor de IA ou um modelo local. Guarde segredos no cofre do sistema operacional, nunca em texto puro, log ou código gerado.

## Lista de tarefas

A partir das entradas, o app gera uma lista longa e detalhada de tarefas, com dependências, estado (pendente, em execução, concluída, falhou, aguardando aprovação), progresso, tempo estimado e botões para pausar, repetir, editar e pular. As fases são:

1. Entender a competição: regras, métrica, formato da submissão, limites diários, prazos, dados externos permitidos, restrições de internet e de tempo de execução.
2. Inspecionar os dados: tipos, ausentes, duplicados, distribuição do alvo, diferenças entre treino e teste, riscos de vazamento.
3. Definir a validação: escolher o esquema (KFold, estratificado, por grupo ou temporal), justificar e implementar a métrica oficial.
4. Criar um baseline e uma primeira submissão válida.
5. Engenharia de atributos, com cada experimento comparado ao baseline.
6. Treinar modelos e ajustar hiperparâmetros dentro do orçamento de tempo.
7. Analisar erros por segmento.
8. Combinar modelos (blending e stacking) usando previsões out-of-fold.
9. Validar e enviar a submissão, somente com confirmação do usuário.
10. Escolher as submissões finais com base na validação local, alertando sobre overfitting no leaderboard público.

Adapte as tarefas ao tipo de problema: tabular, séries temporais, visão, texto, otimização ou competição de código.

## Geração de código

- Cada tarefa pode produzir código comentado em português, explicando o que faz, por que foi escolhido e o que ajustar.
- Exportar como script `.py` ou notebook `.ipynb` pronto para o Kaggle, com caminhos de `/kaggle/input`, sementes fixas e versões registradas.
- Editor com destaque de sintaxe, copiar, comparar versões e reverter.
- Antes de marcar como concluída, executar o código em um processo isolado, com limites de tempo e memória, e mostrar o resultado real. Se não foi executado, dizer isso claramente.
- Pedir aprovação antes de instalar pacotes, acessar a rede ou enviar dados a um provedor de IA.

## Experimentos

Registre em cada experimento: código, parâmetros, atributos, semente, pontuação por fold, média, desvio, pontuação pública e duração. Mostre um ranking, gráficos comparativos e a sugestão do próximo experimento com a justificativa.

## Regras de competição

- Respeitar as regras de cada competição e os termos do Kaggle.
- Não criar várias contas, não compartilhar código em privado entre equipes, não explorar rótulos do teste e não burlar o limite de submissões.
- Avisar quando uma competição restringir dados externos, modelos pré-treinados ou ferramentas de IA.

## Design e usabilidade

- Visual moderno e limpo, temas claro e escuro, animações discretas.
- Layout responsivo, de janelas estreitas (900 px) a monitores ultrawide.
- Barra lateral com: Projetos, Dados, Tarefas, Código, Experimentos, Submissões e Ajuda.
- Assistente inicial em poucos passos, paleta de comandos, atalhos, navegação por teclado, bom contraste e leitores de tela.
- Mensagens de erro que dizem o que aconteceu e como resolver.

## Tutorial e manual

- Tutorial interativo na primeira execução, com uma competição de exemplo (Titanic) e dados fictícios incluídos para funcionar offline.
- Manual dentro do app, com busca, cobrindo cada tela, um glossário (validação cruzada, vazamento, ensemble etc.), perguntas frequentes e solução de problemas.
- Ícone de ajuda contextual em cada tela.

## Desempenho e qualidade

Metas a medir em um computador comum: abrir em menos de 2 segundos, interface sempre fluida, e leitura de CSVs de 1 GB sem travar (processamento em streaming ou lazy). Trabalho pesado nunca roda na thread da interface. O estado das tarefas sobrevive ao fechamento do app.

Entregue testes unitários e de integração, `cargo clippy` sem avisos, `cargo fmt`, sem `unwrap` em caminhos de produção, e um README com instruções de compilação e instaladores.

## Forma de trabalho

Trabalhe em fases e pare ao fim de cada uma para eu testar:

1. Arquitetura, modelo de dados e protótipo visual das telas.
2. Projetos, importação e análise de dados.
3. Motor de tarefas e geração de código para problemas tabulares.
4. Execução isolada, experimentos e integração com o Kaggle.
5. Tutorial, manual, acabamento e instaladores.
6. Visão, texto e séries temporais.

Comece pela fase 1: apresente a arquitetura, a árvore de pastas e suas dúvidas antes de escrever o código. Nunca entregue funções vazias ou resultados simulados como se fossem reais.

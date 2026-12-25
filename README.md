<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/DevKove/KaggX/main/docs/assets/kaggx-banner-dark.png">
  <img alt="KagglePilot" src="https://raw.githubusercontent.com/DevKove/KaggX/main/docs/assets/kaggx-banner-light.png" width="920">
</picture>

</div>

<br>

<div align="center">

# KagglePilot

### Transforme uma competição de Kaggle em decisões acompanháveis.

<sub>Organize dados, valide modelos, preserve experimentos e envie resultados com controle humano.</sub>

<br>

[![Visual](https://img.shields.io/badge/Interface-Leptos%20%2B%20Tauri-111827?style=for-the-badge)](https://tauri.app/)
[![Linguagem](https://img.shields.io/badge/Linguagem-Rust-DE8B3E?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Dados](https://img.shields.io/badge/Dados-Polars-4F46E5?style=for-the-badge)](https://pola.rs/)
[![Estado](https://img.shields.io/badge/Estado-SQLite-4EA1D3?style=for-the-badge&logo=sqlite&logoColor=white)](https://sqlite.org/)

</div>

<br>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/DevKove/KaggX/main/docs/assets/kaggx-workflow-dark.png">
  <img alt="Fluxo de trabalho do KagglePilot" src="https://raw.githubusercontent.com/DevKove/KaggX/main/docs/assets/kaggx-workflow-light.png" width="920">
</picture>

<br>

## Por que o KagglePilot

Uma competição não deve depender de notas soltas, scripts perdidos ou resultados sem contexto.

O KagglePilot acompanha o trabalho completo — da leitura das regras à escolha da submissão final — mantendo o processo claro, rastreável e responsável.

<br>

<div>

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🧭 Comece sem a planilha virar caos</h3>
      Concentre competição, hardware, métrica, coluna alvo e arquivos em um único projeto.
    </td>
    <td width="50%" valign="top">
      <h3>📊 Veja os dados antes de modelar</h3>
      Identifique tipos, ausências e dimensões dos arquivos importados antes do primeiro experimento.
    </td>
  </tr>
  <tr>
    <td valign="top">
      <h3>🧪 Confie na validação</h3>
      Acompanhe folds, métricas, versões e comparações em vez de otimizar apenas o leaderboard público.
    </td>
    <td valign="top">
      <h3>🔐 Preserve seus segredos</h3>
      Credenciais ficam no cofre do sistema operacional, fora de código, logs e arquivos de projeto.
    </td>
  </tr>
</table>

</div>

<br>

## Acompanhamento completo

Cada projeto avança por uma sequência adaptada ao tipo de problema:

<div align="center">

**Entender** &nbsp;→&nbsp; **Inspecionar** &nbsp;→&nbsp; **Validar** &nbsp;→&nbsp; **Modelar** &nbsp;→&nbsp; **Analisar** &nbsp;→&nbsp; **Submeter**

</div>

O progresso persiste no SQLite. O trabalho pesado é isolado da interface. Nenhuma submissão é enviada sem confirmação explícita.

<br>

## Experiência planejada

<table>
  <tr>
    <td width="25%" align="center"><b>Projetos</b><br><sub>Escopo e configuração</sub></td>
    <td width="25%" align="center"><b>Dados</b><br><sub>Inspeção e perfis</sub></td>
    <td width="25%" align="center"><b>Tarefas</b><br><sub>Dependências e estado</sub></td>
    <td width="25%" align="center"><b>Experimentos</b><br><sub>Métricas e comparações</sub></td>
  </tr>
</table>

<br>

## Tecnologia

O KagglePilot combina uma interface desktop moderna com ferramentas Rust maduras:

- **Tauri 2** para integração nativa com Windows e Linux
- **Leptos** para uma interface responsiva compilada em WebAssembly
- **Tokio** para operações assíncronas
- **Polars** para leitura eficiente de dados
- **SQLite** para estado persistente
- **Serde** e **thiserror** para tipos claros e mensagens úteis

<br>

## Preparar o projeto

Use Rust estável, Node.js, Trunk e as dependências nativas do Tauri 2.

No Linux, instale GTK, WebKitGTK e utilitários de empacotamento por meio do gerenciador da distribuição.

Para executar o aplicativo desktop:

No diretório de desenvolvimento, use **KagglePilot Desktop** para iniciar o Tauri em modo local.

Para compilar instaladores:

Os instaladores são produzidos pelo Tauri a partir do crate desktop do workspace.

<br>

## Estado atual

<table>
  <tr>
    <td width="16%" align="center"><b>01</b><br><sub>Arquitetura</sub></td>
    <td width="16%" align="center"><b>02</b><br><sub>Dados</sub></td>
    <td width="16%" align="center"><b>03</b><br><sub>Tarefas</sub></td>
    <td width="16%" align="center"><b>04</b><br><sub>Execução</sub></td>
    <td width="16%" align="center"><b>05</b><br><sub>Acabamento</sub></td>
    <td width="16%" align="center"><b>06</b><br><sub>IA aplicada</sub></td>
  </tr>
  <tr>
    <td align="center">Concluído</td>
    <td align="center">Concluído</td>
    <td align="center">Próxima fase</td>
    <td align="center">Planejado</td>
    <td align="center">Planejado</td>
    <td align="center">Planejado</td>
  </tr>
</table>

<br>

<div align="center">

<sub>Feito para competir melhor — não para confiar cegamente em um número.</sub>

</div>

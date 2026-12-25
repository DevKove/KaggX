use kaggx_core::{Dataset, Project, ProjectDraft};
use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::JsValue;

#[wasm_bindgen::prelude::wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"])]
    async fn invoke(cmd: &str, args: JsValue) -> JsValue;
}

async fn list_projects() -> Result<Vec<Project>, String> {
    let value = invoke("list_projects", JsValue::NULL).await;
    serde_wasm_bindgen::from_value(value)
        .map_err(|error| format!("Não foi possível carregar os projetos: {error}"))
}

async fn create_project(draft: ProjectDraft) -> Result<Project, String> {
    let args = serde_wasm_bindgen::to_value(&serde_json::json!({ "draft": draft }))
        .map_err(|error| format!("Não foi possível preparar o projeto: {error}"))?;
    let value = invoke("create_project", args).await;
    serde_wasm_bindgen::from_value(value)
        .map_err(|error| format!("Não foi possível criar o projeto: {error}"))
}

async fn choose_dataset() -> Result<Option<String>, String> {
    let value = invoke("choose_dataset_command", JsValue::NULL).await;
    serde_wasm_bindgen::from_value(value)
        .map_err(|error| format!("Não foi possível abrir o seletor de arquivos: {error}"))
}

async fn import_dataset(project_id: i64, path: String) -> Result<Dataset, String> {
    let args = serde_wasm_bindgen::to_value(
        &serde_json::json!({ "project_id": project_id, "path": path }),
    )
    .map_err(|error| format!("Não foi possível preparar a importação: {error}"))?;
    let value = invoke("import_dataset_command", args).await;
    serde_wasm_bindgen::from_value(value)
        .map_err(|error| format!("Não foi possível importar os dados: {error}"))
}

async fn list_datasets(project_id: i64) -> Result<Vec<Dataset>, String> {
    let args = serde_wasm_bindgen::to_value(&serde_json::json!({ "project_id": project_id }))
        .map_err(|error| format!("Não foi possível preparar a consulta: {error}"))?;
    let value = invoke("list_datasets_command", args).await;
    serde_wasm_bindgen::from_value(value)
        .map_err(|error| format!("Não foi possível listar os dados: {error}"))
}

#[component]
fn App() -> impl IntoView {
    let (active, set_active) = signal("Projetos");
    let (projects, set_projects) = signal(Vec::<Project>::new());
    let (draft, set_draft) = signal(ProjectDraft::default());
    let (error, set_error) = signal(Option::<String>::None);
    let (selected_project, set_selected_project) = signal(Option::<Project>::None);
    let (datasets, set_datasets) = signal(Vec::<Dataset>::new());

    spawn_local(async move {
        match list_projects().await {
            Ok(items) => set_projects.set(items),
            Err(message) => set_error.set(Some(message)),
        }
    });

    let items = [
        ("Projetos", "▦"),
        ("Dados", "↧"),
        ("Tarefas", "✓"),
        ("Código", "</>"),
        ("Experimentos", "⌁"),
        ("Submissões", "↑"),
        ("Ajuda", "?"),
    ];

    view! {
        <main class="app-shell">
            <aside class="sidebar" aria-label="Navegação principal">
                <div class="brand">
                    <div class="brand-mark" aria-hidden="true">"K"</div>
                    <span>"KagglePilot"</span>
                </div>
                <nav class="nav">
                    {items.into_iter().map(|(label, icon)| {
                        let name = label;
                        view! {
                            <button
                                class=move || if active.get() == name { "active" } else { "" }
                                on:click=move |_| set_active.set(name)
                                title=name
                            >
                                <span aria-hidden="true">{icon}</span>
                                <span>{name}</span>
                            </button>
                        }
                    }).collect_view()}
                </nav>
            </aside>

            <section class="main">
                <header class="topbar">
                    <h1>{move || active.get()}</h1>
                    <div class="topbar-actions">
                        <button class="secondary-button">"Manual"</button>
                        <button class="icon-button" title="Atalhos" aria-label="Atalhos">"⌘"</button>
                    </div>
                </header>

                <div class="content-grid">
                    <section class="card">
                        <div class="card-header">
                            <h2>"Projetos"</h2>
                            <span class="status">{move || format!("{} projeto(s)", projects.get().len())}</span>
                        </div>
                        <div class="card-body">
                            <Show
                                when=move || !projects.get().is_empty()
                                fallback=|| view! {
                                    <div class="empty">
                                        "Nenhum projeto criado. Comece informando a competição ou descrevendo o problema."
                                    </div>
                                }
                            >
                                <div class="project-list">
                                    <For
                                        each=move || projects.get()
                                        key=|project| project.id
                                        children=move |project| view! {
                                            <article
                                                class="project-row"
                                                on:click={
                                                    let project_id = project.id;
                                                    move |_| {
                                                        set_selected_project.set(Some(project.clone()));
                                                        spawn_local(async move {
                                                            match list_datasets(project_id).await {
                                                                Ok(items) => set_datasets.set(items),
                                                                Err(message) => set_error.set(Some(message)),
                                                            }
                                                        });
                                                    }
                                                }
                                            >
                                                <div class="project-icon" aria-hidden="true">"▦"</div>
                                                <div>
                                                    <div class="project-name">{project.name.clone()}</div>
                                                    <div class="project-meta">
                                                        {project.competition.clone().unwrap_or_else(|| "Descrição manual".to_string())}
                                                    </div>
                                                </div>
                                                <span class="status">"Persistente"</span>
                                            </article>
                                        }
                                    />
                                </div>
                            </Show>
                        </div>
                    </section>

                    <section class="card">
                        <div class="card-header"><h2>"Novo projeto"</h2></div>
                        <div class="card-body">
                            <form class="form" on:submit=move |event| {
                                event.prevent_default();
                                let current = draft.get();
                                spawn_local(async move {
                                    match create_project(current).await {
                                        Ok(project) => {
                                            set_error.set(None);
                                            set_projects.update(|items| items.insert(0, project));
                                        }
                                        Err(message) => set_error.set(Some(message)),
                                    }
                                });
                            }>
                                <div class="field">
                                    <label for="project-name">"Nome do projeto"</label>
                                    <input
                                        id="project-name"
                                        value=move || draft.get().name
                                        on:input=move |event| {
                                            let value = event_target_value(&event);
                                            set_draft.update(|item| item.name = value);
                                        }
                                    />
                                </div>
                                <div class="field">
                                    <label for="competition">"Competição ou descrição"</label>
                                    <input
                                        id="competition"
                                        placeholder="Link, identificador ou resumo"
                                        value=move || draft.get().competition.unwrap_or_default()
                                        on:input=move |event| {
                                            let value = event_target_value(&event);
                                            set_draft.update(|item| {
                                                item.competition = if value.trim().is_empty() { None } else { Some(value) };
                                            });
                                        }
                                    />
                                </div>
                                <div class="field">
                                    <label for="hardware">"Hardware"</label>
                                    <select
                                        id="hardware"
                                        on:change=move |event| set_draft.update(|item| item.hardware = event_target_value(&event))
                                    >
                                        <option>"CPU"</option>
                                        <option>"GPU local"</option>
                                        <option>"Notebook Kaggle"</option>
                                    </select>
                                </div>
                                <button class="primary-button" type="submit">"Criar projeto"</button>
                                <Show when=move || error.get().is_some()>
                                    <div class="error" role="alert">{move || error.get().unwrap_or_default()}</div>
                                </Show>
                            </form>
                        </div>
                    </section>

                    <section class="card">
                        <div class="card-header"><h2>"Fluxo de trabalho"</h2></div>
                        <div class="card-body phases">
                            {[
                                "Entender a competição",
                                "Inspecionar os dados",
                                "Definir a validação",
                                "Criar baseline",
                                "Gerar atributos",
                                "Treinar modelos",
                            ].into_iter().enumerate().map(|(index, title)| view! {
                                <div class="phase">
                                    <div class="phase-dot">{index + 1}</div>
                                    <span>{title}</span>
                                </div>
                            }).collect_view()}
                        </div>
                    </section>

                    <Show when=move || active.get() == "Dados">
                        <section class="card">
                            <div class="card-header">
                                <h2>"Importar dados"</h2>
                                <span class="status">
                                    {move || selected_project.get().map(|project| project.name).unwrap_or_else(|| "Selecione um projeto".to_string())}
                                </span>
                            </div>
                            <div class="card-body">
                                <button
                                    class="upload-button"
                                    on:click=move |_| {
                                        spawn_local(async move {
                                            match choose_dataset().await {
                                                Ok(Some(path)) => {
                                                    if let Some(project) = selected_project.get() {
                                                        match import_dataset(project.id, path).await {
                                                            Ok(dataset) => {
                                                                set_error.set(None);
                                                                set_datasets.update(|items| items.insert(0, dataset));
                                                            }
                                                            Err(message) => set_error.set(Some(message)),
                                                        }
                                                    } else {
                                                        set_error.set(Some("Selecione um projeto antes de importar dados.".to_string()));
                                                    }
                                                }
                                                Ok(None) => {}
                                                Err(message) => set_error.set(Some(message)),
                                            }
                                        });
                                    }
                                >
                                    "Escolher CSV, Parquet ou JSON"
                                </button>
                                <div class="upload-empty empty">
                                    {move || format!("{} conjunto(s) importado(s)", datasets.get().len())}
                                </div>
                                <Show when=move || error.get().is_some()>
                                    <div class="error" role="alert">
                                        {move || error.get().unwrap_or_default()}
                                    </div>
                                </Show>
                            </div>
                        </section>
                    </Show>
                </div>
            </section>
        </main>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}

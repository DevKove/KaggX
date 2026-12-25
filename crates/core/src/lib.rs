use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    Pending,
    Running,
    Completed,
    Failed,
    AwaitingApproval,
    Paused,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskPhase {
    Competition,
    Inspection,
    Validation,
    Baseline,
    Features,
    Training,
    ErrorAnalysis,
    Ensemble,
    Submission,
    FinalSelection,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Project {
    pub id: i64,
    pub name: String,
    pub competition: Option<String>,
    pub problem_type: Option<String>,
    pub metric: Option<String>,
    pub target_column: Option<String>,
    pub hardware: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectDraft {
    pub name: String,
    pub competition: Option<String>,
    pub problem_type: Option<String>,
    pub metric: Option<String>,
    pub target_column: Option<String>,
    pub hardware: String,
}

impl Default for ProjectDraft {
    fn default() -> Self {
        Self {
            name: "Novo projeto".to_string(),
            competition: None,
            problem_type: None,
            metric: None,
            target_column: None,
            hardware: "CPU".to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    pub id: i64,
    pub project_id: i64,
    pub phase: TaskPhase,
    pub title: String,
    pub description: String,
    pub status: TaskStatus,
    pub progress: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ColumnProfile {
    pub name: String,
    pub dtype: String,
    pub null_count: u64,
    pub null_ratio: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DatasetAnalysis {
    pub row_count: u64,
    pub column_count: u64,
    pub columns: Vec<ColumnProfile>,
    pub duplicate_rows: Option<u64>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Dataset {
    pub id: i64,
    pub project_id: i64,
    pub name: String,
    pub path: String,
    pub format: String,
    pub size_bytes: i64,
    pub row_count: Option<i64>,
    pub column_count: Option<i64>,
    pub analysis: Option<DatasetAnalysis>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    #[error("banco de dados: {0}")]
    Database(#[from] sqlx::Error),
    #[error("migração do banco de dados: {0}")]
    Migration(#[from] sqlx::migrate::MigrateError),
    #[error("entrada inválida: {0}")]
    InvalidInput(String),
}

pub async fn open_database(path: &std::path::Path) -> Result<sqlx::SqlitePool, CoreError> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        tokio::fs::create_dir_all(parent).await.map_err(|error| {
            CoreError::InvalidInput(format!(
                "não foi possível criar o diretório do banco: {error}"
            ))
        })?;
    }

    let url = format!("sqlite:{}?mode=rwc", path.display());
    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&url)
        .await?;

    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(pool)
}

pub async fn create_project(
    pool: &sqlx::SqlitePool,
    draft: &ProjectDraft,
) -> Result<Project, CoreError> {
    if draft.name.trim().is_empty() {
        return Err(CoreError::InvalidInput(
            "Informe um nome para o projeto.".to_string(),
        ));
    }

    let now = chrono_now();
    let result = sqlx::query(
        r#"INSERT INTO projects
           (name, competition, problem_type, metric, target_column, hardware, created_at, updated_at)
           VALUES (?, ?, ?, ?, ?, ?, ?, ?)"#,
    )
    .bind(draft.name.trim())
    .bind(&draft.competition)
    .bind(&draft.problem_type)
    .bind(&draft.metric)
    .bind(&draft.target_column)
    .bind(&draft.hardware)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await?;

    project_by_id(pool, result.last_insert_rowid()).await
}

pub async fn list_projects(pool: &sqlx::SqlitePool) -> Result<Vec<Project>, CoreError> {
    let rows = sqlx::query(
        r#"SELECT id, name, competition, problem_type, metric, target_column,
                  hardware, created_at, updated_at
           FROM projects
           ORDER BY updated_at DESC, id DESC"#,
    )
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|row| Project {
            id: sqlx::Row::get(&row, "id"),
            name: sqlx::Row::get(&row, "name"),
            competition: sqlx::Row::get(&row, "competition"),
            problem_type: sqlx::Row::get(&row, "problem_type"),
            metric: sqlx::Row::get(&row, "metric"),
            target_column: sqlx::Row::get(&row, "target_column"),
            hardware: sqlx::Row::get(&row, "hardware"),
            created_at: sqlx::Row::get(&row, "created_at"),
            updated_at: sqlx::Row::get(&row, "updated_at"),
        })
        .collect())
}

async fn project_by_id(pool: &sqlx::SqlitePool, id: i64) -> Result<Project, CoreError> {
    let row = sqlx::query(
        r#"SELECT id, name, competition, problem_type, metric, target_column,
                  hardware, created_at, updated_at
           FROM projects WHERE id = ?"#,
    )
    .bind(id)
    .fetch_one(pool)
    .await?;

    Ok(Project {
        id: sqlx::Row::get(&row, "id"),
        name: sqlx::Row::get(&row, "name"),
        competition: sqlx::Row::get(&row, "competition"),
        problem_type: sqlx::Row::get(&row, "problem_type"),
        metric: sqlx::Row::get(&row, "metric"),
        target_column: sqlx::Row::get(&row, "target_column"),
        hardware: sqlx::Row::get(&row, "hardware"),
        created_at: sqlx::Row::get(&row, "created_at"),
        updated_at: sqlx::Row::get(&row, "updated_at"),
    })
}

pub async fn register_dataset(
    pool: &sqlx::SqlitePool,
    project_id: i64,
    path: &std::path::Path,
) -> Result<Dataset, CoreError> {
    if !path.is_file() {
        return Err(CoreError::InvalidInput(format!(
            "Arquivo não encontrado: {}",
            path.display()
        )));
    }

    let name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("arquivo")
        .to_string();
    let format = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("desconhecido")
        .to_ascii_lowercase();
    if !matches!(format.as_str(), "csv" | "parquet" | "json" | "jsonl") {
        return Err(CoreError::InvalidInput(format!(
            "Formato .{format} ainda não é suportado nesta fase"
        )));
    }

    let metadata = std::fs::metadata(path).map_err(|error| {
        CoreError::InvalidInput(format!("não foi possível ler o arquivo: {error}"))
    })?;
    let now = chrono_now();
    let result = sqlx::query(
        r#"INSERT INTO datasets
           (project_id, name, path, format, size_bytes, created_at, updated_at)
           VALUES (?, ?, ?, ?, ?, ?, ?)"#,
    )
    .bind(project_id)
    .bind(&name)
    .bind(path.to_string_lossy().as_ref())
    .bind(&format)
    .bind(metadata.len() as i64)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await?;

    dataset_by_id(pool, result.last_insert_rowid()).await
}

pub async fn update_dataset_analysis(
    pool: &sqlx::SqlitePool,
    dataset_id: i64,
    analysis: &DatasetAnalysis,
) -> Result<Dataset, CoreError> {
    let analysis_json = serde_json::to_string(analysis).map_err(|error| {
        CoreError::InvalidInput(format!("não foi possível serializar a análise: {error}"))
    })?;
    let now = chrono_now();
    sqlx::query(
        r#"UPDATE datasets
           SET row_count = ?, column_count = ?, analysis_json = ?, updated_at = ?
           WHERE id = ?"#,
    )
    .bind(analysis.row_count as i64)
    .bind(analysis.column_count as i64)
    .bind(&analysis_json)
    .bind(&now)
    .bind(dataset_id)
    .execute(pool)
    .await?;

    dataset_by_id(pool, dataset_id).await
}

pub async fn list_datasets(
    pool: &sqlx::SqlitePool,
    project_id: i64,
) -> Result<Vec<Dataset>, CoreError> {
    let rows = sqlx::query(
        r#"SELECT id, project_id, name, path, format, size_bytes, row_count,
                  column_count, analysis_json, created_at, updated_at
           FROM datasets
           WHERE project_id = ?
           ORDER BY updated_at DESC, id DESC"#,
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .filter_map(|row| dataset_from_row(row).ok())
        .collect())
}

async fn dataset_by_id(pool: &sqlx::SqlitePool, id: i64) -> Result<Dataset, CoreError> {
    let row = sqlx::query(
        r#"SELECT id, project_id, name, path, format, size_bytes, row_count,
                  column_count, analysis_json, created_at, updated_at
           FROM datasets WHERE id = ?"#,
    )
    .bind(id)
    .fetch_one(pool)
    .await?;

    dataset_from_row(row)
}

fn dataset_from_row(row: sqlx::sqlite::SqliteRow) -> Result<Dataset, CoreError> {
    let analysis_json: Option<String> = sqlx::Row::get(&row, "analysis_json");
    let analysis = match analysis_json {
        Some(json) => Some(serde_json::from_str(&json).map_err(|error| {
            CoreError::InvalidInput(format!("dados de análise inválidos: {error}"))
        })?),
        None => None,
    };

    Ok(Dataset {
        id: sqlx::Row::get(&row, "id"),
        project_id: sqlx::Row::get(&row, "project_id"),
        name: sqlx::Row::get(&row, "name"),
        path: sqlx::Row::get(&row, "path"),
        format: sqlx::Row::get(&row, "format"),
        size_bytes: sqlx::Row::get(&row, "size_bytes"),
        row_count: sqlx::Row::get(&row, "row_count"),
        column_count: sqlx::Row::get(&row, "column_count"),
        analysis,
        created_at: sqlx::Row::get(&row, "created_at"),
        updated_at: sqlx::Row::get(&row, "updated_at"),
    })
}

fn chrono_now() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    seconds.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn creates_and_lists_a_project() {
        let path = std::env::temp_dir().join(format!("kaggx-core-{}.sqlite", std::process::id()));
        let _ = tokio::fs::remove_file(&path).await;

        let pool = open_database(&path).await.expect("deve abrir o banco");
        let draft = ProjectDraft {
            name: "Titanic".to_string(),
            competition: Some("titanic".to_string()),
            problem_type: Some("tabular".to_string()),
            metric: Some("accuracy".to_string()),
            target_column: Some("Survived".to_string()),
            hardware: "CPU".to_string(),
        };

        let created = create_project(&pool, &draft)
            .await
            .expect("deve criar o projeto");
        let projects = list_projects(&pool).await.expect("deve listar os projetos");

        assert_eq!(projects.len(), 1);
        assert_eq!(projects[0].name, created.name);

        pool.close().await;
        let _ = tokio::fs::remove_file(&path).await;
    }

    #[tokio::test]
    async fn rejects_empty_project_name() {
        let path =
            std::env::temp_dir().join(format!("kaggx-validation-{}.sqlite", std::process::id()));
        let _ = tokio::fs::remove_file(&path).await;
        let pool = open_database(&path).await.expect("deve abrir o banco");

        let result = create_project(
            &pool,
            &ProjectDraft {
                name: "   ".to_string(),
                ..ProjectDraft::default()
            },
        )
        .await;

        assert!(matches!(result, Err(CoreError::InvalidInput(_))));
        pool.close().await;
        let _ = tokio::fs::remove_file(&path).await;
    }
}

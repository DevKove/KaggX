//! Scheduling and execution boundary for project tasks.

use kaggx_core::{ColumnProfile, DatasetAnalysis};
use polars::prelude::*;
use std::path::Path;

#[derive(Debug, thiserror::Error)]
pub enum PipelineError {
    #[error("tipo de arquivo não suportado: {0}")]
    UnsupportedFormat(String),
    #[error("não foi possível analisar os dados: {0}")]
    Polars(#[from] PolarsError),
    #[error("entrada inválida: {0}")]
    InvalidInput(String),
}

pub fn analyze_dataset(path: &Path) -> Result<DatasetAnalysis, PipelineError> {
    let format = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();

    let lazy_frame = match format.as_str() {
        "csv" => LazyCsvReader::new(path)
            .with_has_header(true)
            .with_infer_schema_length(None)
            .finish()
            .map_err(PipelineError::Polars)?,
        "parquet" => {
            LazyFrame::scan_parquet(path, Default::default()).map_err(PipelineError::Polars)?
        }
        "json" | "jsonl" => LazyJsonLineReader::new(path)
            .finish()
            .map_err(PipelineError::Polars)?,
        _ => return Err(PipelineError::UnsupportedFormat(format)),
    };

    let schema = lazy_frame
        .clone()
        .collect_schema()
        .map_err(PipelineError::Polars)?;
    let row_count_frame = lazy_frame
        .clone()
        .select([len().alias("row_count")])
        .collect()
        .map_err(PipelineError::Polars)?;
    let row_count = row_count_frame
        .column("row_count")
        .map_err(PipelineError::Polars)?
        .get(0)
        .map_err(PipelineError::Polars)?
        .to_string()
        .parse::<u64>()
        .map_err(|_| PipelineError::InvalidInput("contagem de linhas inválida".to_string()))?;

    let null_frame = lazy_frame
        .select([all().null_count()])
        .collect()
        .map_err(PipelineError::Polars)?;
    let mut columns = Vec::with_capacity(schema.len());
    let mut warnings = Vec::new();

    for (name, dtype) in schema.iter() {
        let null_count = null_frame
            .column(name.as_ref())
            .map_err(PipelineError::Polars)?
            .get(0)
            .map_err(PipelineError::Polars)?
            .to_string()
            .parse::<u64>()
            .unwrap_or(0);
        let null_ratio = if row_count == 0 {
            0.0
        } else {
            null_count as f64 / row_count as f64
        };

        if null_ratio >= 0.5 {
            warnings.push(format!(
                "A coluna {name} tem {:.1}% de valores ausentes.",
                null_ratio * 100.0
            ));
        }
        columns.push(ColumnProfile {
            name: name.to_string(),
            dtype: dtype.to_string(),
            null_count,
            null_ratio,
        });
    }

    Ok(DatasetAnalysis {
        row_count,
        column_count: columns.len() as u64,
        columns,
        duplicate_rows: None,
        warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn analyzes_a_small_csv() {
        let path = std::env::temp_dir().join(format!("kaggx-pipeline-{}.csv", std::process::id()));
        std::fs::write(&path, "id,name,Survived\n1,Ana,1\n2,,0\n").expect("deve escrever CSV");

        let analysis = analyze_dataset(&path).expect("deve analisar CSV");

        assert_eq!(analysis.row_count, 2);
        assert_eq!(analysis.column_count, 3);
        assert_eq!(
            analysis
                .columns
                .iter()
                .find(|column| column.name == "name")
                .map(|column| column.null_count),
            Some(1)
        );
        let _ = std::fs::remove_file(path);
    }
}

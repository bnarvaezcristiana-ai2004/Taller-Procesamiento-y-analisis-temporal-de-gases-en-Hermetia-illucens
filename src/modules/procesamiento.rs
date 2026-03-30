use crate::{Result, utils};
use polars::prelude::*;
use tracing::info;
use std::fs::File;
use std::collections::HashMap;

pub fn ejecutar_procesamiento() -> Result<()> {
    info!("⚙️ Iniciando procesamiento...");
    
    utils::ensure_dir("data/processed/datos_por_dia")?;
    
    let file = File::open("data/interim/datos_filtrados.csv")?;
    let df = CsvReader::new(file)
        .has_header(true)
        .finish()
        .map_err(|e| crate::GasAnalysisError::PolarsError(e))?;
    
    info!("✅ Datos cargados: {} filas", df.height());
    
    // Filtrar valores donde CO2 o CH4 cambian
    let co2_col = df.column("co2_ppm")?;
    let ch4_col = df.column("ch4_ppm")?;
    
    // Convertir a Vec<f64> manejando i64 o f64
    let co2: Vec<Option<f64>> = match co2_col.dtype() {
        DataType::Float64 => co2_col.f64()?.into_iter().collect(),
        DataType::Int64 => co2_col.i64()?.into_iter().map(|v| v.map(|x| x as f64)).collect(),
        _ => vec![None; df.height()],
    };
    
    let ch4: Vec<Option<f64>> = match ch4_col.dtype() {
        DataType::Float64 => ch4_col.f64()?.into_iter().collect(),
        DataType::Int64 => ch4_col.i64()?.into_iter().map(|v| v.map(|x| x as f64)).collect(),
        _ => vec![None; df.height()],
    };
    
    let mut indices_validos: Vec<IdxSize> = Vec::new();
    let mut prev_co2 = co2.get(0).copied().flatten();
    let mut prev_ch4 = ch4.get(0).copied().flatten();
    
    for i in 1..df.height() {
        let curr_co2 = co2.get(i).copied().flatten();
        let curr_ch4 = ch4.get(i).copied().flatten();
        
        let cambio = match (prev_co2, curr_co2, prev_ch4, curr_ch4) {
            (Some(p_c), Some(c_c), Some(p_m), Some(c_m)) => {
                (c_c - p_c).abs() > 0.0 || (c_m - p_m).abs() > 0.0
            }
            _ => false,
        };
        
        if cambio {
            indices_validos.push(i as IdxSize);
        }
        
        prev_co2 = curr_co2;
        prev_ch4 = curr_ch4;
    }
    
    if indices_validos.is_empty() {
        info!("⚠️ No se encontraron cambios significativos");
        return Ok(());
    }
    
    let idx_ca = IdxCa::from_vec("idx".into(), indices_validos.clone());
    let df_filtrado = df.take(&idx_ca)
        .map_err(|e| crate::GasAnalysisError::PolarsError(e))?;
    
    info!("✅ Después de filtrar: {} filas", df_filtrado.height());
    
    // Agrupar por día
    let created_at = df_filtrado.column("created_at")?.str()?;
    let mut grupos: HashMap<String, Vec<IdxSize>> = HashMap::new();
    
    for i in 0..df_filtrado.height() {
        if let Some(fecha) = created_at.get(i) {
            let dia = fecha[0..10].to_string();
            grupos.entry(dia).or_insert_with(Vec::new).push(i as IdxSize);
        }
    }
    
    // Guardar por día
    for (dia, indices) in &grupos {
        let idx_ca = IdxCa::from_vec("idx".into(), indices.clone());
        let mut df_dia = df_filtrado.take(&idx_ca)
            .map_err(|e| crate::GasAnalysisError::PolarsError(e))?;
        
        // Calcular tiempo relativo
        let tiempo_rel = calcular_tiempo_relativo(&df_dia)?;
        df_dia.with_column(Series::new("tiempo_relativo_seg", tiempo_rel))?;
        df_dia.with_column(Series::new("dia", vec![dia.as_str(); df_dia.height()]))?;
        
        let path = format!("data/processed/datos_por_dia/dia_{}.csv", dia);
        let file = std::fs::File::create(&path)?;
        CsvWriter::new(file).finish(&mut df_dia)?;
        
        info!("✅ Guardado: {}", path);
    }
    
    Ok(())
}

fn calcular_tiempo_relativo(df: &DataFrame) -> Result<Vec<f64>> {
    let created_at = df.column("created_at")?.str()?;
    
    if created_at.len() == 0 {
        return Ok(vec![]);
    }
    
    let t0_str = created_at.get(0).unwrap_or("");
    let t0_dt = chrono::DateTime::parse_from_rfc3339(t0_str)
        .map_err(|e| crate::GasAnalysisError::InsufficientData(e.to_string()))?;
    
    let mut tiempos = Vec::new();
    for i in 0..created_at.len() {
        if let Some(fecha) = created_at.get(i) {
            let dt = chrono::DateTime::parse_from_rfc3339(fecha)
                .map_err(|e| crate::GasAnalysisError::InsufficientData(e.to_string()))?;
            let diff = dt.signed_duration_since(t0_dt).num_milliseconds() as f64 / 1000.0;
            tiempos.push(diff);
        } else {
            tiempos.push(0.0);
        }
    }
    
    Ok(tiempos)
}

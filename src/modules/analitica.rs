use crate::{Result, utils, PendienteTramo, ResumenDiario};
use polars::prelude::*;
use tracing::info;
use std::fs::File;
use std::io::Write;

pub fn ejecutar_analitica() -> Result<()> {
    info!("📉 Iniciando análisis de pendientes...");
    
    utils::ensure_dir("reports")?;
    
    let mut pendientes: Vec<PendienteTramo> = Vec::new();
    let mut resumenes: Vec<ResumenDiario> = Vec::new();
    
    let dias = std::fs::read_dir("data/processed/datos_por_dia")
        .map_err(|e| crate::GasAnalysisError::IoError(e))?;
    
    for entry in dias {
        let entry = entry.map_err(|e| crate::GasAnalysisError::IoError(e))?;
        let path = entry.path();
        if path.extension().map_or(false, |ext| ext == "csv") {
            let dia = path.file_stem().unwrap().to_string_lossy().replace("dia_", "");
            analizar_dia(&path.to_string_lossy(), &dia, &mut pendientes, &mut resumenes)?;
        }
    }
    
    // Guardar pendientes
    let mut file = File::create("reports/pendientes_por_tramo.csv")?;
    writeln!(file, "dia,gas,pendiente,r_cuadrado,punto_inicio,punto_fin,duracion_min")?;
    for p in &pendientes {
        writeln!(file, "{},{},{:.6},{:.4},{:.2},{:.2},{:.2}", 
            p.dia, p.gas, p.pendiente, p.r_cuadrado, p.punto_inicio, p.punto_fin, p.duracion_min)?;
    }
    
    // Guardar resumen
    let mut file = File::create("reports/resumen_pendientes.csv")?;
    writeln!(file, "dia,co2_pendiente_prom,ch4_pendiente_prom,co2_max,ch4_max,registros_validos,duracion_total_min")?;
    for r in &resumenes {
        writeln!(file, "{},{:.6},{:.6},{:.2},{:.2},{},{:.2}", 
            r.dia, r.co2_pendiente_prom, r.ch4_pendiente_prom, 
            r.co2_max, r.ch4_max, r.registros_validos, r.duracion_total_min)?;
    }
    
    info!("✅ Reportes guardados en reports/");
    Ok(())
}

fn analizar_dia(ruta: &str, dia: &str, pendientes: &mut Vec<PendienteTramo>, resumenes: &mut Vec<ResumenDiario>) -> Result<()> {
    let file = File::open(ruta)?;
    let df = CsvReader::new(file)
        .has_header(true)
        .finish()
        .map_err(|e| crate::GasAnalysisError::PolarsError(e))?;
    
    // Obtener co2 como Vec<f64> manejando i64 o f64
    let co2_col = df.column("co2_ppm")?;
    let co2: Vec<f64> = match co2_col.dtype() {
        DataType::Float64 => co2_col.f64()?.into_no_null_iter().collect(),
        DataType::Int64 => co2_col.i64()?.into_no_null_iter().map(|v| v as f64).collect(),
        _ => return Err(crate::GasAnalysisError::InsufficientData("co2_ppm tipo no soportado".into())),
    };
    
    // Obtener ch4 como Vec<f64> manejando i64 o f64
    let ch4_col = df.column("ch4_ppm")?;
    let ch4: Vec<f64> = match ch4_col.dtype() {
        DataType::Float64 => ch4_col.f64()?.into_no_null_iter().collect(),
        DataType::Int64 => ch4_col.i64()?.into_no_null_iter().map(|v| v as f64).collect(),
        _ => return Err(crate::GasAnalysisError::InsufficientData("ch4_ppm tipo no soportado".into())),
    };
    
    // Obtener tiempo_relativo_seg
    let tiempo_col = df.column("tiempo_relativo_seg")?;
    let tiempo: Vec<f64> = match tiempo_col.dtype() {
        DataType::Float64 => tiempo_col.f64()?.into_no_null_iter().collect(),
        DataType::Int64 => tiempo_col.i64()?.into_no_null_iter().map(|v| v as f64).collect(),
        _ => vec![0.0; co2.len()], // Fallback
    };
    
    if co2.len() < 2 {
        return Ok(());
    }
    
    // Calcular pendientes para tramos de ascenso (antes de saturación 6000 ppm)
    let tramos_co2 = identificar_tramos_ascenso(&tiempo, &co2, 6000.0);
    let tramos_ch4 = identificar_tramos_ascenso(&tiempo, &ch4, 6000.0);
    
    for tramo in tramos_co2 {
        if tramo.fin - tramo.inicio >= 2 {
            let x: Vec<f64> = tiempo[tramo.inicio..=tramo.fin].to_vec();
            let y: Vec<f64> = co2[tramo.inicio..=tramo.fin].to_vec();
            pendientes.push(PendienteTramo {
                dia: dia.to_string(),
                gas: "CO2".to_string(),
                pendiente: crate::utils::calculate_slope(&x, &y),
                r_cuadrado: crate::utils::calculate_r_squared(&x, &y),
                punto_inicio: *y.first().unwrap_or(&0.0),
                punto_fin: *y.last().unwrap_or(&0.0),
                duracion_min: (x.last().unwrap_or(&0.0) - x.first().unwrap_or(&0.0)) / 60.0,
            });
        }
    }
    
    for tramo in tramos_ch4 {
        if tramo.fin - tramo.inicio >= 2 {
            let x: Vec<f64> = tiempo[tramo.inicio..=tramo.fin].to_vec();
            let y: Vec<f64> = ch4[tramo.inicio..=tramo.fin].to_vec();
            pendientes.push(PendienteTramo {
                dia: dia.to_string(),
                gas: "CH4".to_string(),
                pendiente: crate::utils::calculate_slope(&x, &y),
                r_cuadrado: crate::utils::calculate_r_squared(&x, &y),
                punto_inicio: *y.first().unwrap_or(&0.0),
                punto_fin: *y.last().unwrap_or(&0.0),
                duracion_min: (x.last().unwrap_or(&0.0) - x.first().unwrap_or(&0.0)) / 60.0,
            });
        }
    }
    
    let co2_max = co2.iter().cloned().fold(0.0f64, f64::max);
    let ch4_max = ch4.iter().cloned().fold(0.0f64, f64::max);
    let duracion = if !tiempo.is_empty() {
        (tiempo.last().unwrap_or(&0.0) - tiempo.first().unwrap_or(&0.0)) / 60.0
    } else {
        0.0
    };
    
    let co2_pendientes: Vec<f64> = pendientes.iter()
        .filter(|p| p.gas == "CO2" && p.dia == dia).map(|p| p.pendiente).collect();
    let ch4_pendientes: Vec<f64> = pendientes.iter()
        .filter(|p| p.gas == "CH4" && p.dia == dia).map(|p| p.pendiente).collect();
    
    resumenes.push(ResumenDiario {
        dia: dia.to_string(),
        co2_pendiente_prom: if co2_pendientes.is_empty() { 0.0 } else { co2_pendientes.iter().sum::<f64>() / co2_pendientes.len() as f64 },
        ch4_pendiente_prom: if ch4_pendientes.is_empty() { 0.0 } else { ch4_pendientes.iter().sum::<f64>() / ch4_pendientes.len() as f64 },
        co2_max,
        ch4_max,
        registros_validos: co2.len(),
        duracion_total_min: duracion,
    });
    
    Ok(())
}

struct Tramo { inicio: usize, fin: usize }

fn identificar_tramos_ascenso(_tiempo: &[f64], valores: &[f64], threshold: f64) -> Vec<Tramo> {
    let mut tramos = Vec::new();
    let mut inicio: Option<usize> = None;
    
    for i in 1..valores.len() {
        let delta = valores[i] - valores[i - 1];
        if delta > 0.5 && inicio.is_none() {
            inicio = Some(i - 1);
        }
        if let Some(start) = inicio {
            if delta <= 0.0 || valores[i] >= threshold {
                tramos.push(Tramo { inicio: start, fin: i });
                inicio = None;
            }
        }
    }
    
    if let Some(start) = inicio {
        tramos.push(Tramo { inicio: start, fin: valores.len().saturating_sub(1) });
    }
    
    tramos
}

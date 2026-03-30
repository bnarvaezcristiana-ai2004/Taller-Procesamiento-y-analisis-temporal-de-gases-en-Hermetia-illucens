use crate::{Result, utils};
use plotters::prelude::*;
use polars::prelude::*;
use tracing::info;
use std::fs::File;

pub fn ejecutar_visualizacion() -> Result<()> {
    info!("📈 Iniciando visualización...");
    utils::ensure_dir("figures")?;
    
    let dias = std::fs::read_dir("data/processed/datos_por_dia")
        .map_err(|e| crate::GasAnalysisError::IoError(e))?;
    
    for entry in dias {
        let entry = entry.map_err(|e| crate::GasAnalysisError::IoError(e))?;
        let path = entry.path();
        if path.extension().map_or(false, |ext| ext == "csv") {
            let dia = path.file_stem().unwrap().to_string_lossy().replace("dia_", "");
            generar_grafico_conjunto(&path.to_string_lossy(), &dia)?;
        }
    }
    info!("✅ Gráficos generados en figures/");
    Ok(())
}

fn generar_grafico_conjunto(ruta: &str, dia: &str) -> Result<()> {
    let file = File::open(ruta)?;
    let df = CsvReader::new(file).has_header(true).finish()?;
    
    let co2: Vec<f64> = get_columna_f64(&df, "co2_ppm")?;
    let ch4: Vec<f64> = get_columna_f64(&df, "ch4_ppm")?;
    let tiempo: Vec<f64> = get_columna_f64(&df, "tiempo_relativo_seg")?
        .iter().map(|t| t / 60.0).collect();
    
    if tiempo.is_empty() { return Ok(()); }
    
    // Calcular línea base (promedio primeros 10 valores)
    let baseline_end = 10.min(co2.len());
    let baseline_co2 = co2.iter().take(baseline_end).sum::<f64>() / baseline_end as f64;
    let _baseline_ch4 = ch4.iter().take(baseline_end).sum::<f64>() / baseline_end as f64;
    
    // Calcular CO2 solo larvas
    let co2_larvas: Vec<f64> = co2.iter().map(|&v| (v - baseline_co2).max(0.0)).collect();
    
    let filename = format!("figures/grafico_conjunto_{}.png", dia);
    let root = BitMapBackend::new(&filename, (1400, 1000)).into_drawing_area();
    root.fill(&WHITE)
        .map_err(|e| crate::GasAnalysisError::PlotError(e.to_string()))?;
    
    let split = root.split_vertically(500);
    let area_superior = split.0.margin(20, 20, 20, 10);
    let area_inferior = split.1.margin(20, 20, 10, 20);
    
    // === GRÁFICO SUPERIOR: CO2 Total vs Baseline ===
    let max_t = tiempo.iter().cloned().fold(0.0f64, f64::max);
    let max_co2 = co2.iter().cloned().fold(0.0f64, f64::max);
    
    let mut chart_sup = ChartBuilder::on(&area_superior)
        .caption(format!("Incremento CO2 - {}", dia), ("sans-serif", 20).into_font())
        .margin(30).x_label_area_size(40).y_label_area_size(70)
        .build_cartesian_2d(0.0..max_t.max(10.0), 0.0..max_co2.max(1000.0))
        .map_err(|e| crate::GasAnalysisError::PlotError(e.to_string()))?;
    
    chart_sup.configure_mesh().draw()
        .map_err(|e| crate::GasAnalysisError::PlotError(e.to_string()))?;
    
    // Línea CO2 total (azul)
    let datos_co2: Vec<(f64, f64)> = tiempo.iter().copied().zip(co2.iter().copied()).collect();
    chart_sup.draw_series(LineSeries::new(datos_co2, &BLUE))
        .map_err(|e| crate::GasAnalysisError::PlotError(e.to_string()))?
        .label("Incremento: Larvas + Alimento")
        .legend(|(x,y)| PathElement::new(vec![(x,y), (x+20,y)], &BLUE));
    
    // Línea baseline (roja)
    let baseline_line = vec![(0.0, baseline_co2), (max_t, baseline_co2)];
    chart_sup.draw_series(LineSeries::new(baseline_line, &RED))
        .map_err(|e| crate::GasAnalysisError::PlotError(e.to_string()))?
        .label("Incremento: Solo Alimento (Interpolado)")
        .legend(|(x,y)| PathElement::new(vec![(x,y), (x+20,y)], &RED));
    
    chart_sup.configure_series_labels()
        .background_style(&WHITE.mix(0.8)).border_style(&BLACK)
        .position(SeriesLabelPosition::UpperLeft).draw()
        .map_err(|e| crate::GasAnalysisError::PlotError(e.to_string()))?;
    
    // === GRÁFICO INFERIOR: CO2 Solo Larvas ===
    let max_larvas = co2_larvas.iter().cloned().fold(0.0f64, f64::max);
    
    let mut chart_inf = ChartBuilder::on(&area_inferior)
        .caption(format!("Estimación de CO2 Generado ÚNICAMENTE por las Larvas - {}", dia), 
            ("sans-serif", 18).into_font())
        .margin(30).x_label_area_size(40).y_label_area_size(70)
        .build_cartesian_2d(0.0..max_t.max(10.0), 0.0..max_larvas.max(1000.0))
        .map_err(|e| crate::GasAnalysisError::PlotError(e.to_string()))?;
    
    chart_inf.configure_mesh().draw()
        .map_err(|e| crate::GasAnalysisError::PlotError(e.to_string()))?;
    
    let datos_larvas: Vec<(f64, f64)> = tiempo.iter().copied().zip(co2_larvas.iter().copied()).collect();
    chart_inf.draw_series(LineSeries::new(datos_larvas, &GREEN))
        .map_err(|e| crate::GasAnalysisError::PlotError(e.to_string()))?
        .label("Contribución de las LARVAS")
        .legend(|(x,y)| PathElement::new(vec![(x,y), (x+20,y)], &GREEN));
    
    chart_inf.configure_series_labels()
        .background_style(&WHITE.mix(0.8)).border_style(&BLACK)
        .position(SeriesLabelPosition::UpperRight).draw()
        .map_err(|e| crate::GasAnalysisError::PlotError(e.to_string()))?;
    
    root.present()
        .map_err(|e| crate::GasAnalysisError::PlotError(e.to_string()))?;
    
    Ok(())
}

fn get_columna_f64(df: &DataFrame, nombre: &str) -> Result<Vec<f64>> {
    let col = df.column(nombre)?;
    match col.dtype() {
        DataType::Float64 => Ok(col.f64()?.into_no_null_iter().collect()),
        DataType::Int64 => Ok(col.i64()?.into_no_null_iter().map(|v| v as f64).collect()),
        _ => Ok(vec![]),
    }
}

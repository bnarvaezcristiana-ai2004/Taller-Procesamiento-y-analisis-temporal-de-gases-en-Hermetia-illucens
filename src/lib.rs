pub mod modules;

use thiserror::Error;
use polars::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Error, Debug)]
pub enum GasAnalysisError {
    #[error("Error de IO: {0}")]
    IoError(#[from] std::io::Error),
    #[error("Error de Polars: {0}")]
    PolarsError(#[from] PolarsError),
    #[error("Error de gráfico: {0}")]
    PlotError(String),
    #[error("Datos insuficientes: {0}")]
    InsufficientData(String),
}

pub type Result<T> = std::result::Result<T, GasAnalysisError>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendienteTramo {
    pub dia: String,
    pub gas: String,
    pub pendiente: f64,
    pub r_cuadrado: f64,
    pub punto_inicio: f64,
    pub punto_fin: f64,
    pub duracion_min: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResumenDiario {
    pub dia: String,
    pub co2_pendiente_prom: f64,
    pub ch4_pendiente_prom: f64,
    pub co2_max: f64,
    pub ch4_max: f64,
    pub registros_validos: usize,
    pub duracion_total_min: f64,
}

pub mod utils {
    use super::*;
    
    pub fn ensure_dir(path: &str) -> Result<()> {
        std::fs::create_dir_all(path).map_err(GasAnalysisError::from)
    }
    
    pub fn calculate_slope(x: &[f64], y: &[f64]) -> f64 {
        if x.len() < 2 || y.len() < 2 { return 0.0; }
        let n = x.len() as f64;
        let sum_x: f64 = x.iter().sum();
        let sum_y: f64 = y.iter().sum();
        let sum_xy: f64 = x.iter().zip(y.iter()).map(|(a, b)| a * b).sum();
        let sum_x2: f64 = x.iter().map(|a| a * a).sum();
        let denom = n * sum_x2 - sum_x.powi(2);
        if denom == 0.0 { return 0.0; }
        (n * sum_xy - sum_x * sum_y) / denom
    }
    
    pub fn calculate_r_squared(x: &[f64], y: &[f64]) -> f64 {
        if x.len() < 2 { return 0.0; }
        let slope = calculate_slope(x, y);
        let x_mean = x.iter().sum::<f64>() / x.len() as f64;
        let y_mean = y.iter().sum::<f64>() / y.len() as f64;
        let ss_tot: f64 = y.iter().map(|y| (y - y_mean).powi(2)).sum();
        let ss_res: f64 = x.iter().zip(y.iter())
            .map(|(x, y)| (y - (y_mean + slope * (x - x_mean))).powi(2)).sum();
        if ss_tot == 0.0 { return 0.0; }
        1.0 - (ss_res / ss_tot)
    }
}

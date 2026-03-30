use crate::{Result, utils};
use polars::prelude::*;
use std::fs::File;

pub fn ejecutar_preparacion() -> Result<()> {
    println!("📊 Iniciando preparación de datos...");
    
    utils::ensure_dir("data/interim")?;
    
    let file = File::open("data/raw/datosbase.csv")?;
    let df = CsvReader::new(file)
        .has_header(true)
        .finish()?;
    
    println!("✅ CSV leído: {} filas", df.height());
    
    let mut selected = df.select(["entry_id", "field2", "field4", "created_at"])?;
    selected.rename("field2", "co2_ppm")?;
    selected.rename("field4", "ch4_ppm")?;
    
    let file = std::fs::File::create("data/interim/datos_filtrados.csv")?;
    CsvWriter::new(file).finish(&mut selected)?;
    
    println!("✅ Datos guardados en data/interim/datos_filtrados.csv");
    Ok(())
}

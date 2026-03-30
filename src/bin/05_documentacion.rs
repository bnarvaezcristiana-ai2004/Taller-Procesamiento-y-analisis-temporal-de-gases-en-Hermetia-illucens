use proyecto_gases_agro::modules::documentacion;

fn main() -> anyhow::Result<()> {
    documentacion::generar_documentacion()?;
    println!("✅ Documentación generada en reports/");
    Ok(())
}

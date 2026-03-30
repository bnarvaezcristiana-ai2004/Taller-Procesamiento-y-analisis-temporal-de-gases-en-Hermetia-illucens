pub mod preparacion;
pub mod procesamiento;
pub mod visualizacion;
pub mod analitica;
pub mod documentacion;

pub use preparacion::ejecutar_preparacion;
pub use procesamiento::ejecutar_procesamiento;
pub use visualizacion::ejecutar_visualizacion;
pub use analitica::ejecutar_analitica;
pub use documentacion::generar_documentacion; 

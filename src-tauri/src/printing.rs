use printers::common::base::job::PrinterJobOptions;
use serde::Serialize;

#[derive(Serialize)]
pub struct PrinterInfo {
    pub name: String,
    pub system_name: String,
    pub driver_name: String,
    pub uri: String,
    pub is_default: bool,
    pub is_shared: bool,
    pub state: String,
    pub location: String,
    pub description: String,
}

/// Devuelve la lista de impresoras instaladas en el sistema.
#[tauri::command]
pub fn listar_impresoras() -> Vec<PrinterInfo> {
    printers::get_printers()
        .iter()
        .map(|p| PrinterInfo {
            name: p.name.clone(),
            system_name: p.system_name.clone(),
            driver_name: p.driver_name.clone(),
            uri: p.uri.clone(),
            is_default: p.is_default,
            is_shared: p.is_shared,
            state: format!("{:?}", p.state),
            location: p.location.clone(),
            description: p.description.clone(),
        })
        .collect()
}

/// Envía un archivo PDF directamente al spooler de la impresora indicada.
/// No abre ningún diálogo; la impresión es silenciosa.
#[tauri::command]
pub fn imprimir_pdf(impresora: String, ruta_pdf: String) -> Result<u64, String> {
    let printer = printers::get_printer_by_name(&impresora)
        .ok_or_else(|| format!("Impresora '{}' no encontrada", impresora))?;
    printer
        .print_file(&ruta_pdf, PrinterJobOptions::none())
        .map_err(|e| format!("{:?}", e))
}

/// Envía bytes RAW directamente a la impresora (para ESC/POS o datos crudos).
#[tauri::command]
pub fn imprimir_raw(impresora: String, bytes: Vec<u8>) -> Result<u64, String> {
    let printer = printers::get_printer_by_name(&impresora)
        .ok_or_else(|| format!("Impresora '{}' no encontrada", impresora))?;
    printer
        .print(
            &bytes,
            PrinterJobOptions {
                name: None,
                raw_properties: &[("document-format", "application/vnd.cups-raw")],
                converter: printers::common::converters::Converter::None,
            },
        )
        .map_err(|e| format!("{:?}", e))
}

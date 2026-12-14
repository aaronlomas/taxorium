use printers::common::base::job::PrinterJobOptions;
use serde::Serialize;
use tauri::Manager;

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
///
/// La ruta recibida por IPC se valida estrictamente: debe ser un archivo .pdf
/// existente dentro del directorio temporal controlado por la aplicación. Así
/// se evita que un WebView comprometido use este comando para imprimir archivos
/// arbitrarios del equipo o inyectar rutas/flags al spooler.
#[tauri::command]
pub fn imprimir_pdf(
    app: tauri::AppHandle,
    impresora: String,
    ruta_pdf: String,
) -> Result<u64, String> {
    let temp_dir = app
        .path()
        .temp_dir()
        .map_err(|e| format!("No se pudo resolver el directorio temporal: {e}"))?;

    let temp_root = std::fs::canonicalize(&temp_dir)
        .map_err(|e| format!("No se pudo canonizar el directorio temporal: {e}"))?;

    let pdf_path = std::path::PathBuf::from(&ruta_pdf);

    // Rechazar rutas sospechosas antes de cualquier resolución.
    if ruta_pdf.starts_with('-') {
        return Err("Ruta de PDF no válida".into());
    }

    let has_pdf_ext = pdf_path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.eq_ignore_ascii_case("pdf"))
        .unwrap_or(false);
    if !has_pdf_ext {
        return Err("Solo se pueden imprimir archivos .pdf".into());
    }

    let canon = std::fs::canonicalize(&pdf_path)
        .map_err(|_| "El archivo PDF no existe o no es accesible".to_string())?;

    if !canon.starts_with(&temp_root) {
        return Err("El PDF debe estar dentro del directorio temporal de la aplicación".into());
    }

    if !canon.is_file() {
        return Err("La ruta indicada no corresponde a un archivo".into());
    }

    let printer = printers::get_printer_by_name(&impresora)
        .ok_or_else(|| format!("Impresora '{}' no encontrada", impresora))?;

    let ruta_segura = canon.to_string_lossy().to_string();
    printer
        .print_file(&ruta_segura, PrinterJobOptions::none())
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

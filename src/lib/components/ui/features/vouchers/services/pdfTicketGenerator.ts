/**
 * Generador de PDF para comprobantes de Taxorium.
 *
 * Usa html-to-image + jsPDF para capturar el elemento renderizado de InvoiceTemplate
 * directamente a imagen (sin parsear colores ni fallar con oklch de Tailwind v4),
 * produciendo un PDF con dimensiones exactas:
 * - Ticket: 80mm x (altura proporcional real del contenido)
 * - A4: 210mm x 297mm
 *
 * Anula cualquier margin computado del DOM (como mx-auto) para que el ticket
 * mantenga márgenes laterales perfectamente simétricos e idénticos al diseño original.
 */

import { toPng } from 'html-to-image';
import { jsPDF } from 'jspdf';
import { invoke } from '@tauri-apps/api/core';
import { writeFile } from '@tauri-apps/plugin-fs';
import { save } from '@tauri-apps/plugin-dialog';
import { openPath } from '@tauri-apps/plugin-opener';
import { tempDir as getSystemTempDir } from '@tauri-apps/api/path';

// ─── Constantes ──────────────────────────────────────────────────────────────

const TICKET_WIDTH_MM = 80;

// ─── Tipos ───────────────────────────────────────────────────────────────────

export interface PdfResult {
	/** Bytes del PDF generado */
	bytes: Uint8Array;
	/** Ancho en mm del PDF */
	widthMm: number;
	/** Alto en mm del PDF */
	heightMm: number;
}

// ─── Generación de PDF ──────────────────────────────────────────────────────

/**
 * Genera un PDF de ticket (80mm de ancho) a partir de un elemento HTML.
 * La altura se calcula automáticamente según la proporción exacta de la imagen renderizada,
 * eliminando cualquier margin (mx-auto) del clon para conservar márgenes laterales simétricos.
 */
export async function generarPdfTicket(element: HTMLElement): Promise<PdfResult> {
	// toPng con style.margin = 0 asegura que el contenedor no tenga offset a la derecha
	// provocado por mx-auto dentro del modal o ventana de vista previa.
	const dataUrl = await toPng(element, {
		backgroundColor: '#ffffff',
		pixelRatio: 3,
		skipFonts: true,
		cacheBust: true,
		filter: (node) => {
			if (
				node instanceof HTMLElement &&
				(node.classList.contains('no-print') || node.classList.contains('voucher-preview-chrome'))
			) {
				return false;
			}
			return true;
		},
		style: {
			margin: '0',
			marginLeft: '0',
			marginRight: '0',
			marginTop: '0',
			marginBottom: '0',
			transform: 'none'
		}
	});

	// Crear documento temporal para obtener las proporciones exactas de la imagen
	const tempDoc = new jsPDF({ unit: 'mm' });
	const imgProps = tempDoc.getImageProperties(dataUrl);

	// Calcular altura en mm preservando 100% la relación de aspecto sin distorsión
	const heightMm = Math.ceil((imgProps.height * TICKET_WIDTH_MM) / imgProps.width);

	const doc = new jsPDF({
		unit: 'mm',
		format: [TICKET_WIDTH_MM, heightMm],
		orientation: 'portrait'
	});

	doc.addImage(dataUrl, 'PNG', 0, 0, TICKET_WIDTH_MM, heightMm);
	const arrayBuffer = doc.output('arraybuffer');
	const bytes = new Uint8Array(arrayBuffer);

	return { bytes, widthMm: TICKET_WIDTH_MM, heightMm };
}

/**
 * Genera un PDF A4 a partir de un elemento HTML.
 *
 * El comprobante se dibuja sin márgenes adicionales sobre la hoja: el único
 * espaciado es el que define InvoiceTemplate. Solo se escala si el contenido
 * supera la altura de la página.
 */
export async function generarPdfA4(element: HTMLElement): Promise<PdfResult> {
	const widthMm = 210;
	const heightMm = 297;

	const dataUrl = await toPng(element, {
		backgroundColor: '#ffffff',
		pixelRatio: 2.5,
		skipFonts: true,
		cacheBust: true,
		filter: (node) => {
			if (
				node instanceof HTMLElement &&
				(node.classList.contains('no-print') || node.classList.contains('voucher-preview-chrome'))
			) {
				return false;
			}
			return true;
		},
		style: {
			margin: '0',
			marginLeft: '0',
			marginRight: '0',
			marginTop: '0',
			marginBottom: '0',
			transform: 'none'
		}
	});

	const doc = new jsPDF({
		unit: 'mm',
		format: 'a4',
		orientation: 'portrait'
	});

	const imgProps = doc.getImageProperties(dataUrl);
	const pageWidth = doc.internal.pageSize.getWidth();
	const pageHeight = doc.internal.pageSize.getHeight();

	// Sin márgenes artificiales: la imagen ocupa todo el ancho de la hoja y
	// conserva únicamente el padding definido en InvoiceTemplate. Solo se
	// reduce la escala si el contenido excede la altura de la página para
	// evitar que se recorte.
	const scale = Math.min(pageWidth / imgProps.width, pageHeight / imgProps.height);
	const renderWidth = imgProps.width * scale;
	const renderHeight = imgProps.height * scale;

	doc.addImage(dataUrl, 'PNG', (pageWidth - renderWidth) / 2, 0, renderWidth, renderHeight);
	const arrayBuffer = doc.output('arraybuffer');
	const bytes = new Uint8Array(arrayBuffer);

	return { bytes, widthMm, heightMm };
}

// ─── Guardar y Ver PDF ───────────────────────────────────────────────────────

/**
 * Abre el diálogo "Guardar como" del SO y escribe el PDF en la ruta elegida.
 * Devuelve la ruta donde se guardó, o null si el usuario canceló.
 */
export async function guardarPdf(
	result: PdfResult,
	nombreSugerido: string
): Promise<string | null> {
	const filePath = await save({
		defaultPath: `${nombreSugerido}.pdf`,
		filters: [{ name: 'PDF', extensions: ['pdf'] }]
	});

	if (!filePath) return null;

	await writeFile(filePath, result.bytes);
	return filePath;
}

/**
 * Guarda el PDF en una ruta temporal y lo abre inmediatamente con el visor
 * de PDFs predeterminado del sistema operativo (Evince, Chrome, Acrobat, etc.).
 */
export async function verPdf(result: PdfResult, nombreSugerido: string): Promise<string> {
	const tempDir = await getTempDir();
	const sanitized = nombreSugerido.replace(/[^a-zA-Z0-9_-]/g, '_');
	const tempPath = `${tempDir}/${sanitized}_${Date.now()}.pdf`;

	await writeFile(tempPath, result.bytes);
	await openPath(tempPath);
	return tempPath;
}

// ─── Impresión silenciosa ───────────────────────────────────────────────────

/**
 * Genera el PDF y lo envía directamente a la impresora configurada sin
 * abrir ningún diálogo. Requiere que los comandos Rust estén registrados.
 */
export async function imprimirDirecto(
	element: HTMLElement,
	impresora: string,
	formato: 'ticket80mm' | 'a4'
): Promise<{ jobId: number; filePath: string }> {
	const result =
		formato === 'ticket80mm' ? await generarPdfTicket(element) : await generarPdfA4(element);

	const timestamp = Date.now();
	const tempDir = await getTempDir();
	const tempPath = `${tempDir}/taxorium_print_${timestamp}.pdf`;

	await writeFile(tempPath, result.bytes);

	const jobId = await invoke<number>('imprimir_pdf', {
		impresora,
		rutaPdf: tempPath
	});

	return { jobId, filePath: tempPath };
}

/**
 * Obtiene el directorio temporal del sistema permitido por los scopes de Tauri.
 */
async function getTempDir(): Promise<string> {
	try {
		const dir = await getSystemTempDir();
		return dir.replace(/[\/\\]$/, '');
	} catch {
		if (typeof navigator !== 'undefined' && navigator.userAgent.includes('Windows')) {
			return 'C:\\Temp';
		}
		return '/tmp';
	}
}

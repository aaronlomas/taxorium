import * as XLSX from 'xlsx';
import { save } from '@tauri-apps/plugin-dialog';
import { writeFile } from '@tauri-apps/plugin-fs';

export interface ColumnDefinition {
	key: string;
	label: string;
}

/**
 * Guarda un archivo binario utilizando el diálogo nativo del sistema operativo.
 * Retorna la ruta guardada o `null` si el usuario canceló.
 */
export async function saveFileNative(
	content: Uint8Array,
	defaultPath: string,
	filters: { name: string; extensions: string[] }[]
): Promise<string | null> {
	try {
		const filePath = await save({
			defaultPath,
			filters
		});

		if (filePath) {
			await writeFile(filePath, content);
			return filePath;
		}
		return null;
	} catch (error) {
		console.error('Error al guardar archivo nativo:', error);
		return null;
	}
}

/**
 * Exporta datos a un archivo XLSX y permite al usuario guardarlo en su sistema.
 */
export async function exportData(
	data: any[],
	columns: ColumnDefinition[],
	filename: string,
	sheetName = 'Datos'
): Promise<string | null> {
	if (data.length === 0) return null;

	const exportDataArray = data.map((row) => {
		const newRow: Record<string, any> = {};
		columns.forEach((col) => {
			let val = row[col.key];
			if (typeof val === 'string') {
				val = val.trim();
			}
			newRow[col.label] = val;
		});
		return newRow;
	});

	const worksheet = XLSX.utils.json_to_sheet(exportDataArray);
	const workbook = XLSX.utils.book_new();
	XLSX.utils.book_append_sheet(workbook, worksheet, sheetName);

	const excelBuffer = XLSX.write(workbook, { bookType: 'xlsx', type: 'array' });

	return await saveFileNative(new Uint8Array(excelBuffer), `${filename}.xlsx`, [
		{ name: 'Excel', extensions: ['xlsx'] }
	]);
}

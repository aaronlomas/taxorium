import * as XLSX from 'xlsx';
import { open } from '@tauri-apps/plugin-dialog';
import { readFile } from '@tauri-apps/plugin-fs';
import { saveFileNative } from '$lib/utilities/formats/export';
import { customerClient } from './api';
import type { CreateCustomerPayload } from './types';

type CustomerImportKey =
	| 'tipo_documento'
	| 'numero_documento'
	| 'nombre'
	| 'nombre_comercial'
	| 'pais'
	| 'departamento'
	| 'provincia'
	| 'distrito'
	| 'direccion'
	| 'telefono'
	| 'correo';

interface CustomerImportColumn {
	key: CustomerImportKey;
	label: string;
	aliases: string[];
}

export interface CustomerImportIssue {
	row: number;
	message: string;
}

export interface CustomerImportResult {
	total: number;
	imported: number;
	failed: number;
	issues: CustomerImportIssue[];
}

const IMPORT_COLUMNS: CustomerImportColumn[] = [
	{
		key: 'tipo_documento',
		label: 'Tipo de Documento',
		aliases: ['tipo documento', 'tipo_doc', 'documento', 'tipo de identidad']
	},
	{
		key: 'numero_documento',
		label: 'Número de Documento',
		aliases: ['numero documento', 'num documento', 'número documento', 'dni', 'ruc', 'documento']
	},
	{
		key: 'nombre',
		label: 'Nombre',
		aliases: ['nombre', 'razon social', 'razón social', 'cliente', 'nombres']
	},
	{
		key: 'nombre_comercial',
		label: 'Nombre Comercial',
		aliases: ['nombre comercial', 'nombre fantasia', 'fantasía']
	},
	{
		key: 'pais',
		label: 'País',
		aliases: ['pais', 'país']
	},
	{
		key: 'departamento',
		label: 'Departamento',
		aliases: ['departamento']
	},
	{
		key: 'provincia',
		label: 'Provincia',
		aliases: ['provincia']
	},
	{
		key: 'distrito',
		label: 'Distrito',
		aliases: ['distrito']
	},
	{
		key: 'direccion',
		label: 'Dirección',
		aliases: ['direccion', 'dirección', 'domicilio']
	},
	{
		key: 'telefono',
		label: 'Teléfono',
		aliases: ['telefono', 'teléfono', 'celular', 'movil']
	},
	{
		key: 'correo',
		label: 'Correo',
		aliases: ['correo', 'email', 'e-mail']
	}
];

const REQUIRED_HEADERS: CustomerImportKey[] = ['numero_documento', 'nombre'];

function normalizar(valor: unknown): string {
	return String(valor ?? '')
		.normalize('NFD')
		.replace(/[\u0300-\u036f]/g, '')
		.toLowerCase()
		.replace(/[^a-z0-9]+/g, ' ')
		.trim();
}

function texto(valor: unknown): string {
	return valor === null || valor === undefined ? '' : String(valor).trim();
}

function esVacio(valor: unknown): boolean {
	return texto(valor) === '';
}

export function resolveCustomerDocumentType(valor: unknown): string {
	const raw = texto(valor).trim();
	if (!raw) return 'DNI';

	const key = normalizar(raw);
	const byAlias: Record<string, string> = {
		dni: 'DNI',
		'documento nacional de identidad': 'DNI',
		'doc nacional de identidad': 'DNI',
		ruc: 'RUC',
		'registro unico de contribuyentes': 'RUC',
		ce: 'CE',
		'carnet de extranjeria': 'CE',
		'carnet de extranjería': 'CE',
		'carne de extranjeria': 'CE',
		'carne de extranjería': 'CE',
		pasaporte: 'PASAPORTE',
		passport: 'PASAPORTE',
		otros: 'OTROS',
		otro: 'OTROS'
	};

	if (byAlias[key]) return byAlias[key];

	const digits = raw.replace(/\D/g, '');
	if (digits.length === 8) return 'DNI';
	if (digits.length === 11) return 'RUC';

	return raw.toUpperCase();
}

export function buildCustomerImportPayload(
	row: Partial<Record<CustomerImportKey, unknown>>
): CreateCustomerPayload {
	const tipoDocumento = resolveCustomerDocumentType(row.tipo_documento ?? row.numero_documento);
	const numeroDocumento = texto(row.numero_documento).replace(/\s+/g, '');
	const nombre = texto(row.nombre);

	if (!numeroDocumento) {
		throw new Error('El número de documento es obligatorio.');
	}

	if (!nombre) {
		throw new Error('El nombre del cliente es obligatorio.');
	}

	return {
		tipo_documento: tipoDocumento,
		numero_documento: numeroDocumento,
		nombre,
		nombre_comercial: texto(row.nombre_comercial) || undefined,
		pais: texto(row.pais) || 'PERU',
		departamento: texto(row.departamento) || undefined,
		provincia: texto(row.provincia) || undefined,
		distrito: texto(row.distrito) || undefined,
		direccion: texto(row.direccion) || undefined,
		telefono: texto(row.telefono) || undefined,
		correo: texto(row.correo) || undefined
	};
}

function crearHoja(headers: string[], rows: (string | number)[][]): XLSX.WorkSheet {
	const worksheet = XLSX.utils.aoa_to_sheet([headers, ...rows]);
	worksheet['!cols'] = headers.map((header) => ({ wch: Math.max(16, header.length + 4) }));
	return worksheet;
}

export async function exportCustomerImportTemplate(): Promise<string | null> {
	const headers = IMPORT_COLUMNS.map((column) => column.label);
	const clientes = XLSX.utils.aoa_to_sheet([headers]);
	clientes['!cols'] = headers.map((header) => ({ wch: Math.max(18, header.length + 4) }));

	const instrucciones = crearHoja(
		['Columna', 'Obligatoria', 'Descripción / valor sugerido'],
		[
			['Tipo de Documento', 'No', 'DNI, RUC, CE o PASAPORTE. Se autodetecta si se deja vacío.'],
			['Número de Documento', 'Sí', 'Número del documento sin espacios.'],
			['Nombre', 'Sí', 'Nombre o razón social del cliente.'],
			['Nombre Comercial', 'No', 'Nombre comercial, si aplica.'],
			['País', 'No', 'País del cliente. Por defecto PERU.'],
			['Departamento', 'No', 'Departamento.'],
			['Provincia', 'No', 'Provincia.'],
			['Distrito', 'No', 'Distrito.'],
			['Dirección', 'No', 'Dirección completa.'],
			['Teléfono', 'No', 'Número de contacto.'],
			['Correo', 'No', 'Correo electrónico.']
		]
	);

	const workbook = XLSX.utils.book_new();
	XLSX.utils.book_append_sheet(workbook, clientes, 'Clientes');
	XLSX.utils.book_append_sheet(workbook, instrucciones, 'Instrucciones');

	const excelBuffer = XLSX.write(workbook, { bookType: 'xlsx', type: 'array' });

	return saveFileNative(new Uint8Array(excelBuffer), 'formato_importacion_clientes.xlsx', [
		{ name: 'Excel', extensions: ['xlsx'] }
	]);
}

export async function importCustomersFromFile(): Promise<CustomerImportResult | null> {
	const selected = await open({
		multiple: false,
		directory: false,
		filters: [{ name: 'Excel', extensions: ['xlsx'] }]
	});

	if (!selected || Array.isArray(selected)) return null;

	const bytes = await readFile(selected);

	let workbook: XLSX.WorkBook;
	try {
		workbook = XLSX.read(bytes, { type: 'array' });
	} catch {
		throw new Error('No se pudo leer el archivo. Verifique que sea un Excel (.xlsx) válido.');
	}

	const sheetName =
		workbook.SheetNames.find((name) => normalizar(name) === 'clientes') ?? workbook.SheetNames[0];
	const worksheet = workbook.Sheets[sheetName];

	if (!worksheet) {
		throw new Error('El archivo no contiene ninguna hoja de datos.');
	}

	const matrix = XLSX.utils.sheet_to_json<unknown[]>(worksheet, {
		header: 1,
		defval: '',
		raw: true
	});

	if (matrix.length === 0) {
		return { total: 0, imported: 0, failed: 0, issues: [] };
	}

	const headerRow = matrix[0] as unknown[];
	const columnIndexByKey = new Map<CustomerImportKey, number>();
	const aliasMap = new Map<string, CustomerImportKey>();

	for (const column of IMPORT_COLUMNS) {
		for (const alias of [column.label, ...column.aliases]) {
			aliasMap.set(normalizar(alias), column.key);
		}
	}

	headerRow.forEach((header, index) => {
		const key = aliasMap.get(normalizar(header));
		if (key && !columnIndexByKey.has(key)) {
			columnIndexByKey.set(key, index);
		}
	});

	const faltantes = REQUIRED_HEADERS.filter((key) => !columnIndexByKey.has(key));
	if (faltantes.length > 0) {
		const labels = faltantes
			.map((key) => IMPORT_COLUMNS.find((column) => column.key === key)?.label ?? key)
			.join(', ');
		throw new Error(`El archivo no contiene las columnas obligatorias: ${labels}.`);
	}

	const issues: CustomerImportIssue[] = [];
	let total = 0;
	let imported = 0;

	for (let index = 1; index < matrix.length; index++) {
		const rowValues = matrix[index] ?? [];
		const isEmpty = rowValues.every((value) => esVacio(value));
		if (isEmpty) continue;

		total++;
		const rowNumber = index + 1;

		const row: Partial<Record<CustomerImportKey, unknown>> = {};
		for (const [key, columnIndex] of columnIndexByKey.entries()) {
			row[key] = rowValues[columnIndex];
		}

		try {
			const payload = buildCustomerImportPayload(row);
			await customerClient.createCustomer(payload);
			imported++;
		} catch (error) {
			const message = error instanceof Error ? error.message : String(error);
			issues.push({ row: rowNumber, message: `No se pudo guardar: ${message}` });
		}
	}

	return {
		total,
		imported,
		failed: total - imported,
		issues
	};
}

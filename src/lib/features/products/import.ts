import * as XLSX from 'xlsx';
import { get } from 'svelte/store';
import { open } from '@tauri-apps/plugin-dialog';
import { readFile } from '@tauri-apps/plugin-fs';
import { catalogoStore } from '$lib/features/catalogos';
import { saveFileNative } from '$lib/utilities/formats/export';
import { productClient } from './api';
import type { CreateProductPayload } from './types';

type Catalogos = {
	monedas: { codigo: string; descripcion: string; simbolo: string }[];
	unidades: { codigo: string; descripcion: string; simbolo: string | null }[];
	sedes: { codigo: string; label: string; activo: boolean }[];
	afectacionesVenta: { codigo: string; descripcion: string }[];
	afectacionesCompra: { codigo: string; descripcion: string }[];
};

type ProductImportKey =
	| 'codigo_interno'
	| 'codigo_unidad'
	| 'nombre'
	| 'codigo_sunat'
	| 'codigo_gsl'
	| 'moneda'
	| 'precio_unitario_venta'
	| 'precio_unitario_compra'
	| 'stock_minimo'
	| 'afectacion_venta'
	| 'afectacion_compra'
	| 'tiene_icbper'
	| 'marca'
	| 'categoria'
	| 'codigo_sede';

interface ProductImportColumn {
	key: ProductImportKey;
	label: string;
	aliases: string[];
}

export interface ProductImportIssue {
	row: number;
	message: string;
}

export interface ProductImportResult {
	total: number;
	imported: number;
	failed: number;
	issues: ProductImportIssue[];
}

/**
 * Columnas del formato de importación. Los alias permiten leer también
 * archivos generados por versiones anteriores o por el propio exportador.
 */
const IMPORT_COLUMNS: ProductImportColumn[] = [
	{
		key: 'codigo_interno',
		label: 'Código Interno',
		aliases: ['codigo interno', 'cod. interno', 'cod interno', 'codigo', 'sku']
	},
	{
		key: 'codigo_unidad',
		label: 'Unidad',
		aliases: [
			'unidad',
			'codigo unidad',
			'codigo de unidad',
			'tipo de unidad',
			'unidad de medida',
			'um'
		]
	},
	{
		key: 'nombre',
		label: 'Descripción',
		aliases: ['descripcion', 'nombre', 'producto', 'descripcion producto', 'nombre producto']
	},
	{
		key: 'codigo_sunat',
		label: 'Código SUNAT',
		aliases: ['codigo sunat', 'cod. sunat', 'cod sunat', 'sunat']
	},
	{
		key: 'codigo_gsl',
		label: 'Código GSL',
		aliases: ['codigo gsl', 'cod. gsl', 'cod gsl', 'gsl']
	},
	{
		key: 'moneda',
		label: 'Moneda',
		aliases: ['moneda', 'tipo de moneda']
	},
	{
		key: 'precio_unitario_venta',
		label: 'Precio Unitario Venta',
		aliases: [
			'precio unitario venta',
			'p. unitario venta',
			'p unitario venta',
			'precio venta',
			'p venta',
			'precio de venta'
		]
	},
	{
		key: 'precio_unitario_compra',
		label: 'Precio Unitario Compra',
		aliases: [
			'precio unitario compra',
			'p. unitario compra',
			'p unitario compra',
			'precio compra',
			'p compra',
			'precio de compra'
		]
	},
	{
		key: 'stock_minimo',
		label: 'Stock Mínimo',
		aliases: ['stock minimo', 'stock min', 'minimo', 'stock']
	},
	{
		key: 'afectacion_venta',
		label: 'Afectación Venta',
		aliases: ['afectacion venta', 'tipo de afectacion venta', 'afectacion igv venta']
	},
	{
		key: 'afectacion_compra',
		label: 'Afectación Compra',
		aliases: ['afectacion compra', 'tipo de afectacion compra', 'afectacion igv compra']
	},
	{
		key: 'tiene_icbper',
		label: 'ICBPER',
		aliases: ['icbper', 'tiene icbper', 'bolsa plastica', 'bolsas']
	},
	{
		key: 'marca',
		label: 'Marca',
		aliases: ['marca']
	},
	{
		key: 'categoria',
		label: 'Categoría',
		aliases: ['categoria', 'rubro']
	},
	{
		key: 'codigo_sede',
		label: 'Sede',
		aliases: ['sede', 'codigo sede', 'codigo de sede']
	}
];

const REQUIRED_HEADERS: ProductImportKey[] = ['nombre'];

const DEFAULT_UNIDAD = 'NIU';
const DEFAULT_MONEDA = 'PEN';
const DEFAULT_AFECTACION_VENTA = '20';
const DEFAULT_AFECTACION_COMPRA = 'NO_GRAVADO';
const DEFAULT_SEDE = '0000';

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

function parsearNumero(valor: unknown): number | null {
	if (typeof valor === 'number') {
		return Number.isFinite(valor) ? valor : null;
	}

	const text = texto(valor);
	if (!text) return null;

	let limpio = text.replace(/[^\d,.-]/g, '');
	if (!limpio) return null;

	const ultimaComa = limpio.lastIndexOf(',');
	const ultimoPunto = limpio.lastIndexOf('.');

	if (ultimaComa >= 0 && (ultimoPunto === -1 || ultimaComa > ultimoPunto)) {
		limpio = limpio.replace(/\./g, '').replace(',', '.');
	} else {
		limpio = limpio.replace(/,/g, '');
	}

	const numero = Number(limpio);
	return Number.isFinite(numero) ? numero : null;
}

function parsearBooleano(valor: unknown): { value: boolean; error: boolean } {
	const key = normalizar(valor);
	if (!key) return { value: false, error: false };

	if (['si', 's', 'true', '1', 'x', 'yes', 'y', 'verdadero'].includes(key)) {
		return { value: true, error: false };
	}
	if (['no', 'n', 'false', '0', 'falso'].includes(key)) {
		return { value: false, error: false };
	}
	return { value: false, error: true };
}

function resolverUnidad(valor: string, unidades: Catalogos['unidades']): string | null {
	const key = normalizar(valor);
	if (!key) {
		return unidades.some((u) => normalizar(u.codigo) === normalizar(DEFAULT_UNIDAD))
			? DEFAULT_UNIDAD
			: null;
	}

	const encontrada = unidades.find((unidad) =>
		[
			unidad.codigo,
			unidad.descripcion,
			unidad.simbolo ?? '',
			unidad.simbolo ? `${unidad.simbolo} / ${unidad.descripcion}` : ''
		].some((candidato) => candidato && normalizar(candidato) === key)
	);

	return encontrada?.codigo ?? null;
}

function resolverMoneda(valor: string, monedas: Catalogos['monedas']): string | null {
	const key = normalizar(valor);
	if (!key) {
		return monedas.some((m) => normalizar(m.codigo) === normalizar(DEFAULT_MONEDA))
			? DEFAULT_MONEDA
			: null;
	}

	const encontrada = monedas.find((moneda) =>
		[moneda.codigo, moneda.descripcion, moneda.simbolo].some(
			(candidato) => candidato && normalizar(candidato) === key
		)
	);

	return encontrada?.codigo ?? null;
}

function resolverAfectacion(
	valor: string,
	afectaciones: Catalogos['afectacionesVenta'] | Catalogos['afectacionesCompra'],
	porDefecto: string
): string | null {
	const key = normalizar(valor);
	if (!key) {
		return afectaciones.some((a) => normalizar(a.codigo) === normalizar(porDefecto))
			? porDefecto
			: null;
	}

	const encontrada = afectaciones.find((afectacion) =>
		[afectacion.codigo, afectacion.descripcion].some(
			(candidato) => candidato && normalizar(candidato) === key
		)
	);

	return encontrada?.codigo ?? null;
}

function resolverSede(valor: string, sedes: Catalogos['sedes']): string | null {
	const key = normalizar(valor);
	if (!key) {
		return sedes.some((s) => normalizar(s.codigo) === normalizar(DEFAULT_SEDE))
			? DEFAULT_SEDE
			: null;
	}

	const encontrada = sedes.find((sede) =>
		[sede.codigo, sede.label].some((candidato) => candidato && normalizar(candidato) === key)
	);

	return encontrada?.codigo ?? null;
}

function construirPayload(
	row: Partial<Record<ProductImportKey, unknown>>,
	catalogos: Catalogos
): { payload?: CreateProductPayload; errores: string[] } {
	const errores: string[] = [];

	const nombre = texto(row.nombre);
	if (!nombre) {
		errores.push('La descripción es obligatoria.');
	}

	const unidad = resolverUnidad(texto(row.codigo_unidad), catalogos.unidades);
	if (!unidad) {
		const valor = texto(row.codigo_unidad);
		errores.push(
			valor
				? `Unidad no válida: "${valor}".`
				: 'No se encontró una unidad válida para el producto.'
		);
	}

	const moneda = resolverMoneda(texto(row.moneda), catalogos.monedas);
	if (!moneda) {
		const valor = texto(row.moneda);
		errores.push(valor ? `Moneda no válida: "${valor}".` : 'No se encontró una moneda válida.');
	}

	const afectacionVenta = resolverAfectacion(
		texto(row.afectacion_venta),
		catalogos.afectacionesVenta,
		DEFAULT_AFECTACION_VENTA
	);
	if (!afectacionVenta) {
		const valor = texto(row.afectacion_venta);
		errores.push(
			valor
				? `Afectación de venta no válida: "${valor}".`
				: 'No se encontró una afectación de venta válida.'
		);
	}

	const afectacionCompra = resolverAfectacion(
		texto(row.afectacion_compra),
		catalogos.afectacionesCompra,
		DEFAULT_AFECTACION_COMPRA
	);
	if (!afectacionCompra) {
		const valor = texto(row.afectacion_compra);
		errores.push(
			valor
				? `Afectación de compra no válida: "${valor}".`
				: 'No se encontró una afectación de compra válida.'
		);
	}

	const sede = resolverSede(texto(row.codigo_sede), catalogos.sedes);
	if (!sede) {
		const valor = texto(row.codigo_sede);
		errores.push(valor ? `Sede no válida: "${valor}".` : 'No se encontró una sede válida.');
	}

	const precioVenta = parsearNumero(row.precio_unitario_venta);
	if (precioVenta === null && !esVacio(row.precio_unitario_venta)) {
		errores.push(`Precio de venta no válido: "${texto(row.precio_unitario_venta)}".`);
	}

	const precioCompra = parsearNumero(row.precio_unitario_compra);
	if (precioCompra === null && !esVacio(row.precio_unitario_compra)) {
		errores.push(`Precio de compra no válido: "${texto(row.precio_unitario_compra)}".`);
	}

	const stockMinimo = parsearNumero(row.stock_minimo);
	if (stockMinimo === null && !esVacio(row.stock_minimo)) {
		errores.push(`Stock mínimo no válido: "${texto(row.stock_minimo)}".`);
	}

	const icbper = parsearBooleano(row.tiene_icbper);
	if (icbper.error) {
		errores.push(`Valor de ICBPER no válido: "${texto(row.tiene_icbper)}". Use Sí o No.`);
	}

	if (errores.length > 0 || !unidad || !moneda || !afectacionVenta || !afectacionCompra || !sede) {
		return { errores };
	}

	return {
		payload: {
			codigo_interno: texto(row.codigo_interno) || undefined,
			codigo_unidad: unidad,
			nombre,
			codigo_sunat: texto(row.codigo_sunat) || undefined,
			codigo_gsl: texto(row.codigo_gsl) || undefined,
			moneda,
			precio_unitario_venta: precioVenta ?? 0,
			precio_unitario_compra: precioCompra ?? 0,
			stock_minimo: stockMinimo ?? 1,
			afectacion_venta: afectacionVenta,
			afectacion_compra: afectacionCompra,
			tiene_icbper: icbper.value,
			marca: texto(row.marca) || undefined,
			categoria: texto(row.categoria) || undefined,
			codigo_sede: sede
		},
		errores
	};
}

function obtenerCatalogos(): Catalogos {
	const state = get(catalogoStore);
	return {
		monedas: state.monedas,
		unidades: state.unidades,
		sedes: state.sedes,
		afectacionesVenta: state.afectacionesVenta,
		afectacionesCompra: state.afectacionesCompra
	};
}

/**
 * Espera a que los catálogos terminen de cargar. `catalogoStore.load()` retorna
 * de inmediato si ya hay una carga en curso, por lo que se consulta el estado
 * hasta que esté disponible o se agote el tiempo de espera.
 */
async function esperarCatalogos(): Promise<Catalogos> {
	const inicio = Date.now();
	const limite = inicio + 15000;

	await catalogoStore.load();

	while (!get(catalogoStore).loaded && get(catalogoStore).loading && Date.now() < limite) {
		await new Promise((resolve) => setTimeout(resolve, 50));
	}

	if (!get(catalogoStore).loaded) {
		throw new Error('No se pudieron cargar los catálogos necesarios para la importación.');
	}

	return obtenerCatalogos();
}

function crearHoja(headers: string[], rows: (string | number)[][]): XLSX.WorkSheet {
	const worksheet = XLSX.utils.aoa_to_sheet([headers, ...rows]);
	worksheet['!cols'] = headers.map((header) => ({ wch: Math.max(16, header.length + 4) }));
	return worksheet;
}

/**
 * Genera y guarda el formato XLSX de importación de productos, incluyendo
 * las hojas de catálogo para que el usuario conozca los valores permitidos.
 */
export async function exportProductImportTemplate(): Promise<string | null> {
	const catalogos = await esperarCatalogos();

	const headers = IMPORT_COLUMNS.map((column) => column.label);
	const productos = XLSX.utils.aoa_to_sheet([headers]);
	productos['!cols'] = headers.map((header) => ({ wch: Math.max(18, header.length + 4) }));

	const instrucciones = crearHoja(
		['Columna', 'Obligatoria', 'Descripción / valor por defecto'],
		[
			['Descripción', 'Sí', 'Nombre del producto.'],
			['Unidad', 'No', 'Código de unidad según la hoja "Unidades". Por defecto NIU.'],
			['Moneda', 'No', 'Código de moneda según la hoja "Monedas". Por defecto PEN.'],
			['Precio Unitario Venta', 'No', 'Valor numérico. Por defecto 0.'],
			['Precio Unitario Compra', 'No', 'Valor numérico. Por defecto 0.'],
			['Stock Mínimo', 'No', 'Valor numérico. Por defecto 1.'],
			[
				'Afectación Venta',
				'No',
				'Código según la hoja "Afectaciones Venta". Por defecto 20.'
			],
			[
				'Afectación Compra',
				'No',
				'Código según la hoja "Afectaciones Compra". Por defecto NO_GRAVADO.'
			],
			['ICBPER', 'No', 'Use Sí o No. Por defecto No.'],
			['Sede', 'No', 'Código según la hoja "Sedes". Por defecto 0000.'],
			['Código Interno', 'No', 'Código propio del producto.'],
			['Código SUNAT', 'No', 'Código de producto SUNAT.'],
			['Código GSL', 'No', 'Código GSL del producto.'],
			['Marca', 'No', 'Marca del producto.'],
			['Categoría', 'No', 'Categoría o rubro del producto.']
		]
	);

	const unidades = crearHoja(
		['Código', 'Descripción', 'Símbolo'],
		catalogos.unidades.map((u) => [u.codigo, u.descripcion, u.simbolo ?? ''])
	);

	const monedas = crearHoja(
		['Código', 'Descripción', 'Símbolo'],
		catalogos.monedas.map((m) => [m.codigo, m.descripcion, m.simbolo])
	);

	const afectacionesVenta = crearHoja(
		['Código', 'Descripción'],
		catalogos.afectacionesVenta.map((a) => [a.codigo, a.descripcion])
	);

	const afectacionesCompra = crearHoja(
		['Código', 'Descripción'],
		catalogos.afectacionesCompra.map((a) => [a.codigo, a.descripcion])
	);

	const sedes = crearHoja(
		['Código', 'Nombre'],
		catalogos.sedes.filter((s) => s.activo).map((s) => [s.codigo, s.label])
	);

	const workbook = XLSX.utils.book_new();
	XLSX.utils.book_append_sheet(workbook, productos, 'Productos');
	XLSX.utils.book_append_sheet(workbook, instrucciones, 'Instrucciones');
	XLSX.utils.book_append_sheet(workbook, unidades, 'Unidades');
	XLSX.utils.book_append_sheet(workbook, monedas, 'Monedas');
	XLSX.utils.book_append_sheet(workbook, afectacionesVenta, 'Afectaciones Venta');
	XLSX.utils.book_append_sheet(workbook, afectacionesCompra, 'Afectaciones Compra');
	XLSX.utils.book_append_sheet(workbook, sedes, 'Sedes');

	const excelBuffer = XLSX.write(workbook, { bookType: 'xlsx', type: 'array' });

	return saveFileNative(new Uint8Array(excelBuffer), 'formato_importacion_productos.xlsx', [
		{ name: 'Excel', extensions: ['xlsx'] }
	]);
}

/**
 * Abre un archivo XLSX, valida sus filas y crea los productos uno por uno.
 * Los errores se acumulan por fila para que el usuario pueda corregir el archivo.
 */
export async function importProductsFromFile(): Promise<ProductImportResult | null> {
	const selected = await open({
		multiple: false,
		directory: false,
		filters: [{ name: 'Excel', extensions: ['xlsx'] }]
	});

	if (!selected || Array.isArray(selected)) return null;

	const catalogos = await esperarCatalogos();
	const bytes = await readFile(selected);

	let workbook: XLSX.WorkBook;
	try {
		workbook = XLSX.read(bytes, { type: 'array' });
	} catch {
		throw new Error('No se pudo leer el archivo. Verifique que sea un Excel (.xlsx) válido.');
	}

	const sheetName =
		workbook.SheetNames.find((name) => normalizar(name) === 'productos') ?? workbook.SheetNames[0];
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

	const headerRow = matrix[0];
	const columnIndexByKey = new Map<ProductImportKey, number>();
	const aliasMap = new Map<string, ProductImportKey>();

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

	const issues: ProductImportIssue[] = [];
	let total = 0;
	let imported = 0;

	for (let index = 1; index < matrix.length; index++) {
		const rowValues = matrix[index] ?? [];
		const isEmpty = rowValues.every((value) => esVacio(value));
		if (isEmpty) continue;

		total++;
		const rowNumber = index + 1;

		const row: Partial<Record<ProductImportKey, unknown>> = {};
		for (const [key, columnIndex] of columnIndexByKey.entries()) {
			row[key] = rowValues[columnIndex];
		}

		const { payload, errores } = construirPayload(row, catalogos);

		if (!payload) {
			issues.push({ row: rowNumber, message: errores.join(' ') });
			continue;
		}

		try {
			await productClient.createProduct(payload);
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

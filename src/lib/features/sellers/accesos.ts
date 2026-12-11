/**
 * La columna `vendedores.accesos` guarda los módulos como CSV (ej. "sales,products").
 * El Select de accesos trabaja con un arreglo porque permite selección múltiple,
 * así que estas funciones son el único punto de conversión entre ambos formatos.
 */

/** Convierte el CSV almacenado al arreglo que consume el Select. */
export function parseAccesos(raw?: string | null): string[] {
	if (!raw) return [];
	return raw
		.split(',')
		.map((acceso) => acceso.trim())
		.filter((acceso) => acceso.length > 0);
}

/** Convierte la selección del Select al CSV que espera la base de datos. */
export function serializeAccesos(accesos: readonly (string | number)[]): string | undefined {
	const limpios = accesos
		.map((acceso) => String(acceso).trim())
		.filter((acceso) => acceso.length > 0);
	return limpios.length > 0 ? limpios.join(',') : undefined;
}

/**
 * La columna `vendedores.accesos` guarda los módulos como CSV (ej. "sales,products").
 * El Select de accesos trabaja con un arreglo porque permite selección múltiple,
 * así que estas funciones son el único punto de conversión entre ambos formatos.
 *
 * Algunas versiones anteriores guardaron el arreglo como JSON (`["sales"]`), por
 * eso `parseAccesos` tolera ambos formatos.
 */

function limpiar(valores: readonly unknown[]): string[] {
	const vistos = new Set<string>();
	const limpios: string[] = [];
	for (const valor of valores) {
		const texto = String(valor ?? '')
			.trim()
			.toLowerCase();
		if (!texto || vistos.has(texto)) continue;
		vistos.add(texto);
		limpios.push(texto);
	}
	return limpios;
}

/** Convierte el CSV almacenado al arreglo que consume el Select. */
export function parseAccesos(raw?: string | null): string[] {
	if (!raw) return [];

	const texto = raw.trim();
	if (!texto) return [];

	// Formato legado: arreglo serializado como JSON.
	if (texto.startsWith('[')) {
		try {
			const lista = JSON.parse(texto);
			if (Array.isArray(lista)) return limpiar(lista);
		} catch {
			// No era JSON válido: se procesa como CSV.
		}
	}

	return limpiar(texto.split(','));
}

/** Convierte la selección del Select al CSV que espera la base de datos. */
export function serializeAccesos(accesos: readonly (string | number)[]): string | undefined {
	const limpios = limpiar(accesos);
	return limpios.length > 0 ? limpios.join(',') : undefined;
}

/**
 * Indica si un vendedor puede ver un módulo.
 *
 * Un vendedor sin accesos configurados conserva acceso a todo. Esto mantiene
 * operativas las cajas con vendedores creados antes de que existieran los
 * accesos por módulo, y evita que un registro incompleto deje al cajero sin
 * ninguna opción en el sidebar.
 */
export function permiteAcceso(raw: string | null | undefined, requerido?: string): boolean {
	if (!requerido) return true;
	const lista = parseAccesos(raw);
	if (lista.length === 0) return true;
	return lista.includes(requerido.trim().toLowerCase());
}

/**
 * Claves de acceso de extensiones dentro de `vendedores.accesos`.
 *
 * Se prefijan con `extension:` para no colisionar con los módulos base del
 * sistema (`sales`, `cash`, etc.). El valor se guarda en minúsculas, igual que
 * el resto de accesos.
 */
export const PREFIJO_ACCESO_EXTENSION = 'extension:';

/** Clave que se guarda en `vendedores.accesos` para habilitar una extensión. */
export function claveAccesoExtension(pluginId: string): string {
	return `${PREFIJO_ACCESO_EXTENSION}${pluginId.trim().toLowerCase()}`;
}

/** Extrae el ID de la extensión si el acceso es una clave de extensión. */
export function pluginIdDeAcceso(acceso: string): string | null {
	const valor = acceso.trim().toLowerCase();
	if (!valor.startsWith(PREFIJO_ACCESO_EXTENSION)) return null;
	const id = valor.slice(PREFIJO_ACCESO_EXTENSION.length).trim();
	return id || null;
}

/** Indica si un acceso corresponde a una extensión y no a un módulo base. */
export function esAccesoExtension(acceso: string): boolean {
	return pluginIdDeAcceso(acceso) !== null;
}

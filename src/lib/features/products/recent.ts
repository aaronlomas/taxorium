/**
 * Últimos productos usados en la caja móvil.
 *
 * Se guardan solo los IDs (máximo 2) en el almacenamiento local del
 * dispositivo para ofrecer accesos rápidos sin cargar todo el catálogo, que
 * puede tener miles de productos.
 */
const STORAGE_KEY = 'taxorium_recent_products_v1';
export const MAX_RECENT_PRODUCTS = 2;

function leerIds(): number[] {
	if (typeof localStorage === 'undefined') return [];
	try {
		const raw = localStorage.getItem(STORAGE_KEY);
		if (!raw) return [];
		const parsed = JSON.parse(raw);
		if (!Array.isArray(parsed)) return [];

		const ids: number[] = [];
		for (const valor of parsed) {
			const id = Number(valor);
			if (!Number.isFinite(id) || id <= 0 || ids.includes(id)) continue;
			ids.push(id);
			if (ids.length >= MAX_RECENT_PRODUCTS) break;
		}
		return ids;
	} catch {
		return [];
	}
}

function guardarIds(ids: number[]) {
	if (typeof localStorage === 'undefined') return;
	try {
		localStorage.setItem(STORAGE_KEY, JSON.stringify(ids));
	} catch {
		// Sin almacenamiento local el acceso rápido funciona solo en memoria.
	}
}

/** Devuelve los IDs de los últimos productos usados, del más reciente al más antiguo. */
export function getRecentProductIds(): number[] {
	return leerIds();
}

/** Registra un producto como usado y devuelve la lista actualizada (máximo 2). */
export function rememberRecentProduct(productId: number): number[] {
	const id = Number(productId);
	if (!Number.isFinite(id) || id <= 0) return leerIds();

	const actualizados = [id, ...leerIds().filter((existente) => existente !== id)].slice(
		0,
		MAX_RECENT_PRODUCTS
	);
	guardarIds(actualizados);
	return actualizados;
}

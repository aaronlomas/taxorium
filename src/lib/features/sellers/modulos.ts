import { pluginIdDeAcceso } from '$lib/core/plugins/access';

/**
 * Catálogo único de módulos que el administrador puede habilitar a un vendedor.
 *
 * La clave (`value`) debe coincidir con el campo `accesoRequerido` de
 * `navigation.ts`. Si se agrega un módulo al sidebar, también debe agregarse
 * aquí; de lo contrario nunca podrá asignarse a un vendedor.
 *
 * Las extensiones instaladas se agregan dinámicamente con la clave
 * `extension:<pluginId>` (ver `core/plugins/access.ts`).
 */
export interface ModuloAcceso {
	value: string;
	label: string;
}

/** Datos mínimos de una extensión para mostrar su nombre en los accesos. */
export interface ExtensionAcceso {
	id: string;
	nombre: string;
}

export const MODULOS_ACCESO: ModuloAcceso[] = [
	{ value: 'sales', label: 'Ventas' },
	{ value: 'cash', label: 'Caja' },
	{ value: 'dashboard', label: 'Dashboard' },
	{ value: 'vouchers', label: 'Comprobantes' },
	{ value: 'products', label: 'Productos' },
	{ value: 'reports', label: 'Reportes' },
	{ value: 'customers', label: 'Clientes' },
	{ value: 'vendors', label: 'Proveedores' },
	{ value: 'inventory', label: 'Inventario' },
	{ value: 'shop', label: 'Compras' },
	{ value: 'templates', label: 'Plantillas' }
];

/** Todas las claves de módulo, en el orden del catálogo. */
export const TODOS_LOS_MODULOS: string[] = MODULOS_ACCESO.map((modulo) => modulo.value);

/** Nombre visible de un módulo o extensión; si la clave es desconocida se muestra tal cual. */
export function etiquetaModulo(
	valor: string,
	extensiones: readonly ExtensionAcceso[] = []
): string {
	const pluginId = pluginIdDeAcceso(valor);
	if (pluginId) {
		const extension = extensiones.find(
			(item) => item.id.trim().toLowerCase() === pluginId.toLowerCase()
		);
		return `Extensión: ${extension?.nombre ?? pluginId}`;
	}

	return MODULOS_ACCESO.find((modulo) => modulo.value === valor)?.label ?? valor;
}

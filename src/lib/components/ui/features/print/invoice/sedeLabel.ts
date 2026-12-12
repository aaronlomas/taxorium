import { get } from 'svelte/store';
import { catalogoStore, type Sede } from '$lib/features/catalogos';

export const DEFAULT_SEDE_CODIGO = '0000';
export const DEFAULT_SEDE_LABEL = 'Oficina Principal';

/**
 * Texto de la sede que se muestra en el encabezado del comprobante.
 *
 * Prefiere la etiqueta del catálogo `sedes`; si el catálogo aún no está cargado,
 * usa la etiqueta conocida de la oficina principal y, para sedes personalizadas,
 * muestra únicamente el código.
 */
export function resolveSedeDisplay(codigo?: string | null, sedes?: readonly Sede[]): string {
	const codigoNormalizado = codigo?.trim() || DEFAULT_SEDE_CODIGO;
	const catalogo = sedes ?? get(catalogoStore).sedes;
	const sede = catalogo.find((item) => item.codigo === codigoNormalizado);

	if (sede) return `${sede.codigo} - ${sede.label}`;

	if (codigoNormalizado === DEFAULT_SEDE_CODIGO) {
		return `${DEFAULT_SEDE_CODIGO} - ${DEFAULT_SEDE_LABEL}`;
	}

	return codigoNormalizado;
}

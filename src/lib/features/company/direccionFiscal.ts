import type { TenantRow } from '$lib/database.types';

type DatosDireccionFiscal = Pick<
	TenantRow,
	'direccion' | 'departamento' | 'provincia' | 'distrito'
>;

function normalizar(valor: string | null | undefined): string {
	return valor?.trim().toLocaleLowerCase('es') ?? '';
}

/**
 * Arma la dirección fiscal completa exigida por SUNAT:
 * vía, distrito, provincia y departamento.
 * Ejemplo: "Av. Javier Prado #123, San Isidro, Lima - Lima".
 *
 * Si la vía ya contiene el nombre de alguno de los niveles geográficos,
 * no lo repite (evita direcciones como "Av. Lima 123, ... Lima - Lima").
 */
export function formatearDireccionFiscal(tenant: DatosDireccionFiscal | null | undefined): string {
	const via = tenant?.direccion?.trim();
	if (!via) return '';

	const viaNormalizada = normalizar(via);
	const yaIncluye = (valor: string) => valor.length > 0 && viaNormalizada.includes(valor);

	const distrito = tenant?.distrito?.trim() ?? '';
	const provincia = tenant?.provincia?.trim() ?? '';
	const departamento = tenant?.departamento?.trim() ?? '';

	const partes = [via];

	if (distrito && !yaIncluye(normalizar(distrito))) {
		partes.push(distrito);
	}

	if (
		provincia &&
		!yaIncluye(normalizar(provincia)) &&
		departamento &&
		!yaIncluye(normalizar(departamento))
	) {
		partes.push(`${provincia} - ${departamento}`);
		return partes.join(', ');
	}

	if (provincia && !yaIncluye(normalizar(provincia))) {
		partes.push(provincia);
	}

	if (departamento && !yaIncluye(normalizar(departamento))) {
		partes.push(departamento);
	}

	return partes.join(', ');
}

/**
 * Cliente genérico sembrado por Taxorium en cada base de datos.
 *
 * No es una persona real: el guion en tipo y número evita inventar un DNI falso.
 * Al generar el XML se traduce al catálogo 06 de SUNAT ('0' / '0') con el nombre
 * 'CLIENTES VARIOS', porque UBL 2.1 no admite esos tags vacíos.
 */
export const CLIENTES_VARIOS_TIPO_DOCUMENTO = '-';
export const CLIENTES_VARIOS_NUMERO_DOCUMENTO = '-';
export const CLIENTES_VARIOS_NOMBRE = 'CLIENTES VARIOS';

/** Identifica al cliente genérico por su número reservado, no por un ID mutable. */
export function esClienteVarios(cliente: { numero_documento: string }): boolean {
	return cliente.numero_documento.trim() === CLIENTES_VARIOS_NUMERO_DOCUMENTO;
}

/**
 * Indica si el cliente tiene un documento real que deba mostrarse en la boleta,
 * el ticket o cualquier impresión. El guion de "Clientes Varios", el código '0'
 * del catálogo 06 y los rellenos de ceros son marcadores de "sin documento",
 * no un DNI. Un cliente con DNI/RUC sí muestra su número.
 */
export function clienteTieneDocumento(
	tipo: string | null | undefined,
	numero: string | null | undefined
): boolean {
	const tipoNormalizado = (tipo ?? '').trim().toLowerCase();
	const numeroNormalizado = (numero ?? '').trim();

	if (!numeroNormalizado) return false;
	if (numeroNormalizado === CLIENTES_VARIOS_NUMERO_DOCUMENTO) return false;
	if (/^0+$/.test(numeroNormalizado)) return false;
	if (
		tipoNormalizado === CLIENTES_VARIOS_TIPO_DOCUMENTO ||
		tipoNormalizado === '0' ||
		tipoNormalizado === 'sin documento'
	) {
		return false;
	}

	return true;
}

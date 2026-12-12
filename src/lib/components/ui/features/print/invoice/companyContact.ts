/** Devuelve la línea de teléfonos del encabezado del comprobante. */
export function formatPhoneLine(telefono?: string | null, telefono2?: string | null): string {
	const numeros = [telefono, telefono2]
		.map((numero) => numero?.trim())
		.filter((numero): numero is string => Boolean(numero));

	return numeros.length > 0 ? `Telf: ${numeros.join(' - ')}` : '';
}

export interface DestinatarioBase {
	/** Usuario canónico de la base de datos (p. ej. `alex@gmail.com`). */
	usuario: string;
	/** Nombre visible para la interfaz. */
	etiqueta: string;
	/** Caja física asignada al usuario, si tiene una. */
	caja?: string | null;
}

export interface DestinatarioChat extends DestinatarioBase {
	/** Texto único que se escribe después de `@` para mencionar al usuario. */
	mencion: string;
}

export function parteLocalUsuario(usuario: string): string {
	const limpio = usuario.trim();
	const arroba = limpio.indexOf('@');
	if (arroba <= 0) return limpio;
	return limpio.slice(0, arroba);
}

/**
 * Construye destinatarios con una mención única y corta.
 *
 * - Si el usuario es un correo (`alex@gmail.com`), la mención es `alex`.
 * - Si dos usuarios comparten la parte local (`alex@gmail.com` y
 *   `alex@hotmail.com`), se usa el usuario completo como mención para evitar
 *   ambigüedad.
 * - Si se repite el nombre visible, se agrega la mención entre paréntesis
 *   para distinguirlos en la interfaz.
 */
export function construirDestinatarios(entradas: DestinatarioBase[]): DestinatarioChat[] {
	const conteoAlias = new Map<string, number>();
	for (const entrada of entradas) {
		const clave = parteLocalUsuario(entrada.usuario).toLowerCase();
		conteoAlias.set(clave, (conteoAlias.get(clave) ?? 0) + 1);
	}

	const usados = new Set<string>();
	const conMencion = entradas.map((entrada) => {
		const base = parteLocalUsuario(entrada.usuario);
		const aliasRepetido = (conteoAlias.get(base.toLowerCase()) ?? 0) > 1;
		const aliasReservado = base.toLowerCase() === 'todos' || base.toLowerCase() === 'all';
		let mencion = !base || aliasRepetido || aliasReservado ? entrada.usuario.trim() : base;
		if (usados.has(mencion.toLowerCase())) {
			mencion = entrada.usuario.trim();
		}
		usados.add(mencion.toLowerCase());
		return { ...entrada, mencion };
	});

	const conteoEtiquetas = new Map<string, number>();
	for (const entrada of conMencion) {
		const clave = entrada.etiqueta.trim().toLowerCase();
		conteoEtiquetas.set(clave, (conteoEtiquetas.get(clave) ?? 0) + 1);
	}

	return conMencion.map((entrada) => {
		const clave = entrada.etiqueta.trim().toLowerCase();
		const repetida = (conteoEtiquetas.get(clave) ?? 0) > 1;
		return {
			...entrada,
			etiqueta: repetida ? `${entrada.etiqueta} (@${entrada.mencion})` : entrada.etiqueta
		};
	});
}

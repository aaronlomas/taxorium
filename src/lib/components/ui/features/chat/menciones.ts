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

export type ResultadoMensajeChat =
	{ ok: true; destino: string; mensaje: string; esMencion: boolean } | { ok: false; error: string };

/**
 * Interpreta el texto del chat con menciones opcionales.
 *
 * - Si no hay mención, el mensaje va para todos y conserva el texto íntegro.
 * - Una mención `@usuario`, `@todos` o `@all` puede ir al inicio o dentro del
 *   texto; se extrae como destino y se quita del cuerpo del mensaje.
 */
export function interpretarMensajeChat(
	texto: string,
	destinatarios: DestinatarioChat[]
): ResultadoMensajeChat {
	const limpio = texto.trim();
	if (!limpio) {
		return { ok: false, error: 'Escribe un mensaje antes de enviar.' };
	}

	const limpiarToken = (token: string): string => token.replace(/[.,;:!?)\]]+$/, '');

	const resolverDestino = (token: string): string | null => {
		const minusculas = token.toLowerCase();
		if (minusculas === 'todos' || minusculas === 'all') return 'todos';
		const destinatario = destinatarios.find(
			(candidato) =>
				candidato.usuario.toLowerCase() === minusculas ||
				candidato.mencion.toLowerCase() === minusculas
		);
		return destinatario?.usuario ?? null;
	};

	const inicial = /^@(\S+)(?:\s+([\s\S]*))?$/.exec(limpio);
	if (inicial) {
		const token = limpiarToken(inicial[1]);
		const mensaje = (inicial[2] ?? '').trim();
		if (!mensaje) {
			return { ok: false, error: 'Escribe el mensaje después de la mención.' };
		}
		// Si aún no se cargó la lista de vendedores, el backend valida y
		// canonicaliza el usuario desconocido.
		return { ok: true, destino: resolverDestino(token) ?? token, mensaje, esMencion: true };
	}

	for (const coincidencia of limpio.matchAll(/(^|\s)@(\S+)/g)) {
		const token = limpiarToken(coincidencia[2] ?? '');
		if (!token) continue;
		const destino = resolverDestino(token);
		if (!destino) continue;

		const inicio = coincidencia.index ?? 0;
		const prefijo = coincidencia[1]?.length ?? 0;
		const fin = inicio + prefijo + 1 + token.length;
		const antes = limpio.slice(0, inicio).trimEnd();
		const despues = limpio.slice(fin).trimStart();
		const pegar = (a: string, b: string): string => {
			if (!a) return b;
			if (!b) return a;
			// Si el mensaje continúa con puntuación, no se agrega espacio antes.
			return /^[,.;:!?]/.test(b) ? `${a}${b}` : `${a} ${b}`;
		};
		const mensaje = pegar(antes, despues);
		if (!mensaje) {
			return { ok: false, error: 'Escribe el mensaje después de la mención.' };
		}
		return { ok: true, destino, mensaje, esMencion: true };
	}

	return { ok: true, destino: 'todos', mensaje: limpio, esMencion: false };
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

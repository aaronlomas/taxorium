import { get, writable } from 'svelte/store';

const SESSION_KEY = 'taxorium_seller_session';

function leerToken(): string | null {
	if (typeof localStorage === 'undefined') return null;
	try {
		const token = localStorage.getItem(SESSION_KEY);
		return token?.trim() ? token : null;
	} catch {
		return null;
	}
}

/** Token de sesión del vendedor en una caja. Solo se usa en peticiones HTTP. */
export const sessionToken = writable<string | null>(leerToken());

export function setSessionToken(token: string | null): void {
	const limpio = token?.trim() || null;
	sessionToken.set(limpio);
	if (typeof localStorage === 'undefined') return;
	try {
		if (limpio) {
			localStorage.setItem(SESSION_KEY, limpio);
		} else {
			localStorage.removeItem(SESSION_KEY);
		}
	} catch {
		// Sin localStorage la sesión sigue viva en memoria.
	}
}

export function getSessionToken(): string | null {
	return leerToken() ?? get(sessionToken);
}

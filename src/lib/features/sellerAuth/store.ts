import { get, writable } from 'svelte/store';
import { sellerClient, type LoginSellerPayload, type Seller } from '$lib/features/sellers';
import { setSessionToken } from '$lib/core/http';

function createSellerAuth() {
	const isBrowser = typeof window !== 'undefined';
	let initialSeller: Seller | null = null;
	if (isBrowser) {
		try {
			const storedSeller = localStorage.getItem('activeSeller');
			initialSeller = storedSeller ? JSON.parse(storedSeller) : null;
		} catch {
			localStorage.removeItem('activeSeller');
		}
	}

	const { subscribe, set } = writable<Seller | null>(initialSeller);

	function guardar(seller: Seller | null) {
		set(seller);
		if (!isBrowser) return;
		if (seller) {
			localStorage.setItem('activeSeller', JSON.stringify(seller));
		} else {
			localStorage.removeItem('activeSeller');
		}
	}

	return {
		subscribe,
		login: async (payload: LoginSellerPayload) => {
			try {
				const respuesta = await sellerClient.loginSeller(payload);
				setSessionToken(respuesta.session_token);
				guardar(respuesta.seller);
				return respuesta.seller;
			} catch (e) {
				console.error('Login failed:', e);
				throw e;
			}
		},
		logout: () => {
			setSessionToken(null);
			guardar(null);
		},
		/**
		 * Vuelve a leer el vendedor desde el servidor para aplicar cambios hechos
		 * por el administrador (módulos, caja asignada) sin exigir un nuevo
		 * inicio de sesión. Si el vendedor ya no existe, fue desactivado o la
		 * sesión expiró, se cierra la sesión.
		 */
		refresh: async (): Promise<Seller | null> => {
			const actual = get({ subscribe });
			if (!actual) return null;
			try {
				const encontrado = await sellerClient.getMe();
				guardar(encontrado);
				return encontrado;
			} catch (e) {
				const mensaje = e instanceof Error ? e.message : String(e);
				if (mensaje.includes('sesión del vendedor')) {
					setSessionToken(null);
					guardar(null);
					return null;
				}
				// Sin conexión se conserva la sesión actual; la caja sigue operando
				// con los datos que ya tenía.
				console.warn('No se pudo actualizar la sesión del vendedor:', e);
				return actual;
			}
		}
	};
}

export const sellerAuth = createSellerAuth();

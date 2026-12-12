import { get, writable } from 'svelte/store';
import { sellerClient, type LoginSellerPayload, type Seller } from '$lib/features/sellers';

function createSellerAuth() {
	const isBrowser = typeof window !== 'undefined';
	const storedSeller = isBrowser ? localStorage.getItem('activeSeller') : null;
	const initialSeller = storedSeller ? JSON.parse(storedSeller) : null;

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
				const seller = await sellerClient.loginSeller(payload);
				guardar(seller);
				return seller;
			} catch (e) {
				console.error('Login failed:', e);
				throw e;
			}
		},
		logout: () => {
			guardar(null);
		},
		/**
		 * Vuelve a leer el vendedor desde el servidor para aplicar cambios hechos
		 * por el administrador (módulos, caja asignada) sin exigir un nuevo
		 * inicio de sesión. Si el vendedor ya no existe o fue desactivado, se
		 * cierra la sesión.
		 */
		refresh: async (): Promise<Seller | null> => {
			const actual = get({ subscribe });
			if (!actual) return null;
			try {
				const sellers = await sellerClient.getSellers();
				const encontrado = sellers.find((seller) => seller.id === actual.id);
				if (!encontrado) {
					guardar(null);
					return null;
				}
				guardar(encontrado);
				return encontrado;
			} catch (e) {
				// Sin conexión se conserva la sesión actual; la caja sigue operando
				// con los datos que ya tenía.
				console.warn('No se pudo actualizar la sesión del vendedor:', e);
				return actual;
			}
		}
	};
}

export const sellerAuth = createSellerAuth();

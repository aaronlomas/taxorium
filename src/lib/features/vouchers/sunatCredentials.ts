import { invoke } from '@tauri-apps/api/core';

export interface SunatCredencialesInput {
	ruc: string;
	usuario_sol: string;
	clave_sol: string;
}

/**
 * Guarda las credenciales SOL en el llavero del sistema operativo mediante el
 * backend. Las operaciones SUNAT posteriores ya no reciben estos secretos desde
 * el WebView.
 */
export async function guardarCredencialesSunat(
	credenciales: SunatCredencialesInput
): Promise<void> {
	await invoke('guardar_credenciales_sunat', {
		payload: {
			ruc: credenciales.ruc.trim(),
			usuario_sol: credenciales.usuario_sol.trim(),
			clave_sol: credenciales.clave_sol.trim()
		}
	});
}

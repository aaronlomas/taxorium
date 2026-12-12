import { invoke } from '@tauri-apps/api/core';

/**
 * Genera una copia de seguridad local (.bk-tx) cifrada con el SDK `criptor`
 * y vinculada a la cuenta autenticada del propietario.
 */
export async function exportarCopiaSeguridad(
	ownerId: string,
	ownerEmail?: string | null
): Promise<string> {
	return invoke<string>('exportar_copia_seguridad', {
		ownerId,
		ownerEmail: ownerEmail ?? null
	});
}

/**
 * Importa una copia de seguridad local (.bk-tx) validando que pertenezca a la
 * cuenta autenticada del propietario, descifra la base de datos y la restaura.
 */
export async function importarCopiaSeguridad(ownerId: string): Promise<string> {
	return invoke<string>('importar_copia_seguridad', { ownerId });
}

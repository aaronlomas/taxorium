import { invoke } from '@tauri-apps/api/core';

/**
 * Genera una copia de seguridad local (.bk-tx) cifrada con el SDK `criptor`,
 * vinculada a la cuenta autenticada y protegida con una frase definida por el
 * propietario. Sin esa frase el archivo no se puede descifrar.
 */
export async function exportarCopiaSeguridad(
	ownerId: string,
	ownerEmail: string | null,
	passphrase: string
): Promise<string> {
	return invoke<string>('exportar_copia_seguridad', {
		ownerId,
		ownerEmail,
		passphrase
	});
}

/**
 * Importa una copia de seguridad local (.bk-tx) validando que pertenezca a la
 * cuenta autenticada y usando la misma frase definida al exportarla.
 */
export async function importarCopiaSeguridad(
	ownerId: string,
	passphrase: string
): Promise<string> {
	return invoke<string>('importar_copia_seguridad', { ownerId, passphrase });
}

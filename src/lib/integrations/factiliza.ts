import { invoke } from '@tauri-apps/api/core';
import { ApiClient } from '$lib/core/http';

export type FactilizaDocType = 'dni' | 'ruc' | 'cee';

export interface FactilizaLookupResult {
	nombre: string;
	nombre_comercial?: string;
	direccion?: string;
	departamento?: string;
	provincia?: string;
	distrito?: string;
}

/**
 * Cliente de consultas de documentos.
 *
 * En el servidor se ejecuta por IPC; en una caja, por HTTP contra el servidor.
 * El token de Factiliza permanece en el nodo servidor y nunca viaja al
 * frontend ni a las cajas.
 */
class FactilizaClient extends ApiClient {
	async lookup(tipo: FactilizaDocType, numero: string): Promise<FactilizaLookupResult> {
		const limpio = numero.trim();
		return this.request<FactilizaLookupResult>(
			`api/factiliza/${tipo}/${encodeURIComponent(limpio)}`,
			'lookup_documento',
			{},
			undefined,
			{ tipo, numero: limpio }
		);
	}
}

export const factilizaClient = new FactilizaClient();

/** Indica si el servidor ya tiene configurado el token de Factiliza. */
export function factilizaTokenConfigurado(): Promise<boolean> {
	return invoke<boolean>('factiliza_token_configurado');
}

/**
 * Guarda el token de Factiliza en el servidor.
 * Solo debe llamarse desde el nodo servidor; un valor vacío lo elimina.
 */
export function guardarFactilizaToken(token: string): Promise<void> {
	return invoke<void>('guardar_factiliza_token', { token });
}

function normalizeTipoDocumento(tipoDocumento: string): string {
	const t = tipoDocumento.trim().toUpperCase();
	if (t === '1') return 'DNI';
	if (t === '6') return 'RUC';
	if (t === '4') return 'CE';
	return t;
}

export function factilizaTypeForDocument(tipoDocumento: string): FactilizaDocType | null {
	switch (normalizeTipoDocumento(tipoDocumento)) {
		case 'DNI':
			return 'dni';
		case 'RUC':
			return 'ruc';
		case 'CE':
			return 'cee';
		default:
			return null;
	}
}

export function validateDocumentNumber(tipoDocumento: string, numero: string): string | null {
	const n = numero.trim();
	if (!n) return 'Ingresa el número de documento.';

	const tipo = normalizeTipoDocumento(tipoDocumento);
	if (tipo === 'DNI' && !/^\d{8}$/.test(n)) {
		return 'El DNI debe tener 8 dígitos.';
	}
	if (tipo === 'RUC' && !/^\d{11}$/.test(n)) {
		return 'El RUC debe tener 11 dígitos.';
	}
	if (tipo === 'CE' && n.length < 8) {
		return 'El carnet de extranjería no es válido.';
	}
	return null;
}

export async function lookupDocument(
	tipoDocumento: string,
	numero: string
): Promise<FactilizaLookupResult> {
	const type = factilizaTypeForDocument(tipoDocumento);
	if (!type) {
		throw new Error('Tipo de documento no soportado para consulta Factiliza.');
	}

	const validationError = validateDocumentNumber(tipoDocumento, numero);
	if (validationError) {
		throw new Error(validationError);
	}

	return factilizaClient.lookup(type, numero);
}

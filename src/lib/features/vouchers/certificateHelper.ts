import { readFile } from '@tauri-apps/plugin-fs';
import { get } from 'svelte/store';
import { configLocalClient } from '$lib/integrations/tauri/deviceConfig';
import { tenantStore } from '$lib/features/tenant';

export interface CompanyCertificateData {
	certPath: string;
	p12Password: string;
	readP12Bytes: () => Promise<number[]>;
}

/**
 * Obtiene la ruta y contraseña del certificado digital PKCS#12 (.p12)
 * configurado para la empresa activa desde SQLite local o tenantStore.
 */
export async function getCompanyCertificate(): Promise<CompanyCertificateData> {
	let certPath = '';
	let p12Password = '';

	try {
		const cfg = await configLocalClient.getAll();
		certPath = cfg.certificado_path ?? '';
		p12Password = cfg.clave_cert ?? localStorage.getItem('taxorium_cert_pwd') ?? '';
	} catch {
		p12Password = localStorage.getItem('taxorium_cert_pwd') ?? '';
	}

	if (!certPath) {
		const tenant = get(tenantStore).tenant;
		certPath = tenant?.certificado_path ?? '';
	}

	return {
		certPath,
		p12Password,
		async readP12Bytes(): Promise<number[]> {
			if (!certPath) {
				throw new Error('La empresa no tiene un certificado digital (.p12) configurado.');
			}
			const bytes = await readFile(certPath);
			return Array.from(bytes);
		}
	};
}


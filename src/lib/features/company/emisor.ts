import { get, writable } from 'svelte/store';
import { invoke } from '@tauri-apps/api/core';
import { ApiClient } from '$lib/core/http';
import type { TenantRow } from '$lib/database.types';
import { tenantStore } from '$lib/features/tenant';
import type { EmpresaEmisor } from './types';

/** Copia local de la empresa para que la caja imprima sin internet. */
const CACHE_KEY = 'taxorium_empresa';

class EmpresaClient extends ApiClient {
	/** Lee la identidad del emisor configurada en el servidor. */
	getCompany(): Promise<EmpresaEmisor | null> {
		return this.request<EmpresaEmisor | null>('api/company', 'get_empresa_local');
	}
}

export const empresaClient = new EmpresaClient();

/** Convierte el tenant de Supabase en la identidad pública que viaja a la caja. */
export function mapearTenant(tenant: TenantRow | null | undefined): EmpresaEmisor | null {
	if (!tenant?.ruc) return null;

	return {
		ruc: tenant.ruc,
		razon_social: tenant.razon_social ?? '',
		nombre_comercial: tenant.nombre_comercial,
		ubigeo: tenant.ubigeo,
		direccion: tenant.direccion,
		departamento: tenant.departamento,
		provincia: tenant.provincia,
		distrito: tenant.distrito,
		telefono: tenant.telefono,
		telefono2: tenant.telefono2,
		email: tenant.email,
		logo_url: tenant.logo_url
	};
}

function leerCache(): EmpresaEmisor | null {
	if (typeof localStorage === 'undefined') return null;
	try {
		const raw = localStorage.getItem(CACHE_KEY);
		if (!raw) return null;
		const parseado = JSON.parse(raw) as EmpresaEmisor;
		return parseado?.ruc ? parseado : null;
	} catch {
		return null;
	}
}

function guardarCache(empresa: EmpresaEmisor | null) {
	if (typeof localStorage === 'undefined') return;
	if (empresa) {
		localStorage.setItem(CACHE_KEY, JSON.stringify(empresa));
	} else {
		localStorage.removeItem(CACHE_KEY);
	}
}

function createEmpresaStore() {
	const { subscribe, set } = writable<EmpresaEmisor | null>(leerCache());

	return {
		subscribe,
		set(empresa: EmpresaEmisor | null) {
			guardarCache(empresa);
			set(empresa);
		}
	};
}

/** Identidad del emisor disponible en memoria (servidor o caja). */
export const empresaStore = createEmpresaStore();

/**
 * Identidad actual: la copia persistida (caja) o, en el servidor, el tenant.
 * Evita que el resto de la app tenga que saber en qué nodo está corriendo.
 */
export function empresaActual(): EmpresaEmisor | null {
	return mapearTenant(get(tenantStore).tenant) ?? get(empresaStore);
}

/**
 * Guarda la identidad del emisor en el equipo servidor.
 *
 * Se llama cuando el tenant se carga o cambia. El servidor la sirve después
 * por `/api/company` y la usa como respaldo si Supabase no está disponible.
 */
export async function sincronizarEmpresa(tenant: TenantRow | null): Promise<void> {
	const empresa = mapearTenant(tenant);
	if (!empresa) return;

	empresaStore.set(empresa);
	try {
		await invoke<void>('guardar_empresa_local', { empresa });
	} catch {
		// Si el backend aún no está disponible, la copia en memoria/localStorage
		// sigue permitiendo operar en este equipo.
	}
}

/**
 * En una caja: obtiene la empresa desde el servidor y la cachea.
 * Si no hay red, devuelve la última copia conocida.
 */
export async function cargarEmpresaRemota(): Promise<EmpresaEmisor | null> {
	try {
		const empresa = await empresaClient.getCompany();
		if (empresa?.ruc) {
			empresaStore.set(empresa);
			tenantStore.hydrateLocalEmpresa(empresa);
			return empresa;
		}
	} catch {
		// Servidor caído o sin código de acceso: usar la copia local.
	}

	const cache = get(empresaStore);
	if (cache?.ruc) tenantStore.hydrateLocalEmpresa(cache);
	return cache;
}

import { writable, derived } from 'svelte/store';
import { supabase } from '$lib/integrations/supabase/client';
import type { Database } from '$lib/database.types';
import { companyLogoActions } from '$lib/features/companyLogo';

type Tenant = Database['public']['Tables']['tenants']['Row'];

interface TenantState {
	tenant: Tenant | null;
	loading: boolean;
	error: string | null;
}

/**
 * Datos de empresa capturados en el registro que aún no pudieron guardarse
 * porque Supabase exige confirmar el correo antes de abrir sesión.
 * Se reintenta el alta automáticamente en el primer inicio de sesión.
 */
interface PendingTenant {
	user_id: string;
	data: Partial<Tenant>;
}

const PENDING_KEY = 'taxorium_pending_tenant';

/**
 * Los datos pendientes se guardan en localStorage hasta confirmar el correo.
 * Nunca deben incluir contraseñas o secretos SOL/certificado.
 */
function sinSecretosPendiente(data: Partial<Tenant>): Partial<Tenant> {
	const limpio = { ...data };
	delete limpio.clave_sol;
	delete limpio.clave_cert;
	return limpio;
}

function leerPendiente(userId: string): Partial<Tenant> | null {
	try {
		const raw = localStorage.getItem(PENDING_KEY);
		if (!raw) return null;

		const pending = JSON.parse(raw) as PendingTenant;
		if (!pending.user_id || pending.user_id !== userId) return null;

		return sinSecretosPendiente(pending.data);
	} catch {
		return null;
	}
}

/** Limpia secretos que versiones anteriores guardaron en el pendiente local. */
export function limpiarSecretosPendiente(): void {
	if (typeof localStorage === 'undefined') return;
	try {
		const raw = localStorage.getItem(PENDING_KEY);
		if (!raw) return;
		const pending = JSON.parse(raw) as PendingTenant;
		if (!pending?.user_id || !pending.data) return;
		localStorage.setItem(
			PENDING_KEY,
			JSON.stringify({ user_id: pending.user_id, data: sinSecretosPendiente(pending.data) })
		);
	} catch {
		// Si el JSON está corrupto, load() lo ignorará y el usuario completará sus datos.
	}
}

function createTenantStore() {
	const { subscribe, set, update } = writable<TenantState>({
		tenant: null,
		loading: false,
		error: null
	});

	return {
		subscribe,

		/**
		 * Carga el tenant del usuario. Si todavía no tiene empresa pero dejó sus
		 * datos durante el registro, los crea en este primer inicio de sesión.
		 */
		async load(userId?: string) {
			update((s) => ({ ...s, loading: true, error: null }));
			const { data: tenant, error } = await (supabase.from('tenants') as any)
				.select('*')
				.eq('activo', true)
				.maybeSingle();

			if (error) {
				update((s) => ({ ...s, loading: false, error: error.message }));
				return null;
			}

			let data = tenant;

			if (!data && userId) {
				const pending = leerPendiente(userId);
				if (pending) {
					const { data: created, error: insertError } = await (supabase.from('tenants') as any)
						.insert({ ...pending, user_id: userId, activo: true })
						.select()
						.single();

					if (!insertError && created) {
						data = created;
						localStorage.removeItem(PENDING_KEY);
					}
				}
			}

			update((s) => ({ ...s, tenant: data, loading: false }));
			companyLogoActions.hydrateFromTenant(data?.logo_url);
			return data;
		},

		/**
		 * En una caja no hay sesión Supabase: se adopta la copia local del emisor
		 * que llega del servidor para que los módulos que leen `tenantStore`
		 * (como las extensiones) tengan RUC y datos fiscales.
		 */
		hydrateLocalEmpresa(empresa: {
			ruc: string;
			razon_social: string;
			nombre_comercial?: string | null;
			ubigeo?: string | null;
			direccion?: string | null;
			departamento?: string | null;
			provincia?: string | null;
			distrito?: string | null;
			telefono?: string | null;
			telefono2?: string | null;
			email?: string | null;
			logo_url?: string | null;
		}) {
			if (!empresa?.ruc) return;
			update((s) => {
				if (s.tenant) return s;
				return {
					...s,
					tenant: { ...empresa } as unknown as Tenant
				};
			});
			companyLogoActions.hydrateFromTenant(empresa.logo_url);
		},

		/** Guarda los datos de empresa para crearlos cuando el usuario confirme su correo. */
		savePending(userId: string, data: Partial<Tenant>) {
			try {
				const pending: PendingTenant = {
					user_id: userId,
					data: sinSecretosPendiente(data)
				};
				localStorage.setItem(PENDING_KEY, JSON.stringify(pending));
			} catch {
				// Sin localStorage no se puede diferir el alta; el usuario podrá
				// completar los datos desde Mi Cuenta → Editar Información.
			}
		},

		async create(userId: string, data: Partial<Tenant>) {
			update((s) => ({ ...s, loading: true, error: null }));
			const { data: created, error } = await (supabase.from('tenants') as any)
				.insert(data)
				.select()
				.single();

			if (error) {
				update((s) => ({ ...s, loading: false, error: error.message }));
				throw error;
			}
			update((s) => ({ ...s, tenant: created, loading: false }));
			companyLogoActions.hydrateFromTenant(created?.logo_url);
			return created;
		},

		async markConfigured(tenantId: string) {
			const { error } = await (supabase.from('tenants') as any)
				.update({ configurado: true })
				.eq('id', tenantId);
			if (error) throw error;
			update((s) => ({
				...s,
				tenant: s.tenant ? { ...s.tenant, configurado: true } : null
			}));
		},

		async updateTenant(tenantId: string, data: Partial<Tenant>) {
			update((s) => ({ ...s, loading: true, error: null }));
			const { data: updated, error } = await (supabase.from('tenants') as any)
				.update(data)
				.eq('id', tenantId)
				.select()
				.single();

			if (error) {
				update((s) => ({ ...s, loading: false, error: error.message }));
				throw error;
			}
			update((s) => ({ ...s, tenant: updated, loading: false }));
			companyLogoActions.hydrateFromTenant(updated?.logo_url);
			return updated;
		},

		clear() {
			set({ tenant: null, loading: false, error: null });
		}
	};
}

export const tenantStore = createTenantStore();

export const currentTenant = derived(tenantStore, ($t) => $t.tenant);
export const isConfigured = derived(tenantStore, ($t) => $t.tenant?.configurado ?? false);
export const tenantLoading = derived(tenantStore, ($t) => $t.loading);

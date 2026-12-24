import { get, writable, derived } from 'svelte/store';
import { invoke } from '@tauri-apps/api/core';
import { supabase } from '$lib/integrations/supabase/client';
import { notificationsStore } from '$lib/features/notifications';
import { configLocalClient } from '$lib/integrations/tauri/deviceConfig';
import type { RealtimeChannel } from '@supabase/supabase-js';

const SUPABASE_URL = import.meta.env.VITE_SUPABASE_URL as string;
const LEASE_KEY = 'taxorium_lease';
/**
 * Copia del lease en `device_config.json` (vía Tauri). El `localStorage` del
 * WebView depende del origen (`localhost:1420`, `localhost:1421`, app
 * empaquetada...), así que cambiar de puerto o entre dev/build perdía la
 * licencia. Esta copia vive en los datos de la app y es compartida por todos
 * los orígenes del equipo.
 */
const DEVICE_LEASE_KEY = 'license_lease';

// Constantes de temporización optimizadas para rendimiento y seguridad:
// 1. Renovación normal de lease en segundo plano cada 4 horas (solo 6 peticiones al día por equipo)
const RENEWAL_INTERVAL_MS = 4 * 60 * 60 * 1000;
// 2. Si faltan menos de 24 horas de gracia offline, reintentar cada 30 minutos
const URGENT_THRESHOLD_MS = 24 * 60 * 60 * 1000;
const URGENT_RENEWAL_INTERVAL_MS = 30 * 60 * 1000;
// 3. Cooldown para eventos oportunistas (focus / online): no reintentar antes de 1 hora
const MIN_OPPORTUNISTIC_INTERVAL_MS = 60 * 60 * 1000;
// 4. Verificación local en memoria cada 60 segundos (0 llamadas de red, 0.0001 ms CPU)
const LOCAL_TICK_INTERVAL_MS = 60 * 1000;

interface LeasePayload {
	license_id: string;
	tenant_id: string;
	device_id: string;
	expires_at: string;
	issued_at: string;
	/**
	 * Vencimiento real de la licencia (columna licenses.expiry_at).
	 * `null` = licencia sin vencimiento.
	 * `undefined` = lease emitido antes de que existiera este campo.
	 */
	license_expiry_at?: string | null;
}

interface LicenseState {
	valid: boolean;
	initialized: boolean;
	/** Vencimiento del lease local (gracia offline, normalmente 7 días). */
	expiresAt: Date | null;
	/** Vencimiento real de la licencia. `undefined` = todavía no se conoce. */
	licenseExpiresAt: Date | null | undefined;
	tenantId: string | null;
	leaseToken: string | null;
	activating: boolean;
	error: string | null;
}

function fechaOpcional(valor: string | null | undefined): Date | null | undefined {
	if (valor === null) return null;
	if (valor === undefined) return undefined;
	const fecha = new Date(valor);
	return Number.isNaN(fecha.getTime()) ? undefined : fecha;
}

function createLicenseStore() {
	const state = writable<LicenseState>({
		valid: false,
		initialized: false,
		expiresAt: null,
		licenseExpiresAt: undefined,
		tenantId: null,
		leaseToken: null,
		activating: false,
		error: null
	});
	const { subscribe, set, update } = state;

	let checkTimer: ReturnType<typeof setInterval> | null = null;
	let lastRenewalAttempt = 0;
	let isRenewing = false;
	let listenersAttached = false;
	let realtimeChannel: RealtimeChannel | null = null;
	let estadoAviso: 'cortada' | 'reactivada' | null = null;
	let leaseActual: { token: string; payload: LeasePayload } | null = null;

	/**
	 * Corta la licencia localmente y notifica una sola vez aunque el mismo
	 * corte llegue por realtime y por la renovación HTTP.
	 */
	function cortarLicencia(mensaje: string, detalleError?: string | null) {
		borrarLeaseLocal();
		update((s) => ({
			...s,
			valid: false,
			leaseToken: null,
			error: detalleError ?? mensaje
		}));

		if (estadoAviso === 'cortada') return;
		estadoAviso = 'cortada';
		notificationsStore.add({
			title: 'Licencia del Sistema',
			message: mensaje,
			type: 'error',
			source: 'Licencia'
		});
	}

	function suscribirRealtime(licenseId: string) {
		if (!licenseId) return;
		if (realtimeChannel) {
			realtimeChannel.unsubscribe();
			realtimeChannel = null;
		}

		try {
			const topic = `license:${licenseId}`;
			realtimeChannel = supabase
				.channel(topic)
				.on('broadcast', { event: 'license_status' }, async (msg) => {
					const data = msg.payload as {
						license_id: string;
						activa: boolean;
						revocada: boolean;
						reason: string | null;
						expiry_at: string | null;
						device_id: string | null;
					};

					const actual = get(state);

					// 1. Corte inmediato si fue suspendida (activa=false) o revocada (revocada=true)
					if (data.activa === false || data.revocada === true) {
						const accion = data.revocada ? 'revocada' : 'suspendida';
						const mensaje = `Su cuenta está ${accion} estimado cliente, no dude en contactarnos para mas novedades!`;
						cortarLicencia(mensaje, data.reason);
						return;
					}

					const nuevaFecha = 'expiry_at' in data ? fechaOpcional(data.expiry_at) : undefined;
					const fechaAnterior = actual.licenseExpiresAt?.getTime() ?? null;
					const fechaNueva = nuevaFecha?.getTime() ?? null;
					const fechaCambio =
						'expiry_at' in data && nuevaFecha !== undefined && fechaAnterior !== fechaNueva;

					// 2. Si se extendió la vigencia o se modificó expiry_at
					if ('expiry_at' in data) {
						update((s) => ({
							...s,
							licenseExpiresAt: nuevaFecha === undefined ? s.licenseExpiresAt : nuevaFecha
						}));
						verificarExpiracionLocal();
					}

					// 3. Reactivación (activa=true y revocada=false). Si el evento trae
					// también expiry_at, se avisa solo una vez como reactivación.
					const reactivada = data.activa === true && data.revocada === false && !actual.valid;

					if (reactivada) {
						const lease = leerLeaseEnMemoria();
						if (lease) {
							await ejecutarRenovacion(lease.token);
						}

						if (estadoAviso !== 'reactivada' && (estadoAviso === 'cortada' || !actual.valid)) {
							estadoAviso = 'reactivada';
							notificationsStore.add({
								title: 'Licencia Reactivada',
								message:
									'Su cuenta está reactivada estimado cliente, no dude en contactarnos para mas novedades!',
								type: 'success',
								source: 'Licencia'
							});
						}
					} else if (fechaCambio) {
						notificationsStore.add({
							title: 'Licencia Extendida',
							message: 'La vigencia de su cuenta ha sido actualizada con éxito.',
							type: 'info',
							source: 'Licencia'
						});
					}
				})
				.subscribe();
		} catch (err) {
			console.warn('[LicenseStore] No se pudo inicializar canal Realtime:', err);
		}
	}

	function desuscribirRealtime() {
		if (realtimeChannel) {
			realtimeChannel.unsubscribe();
			realtimeChannel = null;
		}
	}

	function leerLeaseEnMemoria(): { token: string; payload: LeasePayload } | null {
		return leaseActual;
	}

	function leerLeaseNavegador(): string | null {
		try {
			const raw = localStorage.getItem(LEASE_KEY)?.trim();
			return raw || null;
		} catch {
			return null;
		}
	}

	function guardarLeaseNavegador(token: string | null) {
		try {
			if (token) localStorage.setItem(LEASE_KEY, token);
			else localStorage.removeItem(LEASE_KEY);
		} catch {
			// Sin localStorage el lease sigue en device_config.
		}
	}

	async function leerLeaseDispositivo(): Promise<string | null> {
		try {
			const config = await configLocalClient.getAll();
			const raw = config[DEVICE_LEASE_KEY]?.trim();
			return raw || null;
		} catch {
			return null;
		}
	}

	async function guardarLeaseDispositivo(token: string | null) {
		try {
			await configLocalClient.set(DEVICE_LEASE_KEY, token ?? '');
		} catch {
			// Sin backend disponible se conserva la copia en localStorage.
		}
	}

	/**
	 * Lee el lease desde `device_config` y/o localStorage y verifica su firma
	 * RSA en Rust antes de confiar en su contenido. Un token manipulado o sin
	 * firma se descarta. Si ambos orígenes tienen copias, se conserva la más
	 * reciente y se sincronizan.
	 */
	async function leerLeaseLocal(): Promise<{ token: string; payload: LeasePayload } | null> {
		const enNavegador = leerLeaseNavegador();
		const enDispositivo = await leerLeaseDispositivo();
		const candidatos = Array.from(
			new Set([enNavegador, enDispositivo].filter((valor): valor is string => Boolean(valor)))
		);

		let mejor: { token: string; payload: LeasePayload } | null = null;
		for (const raw of candidatos) {
			try {
				const payload = await invoke<LeasePayload>('verificar_lease_licencia', { token: raw });
				if (
					!mejor ||
					Date.parse(payload.issued_at || '') >= Date.parse(mejor.payload.issued_at || '')
				) {
					mejor = { token: raw, payload };
				}
			} catch {
				// Token inválido o de otro dispositivo: se ignora.
			}
		}

		if (mejor) {
			if (mejor.token !== enDispositivo) await guardarLeaseDispositivo(mejor.token);
			if (mejor.token !== enNavegador) guardarLeaseNavegador(mejor.token);
			return mejor;
		}

		if (enNavegador || enDispositivo) {
			guardarLeaseNavegador(null);
			await guardarLeaseDispositivo(null);
		}
		return null;
	}

	async function guardarLeaseLocal(token: string, payload: LeasePayload) {
		guardarLeaseNavegador(token);
		leaseActual = { token, payload };
		await guardarLeaseDispositivo(token);
	}

	function borrarLeaseLocal() {
		guardarLeaseNavegador(null);
		leaseActual = null;
		void guardarLeaseDispositivo(null);
	}

	/**
	 * Verifica en memoria (0 coste de red) si el lease o la licencia comercial expiró.
	 * Retorna false si expiró o no existe lease.
	 */
	function verificarExpiracionLocal(): boolean {
		const lease = leerLeaseEnMemoria();
		if (!lease) {
			update((s) => (s.valid ? { ...s, valid: false, error: 'No hay licencia registrada.' } : s));
			return false;
		}

		const now = Date.now();
		const leaseExpires = new Date(lease.payload.expires_at).getTime();
		const licenseExpires = lease.payload.license_expiry_at
			? new Date(lease.payload.license_expiry_at).getTime()
			: null;

		// 1. Verificación de expiración de licencia comercial
		if (licenseExpires && licenseExpires <= now) {
			update((s) =>
				s.valid
					? { ...s, valid: false, error: 'La licencia ha vencido. Renueva tu suscripción.' }
					: s
			);
			return false;
		}

		// 2. Verificación de expiración del lease local (gracia offline)
		if (leaseExpires <= now) {
			update((s) =>
				s.valid
					? {
							...s,
							valid: false,
							error: 'Se agotó la gracia offline. Conecta a internet para renovar.'
						}
					: s
			);
			return false;
		}

		return true;
	}

	async function ejecutarRenovacion(token: string) {
		if (isRenewing) return;
		isRenewing = true;
		lastRenewalAttempt = Date.now();

		let deviceId: string;
		try {
			deviceId = await invoke<string>('get_device_id');
		} catch {
			isRenewing = false;
			return;
		}

		try {
			const res = await fetch(`${SUPABASE_URL}/functions/v1/renew-lease`, {
				method: 'POST',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify({ lease_token: token, device_id: deviceId })
			});

			if (!res.ok) {
				const json = await res.json().catch(() => ({}));
				// Si fue revocada, suspendida (activa=false) o desvinculada (403 o 404):
				// corte inmediato en tiempo real
				if (res.status === 403 || res.status === 404) {
					const accion = json.error?.toLowerCase().includes('revocada') ? 'revocada' : 'suspendida';
					const mensaje = `Su cuenta está ${accion} estimado cliente, no dude en contactarnos para mas novedades!`;
					cortarLicencia(mensaje, json.error ?? mensaje);
				}
				isRenewing = false;
				return;
			}

			const json = await res.json();
			let payload: LeasePayload;
			try {
				payload = await invoke<LeasePayload>('verificar_lease_licencia', {
					token: json.lease_token
				});
			} catch {
				console.warn('[LicenseStore] El servidor devolvió un lease con firma inválida.');
				isRenewing = false;
				verificarExpiracionLocal();
				return;
			}

			await guardarLeaseLocal(json.lease_token, payload);

			const expiresAt = new Date(payload.expires_at);
			const licenseExpiresAt = fechaOpcional(payload.license_expiry_at);
			estadoAviso = null;

			update((s) => ({
				...s,
				valid: true,
				expiresAt,
				licenseExpiresAt: licenseExpiresAt === undefined ? s.licenseExpiresAt : licenseExpiresAt,
				leaseToken: json.lease_token,
				error: null
			}));
		} catch {
			// Sin conexión a internet:
			// Si el lease local sigue vigente dentro del período de gracia, la app sigue funcionando offline
			verificarExpiracionLocal();
		} finally {
			isRenewing = false;
		}
	}

	function iniciarMonitoreo() {
		if (checkTimer) return;

		// Timer de 60 segundos:
		// - Chequeo en memoria sin red (0% CPU)
		// - Disparo de renovación periódica solo si corresponde
		checkTimer = setInterval(() => {
			const esValido = verificarExpiracionLocal();
			if (!esValido) return;

			const lease = leerLeaseEnMemoria();
			if (!lease) return;

			const now = Date.now();
			const leaseExpires = new Date(lease.payload.expires_at).getTime();
			const tiempoRestante = leaseExpires - now;

			// Si quedan menos de 24 horas de gracia, reintentar cada 30 min.
			// Si no, renovar en segundo plano cada 4 horas.
			const intervaloRequerido =
				tiempoRestante < URGENT_THRESHOLD_MS ? URGENT_RENEWAL_INTERVAL_MS : RENEWAL_INTERVAL_MS;

			if (now - lastRenewalAttempt >= intervaloRequerido) {
				ejecutarRenovacion(lease.token);
			}
		}, LOCAL_TICK_INTERVAL_MS);

		// Eventos oportunistas (solo en navegador/webview):
		if (typeof window !== 'undefined' && !listenersAttached) {
			listenersAttached = true;

			// Al recuperar conexión a internet:
			window.addEventListener('online', () => {
				const lease = leerLeaseEnMemoria();
				if (!lease) return;
				const now = Date.now();
				if (now - lastRenewalAttempt >= MIN_OPPORTUNISTIC_INTERVAL_MS) {
					ejecutarRenovacion(lease.token);
				}
			});

			// Al enfocar la ventana de la aplicación:
			window.addEventListener('focus', () => {
				verificarExpiracionLocal();
				const lease = leerLeaseEnMemoria();
				if (!lease) return;
				const now = Date.now();
				const leaseExpires = new Date(lease.payload.expires_at).getTime();
				const tiempoRestante = leaseExpires - now;

				if (
					tiempoRestante < URGENT_THRESHOLD_MS &&
					now - lastRenewalAttempt >= URGENT_RENEWAL_INTERVAL_MS
				) {
					ejecutarRenovacion(lease.token);
				} else if (now - lastRenewalAttempt >= RENEWAL_INTERVAL_MS) {
					ejecutarRenovacion(lease.token);
				}
			});
		}
	}

	function detenerMonitoreo() {
		if (checkTimer) {
			clearInterval(checkTimer);
			checkTimer = null;
		}
		desuscribirRealtime();
	}

	return {
		subscribe,

		async init() {
			const lease = await leerLeaseLocal();
			if (!lease) {
				leaseActual = null;
				set({
					valid: false,
					initialized: true,
					expiresAt: null,
					licenseExpiresAt: undefined,
					tenantId: null,
					leaseToken: null,
					activating: false,
					error: null
				});
				return;
			}

			leaseActual = lease;
			const expiresAt = new Date(lease.payload.expires_at);
			const licenseExpiresAt = fechaOpcional(lease.payload.license_expiry_at);
			const now = Date.now();

			const leaseVigente = expiresAt.getTime() > now;
			const licenciaVigente = !licenseExpiresAt || licenseExpiresAt.getTime() > now;
			const valid = leaseVigente && licenciaVigente;

			let error: string | null = null;
			if (!leaseVigente) {
				error = 'Se agotó la gracia offline. Conecta a internet para renovar.';
			} else if (!licenciaVigente) {
				error = 'La licencia ha vencido. Renueva tu suscripción.';
			}

			set({
				valid,
				initialized: true,
				expiresAt,
				licenseExpiresAt,
				tenantId: lease.payload.tenant_id,
				leaseToken: lease.token,
				activating: false,
				error
			});

			iniciarMonitoreo();
			suscribirRealtime(lease.payload.license_id);

			if (valid) {
				estadoAviso = null;
				ejecutarRenovacion(lease.token);
			}
		},

		async activar(licenseKey: string): Promise<boolean> {
			update((s) => ({ ...s, activating: true, error: null }));

			let deviceId: string;
			try {
				deviceId = await invoke<string>('get_device_id');
			} catch {
				update((s) => ({
					...s,
					activating: false,
					error: 'No se pudo obtener el ID del dispositivo.'
				}));
				return false;
			}

			try {
				const res = await fetch(`${SUPABASE_URL}/functions/v1/activate-license`, {
					method: 'POST',
					headers: { 'Content-Type': 'application/json' },
					body: JSON.stringify({
						license_key: licenseKey.trim().toUpperCase(),
						device_id: deviceId,
						device_name: navigator.userAgent.slice(0, 100)
					})
				});

				const json = await res.json();

				if (!res.ok) {
					update((s) => ({ ...s, activating: false, error: json.error ?? 'Error al activar' }));
					return false;
				}

				let payload: LeasePayload;
				try {
					payload = await invoke<LeasePayload>('verificar_lease_licencia', {
						token: json.lease_token
					});
				} catch (error) {
					const detalle = error instanceof Error ? error.message : String(error);
					update((s) => ({
						...s,
						activating: false,
						error: `El servidor devolvió un token de licencia inválido: ${detalle}`
					}));
					return false;
				}

				await guardarLeaseLocal(json.lease_token, payload);
				estadoAviso = null;

				const expiresAt = new Date(payload.expires_at);
				set({
					valid: true,
					initialized: true,
					expiresAt,
					licenseExpiresAt: fechaOpcional(payload.license_expiry_at),
					tenantId: payload.tenant_id,
					leaseToken: json.lease_token,
					activating: false,
					error: null
				});

				iniciarMonitoreo();
				if (payload.license_id) {
					suscribirRealtime(payload.license_id);
				}

				return true;
			} catch {
				update((s) => ({
					...s,
					activating: false,
					error: 'Sin conexión. Verifica tu internet e intenta de nuevo.'
				}));
				return false;
			}
		},

		async renovarSilencioso(token: string) {
			await ejecutarRenovacion(token);
		},

		limpiar() {
			detenerMonitoreo();
			borrarLeaseLocal();
			estadoAviso = null;
			set({
				valid: false,
				initialized: true,
				expiresAt: null,
				licenseExpiresAt: undefined,
				tenantId: null,
				leaseToken: null,
				activating: false,
				error: null
			});
		}
	};
}

export const licenseStore = createLicenseStore();
export const licenseValid = derived(licenseStore, ($l) => $l.valid);
/** Vencimiento del lease local (gracia offline). */
export const leaseExpiry = derived(licenseStore, ($l) => $l.expiresAt);
/** Vencimiento real de la licencia. `null` = sin vencimiento. */
export const licenseExpiresAt = derived(licenseStore, ($l) => $l.licenseExpiresAt);
export const licenseExpired = derived(licenseStore, ($l) => {
	const fecha = $l.licenseExpiresAt;
	return fecha ? fecha.getTime() <= Date.now() : false;
});

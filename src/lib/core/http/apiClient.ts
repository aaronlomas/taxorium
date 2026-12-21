import { invoke } from '@tauri-apps/api/core';
import { get } from 'svelte/store';
import { configStore } from '$lib/integrations/tauri/nodeConfig';
import { getSessionToken } from './session';

/**
 * Clase base con la infraestructura compartida para comunicarse con el backend.
 * Cada dominio (clientes, productos, vendedores) extiende esta clase y aporta
 * sus propios métodos y tipos.
 */
export class ApiClient {
	private async getBaseUrl(): Promise<string> {
		const config = get(configStore);
		if (!config.server_ip) {
			throw new Error('Dirección IP del servidor no configurada para el nodo cliente.');
		}
		// Asegurar que el protocolo esté presente
		let ip = config.server_ip;
		if (!ip.startsWith('http://') && !ip.startsWith('https://')) {
			ip = `http://${ip}`;
		}
		return ip;
	}

	/**
	 * Ejecuta una petición según el rol del nodo:
	 * - 'server': ejecución local vía Tauri IPC (invoke).
	 * - 'client': ejecución remota vía HTTP (Axum).
	 *
	 * @param endpoint Ruta HTTP (solo usada en modo cliente).
	 * @param tauriCommand Nombre del comando Tauri (solo usada en modo servidor).
	 * @param options Opciones adicionales de fetch.
	 * @param payload Cuerpo de la petición (se envía como `payload` al invoke o como JSON por HTTP).
	 * @param extraInvokeArgs Argumentos extra que se pasan al invoke (p. ej. `{ id }`).
	 */
	protected async request<T>(
		endpoint: string,
		tauriCommand: string,
		options: RequestInit = {},
		payload?: unknown,
		extraInvokeArgs?: Record<string, unknown>
	): Promise<T> {
		let config = get(configStore);

		// Si el rol aún no se cargó (carrera al iniciar la app), forzar una reinicialización
		if (!config.role) {
			await configStore.init();
			config = get(configStore);
		}

		if (config.role === 'server') {
			// Ejecución local vía Tauri IPC
			const invokeArgs: Record<string, unknown> = { ...extraInvokeArgs };
			if (payload !== undefined) {
				invokeArgs.payload = payload;
			}
			if (Object.keys(invokeArgs).length > 0) {
				return invoke<T>(tauriCommand, invokeArgs);
			}
			return invoke<T>(tauriCommand);
		} else if (config.role === 'client') {
			// Ejecución remota vía HTTP (Axum)
			const baseUrl = await this.getBaseUrl();

			// Formatear la URL correctamente para evitar dobles barras
			const cleanEndpoint = endpoint.startsWith('/') ? endpoint.slice(1) : endpoint;
			const url = `${baseUrl}/${cleanEndpoint}`;

			const headers = new Headers(options.headers);
			headers.set('Content-Type', 'application/json');

			// Código de acceso compartido de la red. El servidor rechaza
			// cualquier petición que no lo presente.
			const token = config.api_token?.trim();
			if (token) {
				headers.set('X-Taxorium-Token', token);
			}

			// Sesión del vendedor emitida por el servidor al iniciar sesión.
			const session = getSessionToken();
			if (session) {
				headers.set('X-Taxorium-Session', session);
			}

			const fetchOptions: RequestInit = {
				...options,
				headers
			};

			if (payload !== undefined) {
				fetchOptions.body = JSON.stringify(payload);
			}

			let response: Response;
			try {
				response = await fetch(url, fetchOptions);
			} catch {
				// La IP del servidor pudo cambiar por DHCP. Reencuéntralo por su
				// identidad estable y reintenta una vez con la nueva dirección.
				const direccion = await configStore.resolverServidor();
				if (direccion) {
					try {
						const nuevaBase = await this.getBaseUrl();
						response = await fetch(`${nuevaBase}/${cleanEndpoint}`, fetchOptions);
					} catch {
						throw new Error(
							`No se pudo conectar con el servidor ${baseUrl}. Verifique que el SERVIDOR principal esté encendido y que el puerto 3000 esté abierto en el firewall.`
						);
					}
				} else {
					// `fetch` rechaza con un TypeError opaco cuando el servidor no
					// responde. Sin este mensaje el usuario solo ve "Failed to fetch",
					// que no indica qué revisar.
					throw new Error(
						`No se pudo conectar con el servidor ${baseUrl}. Verifique que la dirección sea la del SERVIDOR principal (no la de esta caja), que esté encendido y que el puerto 3000 esté abierto en el firewall.`
					);
				}
			}

			if (response.status === 401) {
				const text = await response.text().catch(() => '');
				if (text.includes('sesion_vendedor_invalida')) {
					throw new Error(
						'La sesión del vendedor expiró o ya no es válida. Inicia sesión nuevamente.'
					);
				}
				throw new Error(
					'El servidor rechazó el código de acceso de esta caja. Abra "Cambiar servidor" e ingrese el código que muestra el servidor principal en Configuración → Red y Puntos de Venta.'
				);
			}

			if (response.status === 403) {
				const text = await response.text().catch(() => '');
				if (text.includes('permiso_modulo_denegado')) {
					throw new Error('Tu usuario no tiene permiso para realizar esta acción.');
				}
				if (text.includes('operacion_solo_servidor')) {
					throw new Error('Esta operación solo se puede realizar en el servidor principal.');
				}
				if (text.includes('sesion_vendedor_invalida')) {
					throw new Error(
						'La sesión del vendedor expiró o ya no es válida. Inicia sesión nuevamente.'
					);
				}
				throw new Error(text.trim() || 'El servidor rechazó esta operación.');
			}

			if (response.status === 503) {
				throw new Error(
					'El servidor principal todavía no tiene un código de acceso configurado. Reinícielo o vuelva a guardar su rol en Configuración → Red y Puntos de Venta.'
				);
			}

			if (!response.ok) {
				const text = await response.text();
				throw new Error(`API Error (${response.status}): ${text}`);
			}

			// Si es un DELETE o 204 No Content, devolver null como T
			if (response.status === 204) {
				return null as T;
			}

			return response.json();
		} else {
			throw new Error('Rol de nodo no configurado.');
		}
	}
}

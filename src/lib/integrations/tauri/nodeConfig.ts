import { invoke } from '@tauri-apps/api/core';
import { writable } from 'svelte/store';

export interface NodeConfig {
	role: 'server' | 'client' | null;
	server_ip: string | null;
	/**
	 * Código de acceso compartido de la red.
	 *
	 * En el servidor es el código que deben presentar las cajas; en una caja es
	 * el mismo código, guardado para autenticar cada petición HTTP.
	 */
	api_token: string | null;
	/**
	 * Identidad estable del servidor. La caja la guarda para reencontrarlo por
	 * descubrimiento si su IP cambia por DHCP.
	 */
	server_id: string | null;
}

export function createConfigStore() {
	const { subscribe, set, update } = writable<NodeConfig>({
		role: null,
		server_ip: null,
		api_token: null,
		server_id: null
	});

	let initialized = false;

	async function resolverServidor(): Promise<string | null> {
		if (!(window.__TAURI_INTERNALS__ || window.__TAURI__)) return null;
		try {
			const direccion = await invoke<string | null>('resolver_servidor_cliente');
			const config = await invoke<NodeConfig>('get_node_config');
			set(config);
			return direccion;
		} catch (e) {
			console.warn('No se pudo resolver la dirección del servidor:', e);
			return null;
		}
	}

	return {
		subscribe,
		resolverServidor,
		init: async () => {
			if (initialized) return;
			try {
				if (window.__TAURI_INTERNALS__ || window.__TAURI__) {
					const config = await invoke<NodeConfig>('get_node_config');
					set(config);
					if (config.role) {
						initialized = true;
						// En segundo plano: adopta el server_id si falta o reencuentra
						// al servidor si su IP cambió por DHCP.
						if (config.role === 'client') void resolverServidor();
					}
				}
			} catch (e) {
				console.error('Failed to get node config:', e);
			}
		},
		setConfig: async (
			role: 'server' | 'client',
			server_ip: string | null = null,
			api_token: string | null = null,
			server_id: string | null = null
		) => {
			try {
				if (window.__TAURI_INTERNALS__ || window.__TAURI__) {
					await invoke('set_node_config', {
						role,
						serverIp: server_ip,
						apiToken: api_token,
						serverId: server_id
					});
					// Se relee la configuración: el servidor genera su propio
					// código de acceso y normaliza el que ingresa la caja.
					const config = await invoke<NodeConfig>('get_node_config');
					set(config);
					initialized = true;
				}
			} catch (e) {
				console.error('Failed to save node config:', e);
				throw e;
			}
		},
		/**
		 * Rota el código de acceso del servidor. Las cajas existentes dejarán
		 * de conectar hasta que se les actualice el código.
		 */
		regenerarToken: async (): Promise<string | null> => {
			if (!(window.__TAURI_INTERNALS__ || window.__TAURI__)) return null;
			const api_token = await invoke<string>('regenerar_server_token');
			update((config) => ({ ...config, api_token }));
			return api_token;
		},
		initServerDb: async () => {
			try {
				if (window.__TAURI_INTERNALS__ || window.__TAURI__) {
					await invoke('init_server_db');
				}
			} catch (e) {
				console.error('Failed to init server db:', e);
				throw e;
			}
		}
	};
}

export const configStore = createConfigStore();

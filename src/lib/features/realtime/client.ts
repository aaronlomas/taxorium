import { get, writable } from 'svelte/store';
import { configStore } from '$lib/integrations/tauri/nodeConfig';
import { getSessionToken } from '$lib/core/http';
import type { RealtimeEvent, RealtimeHandler, RealtimeStatus } from './types';

const API_PORT = 3000;
const MAX_BACKOFF_MS = 30000;
const WATCHDOG_TIMEOUT_MS = 45000;
const WATCHDOG_INTERVAL_MS = 10000;

interface Listener {
	topic: string;
	handler: RealtimeHandler;
}

/**
 * Servicio global de eventos en tiempo real.
 *
 * No conoce el chat ni ningún otro módulo: solo mantiene una conexión WebSocket,
 * valida el topic de los eventos y los reparte a quienes se suscriban. Chat es
 * el primer consumidor, pero cualquier feature puede usar `subscribe`.
 */
class RealtimeClient {
	readonly status = writable<RealtimeStatus>('disconnected');

	private socket: WebSocket | null = null;
	private usuario = '';
	private connectedUsuario = '';
	private connectedUrl = '';
	private listeners = new Set<Listener>();
	private reconnectAttempts = 0;
	private reconnectTimer: ReturnType<typeof setTimeout> | null = null;
	private watchdog: ReturnType<typeof setInterval> | null = null;
	private lastMessageAt = 0;
	private suppressReconnect = false;

	/** Define la identidad usada por el servidor para filtrar eventos. */
	configure(usuario: string): void {
		const limpio = usuario.trim();
		if (this.usuario === limpio) return;

		this.usuario = limpio;
		if (this.socket) {
			this.cerrarSocket();
			this.connect();
		}
	}

	connect(): void {
		if (typeof WebSocket === 'undefined') return;

		const url = this.buildUrl();
		if (!url) {
			this.status.set('disconnected');
			return;
		}

		if (
			this.socket &&
			this.connectedUsuario === this.usuario &&
			this.connectedUrl === url &&
			(this.socket.readyState === WebSocket.OPEN || this.socket.readyState === WebSocket.CONNECTING)
		) {
			return;
		}

		this.limpiarReconexion();
		this.cerrarSocket();
		this.suppressReconnect = false;
		this.status.set('connecting');
		this.lastMessageAt = Date.now();
		this.connectedUsuario = this.usuario;
		this.connectedUrl = url;

		const socket = new WebSocket(url);
		this.socket = socket;

		socket.onopen = () => {
			this.reconnectAttempts = 0;
			this.lastMessageAt = Date.now();
			this.status.set('connected');
			this.iniciarWatchdog();
			this.dispatch({ topic: 'system.connected', payload: {} });
		};

		socket.onmessage = (event) => {
			this.lastMessageAt = Date.now();
			this.procesarMensaje(event.data);
		};

		socket.onerror = () => {
			// `onclose` programa la reconexión.
		};

		socket.onclose = () => {
			if (this.socket !== socket) return;
			this.socket = null;
			this.detenerWatchdog();
			this.status.set('disconnected');
			if (!this.suppressReconnect) this.programarReconexion();
		};
	}

	/** Cierra la conexión y evita reconexiones automáticas. */
	disconnect(): void {
		this.suppressReconnect = true;
		this.limpiarReconexion();
		this.detenerWatchdog();
		this.cerrarSocket();
		this.status.set('disconnected');
	}

	/**
	 * Suscribe un consumidor a un topic. Devuelve la función de limpieza que
	 * debe llamarse al desmontar el componente o detener la feature.
	 */
	subscribe(topic: string, handler: RealtimeHandler): () => void {
		const listener: Listener = { topic, handler };
		this.listeners.add(listener);
		return () => {
			this.listeners.delete(listener);
		};
	}

	private buildUrl(): string | null {
		const config = get(configStore);
		const token = config.api_token?.trim();
		if (!token) return null;

		let host = config.role === 'server' ? `127.0.0.1:${API_PORT}` : (config.server_ip ?? '');
		host = host.trim();
		if (!host) return null;

		let secure = false;
		if (/^https?:\/\//i.test(host)) {
			secure = /^https:/i.test(host);
			host = host.replace(/^https?:\/\//i, '');
		}

		host = host.split('/')[0];
		if (!/:\d+$/.test(host)) {
			host = `${host}:${API_PORT}`;
		}

		const usuario = this.usuario.trim() || (config.role === 'server' ? 'Administrador' : '');
		if (!usuario) return null;

		const query = `token=${encodeURIComponent(token)}&usuario=${encodeURIComponent(usuario)}`;
		const session = config.role === 'client' ? getSessionToken() : null;
		const sessionQuery = session ? `&session=${encodeURIComponent(session)}` : '';
		return `${secure ? 'wss' : 'ws'}://${host}/ws?${query}${sessionQuery}`;
	}

	private procesarMensaje(data: unknown): void {
		if (typeof data !== 'string') return;

		let evento: RealtimeEvent;
		try {
			evento = JSON.parse(data) as RealtimeEvent;
		} catch {
			return;
		}

		if (!evento?.topic) return;

		if (evento.topic === 'system.ping') {
			this.enviar({ topic: 'system.pong', payload: {} });
			return;
		}

		this.dispatch(evento);
	}

	private enviar(evento: RealtimeEvent): void {
		if (this.socket?.readyState === WebSocket.OPEN) {
			this.socket.send(JSON.stringify(evento));
		}
	}

	private dispatch(evento: RealtimeEvent): void {
		for (const listener of this.listeners) {
			if (listener.topic === '*' || listener.topic === evento.topic) {
				listener.handler(evento);
			}
		}
	}

	private programarReconexion(): void {
		if (this.suppressReconnect) return;

		const delay =
			Math.min(MAX_BACKOFF_MS, 1000 * 2 ** this.reconnectAttempts) + Math.random() * 400;
		this.reconnectAttempts += 1;

		this.reconnectTimer = setTimeout(async () => {
			this.reconnectTimer = null;
			if (get(configStore).role === 'client') {
				await configStore.resolverServidor();
			}
			this.connect();
		}, delay);
	}

	private limpiarReconexion(): void {
		if (this.reconnectTimer) {
			clearTimeout(this.reconnectTimer);
			this.reconnectTimer = null;
		}
	}

	private iniciarWatchdog(): void {
		this.detenerWatchdog();
		this.watchdog = setInterval(() => {
			if (
				this.socket?.readyState === WebSocket.OPEN &&
				Date.now() - this.lastMessageAt > WATCHDOG_TIMEOUT_MS
			) {
				// Sin heartbeat del servidor: cerrar fuerza la reconexión.
				this.socket.close();
			}
		}, WATCHDOG_INTERVAL_MS);
	}

	private detenerWatchdog(): void {
		if (this.watchdog) {
			clearInterval(this.watchdog);
			this.watchdog = null;
		}
	}

	private cerrarSocket(): void {
		if (!this.socket) return;

		const socket = this.socket;
		this.socket = null;
		socket.onopen = null;
		socket.onmessage = null;
		socket.onerror = null;
		socket.onclose = null;

		if (socket.readyState === WebSocket.OPEN || socket.readyState === WebSocket.CONNECTING) {
			socket.close();
		}
	}
}

export const realtimeClient = new RealtimeClient();
export const realtimeStatus = realtimeClient.status;

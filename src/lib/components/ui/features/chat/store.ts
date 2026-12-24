import { get, writable } from 'svelte/store';
import { notificationsStore } from '$lib/features/notifications';
import { realtimeClient, type RealtimeEvent } from '$lib/features/realtime';
import { extractErrorMessage } from '$lib/utilities/errors';
import { chatClient } from './api';
import type { ChatMensaje, ChatPresenciaPayload, EnviarMensajeChatPayload } from './types';

interface ChatState {
	mensajes: ChatMensaje[];
	cargando: boolean;
	error: string | null;
	/** Usuarios con conexión WebSocket activa en el servidor. */
	conectados: string[];
	/** Mensajes visibles para el usuario que aún no ha leído. */
	noLeidos: number;
}

const MAX_MENSAJES = 200;
const LECTURAS_KEY = 'taxorium_chat_lecturas_v1';

function leerMapaLecturas(): Record<string, number> {
	if (typeof localStorage === 'undefined') return {};
	try {
		const raw = localStorage.getItem(LECTURAS_KEY);
		if (!raw) return {};
		const parsed = JSON.parse(raw);
		return parsed && typeof parsed === 'object' && !Array.isArray(parsed)
			? (parsed as Record<string, number>)
			: {};
	} catch {
		return {};
	}
}

function leerUltimoLeido(usuario: string): number {
	const clave = usuario.trim().toLowerCase();
	const valor = Number(leerMapaLecturas()[clave]);
	return Number.isFinite(valor) && valor > 0 ? valor : 0;
}

function guardarUltimoLeido(usuario: string, id: number): void {
	if (typeof localStorage === 'undefined') return;
	try {
		const mapa = leerMapaLecturas();
		mapa[usuario.trim().toLowerCase()] = id;
		localStorage.setItem(LECTURAS_KEY, JSON.stringify(mapa));
	} catch {
		// Sin localStorage la lectura solo se recuerda durante la sesión actual.
	}
}

function fusionar(actuales: ChatMensaje[], nuevos: ChatMensaje[]): ChatMensaje[] {
	const ids = new Set(actuales.map((mensaje) => mensaje.id));
	const agregados = nuevos.filter((mensaje) => !ids.has(mensaje.id));
	return [...actuales, ...agregados].sort((a, b) => a.id - b.id).slice(-MAX_MENSAJES);
}

function createChatStore() {
	const store = writable<ChatState>({
		mensajes: [],
		cargando: false,
		error: null,
		conectados: [],
		noLeidos: 0
	});
	const { subscribe, set, update } = store;

	let usuarioActual = '';
	let ultimoId = 0;
	let ultimoLeido = 0;
	let lectoresActivos = 0;
	let consultando = false;
	let desuscribirMensajes: (() => void) | null = null;
	let desuscribirResync: (() => void) | null = null;
	let desuscribirConexion: (() => void) | null = null;
	let desuscribirUsuarios: (() => void) | null = null;

	function normalizar(usuario: string): string {
		return usuario.trim().toLowerCase();
	}

	function esMensajeNoLeido(mensaje: ChatMensaje): boolean {
		if (!usuarioActual || mensaje.id <= ultimoLeido) return false;
		// Solo las menciones explícitas (@usuario, @todos/@all) marcan la pestaña.
		if (mensaje.es_mencion !== true) return false;
		const yo = normalizar(usuarioActual);
		if (normalizar(mensaje.emisor) === yo) return false;
		const destino = normalizar(mensaje.destino);
		return destino === 'todos' || destino === yo;
	}

	function contarNoLeidos(mensajes: ChatMensaje[]): number {
		return mensajes.filter(esMensajeNoLeido).length;
	}

	function notificar(mensaje: ChatMensaje): void {
		if (normalizar(mensaje.emisor) === normalizar(usuarioActual)) return;
		notificationsStore.add({
			title: `Mensaje de ${mensaje.emisor}`,
			message: mensaje.mensaje,
			type: 'info',
			source: 'Chat'
		});
	}

	function registrarLecturaHasta(id: number): void {
		if (!usuarioActual || id <= ultimoLeido) return;
		ultimoLeido = id;
		guardarUltimoLeido(usuarioActual, id);
	}

	function marcarLeidosAhora(): void {
		if (!usuarioActual) return;
		const estado = get(store);
		const maxId = estado.mensajes.reduce((maximo, mensaje) => Math.max(maximo, mensaje.id), 0);
		registrarLecturaHasta(maxId);
		const noLeidos = contarNoLeidos(estado.mensajes);
		if (noLeidos !== estado.noLeidos) {
			update((actual) => ({ ...actual, noLeidos }));
		}
	}

	function incorporar(nuevos: ChatMensaje[], avisar: boolean): void {
		const existentes = new Set(get(store).mensajes.map((mensaje) => mensaje.id));
		const realmenteNuevos = nuevos.filter((mensaje) => !existentes.has(mensaje.id));

		if (realmenteNuevos.length > 0) {
			ultimoId = Math.max(ultimoId, ...realmenteNuevos.map((mensaje) => mensaje.id));
			const mensajes = fusionar(get(store).mensajes, realmenteNuevos);
			if (lectoresActivos > 0) {
				const maxId = mensajes.reduce((maximo, mensaje) => Math.max(maximo, mensaje.id), 0);
				registrarLecturaHasta(maxId);
			}
			update((estado) => ({
				...estado,
				mensajes,
				error: null,
				noLeidos: lectoresActivos > 0 ? 0 : contarNoLeidos(mensajes)
			}));

			if (avisar) {
				for (const mensaje of realmenteNuevos) notificar(mensaje);
			}
		} else {
			update((estado) => ({ ...estado, error: null }));
		}
	}

	async function consultar(avisar: boolean): Promise<void> {
		if (!usuarioActual || consultando) return;
		const solicitado = usuarioActual;
		consultando = true;

		try {
			const nuevos = await chatClient.getMensajes(solicitado, ultimoId);
			if (usuarioActual !== solicitado) return;
			incorporar(nuevos, avisar);
		} catch (error) {
			if (usuarioActual !== solicitado) return;
			update((estado) => ({ ...estado, error: extractErrorMessage(error) }));
		} finally {
			consultando = false;
		}
	}

	function normalizarUsuarios(valor: unknown): string[] {
		if (!Array.isArray(valor)) return [];
		return valor.filter((usuario): usuario is string => typeof usuario === 'string');
	}

	async function refrescarUsuariosConectados(): Promise<void> {
		if (!usuarioActual) return;
		try {
			const usuarios = await chatClient.getUsuariosConectados();
			if (!usuarioActual) return;
			update((estado) => ({ ...estado, conectados: normalizarUsuarios(usuarios) }));
		} catch {
			// La presencia se actualizará cuando llegue el próximo evento del WebSocket.
		}
	}

	function manejarUsuarios(evento: RealtimeEvent): void {
		const payload = (evento.payload ?? {}) as Partial<ChatPresenciaPayload>;
		update((estado) => ({
			...estado,
			conectados: normalizarUsuarios(payload.usuarios)
		}));
	}

	function manejarEvento(evento: RealtimeEvent): void {
		const mensaje = evento.payload as ChatMensaje;
		if (!mensaje || typeof mensaje.id !== 'number') return;

		const yo = normalizar(usuarioActual);
		const destino = normalizar(mensaje.destino);
		const emisor = normalizar(mensaje.emisor);
		const visible = destino === 'todos' || destino === yo || emisor === yo;
		if (!visible) return;

		incorporar([mensaje], true);
	}

	function detener(): void {
		desuscribirMensajes?.();
		desuscribirResync?.();
		desuscribirConexion?.();
		desuscribirUsuarios?.();
		desuscribirMensajes = null;
		desuscribirResync = null;
		desuscribirConexion = null;
		desuscribirUsuarios = null;
		usuarioActual = '';
		ultimoLeido = 0;
		set({ mensajes: [], cargando: false, error: null, conectados: [], noLeidos: 0 });
	}

	/**
	 * Comienza a escuchar mensajes para `usuario`. El historial inicial se pide
	 * por HTTP; los mensajes nuevos llegan por el WebSocket global.
	 */
	function iniciar(usuario: string): void {
		const limpio = usuario.trim();
		if (!limpio) {
			detener();
			return;
		}
		if (usuarioActual === limpio && desuscribirMensajes) return;

		detener();
		usuarioActual = limpio;
		ultimoId = 0;
		ultimoLeido = leerUltimoLeido(limpio);
		set({ mensajes: [], cargando: true, error: null, conectados: [], noLeidos: 0 });

		desuscribirMensajes = realtimeClient.subscribe('chat.mensaje', manejarEvento);
		desuscribirUsuarios = realtimeClient.subscribe('chat.usuarios', manejarUsuarios);
		desuscribirResync = realtimeClient.subscribe('system.resync', () => {
			void consultar(true);
		});
		desuscribirConexion = realtimeClient.subscribe('system.connected', () => {
			// Al reconectar se recuperan los mensajes perdidos con `desde_id`.
			void consultar(ultimoId > 0);
			void refrescarUsuariosConectados();
		});

		void refrescarUsuariosConectados();
		void consultar(false).finally(() => {
			update((estado) => ({ ...estado, cargando: false }));
		});
	}

	/** Refresca el historial sin reiniciar la suscripción. */
	async function cargar(usuario: string): Promise<void> {
		const limpio = usuario.trim();
		if (!limpio) return;
		if (usuarioActual !== limpio) {
			iniciar(limpio);
			return;
		}
		await consultar(false);
	}

	async function enviar(payload: EnviarMensajeChatPayload): Promise<ChatMensaje> {
		const creado = await chatClient.enviarMensaje(payload);
		incorporar([creado], false);
		return creado;
	}

	/** El chat está visible: los mensajes actuales y los que lleguen se leen. */
	function iniciarLectura(): void {
		lectoresActivos += 1;
		marcarLeidosAhora();
	}

	function detenerLectura(): void {
		lectoresActivos = Math.max(0, lectoresActivos - 1);
	}

	return { subscribe, iniciar, detener, cargar, enviar, iniciarLectura, detenerLectura };
}

export const chatStore = createChatStore();

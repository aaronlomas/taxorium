import { get, writable } from 'svelte/store';
import { notificationsStore } from '$lib/features/notifications';
import { extractErrorMessage } from '$lib/utilities/errors';
import { chatClient } from './api';
import type { ChatMensaje, EnviarMensajeChatPayload } from './types';

interface ChatState {
	mensajes: ChatMensaje[];
	cargando: boolean;
	error: string | null;
}

const INTERVALO_CONSULTA_MS = 5000;
const MAX_MENSAJES = 200;

function fusionar(actuales: ChatMensaje[], nuevos: ChatMensaje[]): ChatMensaje[] {
	const ids = new Set(actuales.map((mensaje) => mensaje.id));
	const agregados = nuevos.filter((mensaje) => !ids.has(mensaje.id));
	return [...actuales, ...agregados].sort((a, b) => a.id - b.id).slice(-MAX_MENSAJES);
}

function createChatStore() {
	const store = writable<ChatState>({
		mensajes: [],
		cargando: false,
		error: null
	});
	const { subscribe, set, update } = store;

	let usuarioActual = '';
	let ultimoId = 0;
	let consultando = false;
	let timer: ReturnType<typeof setInterval> | null = null;

	async function consultar(notificar: boolean): Promise<void> {
		if (!usuarioActual || consultando) return;
		consultando = true;

		try {
			const nuevos = await chatClient.getMensajes(usuarioActual, ultimoId);
			const existentes = new Set(get(store).mensajes.map((mensaje) => mensaje.id));
			const realmenteNuevos = nuevos.filter((mensaje) => !existentes.has(mensaje.id));

			if (nuevos.length > 0) {
				ultimoId = Math.max(ultimoId, ...nuevos.map((mensaje) => mensaje.id));
				update((estado) => ({
					...estado,
					mensajes: fusionar(estado.mensajes, nuevos),
					error: null
				}));
			} else {
				update((estado) => ({ ...estado, error: null }));
			}

			if (notificar) {
				for (const mensaje of realmenteNuevos) {
					if (mensaje.emisor === usuarioActual) continue;
					notificationsStore.add({
						title: `Mensaje de ${mensaje.emisor}`,
						message: mensaje.mensaje,
						type: 'info',
						source: 'Chat'
					});
				}
			}
		} catch (error) {
			update((estado) => ({ ...estado, error: extractErrorMessage(error) }));
		} finally {
			consultando = false;
		}
	}

	function detener(): void {
		if (timer) {
			clearInterval(timer);
			timer = null;
		}
		usuarioActual = '';
		set({ mensajes: [], cargando: false, error: null });
	}

	/**
	 * Comienza a escuchar mensajes para `usuario`. La primera carga no genera
	 * notificaciones para no renotificar el historial al abrir la app.
	 */
	function iniciar(usuario: string): void {
		const limpio = usuario.trim();
		if (!limpio) {
			detener();
			return;
		}
		if (usuarioActual === limpio && timer) return;

		detener();
		usuarioActual = limpio;
		ultimoId = 0;
		set({ mensajes: [], cargando: true, error: null });

		void consultar(false).finally(() => {
			update((estado) => ({ ...estado, cargando: false }));
		});

		timer = setInterval(() => void consultar(true), INTERVALO_CONSULTA_MS);
	}

	/** Refresca el historial sin reiniciar el sondeo. */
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
		update((estado) => ({
			...estado,
			mensajes: fusionar(estado.mensajes, [creado]),
			error: null
		}));
		// Sincroniza cualquier mensaje intermedio sin duplicar el recién enviado.
		void consultar(false);
		return creado;
	}

	return { subscribe, iniciar, detener, cargar, enviar };
}

export const chatStore = createChatStore();

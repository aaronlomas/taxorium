import { ApiClient } from '$lib/core/http';
import type { ChatMensaje, EnviarMensajeChatPayload } from './types';

class ChatClient extends ApiClient {
	async getMensajes(usuario: string, desdeId = 0): Promise<ChatMensaje[]> {
		const limpio = usuario.trim();
		return this.request<ChatMensaje[]>(
			`api/chat/mensajes?usuario=${encodeURIComponent(limpio)}&desde_id=${desdeId}`,
			'get_chat_mensajes',
			{},
			undefined,
			{ usuario: limpio, desdeId }
		);
	}

	async enviarMensaje(payload: EnviarMensajeChatPayload): Promise<ChatMensaje> {
		return this.request<ChatMensaje>(
			'api/chat/mensajes',
			'enviar_mensaje_chat',
			{ method: 'POST' },
			payload
		);
	}

	/** Usuarios con conexión WebSocket activa en el servidor. */
	async getUsuariosConectados(): Promise<string[]> {
		return this.request<string[]>('api/chat/usuarios', 'get_usuarios_chat_conectados');
	}
}

export const chatClient = new ChatClient();

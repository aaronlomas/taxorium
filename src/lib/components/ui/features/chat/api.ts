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
}

export const chatClient = new ChatClient();

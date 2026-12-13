export interface ChatMensaje {
	id: number;
	emisor: string;
	/** Usuario del vendedor destinatario o `"todos"`. */
	destino: string;
	mensaje: string;
	fecha: string;
}

export interface EnviarMensajeChatPayload {
	emisor: string;
	destino: string;
	mensaje: string;
}

export interface OpcionMencion {
	usuario: string;
	etiqueta: string;
	esTodos?: boolean;
}

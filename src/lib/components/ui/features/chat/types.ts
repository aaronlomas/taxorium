export interface ChatMensaje {
	id: number;
	emisor: string;
	/** Usuario del vendedor destinatario, `"Administrador"` o `"todos"`. */
	destino: string;
	mensaje: string;
	fecha: string;
}

export interface EnviarMensajeChatPayload {
	emisor: string;
	destino: string;
	mensaje: string;
}

export interface ChatPresenciaPayload {
	usuarios: string[];
}

export interface OpcionMencion {
	usuario: string;
	etiqueta: string;
	mencion?: string;
	esTodos?: boolean;
}

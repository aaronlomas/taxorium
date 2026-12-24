export interface ChatMensaje {
	id: number;
	emisor: string;
	/** Usuario del vendedor destinatario, `"Administrador"` o `"todos"`. */
	destino: string;
	mensaje: string;
	fecha: string;
	/** `true` cuando se envió con una mención explícita (`@usuario`, `@todos`/`@all`). */
	es_mencion?: boolean;
}

export interface EnviarMensajeChatPayload {
	emisor: string;
	destino: string;
	mensaje: string;
	es_mencion?: boolean;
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

import { ApiClient } from '$lib/core/http';

/**
 * Metadatos de una extensión instalada en el servidor.
 *
 * Es el subconjunto público del manifest que las cajas necesitan para
 * registrar vistas, iconos y nombres sin acceder al disco del servidor.
 */
export interface ExtensionVistaServidor {
	id: string;
	nombre: string;
	ubicacion: string;
	icono?: string;
}

export interface ExtensionComandoServidor {
	id: string;
	titulo: string;
	categoria?: string;
}

export interface ExtensionServidor {
	id: string;
	nombre?: string;
	rubro?: string;
	categoria?: string;
	category?: string;
	version?: string;
	descripcion?: string;
	autor?: string;
	repository?: string;
	icono?: string;
	permisos?: string[];
	vistas?: ExtensionVistaServidor[];
	comandos?: ExtensionComandoServidor[];
	schemaFile?: string;
	detailsFile?: string;
}

class ExtensionesClient extends ApiClient {
	/** Lista las extensiones instaladas en el servidor (solo cajas con sesión). */
	async getExtensionesServidor(): Promise<ExtensionServidor[]> {
		const respuesta = await this.request<ExtensionServidor[]>(
			'api/extensions',
			'get_extensiones_locales'
		);
		return Array.isArray(respuesta) ? respuesta : [];
	}
}

export const extensionesClient = new ExtensionesClient();

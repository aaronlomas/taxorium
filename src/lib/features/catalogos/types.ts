export interface Moneda {
	codigo: string;
	descripcion: string;
	simbolo: string;
}

export interface Unidad {
	codigo: string;
	descripcion: string;
	simbolo: string | null;
}

export interface Sede {
	id: number;
	codigo: string;
	label: string;
	activo: boolean;
}

export interface UpdateSedePayload {
	label: string;
	activo?: boolean;
}

export interface Afectacion {
	codigo: string;
	descripcion: string;
}

export interface Ubigeo {
	codigo: string;
	departamento: string;
	provincia: string;
	distrito: string;
}

export interface TipoOperacion {
	codigo: string;
	descripcion: string;
}

export interface TipoPago {
	codigo: string;
	descripcion: string;
}

export interface TipoComprobante {
	codigo: string;
	descripcion: string;
}

export interface Serie {
	id: number;
	codigo: string;
	tipo_documento: string;
	descripcion: string;
	numero_actual: number;
	activo: boolean;
}

export interface CreateSeriePayload {
	codigo: string;
	tipo_documento: string;
	descripcion: string;
	numero_actual: number;
	activo?: boolean;
}

export type BorradorTipo = 'cotizacion' | 'proforma' | 'pedido' | 'preventa' | 'borrador';
export type BorradorEstado = 'pendiente' | 'aprobado' | 'rechazado' | 'convertido' | 'anulado';

export interface BorradorDetalle {
	id: number;
	borrador_id: number;
	producto_id?: number | null;
	descripcion: string;
	codigo_unidad: string;
	cantidad: number;
	precio_unitario: number;
	afectacion_venta: string;
	igv: number;
	total: number;
	notas?: string | null;
	metadata_json?: string | null;
}

export interface Borrador {
	id: number;
	codigo_sede: string;
	numero: string;
	tipo: BorradorTipo;
	cliente_id?: number | null;
	cliente_tipo_doc?: string | null;
	cliente_num_doc?: string | null;
	cliente_nombre: string;
	cliente_direccion?: string | null;
	moneda: string;
	tipo_cambio?: number | null;
	forma_pago: string;
	fecha_emision: string;
	fecha_vencimiento?: string | null;
	gravado: number;
	exonerado: number;
	inafecto: number;
	igv: number;
	total: number;
	estado: BorradorEstado;
	comprobante_id?: number | null;
	observaciones?: string | null;
	origen_plugin: string;
	metadata_json?: string | null;
	vendedor_id?: number | null;
	creado_en: string;
	actualizado_en: string;
	detalles?: BorradorDetalle[];
}

export interface CreateBorradorItemPayload {
	producto_id?: number | null;
	descripcion: string;
	codigo_unidad?: string;
	cantidad: number;
	precio_unitario: number;
	afectacion_venta?: string;
	total?: number;
	notas?: string;
	metadata_json?: string;
}

export interface CreateBorradorPayload {
	codigo_sede?: string;
	numero?: string;
	tipo: BorradorTipo;
	cliente_id?: number | null;
	cliente_tipo_doc?: string | null;
	cliente_num_doc?: string | null;
	cliente_nombre?: string;
	cliente_direccion?: string | null;
	moneda?: string;
	tipo_cambio?: number;
	forma_pago?: string;
	fecha_emision?: string;
	fecha_vencimiento?: string | null;
	observaciones?: string | null;
	origen_plugin?: string;
	metadata_json?: string | null;
	vendedor_id?: number | null;
	items: CreateBorradorItemPayload[];
}

export interface UpdateBorradorPayload {
	tipo?: BorradorTipo;
	cliente_id?: number | null;
	cliente_tipo_doc?: string | null;
	cliente_num_doc?: string | null;
	cliente_nombre?: string;
	cliente_direccion?: string | null;
	moneda?: string;
	tipo_cambio?: number;
	forma_pago?: string;
	fecha_vencimiento?: string | null;
	estado?: BorradorEstado;
	observaciones?: string | null;
	metadata_json?: string | null;
	items?: CreateBorradorItemPayload[];
}


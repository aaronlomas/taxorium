export interface StockStatus {
	producto_id: number;
	codigo_interno: string | null;
	nombre: string;
	codigo_unidad: string;
	categoria: string | null;
	marca: string | null;
	stock_actual: number;
	stock_minimo: number;
	costo_unitario: number;
	precio_venta: number;
	valorizado: number;
	alerta_stock: boolean;
}

export type TipoMovimiento = 'entrada' | 'salida' | 'ajuste';

export interface InventoryMovement {
	id: number;
	producto_id: number;
	producto_nombre: string;
	codigo_interno: string | null;
	codigo_unidad: string;
	codigo_sede: string;
	tipo: TipoMovimiento;
	cantidad_base: number;
	costo_unitario_base: number;
	total_valorizado: number;
	// Catálogo 12 SUNAT
	codigo_tipo_operacion: string;
	tipo_operacion_descripcion: string | null;
	// Vinculación CPE / GRE (SUNAT)
	tipo_comprobante: string | null;
	serie_comprobante: string | null;
	numero_comprobante: string | null;
	comprobante_id: number | null;
	compra_id: number | null;
	guia_remision_id: number | null;
	referencia_tipo: string | null;
	referencia_id: number | null;
	descripcion: string | null;
	fecha: string;
}

export interface CreateMovementPayload {
	producto_id: number;
	codigo_sede?: string;
	tipo: TipoMovimiento;
	cantidad: number;
	costo_unitario?: number;
	// Catálogo 12 SUNAT
	codigo_tipo_operacion?: string;
	// Vinculación CPE / GRE (SUNAT)
	tipo_comprobante?: string;
	serie_comprobante?: string;
	numero_comprobante?: string;
	comprobante_id?: number;
	compra_id?: number;
	guia_remision_id?: number;
	referencia_tipo?: string;
	referencia_id?: number;
	descripcion?: string;
}

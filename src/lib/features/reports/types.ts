// Tipos para el módulo de reportes

export interface VentasPeriodo {
	periodo: string;
	documentos: number;
	gravado: number;
	igv: number;
	total: number;
}

export interface TopProducto {
	producto_id: number;
	nombre: string;
	codigo_interno: string | null;
	codigo_unidad: string;
	cantidad_vendida: number;
	ingresos_totales: number;
}

export interface EstadoCpe {
	id: number;
	fecha_de_emision: string;
	numero_comprobante: string;
	cliente: string;
	total: number;
	moneda: string;
	/** 'registrado' | 'rechazado' | 'aceptado' | 'anulado' (observado conserva 'aceptado') */
	estado_validez: string;
	/** 0=Pendiente, 1=En proceso, 2=Aceptado, 3=Rechazado, 4=Anulado, 5=Observado */
	estado_sunat: number;
	codigo_cdr: string | null;
	descripcion_cdr: string | null;
	/** Tipo de documento según la serie: '01', '03', '07', '08', 'NV', ... */
	tipo_documento: string;
}

export interface RegistroVentasSire {
	fecha_de_emision: string;
	numero_comprobante: string;
	cliente: string;
	moneda: string;
	gravado: number;
	igv: number;
	total: number;
	estado_validez: string;
}

export interface VentasMetodoPago {
	metodo: string;
	transacciones: number;
	total: number;
}

export interface AnulacionCpe {
	id: number;
	fecha_anulacion: string;
	numero_comprobante: string;
	cliente: string;
	total: number;
	moneda: string;
	tipo: string;
	motivo: string;
	ticket: string | null;
}

export interface AuditoriaStock {
	producto_id: number;
	nombre: string;
	codigo_interno: string | null;
	codigo_unidad: string;
	stock_actual: number;
	stock_minimo: number;
	cantidad_vendida: number;
	estado_consistencia: 'critico' | 'agotado' | 'bajo' | 'correcto';
}

export interface RotacionKardex {
	producto_id: number;
	nombre: string;
	codigo_interno: string | null;
	codigo_unidad: string;
	stock_actual: number;
	total_entradas: number;
	total_salidas: number;
	total_ajustes: number;
}

export type AgrupacionPeriodo = 'dia' | 'semana' | 'mes' | 'anio';

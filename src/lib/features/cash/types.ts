export interface CajaTerminal {
	id: number;
	nombre: string;
	/** IP o dominio asignado al punto de venta. `null` = sin asignar. */
	ip: string | null;
	activo: boolean;
	creado_en?: string;
}

export interface CrearCajaTerminalPayload {
	nombre: string;
	ip?: string | null;
}

export interface ActualizarCajaTerminalPayload {
	nombre: string;
	ip?: string | null;
}

export interface CajaSesion {
	id: number;
	nombre: string;
	caja_id: number | null;
	vendedor_id: number | null;
	vendedor_nombre: string;
	fecha_apertura: string;
	monto_apertura: number;
	fecha_cierre: string | null;
	monto_cierre_efectivo: number | null;
	monto_esperado_efectivo: number | null;
	diferencia_efectivo: number | null;
	total_ventas_efectivo: number;
	total_ventas_tarjeta: number;
	total_ventas_billetera: number;
	total_ventas_transferencia: number;
	total_ingresos_manuales: number;
	total_egresos_manuales: number;
	estado: 'abierta' | 'cerrada';
	nota_apertura: string | null;
	nota_cierre: string | null;
	// Totales calculados en tiempo real
	total_ventas: number;
	total_ingresos: number;
	total_egresos: number;
	saldo_actual_efectivo: number;
}

export interface CajaMovimiento {
	id: number;
	sesion_id: number;
	tipo: 'ingreso' | 'egreso';
	origen: 'apertura' | 'venta' | 'pago' | 'devolucion' | 'manual';
	metodo_pago: 'Efectivo' | 'Tarjeta' | 'Billetera Digital' | 'Transferencia';
	monto: number;
	comprobante_id: number | null;
	motivo: string;
	fecha: string;
	usuario: string | null;
}

export interface AbrirCajaPayload {
	/** Caja física que abre el turno. El backend la resuelve en cajas HTTP. */
	caja_id?: number | null;
	nombre?: string;
	vendedor_id?: number | null;
	vendedor_nombre: string;
	monto_apertura: number;
	nota_apertura?: string;
}

export interface CerrarCajaPayload {
	sesion_id: number;
	monto_cierre_efectivo: number;
	nota_cierre?: string;
}

export interface CrearMovimientoPayload {
	sesion_id?: number | null;
	caja_id?: number | null;
	tipo: 'ingreso' | 'egreso';
	origen?: 'apertura' | 'venta' | 'pago' | 'devolucion' | 'manual';
	metodo_pago?: string;
	monto: number;
	motivo: string;
	comprobante_id?: number | null;
	usuario?: string | null;
}

export interface ResumenCaja {
	sesion: CajaSesion;
	cantidad_ventas: number;
	cantidad_movimientos: number;
}

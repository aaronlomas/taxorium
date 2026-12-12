/**
 * Catálogo N° 09: Códigos de tipo de Nota de Crédito Electrónica según SUNAT (UBL 2.1)
 * Actualizado con R.S. 000193-2020/SUNAT y normas conexas vigentes.
 */
export const MOTIVOS_NOTA_CREDITO = [
	{ value: '01', label: '01 - Anulación de la operación' },
	{ value: '02', label: '02 - Anulación por error en el RUC' },
	{ value: '03', label: '03 - Corrección por error en la descripción o atención de reclamo' },
	{ value: '04', label: '04 - Descuento global' },
	{ value: '05', label: '05 - Descuento por ítem' },
	{ value: '06', label: '06 - Devolución total' },
	{ value: '07', label: '07 - Devolución por ítem' },
	{ value: '08', label: '08 - Bonificación' },
	{ value: '09', label: '09 - Disminución en el valor' },
	{ value: '10', label: '10 - Otros conceptos' },
	{ value: '11', label: '11 - Ajustes de operaciones de exportación' },
	{ value: '12', label: '12 - Ajustes afectos al IVAP' },
	{
		value: '13',
		label: '13 - Corrección del monto neto pendiente de pago y/o cuotas (R.S. 193-2020)'
	}
];

/**
 * Catálogo N° 10: Códigos de tipo de Nota de Débito Electrónica según SUNAT (UBL 2.1)
 * Normativa vigente.
 */
export const MOTIVOS_NOTA_DEBITO = [
	{ value: '01', label: '01 - Intereses por mora' },
	{ value: '02', label: '02 - Aumento en el valor' },
	{ value: '03', label: '03 - Penalidades u otros conceptos' },
	{ value: '11', label: '11 - Ajustes de operaciones de exportación' },
	{ value: '12', label: '12 - Ajustes afectos al IVAP' }
];

export interface EmitirNotaCreditoPayload {
	ruc: string;
	usuario_sol: string;
	clave_sol: string;
	client_id: string;
	client_secret: string;
	ambiente: 'beta' | 'produccion';
	p12_bytes: number[];
	p12_password: string;
	voucher_id: number;
	serie_nota: string;
	tipo_nota: string;
	motivo: string;
	emisor_razon_social: string;
}

export interface EmitirNotaDebitoPayload {
	ruc: string;
	usuario_sol: string;
	clave_sol: string;
	client_id: string;
	client_secret: string;
	ambiente: 'beta' | 'produccion';
	p12_bytes: number[];
	p12_password: string;
	voucher_id: number;
	serie_nota: string;
	tipo_nota: string;
	motivo: string;
	monto?: number;
	emisor_razon_social: string;
}

export interface ResumenNotaCredito {
	numero_nota: string;
	voucher_referenciado: string;
	ticket: string | null;
	codigo: string;
	descripcion: string;
}

export interface ResumenNotaDebito {
	numero_nota: string;
	voucher_referenciado: string;
	ticket: string | null;
	codigo: string;
	descripcion: string;
}

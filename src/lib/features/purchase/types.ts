/** Cabecera de una compra registrada (tabla `compras`). */
export interface Purchase {
	id: number;
	fecha_emision: string;
	proveedor_id: number;
	proveedor: string;
	tipo_comprobante: string;
	serie: string;
	numero: string;
	moneda: string;
	tipo_cambio: number;
	gravado: number;
	igv: number;
	total: number;
	/** Cantidad de líneas registradas en `compras_detalles`. */
	items: number;
}

export interface CreatePurchaseItemPayload {
	producto_id: number;
	cantidad_compra: number;
	cantidad_base: number;
	codigo_unidad_compra: string;
	costo_unitario_compra: number;
	costo_unitario_base: number;
	total: number;
}

export interface CreatePurchasePayload {
	fecha_emision: string;
	proveedor_id: number;
	tipo_comprobante: string;
	serie: string;
	numero: string;
	moneda: string;
	tipo_cambio: number;
	gravado: number;
	igv: number;
	total: number;
	/** Sede donde ingresan las existencias. */
	codigo_sede?: string;
	/** Líneas de la compra; vacío al editar solo la cabecera. */
	items?: CreatePurchaseItemPayload[];
}

export interface PurchaseItem {
	id: number;
	productoId: string | number;
	descripcion: string;
	/** Código de la unidad en la que se compra (productos.codigo_unidad_compra). */
	unidadCompra: string;
	/** Código de la unidad base/stock (productos.codigo_unidad). */
	unidadBase: string;
	/** Cuántas unidades base contiene 1 unidad de compra. */
	factorConversion: number;
	/** Cantidad tal como se ingresa en la unidad de compra. */
	cantidadCompra: number;
	/** Cantidad convertida a unidad base (cantidadCompra * factorConversion). */
	cantidadBase: number;
	/** Costo por unidad de compra. */
	costoUnitarioCompra: number;
	/** Costo por unidad base, para el kardex valorizado (costoUnitarioCompra / factor). */
	costoUnitarioBase: number;
	subtotal: number;
	afectacion: string;
	moneda: string;
}

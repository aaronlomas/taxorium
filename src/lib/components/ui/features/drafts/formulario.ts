import type { CreateBorradorItemPayload } from '$lib/core/drafts/types';
import type { Product } from '$lib/features/products';
import { formatearMonto } from './opciones';

export interface ItemFormulario {
	clave: string;
	producto_id: number | string;
	descripcion: string;
	codigo_unidad: string;
	cantidad: number | string;
	precio_unitario: number | string;
	afectacion_venta: '10' | '20' | '30';
}

export interface TotalesFormulario {
	gravado: number;
	exonerado: number;
	inafecto: number;
	igv: number;
	total: number;
}

export function crearItemFormulario(): ItemFormulario {
	return {
		clave: crypto.randomUUID(),
		producto_id: '',
		descripcion: '',
		codigo_unidad: 'NIU',
		cantidad: 1,
		precio_unitario: 0,
		afectacion_venta: '10'
	};
}

function importe(item: Pick<ItemFormulario, 'cantidad' | 'precio_unitario'>): number {
	const cantidad = Number(item.cantidad) || 0;
	const precio = Number(item.precio_unitario) || 0;
	return Math.max(0, cantidad) * Math.max(0, precio);
}

export function calcularTotales(items: ItemFormulario[]): TotalesFormulario {
	let gravado = 0;
	let exonerado = 0;
	let inafecto = 0;

	for (const item of items) {
		const subtotal = importe(item);
		if (item.afectacion_venta === '10') {
			gravado += subtotal / 1.18;
		} else if (item.afectacion_venta === '20') {
			exonerado += subtotal;
		} else {
			inafecto += subtotal;
		}
	}

	const igv = gravado * 0.18;
	return {
		gravado,
		exonerado,
		inafecto,
		igv,
		total: gravado + igv + exonerado + inafecto
	};
}

export function aPayloadItem(
	item: ItemFormulario,
	productos: Product[]
): CreateBorradorItemPayload {
	const producto = productos.find((p) => p.id === Number(item.producto_id));
	const total = importe(item);
	const descripcion = item.descripcion.trim() || producto?.nombre || '';

	return {
		producto_id: producto?.id ?? null,
		descripcion,
		codigo_unidad: item.codigo_unidad || producto?.codigo_unidad || 'NIU',
		cantidad: Math.max(0, Number(item.cantidad) || 0),
		precio_unitario: Math.max(0, Number(item.precio_unitario) || 0),
		afectacion_venta: item.afectacion_venta,
		total: Number(formatearMonto(total))
	};
}

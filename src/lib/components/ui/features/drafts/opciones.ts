import type { BadgeVariant } from '$lib/components/core/primitives/feedback/Badge.svelte';
import type { BorradorEstado, BorradorTipo } from '$lib/core/drafts/types';

interface Opcion<T extends string> {
	value: T;
	label: string;
}

export const OPCIONES_TIPO: Opcion<BorradorTipo | 'todos'>[] = [
	{ value: 'todos', label: 'Todos' },
	{ value: 'cotizacion', label: 'Cotizaciones' },
	{ value: 'proforma', label: 'Proformas' },
	{ value: 'pedido', label: 'Pedidos' },
	{ value: 'preventa', label: 'Preventas' }
];

export const OPCIONES_TIPO_CREACION: Opcion<BorradorTipo>[] = OPCIONES_TIPO.filter(
	(opcion): opcion is Opcion<BorradorTipo> => opcion.value !== 'todos'
);

export const OPCIONES_ESTADO: Opcion<BorradorEstado | 'todos'>[] = [
	{ value: 'todos', label: 'Todos' },
	{ value: 'pendiente', label: 'Pendientes' },
	{ value: 'aprobado', label: 'Aprobados' },
	{ value: 'rechazado', label: 'Rechazados' },
	{ value: 'convertido', label: 'Convertidos' },
	{ value: 'anulado', label: 'Anulados' }
];

export const OPCIONES_BUSQUEDA: Opcion<'todos' | 'numero' | 'cliente' | 'documento'>[] = [
	{ value: 'todos', label: 'Todos los campos' },
	{ value: 'numero', label: 'Número' },
	{ value: 'cliente', label: 'Cliente' },
	{ value: 'documento', label: 'Nro. documento' }
];

export const OPCIONES_TIPO_DOCUMENTO: Opcion<'1' | '6'>[] = [
	{ value: '1', label: 'DNI' },
	{ value: '6', label: 'RUC' }
];

export const OPCIONES_FORMA_PAGO: Opcion<'Contado' | 'Crédito'>[] = [
	{ value: 'Contado', label: 'Contado' },
	{ value: 'Crédito', label: 'Crédito' }
];

export const OPCIONES_MONEDA: Opcion<'PEN' | 'USD'>[] = [
	{ value: 'PEN', label: 'Soles (PEN)' },
	{ value: 'USD', label: 'Dólares (USD)' }
];

export const OPCIONES_AFECTACION: Opcion<'10' | '20' | '30'>[] = [
	{ value: '10', label: 'Gravado (IGV 18%)' },
	{ value: '20', label: 'Exonerado' },
	{ value: '30', label: 'Inafecto' }
];

export function varianteEstado(estado: BorradorEstado): BadgeVariant {
	switch (estado) {
		case 'aprobado':
			return 'success';
		case 'convertido':
			return 'info';
		case 'rechazado':
		case 'anulado':
			return 'alert';
		case 'pendiente':
		default:
			return 'warning';
	}
}

export function varianteTipo(tipo: BorradorTipo): BadgeVariant {
	switch (tipo) {
		case 'cotizacion':
			return 'info';
		case 'pedido':
			return 'success';
		case 'proforma':
		case 'preventa':
		case 'borrador':
		default:
			return 'basic';
	}
}

export function fechaCorta(valor?: string | null): string {
	return valor?.split(' ')[0] ?? '-';
}

export function formatearMonto(valor: number | string): string {
	const numero = typeof valor === 'number' ? valor : Number(valor);
	return (Number.isFinite(numero) ? numero : 0).toFixed(2);
}

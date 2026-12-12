import type { Component, ComponentType } from 'svelte';
import {
	IconLayoutDashboard,
	IconReportMoney,
	IconShoppingBag,
	IconPackages,
	IconPackage,
	IconReport,
	IconUsers,
	IconReceipt,
	IconFileInvoice,
	IconBuildingEstate,
	IconCashRegister
} from '@tabler/icons-svelte';

import DashboardView from '../../features/dashboard/DashboardView.svelte';
import ProductsView from '../../features/products/ProductsView.svelte';
import ReportsView from '../../features/reports/ReportsView.svelte';
import CashSessionsView from '../../features/reports/cash-sessions/CashSessionsView.svelte';
import CustomersView from '../../features/customers/CustomersView.svelte';
import VendorsView from '../../features/vendors/VendorsView.svelte';
import InventoryView from '../../features/inventory/InventoryView.svelte';
import DesignerPreviewView from '../../features/print/components/DesignerInvoiceView.svelte';
import PanelSalesView from '../../features/sales/panel/SalesView.svelte';
import SalesReceiptView from '../../features/vouchers/components/SalesReceiptView.svelte';
import InvoiceView from '../../features/vouchers/components/InvoiceView.svelte';
import { CreditNoteView, DebitNoteView, SaleNoteView } from '../../features/vouchers/notes';
import PanelPurchaseView from '../../features/purchase/panel/PurchaseView.svelte';
import PurchaseRecordsView from '../../features/purchase/records/PurchaseRecordsView.svelte';
import CashView from '../../features/cash/CashView.svelte';
import DraftsView from '../../features/drafts/DraftsView.svelte';

/**
 * Una opción navegable del sidebar.
 *
 * Si tiene `subitems` es un grupo: al pulsarlo solo se expande y no abre pestaña.
 * Las hojas (opción simple o subitem) abren en pestaña el componente indicado en `vista`,
 * recibiendo `props` si se definieron.
 * Una hoja sin `vista` abre el marcador de "módulo en desarrollo".
 */
export interface SubItemNavegacion {
	nombre: string;
	vista?: Component<any>;
	props?: Record<string, unknown>;
}

export interface ElementoNavegacion {
	/** ID estable de la opción. Se usa como ID de pestaña. */
	nombre: string;
	/** Texto visible en la pestaña. Por defecto se usa `nombre`. */
	titulo?: string;
	/** Dueño de la opción cuando proviene de una extensión. */
	pluginId?: string;
	icono?: ComponentType;
	subitems?: SubItemNavegacion[];
	accesoRequerido?: string;
	vista?: Component<any>;
	props?: Record<string, unknown>;
}

/** Bloque visual del sidebar (ej. "Operaciones", "Registros"). */
export interface SeccionNavegacion {
	titulo: string;
	elementos: ElementoNavegacion[];
}

// Opciones para el panel de Operaciones
export const navegacionOperaciones: ElementoNavegacion[] = [
	{
		nombre: 'Ventas',
		icono: IconReportMoney,
		accesoRequerido: 'sales',
		vista: PanelSalesView
	},
	{
		nombre: 'Cotizaciones',
		icono: IconFileInvoice,
		accesoRequerido: 'sales',
		vista: DraftsView
	},
	{
		nombre: 'Caja',
		icono: IconCashRegister,
		accesoRequerido: 'cash',
		vista: CashView
	}
];

// Opciones para el panel de Registros
export const navegacionRegistros: ElementoNavegacion[] = [
	{
		nombre: 'Dashboard',
		icono: IconLayoutDashboard,
		accesoRequerido: 'dashboard',
		vista: DashboardView
	},
	{
		nombre: 'Comprobantes',
		icono: IconReceipt,
		accesoRequerido: 'vouchers',
		subitems: [
			{ nombre: 'Boletas de Venta', vista: SalesReceiptView },
			{ nombre: 'Facturas', vista: InvoiceView },
			{ nombre: 'Notas de Venta', vista: SaleNoteView },
			{ nombre: 'Notas de Crédito', vista: CreditNoteView },
			{ nombre: 'Notas de Débito', vista: DebitNoteView }
		]
	},
	{ nombre: 'Productos', icono: IconPackages, accesoRequerido: 'products', vista: ProductsView },
	{
		nombre: 'Reportes',
		icono: IconReport,
		accesoRequerido: 'reports',
		subitems: [
			{ nombre: 'Gestión y Operativos', vista: ReportsView, props: { categoria: 'operativos' } },
			{ nombre: 'Auditoría SUNAT', vista: ReportsView, props: { categoria: 'auditoria_sunat' } },
			{ nombre: 'Contables SIRE', vista: ReportsView, props: { categoria: 'contables' } },
			{ nombre: 'Sesiones de Caja', vista: CashSessionsView }
		]
	},
	{ nombre: 'Clientes', icono: IconUsers, accesoRequerido: 'customers', vista: CustomersView },
	{
		nombre: 'Proveedores',
		icono: IconBuildingEstate,
		accesoRequerido: 'vendors',
		vista: VendorsView
	},
	{ nombre: 'Inventario', icono: IconPackage, accesoRequerido: 'inventory', vista: InventoryView },
	{
		nombre: 'Compras',
		icono: IconShoppingBag,
		accesoRequerido: 'shop',
		subitems: [
			{ nombre: 'Panel de Compras', vista: PanelPurchaseView },
			{ nombre: 'Lista de Compras', vista: PurchaseRecordsView }
		]
	},
	{
		nombre: 'Plantillas',
		icono: IconFileInvoice,
		accesoRequerido: 'templates',
		vista: DesignerPreviewView
	}
];

// Opciones para el panel de Rubros (módulos sectoriales base)
export const navegacionRubros: ElementoNavegacion[] = [];

// Agrupación que consume el sidebar. Cada panel activo renderiza sus secciones.
export const seccionesRegistros: SeccionNavegacion[] = [
	{ titulo: 'Operaciones', elementos: navegacionOperaciones },
	{ titulo: 'Registros', elementos: navegacionRegistros }
];

export const seccionesRubros: SeccionNavegacion[] = [
	{ titulo: 'Rubros', elementos: navegacionRubros }
];

export const todasLasSecciones: SeccionNavegacion[] = [...seccionesRegistros, ...seccionesRubros];

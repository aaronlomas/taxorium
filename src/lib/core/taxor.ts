import { voucherClient } from '$lib/features/vouchers/api';
import { draftsApi } from '$lib/core/drafts/api';
import { draftsStore } from '$lib/core/drafts/store';
import { productClient } from '$lib/features/products/api';
import { inventoryClient } from '$lib/features/inventory/api';
import { cashClient } from '$lib/features/cash/api';
import { customerClient } from '$lib/features/customers/api';
import { vendorClient } from '$lib/features/vendors/api';
import { catalogoClient } from '$lib/features/catalogos/api';
import { purchaseClient } from '$lib/features/purchase/api';
import { reportsClient } from '$lib/features/reports/api';
import { pluginRegistry } from '$lib/core/plugins/registry';
import { taxorNotify } from '$lib/core/notify';
import { taxorCommands } from '$lib/core/commands';
import { taxorStatusBar } from '$lib/core/statusbar';

/**
 * Taxor Core SDK
 *
 * Base logica unificada y extensible para facturacion electronica,
 * inventarios, caja, clientes y gestion de borradores/proformas.
 * Los modulos de rubro (restaurante, ferreteria, etc.) se acoplan
 * como plugins sobre esta base sin contaminar el nucleo.
 */
export const taxor = {
	version: '1.0.0',
	name: 'taxor',

	// Facturacion y Comprobantes
	vouchers: voucherClient,

	// Borradores, Cotizaciones y Proformas
	drafts: draftsApi,
	draftsStore,

	// Catalogos Maestros y Existencias
	products: productClient,
	inventory: inventoryClient,
	catalogs: catalogoClient,

	// Punto de Venta y Cobranza
	cash: cashClient,
	customers: customerClient,
	vendors: vendorClient,
	purchases: purchaseClient,
	reports: reportsClient,

	// Sistema de Extension / Plugins estilo VS Code
	plugins: pluginRegistry,

	// Bus global de notificaciones (estilo vscode.window.showInformationMessage)
	notify: taxorNotify,

	// Registro de comandos del core (estilo vscode.commands)
	commands: taxorCommands,

	// Barra de estado del sistema (estilo vscode.window.createStatusBarItem)
	statusBar: taxorStatusBar
};

export type TaxorSDK = typeof taxor;

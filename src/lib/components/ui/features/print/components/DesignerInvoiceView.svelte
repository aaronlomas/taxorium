<script lang="ts">
	import InvoiceTemplate from './InvoiceTemplate.svelte';
	import SettingsInvoiceView from '../settings/SettingsInvoiceView.svelte';
	import type {
		PrintableInvoiceData,
		FooterLayout,
		LogoAlignX,
		LogoAlignY,
		LogoFit,
		LogoPosition,
		LogoShape,
		LogoSize,
		PrintTemplateKind,
		SalesDataLayout,
		SalesDetailsLayout,
		TextHeaderLayout,
		TotalsLayout,
		VoucherFringeLayout
	} from '../invoice/invoiceTypes';
	import { untrack } from 'svelte';
	import Scroll from '$lib/components/core/primitives/Scroll.svelte';
	import Tab, { type TabItem } from '$lib/components/core/primitives/data/Tab.svelte';
	import { templateEditor } from '$lib/features/print';
	import { companyLogo } from '$lib/features/companyLogo';

	const { editTemplateEnabled } = templateEditor;
	// Datos de prueba para FACTURA
	const initialFactura: PrintableInvoiceData = {
		formato: 'A4',
		tipo_comprobante: 'Factura Electrónica',
		serie_correlativo: 'F001-00000123',
		fecha_emision: '2023-10-25 14:30:00',
		empresa: {
			ruc: '20123456789',
			razon_social: 'MI EMPRESA EJEMPLO S.A.C.',
			direccion: 'Av. Las Palmas 123, Lima, Perú',
			sede: '0000 - Oficina Principal',
			ubigeo: '150101',
			telefono: '987 654 321',
			telefono2: '987 654 322',
			email: 'ventas@miempresa.com'
		},
		cliente: {
			tipo_doc: 'RUC',
			num_doc: '20987654321',
			nombre_o_razon_social: 'CLIENTE PRUEBA S.R.L.',
			direccion: 'Calle Falsa 456, Arequipa'
		},
		items: [
			{
				cantidad: 2,
				unidad: 'NIU',
				descripcion: 'Producto de prueba A',
				precio_unitario: 50.0,
				total: 100.0
			},
			{
				cantidad: 1,
				unidad: 'ZZ',
				descripcion: 'Servicio de mantenimiento B',
				precio_unitario: 136.0,
				total: 136.0
			}
		],
		totales: {
			moneda: 'PEN',
			gravado: 205.0,
			igv: 36.0,
			descuento: 5.0,
			total: 236.0,
			total_letras: 'DOSCIENTOS TREINTA Y SEIS Y 00/100 SOLES'
		},
		forma_pago: 'Efectivo - Contado',
		estado_pago: 'Pagado',
		info_adicional: 'Gracias por su compra.\nEntrega en mostrador.',
		hash_cpe: 'x8+ABcDeFgHiJkLmNoPqRsTuVwXyZ='
	};
	let dummyFactura = $state<PrintableInvoiceData>(structuredClone(initialFactura));

	// Datos de prueba para TICKET
	const initialTicket: PrintableInvoiceData = {
		formato: 'TICKET',
		tipo_comprobante: 'Boleta de Venta Electrónica',
		serie_correlativo: 'B001-00000456',
		fecha_emision: '2023-10-25 15:00:00',
		empresa: {
			ruc: '20123456789',
			razon_social: 'MI EMPRESA EJEMPLO S.A.C.',
			direccion: 'Av. Las Palmas 123, Lima, Perú',
			sede: '0000 - Oficina Principal',
			ubigeo: '150101',
			telefono: '987 654 321',
			telefono2: '987 654 322',
			email: 'ventas@miempresa.com'
		},
		cliente: {
			tipo_doc: 'DNI',
			num_doc: '76543210',
			nombre_o_razon_social: 'JUAN PEREZ',
			direccion: 'Av. Siempre Viva 742'
		},
		items: [
			{
				cantidad: 1,
				unidad: 'NIU',
				descripcion: 'Producto de prueba C',
				precio_unitario: 25.0,
				total: 25.0
			}
		],
		totales: {
			moneda: 'PEN',
			gravado: 22.19,
			igv: 3.81,
			descuento: 1.0,
			total: 25.0,
			total_letras: 'VEINTICINCO Y 00/100 SOLES'
		},
		forma_pago: 'Efectivo - Contado',
		estado_pago: 'Pagado',
		info_adicional: 'Gracias por su compra.\nEntrega en mostrador.',
		hash_cpe: 'y9+BCdEfGhIjKkLmMNoPqRsTuVwXyZ='
	};
	let dummyTicket = $state<PrintableInvoiceData>(structuredClone(initialTicket));

	// Datos de prueba para BOLETA
	const initialBoleta: PrintableInvoiceData = {
		tipo_comprobante: 'Boleta de Venta Electrónica',
		serie_correlativo: 'B001-00000456',
		fecha_emision: '2023-10-25 15:00:00',
		empresa: {
			ruc: '20123456789',
			razon_social: 'MI EMPRESA EJEMPLO S.A.C.',
			direccion: 'Av. Las Palmas 123, Lima, Perú',
			sede: '0000 - Oficina Principal',
			ubigeo: '150101',
			telefono: '987 654 321',
			telefono2: '987 654 322',
			email: 'ventas@miempresa.com'
		},
		cliente: {
			tipo_doc: 'DNI',
			num_doc: '76543210',
			nombre_o_razon_social: 'JUAN PEREZ',
			direccion: 'Av. Siempre Viva 742'
		},
		items: [
			{
				cantidad: 1,
				unidad: 'NIU',
				descripcion: 'Producto de prueba C',
				precio_unitario: 25.0,
				total: 25.0
			}
		],
		totales: {
			moneda: 'PEN',
			gravado: 22.19,
			igv: 3.81,
			descuento: 1.0,
			total: 25.0,
			total_letras: 'VEINTICINCO Y 00/100 SOLES'
		},
		forma_pago: 'Efectivo - Contado',
		estado_pago: 'Pagado',
		info_adicional: 'Gracias por su compra.\nEntrega en mostrador.',
		hash_cpe: 'y9+BCdEfGhIjKkLmMNoPqRsTuVwXyZ='
	};
	let dummyBoleta = $state<PrintableInvoiceData>(structuredClone(initialBoleta));

	let tipoPrueba = $state<PrintTemplateKind>('ticket');
	let dummyData = $state<PrintableInvoiceData>(structuredClone(initialTicket));

	$effect(() => {
		dummyData =
			tipoPrueba === 'factura' ? dummyFactura : tipoPrueba === 'boleta' ? dummyBoleta : dummyTicket;
	});

	// El diseñador usa el logo real de la empresa para que los cambios de forma,
	// posición y tamaño de SttsLogo se vean aplicados sobre la imagen correcta.
	$effect(() => {
		const logoUrl = $companyLogo ?? undefined;

		untrack(() => {
			dummyFactura = {
				...dummyFactura,
				empresa: { ...dummyFactura.empresa, logo_url: logoUrl }
			};
			dummyBoleta = {
				...dummyBoleta,
				empresa: { ...dummyBoleta.empresa, logo_url: logoUrl }
			};
			dummyTicket = {
				...dummyTicket,
				empresa: { ...dummyTicket.empresa, logo_url: logoUrl }
			};
		});
	});

	let logoPosition = $state<LogoPosition>('top');
	let logoShape = $state<LogoShape>('circle');
	let logoSize = $state<LogoSize>('md');
	let logoFit = $state<LogoFit>('cover');
	let logoAlignX = $state<LogoAlignX>('center');
	let logoAlignY = $state<LogoAlignY>('center');
	let logoBordered = $state<boolean>(true);
	let logoWidth = $state<number | undefined>(undefined);
	let logoHeight = $state<number | undefined>(undefined);
	let textHeaderLayout = $state<TextHeaderLayout>();
	let voucherFringeLayout = $state<VoucherFringeLayout>();
	let salesDataLayout = $state<SalesDataLayout>();
	let salesDetailsLayouts = $state<Record<PrintTemplateKind, SalesDetailsLayout | undefined>>({
		factura: undefined,
		boleta: undefined,
		ticket: undefined
	});
	let totalsLayouts = $state<Record<PrintTemplateKind, TotalsLayout | undefined>>({
		factura: undefined,
		boleta: undefined,
		ticket: undefined
	});
	let footerLayout = $state<FooterLayout>();

	const PRINT_TAB_ITEMS: readonly TabItem[] = [
		{ label: 'Ver Factura', value: 'factura' },
		{ label: 'Ver Boleta', value: 'boleta' },
		{ label: 'Ver Ticket', value: 'ticket' }
	];
</script>

<div class="flex h-full flex-col bg-brand-bg-secondary text-brand-text-primary">
	<div class="flex items-center justify-between rounded-b bg-brand-bg-primary p-2">
		<!-- TITULO Y DESCRIPCION -->
		<div>
			<h1 class="text-xl font-bold text-blue-400">Plantillas</h1>
		</div>
		<Tab
			items={PRINT_TAB_ITEMS}
			value={tipoPrueba}
			onChange={(value) => (tipoPrueba = value as PrintTemplateKind)}
			size="md"
			class="w-full max-w-100"
		/>
	</div>

	<!-- Contenedor scrolleable que muestra el template en el centro -->

	<div
		class="grid min-h-0 flex-1 grid-rows-[minmax(0,1fr)] {$editTemplateEnabled
			? 'grid-cols-[1fr_240px]'
			: 'grid-cols-1'} py-1"
	>
		<Scroll orientation="both" class="min-h-0 min-w-0" contentClass="w-max min-w-full">
			<!-- Envolvemos el template para aislarlo visualmente -->
			<div class="w-full">
				<InvoiceTemplate
					data={dummyData}
					template={tipoPrueba}
					{logoPosition}
					{logoShape}
					{logoSize}
					{logoFit}
					{logoAlignX}
					{logoAlignY}
					{logoBordered}
					{logoWidth}
					{logoHeight}
					{textHeaderLayout}
					{voucherFringeLayout}
					{salesDataLayout}
					salesDetailsLayout={salesDetailsLayouts[tipoPrueba]}
					totalsLayout={totalsLayouts[tipoPrueba]}
					{footerLayout}
				/>
			</div>
		</Scroll>
		{#if $editTemplateEnabled}
			<!-- Panel de controles de edición -->
			<div
				class="flex h-full min-h-0 w-full flex-col rounded border border-brand-border bg-brand-bg-secondary p-1 text-sm text-brand-text-secondary"
			>
				<h1 class="text-center">Ajustes de Plantilla</h1>

				<SettingsInvoiceView
					bind:data={dummyData}
					template={tipoPrueba}
					bind:logoPosition
					bind:logoShape
					bind:logoSize
					bind:logoFit
					bind:logoAlignX
					bind:logoAlignY
					bind:logoBordered
					bind:logoWidth
					bind:logoHeight
					bind:textHeaderLayout
					bind:voucherFringeLayout
					bind:salesDataLayout
					bind:salesDetailsLayout={salesDetailsLayouts[tipoPrueba]}
					bind:totalsLayout={totalsLayouts[tipoPrueba]}
					bind:footerLayout
				/>
			</div>
		{/if}
	</div>
</div>

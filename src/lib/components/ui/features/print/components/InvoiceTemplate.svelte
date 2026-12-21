<script lang="ts">
	import type { Snippet } from 'svelte';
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
	import InvoiceHeaderView from './InvoiceHeaderView.svelte';
	import InvoiceCustomerInfo from './InvoiceCustomerInfo.svelte';
	import InvoiceItemsTable from './InvoiceItemsTable.svelte';
	import InvoiceTotals from './InvoiceTotals.svelte';
	import InvoiceFooter from './InvoiceFooter.svelte';

	interface Props {
		/** Estructura JSON unificada de comprobante */
		data: PrintableInvoiceData;
		/** Plantilla del logo. Si se omite, se infiere del comprobante. */
		template?: PrintTemplateKind;
		/** Posición del logo. Si se omite, se usa el layout guardado en el comprobante. */
		logoPosition?: LogoPosition;
		/** Forma del logo. Si se omite, se usa el layout guardado en el comprobante. */
		logoShape?: LogoShape;
		/** Tamaño del logo. Si se omite, se usa el layout guardado en el comprobante. */
		logoSize?: LogoSize;
		/** Ajuste del logo dentro del contenedor (`cover` | `fill`). */
		logoFit?: LogoFit;
		/** Enfoque horizontal cuando `logoFit === 'cover'`. */
		logoAlignX?: LogoAlignX;
		/** Enfoque vertical cuando `logoFit === 'cover'`. */
		logoAlignY?: LogoAlignY;
		/** Indica si el contenedor del logo muestra borde. */
		logoBordered?: boolean;
		/** Ancho personalizado en px. Si se omite, se usa el layout guardado. */
		logoWidth?: number;
		/** Alto personalizado en px. Si se omite, se usa el layout guardado. */
		logoHeight?: number;
		/** Configuración del encabezado de texto. Si se omite, se resuelve del comprobante. */
		textHeaderLayout?: TextHeaderLayout;
		/** Configuración de la franja del comprobante. Si se omite, se resuelve del comprobante. */
		voucherFringeLayout?: VoucherFringeLayout;
		/** Configuración de los datos de venta. Si se omite, se resuelve del comprobante. */
		salesDataLayout?: SalesDataLayout;
		/** Configuración del detalle de venta. Si se omite, se resuelve del comprobante. */
		salesDetailsLayout?: SalesDetailsLayout;
		/** Configuración de la tabla de totales. Si se omite, se resuelve del comprobante. */
		totalsLayout?: TotalsLayout;
		/** Configuración del pie (solo ticket). Si se omite, se resuelve del comprobante. */
		footerLayout?: FooterLayout;

		// Extensiones opcionales por snippet
		extraInfo?: Snippet<[PrintableInvoiceData]>;
		headerSnippet?: Snippet<[PrintableInvoiceData]>;
		customerSnippet?: Snippet<[PrintableInvoiceData]>;
		itemsSnippet?: Snippet<[PrintableInvoiceData]>;
		totalsSnippet?: Snippet<[PrintableInvoiceData]>;
		footerSnippet?: Snippet<[PrintableInvoiceData]>;
	}

	const {
		data,
		template,
		logoPosition,
		logoShape,
		logoSize,
		logoFit,
		logoAlignX,
		logoAlignY,
		logoBordered,
		logoWidth,
		logoHeight,
		textHeaderLayout,
		voucherFringeLayout,
		salesDataLayout,
		salesDetailsLayout,
		totalsLayout,
		footerLayout,
		extraInfo,
		headerSnippet,
		customerSnippet,
		itemsSnippet,
		totalsSnippet,
		footerSnippet
	}: Props = $props();

	const isCreditNote = $derived(
		data.tipo_comprobante?.toLowerCase().includes('nota de crédito') ||
			data.tipo_comprobante?.toLowerCase().includes('nota de credito')
	);
	const isDebitNote = $derived(
		data.tipo_comprobante?.toLowerCase().includes('nota de débito') ||
			data.tipo_comprobante?.toLowerCase().includes('nota de debito')
	);
	const relatedDocument = $derived(data.documento_relacionado);
	const relatedDocumentLabel = $derived(
		isCreditNote
			? 'Documento que modifica'
			: isDebitNote
				? 'Documento que afecta'
				: 'Documento relacionado'
	);

	const getCurrencySymbol = (currency: string | undefined | null) => {
		const normalized = (currency ?? '').trim().toUpperCase();
		if (
			normalized === 'PEN' ||
			normalized === 'SOLES' ||
			normalized === 'S/.' ||
			normalized === 'S/'
		) {
			return 'S/';
		}
		if (
			normalized === 'USD' ||
			normalized === 'DOLARES' ||
			normalized === 'DÓLARES' ||
			normalized === '$'
		) {
			return '$';
		}
		if (normalized === 'EUR' || normalized === 'EUROS' || normalized === '€') {
			return '€';
		}
		return normalized || 'S/';
	};

	const currencySymbol = $derived(getCurrencySymbol(data.totales.moneda));
</script>

{#if data.formato === 'TICKET'}
	<!-- VISTA TICKET 80mm -->
	<div
		class="print-container print-container-ticket relative mx-auto bg-white p-3 text-xs text-black"
		style="width: 80mm;"
	>
		<!-- 1. Encabezado -->
		{#if headerSnippet}
			{@render headerSnippet(data)}
		{:else}
			<InvoiceHeaderView
				{data}
				{template}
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
			/>
		{/if}

		<!-- 2. Cliente y Emisión (incluye metadatos ej: MESA, MOZO) -->
		{#if customerSnippet}
			{@render customerSnippet(data)}
		{:else}
			<InvoiceCustomerInfo {data} {currencySymbol} {extraInfo} {salesDataLayout} />
		{/if}

		<!-- 3. Documento Relacionado (si aplica) -->
		{#if relatedDocument}
			<div class="my-2 rounded border border-amber-200 bg-amber-50 p-2 text-[10px] text-amber-900">
				<strong>{relatedDocumentLabel}:</strong>
				{relatedDocument.tipo}
				{relatedDocument.serie}-{relatedDocument.numero}
				{#if relatedDocument.motivo}
					<div class="mt-1">
						<strong>Motivo:</strong>
						{relatedDocument.motivo}
					</div>
				{/if}
			</div>
		{/if}

		<!-- 4. Detalle de Items -->
		{#if itemsSnippet}
			{@render itemsSnippet(data)}
		{:else}
			<InvoiceItemsTable {data} {salesDetailsLayout} />
		{/if}

		<!-- 5. Totales -->
		{#if totalsSnippet}
			{@render totalsSnippet(data)}
		{:else}
			<InvoiceTotals {data} {totalsLayout} />
		{/if}

		<!-- 6. Footer (Letras, QR, Hash, Resolucion) -->
		{#if footerSnippet}
			{@render footerSnippet(data)}
		{:else}
			<InvoiceFooter {data} {footerLayout} />
		{/if}
	</div>
{:else}
	<!-- VISTA COMPROBANTE A4 -->
	<div
		class="print-container print-container-a4 mx-auto max-w-4xl bg-white p-4 text-sm text-black shadow-lg"
	>
		<!-- 1. Encabezado -->
		{#if headerSnippet}
			{@render headerSnippet(data)}
		{:else}
			<InvoiceHeaderView
				{data}
				{template}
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
			/>
		{/if}

		<!-- 2. Cliente y Emisión -->
		{#if customerSnippet}
			{@render customerSnippet(data)}
		{:else}
			<InvoiceCustomerInfo {data} {currencySymbol} {extraInfo} {salesDataLayout} />
		{/if}

		<!-- 3. Documento Relacionado -->
		{#if relatedDocument}
			<div class="mb-4 rounded-md border border-amber-200 bg-amber-50 p-3 text-xs text-amber-900">
				<p class="mb-1 font-bold uppercase">{relatedDocumentLabel}:</p>
				<p>
					{relatedDocument.tipo}
					{relatedDocument.serie}-{relatedDocument.numero}
				</p>
				{#if relatedDocument.motivo}
					<p class="mt-1"><span class="font-semibold">Motivo:</span> {relatedDocument.motivo}</p>
				{/if}
			</div>
		{/if}

		<!-- 4. Detalle de Items -->
		{#if itemsSnippet}
			{@render itemsSnippet(data)}
		{:else}
			<InvoiceItemsTable {data} {salesDetailsLayout} />
		{/if}

		<!-- 5 y 6. Totales y Footer lado a lado -->
		<section class="flex items-start justify-between gap-8">
			{#if footerSnippet}
				{@render footerSnippet(data)}
			{:else}
				<InvoiceFooter {data} {footerLayout} />
			{/if}

			{#if totalsSnippet}
				{@render totalsSnippet(data)}
			{:else}
				<InvoiceTotals {data} {totalsLayout} />
			{/if}
		</section>
	</div>
{/if}

<style>
	.print-container {
		font-family:
			ui-sans-serif, system-ui, sans-serif, 'Apple Color Emoji', 'Segoe UI Emoji',
			'Segoe UI Symbol', 'Noto Color Emoji';
	}

	@media print {
		:global(html),
		:global(body) {
			background: white !important;
			margin: 0 !important;
			padding: 0 !important;
		}
		:global(.no-print) {
			display: none !important;
		}
		.print-container {
			box-shadow: none !important;
		}
		.print-container-ticket {
			margin: 0 !important;
			padding: 2mm !important;
			width: 80mm !important;
			max-width: 80mm !important;
		}
		.print-container-a4 {
			max-width: 100% !important;
			padding: 0 !important;
			margin: 0 !important;
		}
	}
</style>

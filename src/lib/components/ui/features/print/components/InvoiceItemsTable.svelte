<script lang="ts">
	import type { PrintableInvoiceData, SalesDetailsLayout } from '../invoice/invoiceTypes';
	import { getPaperKindForTemplate, getTemplateKindFromPrintable } from '../invoice/logoLayout';
	import { resolveSalesDetailsLayout } from '../invoice/salesDetailsLayout';

	interface Props {
		data: PrintableInvoiceData;
		/** Configuración del detalle. Si se omite, se resuelve del comprobante. */
		salesDetailsLayout?: SalesDetailsLayout;
	}

	let { data, salesDetailsLayout }: Props = $props();

	const activeTemplate = $derived(getTemplateKindFromPrintable(data));
	const resolvedDetails = $derived(
		salesDetailsLayout ??
			resolveSalesDetailsLayout(
				activeTemplate,
				getPaperKindForTemplate(activeTemplate),
				data.empresa.sales_details_layout
			)
	);

	const columnsStyle = $derived(
		`font-size: ${resolvedDetails.columnsSize}px; font-weight: ${resolvedDetails.columnsBold ? 700 : 400};`
	);
	const contentStyle = $derived(
		`font-size: ${resolvedDetails.contentSize}px; font-weight: ${resolvedDetails.contentBold ? 700 : 400};`
	);
	const contentTotalStyle = $derived(
		`font-size: ${resolvedDetails.contentSize}px; font-weight: ${resolvedDetails.contentBold ? 700 : activeTemplate === 'ticket' ? 400 : 600};`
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

	const formatCurrency = (val: number | undefined, currency: string) => {
		const symbol = getCurrencySymbol(currency);
		return `${symbol} ${(val ?? 0).toFixed(2)}`;
	};
</script>

{#if data.formato === 'TICKET'}
	<!-- DETALLE ITEMS (TICKET 80mm) -->
	<section class="black border-b">
		<table class="w-full text-left">
			<thead>
				<tr class="border-y border-black" style={columnsStyle}>
					<th class="text-center">CANT.</th>
					<th class="text-center">UND.</th>
					<th class="text-center">DESCRIPCIÓN</th>
					<th class="text-center">P.UNIT</th>
					<th class="text-center">TOTAL</th>
				</tr>
			</thead>
			<tbody>
				{#each data.items as item}
					<tr style={contentStyle}>
						<td class="py-1 align-top">{item.cantidad}</td>
						<td class="py-1 align-top">{item.unidad}</td>
						<td class="py-1 align-top">{item.descripcion}</td>
						<td class="py-1 align-top">{(item.precio_unitario ?? 0).toFixed(2)}</td>
						<td class="py-1 text-right align-top" style={contentTotalStyle}
							>{formatCurrency(item.total, data.totales.moneda)}</td
						>
					</tr>
				{/each}
			</tbody>
		</table>
	</section>
{:else}
	<!-- DETALLE DE ITEMS (A4) -->
	<section class="mb-6">
		<table class="w-full border-collapse text-left">
			<thead>
				<tr class="bg-neutral-800 text-white" style={columnsStyle}>
					<th class="w-16 px-3 py-2 text-center">Cant.</th>
					<th class="w-16 px-3 py-2 text-center">Und.</th>
					<th class="px-3 py-2">Descripción</th>
					<th class="w-28 px-3 py-2 text-right">P. Unitario</th>
					<th class="w-28 px-3 py-2 text-right">Total</th>
				</tr>
			</thead>
			<tbody>
				{#each data.items as item}
					<tr class="border-b border-neutral-200" style={contentStyle}>
						<td class="px-3 py-2 text-center">{item.cantidad}</td>
						<td class="px-3 py-2 text-center text-neutral-500">{item.unidad}</td>
						<td class="px-3 py-2">{item.descripcion}</td>
						<td class="px-3 py-2 text-right"
							>{formatCurrency(item.precio_unitario, data.totales.moneda)}</td
						>
						<td class="px-3 py-2 text-right" style={contentTotalStyle}
							>{formatCurrency(item.total, data.totales.moneda)}</td
						>
					</tr>
				{/each}
			</tbody>
		</table>
	</section>
{/if}

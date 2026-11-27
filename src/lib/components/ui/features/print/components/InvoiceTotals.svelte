<script lang="ts">
	import type { PrintableInvoiceData } from '../invoice/invoiceTypes';

	interface Props {
		data: PrintableInvoiceData;
	}

	let { data }: Props = $props();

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

	const totalExonerado = $derived.by(() => {
		if (data.totales.exonerado !== undefined && data.totales.exonerado > 0) {
			return data.totales.exonerado;
		}
		if (
			(data.totales.gravado ?? 0) === 0 &&
			(data.totales.igv ?? 0) === 0 &&
			(data.totales.inafecto ?? 0) === 0 &&
			(data.totales.gratuito ?? 0) === 0 &&
			(data.totales.total ?? 0) > 0
		) {
			return data.totales.total;
		}
		return data.totales.exonerado ?? 0;
	});

	/**
	 * SUBTOTAL = valor de venta antes de impuestos, igual que en el panel de
	 * ventas (`baseImponibleTotal`). Incluye gravado, exonerado e inafecto;
	 * excluye IGV, ICBPER y operaciones gratuitas.
	 */
	const subtotal = $derived(
		Math.round(
			((data.totales.gravado ?? 0) + totalExonerado + (data.totales.inafecto ?? 0)) * 100
		) / 100
	);

	const icbper = $derived(Math.round((data.totales.icbper ?? 0) * 100) / 100);

	const formatCurrency = (val: number | undefined, currency: string) => {
		const symbol = getCurrencySymbol(currency);
		return `${symbol} ${(val ?? 0).toFixed(2)}`;
	};
</script>

{#if data.formato === 'TICKET'}
	<!-- TOTALES TICKET 80mm -->
	<section>
		<table class="flex w-full justify-end border-b border-neutral-400 text-xs">
			<tbody>
				<tr class="grid grid-cols-[2fr_auto_1fr] gap-4">
					<td class="text-right font-semibold">SUBTOTAL:</td>
					<td class="text-right">{currencySymbol}</td>
					<td class="text-right">{subtotal.toFixed(2)}</td>
				</tr>
				{#if data.totales.descuento && data.totales.descuento > 0}
					<tr class="grid grid-cols-[2fr_auto_1fr] gap-4">
						<td class="text-left font-medium">DESC</td>
						<td class="text-right">{currencySymbol}</td>
						<td class="text-right">{(data.totales.descuento ?? 0).toFixed(2)}</td>
					</tr>
				{/if}
				<tr class="grid grid-cols-[2fr_auto_1fr] gap-4">
					<td class="text-left">OP. GRATUITAS</td>
					<td class="text-right">{currencySymbol}</td>
					<td class="text-right">{(data.totales.gratuito ?? 0).toFixed(2)}</td>
				</tr>
				<tr class="grid grid-cols-[2fr_auto_1fr] gap-4">
					<td class="text-left">OP. INAFECTA</td>
					<td class="text-right">{currencySymbol}</td>
					<td class="text-right">{(data.totales.inafecto ?? 0).toFixed(2)}</td>
				</tr>
				<tr class="grid grid-cols-[2fr_auto_1fr] gap-4">
					<td class="text-left">OP. GRAVADA</td>
					<td class="text-right">{currencySymbol}</td>
					<td class="text-right">{(data.totales.gravado ?? 0).toFixed(2)}</td>
				</tr>
				<tr class="grid grid-cols-[2fr_auto_1fr] gap-4">
					<td class="text-left">OP. EXONERADA</td>
					<td class="text-right">{currencySymbol}</td>
					<td class="text-right">{totalExonerado.toFixed(2)}</td>
				</tr>
				<tr class="grid grid-cols-[2fr_auto_1fr] gap-4">
					<td class="text-left">IGV 18%</td>
					<td class="text-right">{currencySymbol}</td>
					<td class="text-right">{(data.totales.igv ?? 0).toFixed(2)}</td>
				</tr>
				<tr class="grid grid-cols-[2fr_auto_1fr] gap-4">
					<td class="text-left">TOTAL ICBPER</td>
					<td class="text-right">{currencySymbol}</td>
					<td class="text-right">{icbper.toFixed(2)}</td>
				</tr>
				<tr class="grid grid-cols-[2fr_auto_1fr] gap-4 text-xs font-bold">
					<td class="text-left">IMPORTE TOTAL</td>
					<td class="text-right">{currencySymbol}</td>
					<td class="text-right">{(data.totales.total ?? 0).toFixed(2)}</td>
				</tr>
			</tbody>
		</table>
	</section>
{:else}
	<!-- TABLA DE TOTALES A4 -->
	<div class="w-64">
		<table class="w-full text-sm">
			<tbody>
				<tr>
					<td class="text-right font-semibold">SUBTOTAL:</td>
					<td class="text-right">{formatCurrency(subtotal, data.totales.moneda)}</td>
				</tr>
				{#if data.totales.descuento && data.totales.descuento > 0}
					<tr>
						<td class="text-right font-semibold">Descuentos:</td>
						<td class="text-right">{formatCurrency(data.totales.descuento, data.totales.moneda)}</td
						>
					</tr>
				{/if}
				<tr>
					<td class="text-right font-semibold">Op. Gratuitas:</td>
					<td class="text-right">{formatCurrency(data.totales.gratuito, data.totales.moneda)}</td>
				</tr>
				<tr>
					<td class="py-1 text-right font-semibold">Op. Inafectas:</td>
					<td class="text-right">{formatCurrency(data.totales.inafecto, data.totales.moneda)}</td>
				</tr>
				<tr>
					<td class="text-right font-semibold">Op. Gravadas:</td>
					<td class="text-right">{formatCurrency(data.totales.gravado, data.totales.moneda)}</td>
				</tr>
				<tr>
					<td class="text-right font-semibold">Op. Exoneradas:</td>
					<td class="text-right">{formatCurrency(totalExonerado, data.totales.moneda)}</td>
				</tr>
				<tr>
					<td class="text-right font-semibold">IGV (18%):</td>
					<td class="text-right">{formatCurrency(data.totales.igv, data.totales.moneda)}</td>
				</tr>
				<tr>
					<td class="text-right font-semibold">TOTAL ICBPER:</td>
					<td class="text-right">{formatCurrency(icbper, data.totales.moneda)}</td>
				</tr>
				<tr class="border-t-2 border-neutral-800 text-lg">
					<td class="py-2 text-right font-bold">TOTAL:</td>
					<td class="py-2 text-right font-bold"
						>{formatCurrency(data.totales.total, data.totales.moneda)}</td
					>
				</tr>
			</tbody>
		</table>
	</div>
{/if}

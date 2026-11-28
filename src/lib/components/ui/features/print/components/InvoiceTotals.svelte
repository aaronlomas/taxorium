<script lang="ts">
	import type { PrintableInvoiceData, TotalsLayout } from '../invoice/invoiceTypes';
	import { getPaperKindForTemplate, getTemplateKindFromPrintable } from '../invoice/logoLayout';
	import { resolveTotalsLayout, type TotalsSectionKey } from '../invoice/totalsLayout';

	interface Props {
		data: PrintableInvoiceData;
		/** Configuración de totales. Si se omite, se resuelve del comprobante. */
		totalsLayout?: TotalsLayout;
	}

	let { data, totalsLayout }: Props = $props();

	const activeTemplate = $derived(getTemplateKindFromPrintable(data));
	const resolvedTotals = $derived(
		totalsLayout ??
			resolveTotalsLayout(
				activeTemplate,
				getPaperKindForTemplate(activeTemplate),
				data.empresa.totals_layout
			)
	);

	/** El ticket mantiene las etiquetas normales; el A4 conserva su seminegrita. */
	const styleFor = (key: TotalsSectionKey) => {
		const fallbackWeight = activeTemplate === 'ticket' ? (key === 'subtotal' ? 600 : 400) : 600;
		return `font-size: ${resolvedTotals[`${key}Size`]}px; font-weight: ${resolvedTotals[`${key}Bold`] ? 700 : fallbackWeight};`;
	};

	const styles = $derived({
		subtotal: styleFor('subtotal'),
		descuento: styleFor('descuento'),
		gratuito: styleFor('gratuito'),
		inafecto: styleFor('inafecto'),
		gravado: styleFor('gravado'),
		exonerado: styleFor('exonerado'),
		igv: styleFor('igv'),
		total: styleFor('total'),
		icbper: styleFor('icbper')
	});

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
		<table class="flex w-full justify-end border-b border-black text-xs">
			<tbody>
				<tr class="grid grid-cols-[2fr_auto_1fr] gap-4" style={styles.subtotal}>
					<td class="text-right">SUBTOTAL:</td>
					<td class="text-right">{currencySymbol}</td>
					<td class="text-right">{subtotal.toFixed(2)}</td>
				</tr>
				{#if data.totales.descuento && data.totales.descuento > 0}
					<tr class="grid grid-cols-[2fr_auto_1fr] gap-4" style={styles.descuento}>
						<td class="text-left">DESC</td>
						<td class="text-right">{currencySymbol}</td>
						<td class="text-right">{(data.totales.descuento ?? 0).toFixed(2)}</td>
					</tr>
				{/if}
				<tr class="grid grid-cols-[2fr_auto_1fr] gap-4" style={styles.gratuito}>
					<td class="text-left">OP. GRATUITAS</td>
					<td class="text-right">{currencySymbol}</td>
					<td class="text-right">{(data.totales.gratuito ?? 0).toFixed(2)}</td>
				</tr>
				<tr class="grid grid-cols-[2fr_auto_1fr] gap-4" style={styles.inafecto}>
					<td class="text-left">OP. INAFECTA</td>
					<td class="text-right">{currencySymbol}</td>
					<td class="text-right">{(data.totales.inafecto ?? 0).toFixed(2)}</td>
				</tr>
				<tr class="grid grid-cols-[2fr_auto_1fr] gap-4" style={styles.gravado}>
					<td class="text-left">OP. GRAVADA</td>
					<td class="text-right">{currencySymbol}</td>
					<td class="text-right">{(data.totales.gravado ?? 0).toFixed(2)}</td>
				</tr>
				<tr class="grid grid-cols-[2fr_auto_1fr] gap-4" style={styles.exonerado}>
					<td class="text-left">OP. EXONERADA</td>
					<td class="text-right">{currencySymbol}</td>
					<td class="text-right">{totalExonerado.toFixed(2)}</td>
				</tr>
				<tr class="grid grid-cols-[2fr_auto_1fr] gap-4" style={styles.igv}>
					<td class="text-left">IGV 18%</td>
					<td class="text-right">{currencySymbol}</td>
					<td class="text-right">{(data.totales.igv ?? 0).toFixed(2)}</td>
				</tr>
				<tr class="grid grid-cols-[2fr_auto_1fr] gap-4" style={styles.icbper}>
					<td class="text-left">TOTAL ICBPER</td>
					<td class="text-right">{currencySymbol}</td>
					<td class="text-right">{icbper.toFixed(2)}</td>
				</tr>
				<tr class="grid grid-cols-[2fr_auto_1fr] gap-4" style={styles.total}>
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
				<tr style={styles.subtotal}>
					<td class="text-right">SUBTOTAL:</td>
					<td class="text-right">{formatCurrency(subtotal, data.totales.moneda)}</td>
				</tr>
				{#if data.totales.descuento && data.totales.descuento > 0}
					<tr style={styles.descuento}>
						<td class="text-right">Descuentos:</td>
						<td class="text-right">{formatCurrency(data.totales.descuento, data.totales.moneda)}</td
						>
					</tr>
				{/if}
				<tr style={styles.gratuito}>
					<td class="text-right">Op. Gratuitas:</td>
					<td class="text-right">{formatCurrency(data.totales.gratuito, data.totales.moneda)}</td>
				</tr>
				<tr style={styles.inafecto}>
					<td class="py-1 text-right">Op. Inafectas:</td>
					<td class="text-right">{formatCurrency(data.totales.inafecto, data.totales.moneda)}</td>
				</tr>
				<tr style={styles.gravado}>
					<td class="text-right">Op. Gravadas:</td>
					<td class="text-right">{formatCurrency(data.totales.gravado, data.totales.moneda)}</td>
				</tr>
				<tr style={styles.exonerado}>
					<td class="text-right">Op. Exoneradas:</td>
					<td class="text-right">{formatCurrency(totalExonerado, data.totales.moneda)}</td>
				</tr>
				<tr style={styles.igv}>
					<td class="text-right">IGV (18%):</td>
					<td class="text-right">{formatCurrency(data.totales.igv, data.totales.moneda)}</td>
				</tr>
				<tr style={styles.icbper}>
					<td class="text-right">TOTAL ICBPER:</td>
					<td class="text-right">{formatCurrency(icbper, data.totales.moneda)}</td>
				</tr>
				<tr class="border-t-2 border-neutral-800" style={styles.total}>
					<td class="py-2 text-right">TOTAL:</td>
					<td class="py-2 text-right">{formatCurrency(data.totales.total, data.totales.moneda)}</td>
				</tr>
			</tbody>
		</table>
	</div>
{/if}

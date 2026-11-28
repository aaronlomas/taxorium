<script lang="ts">
	import type { FooterLayout, PrintableInvoiceData } from '../invoice/invoiceTypes';
	import { getPaperKindForTemplate, getTemplateKindFromPrintable } from '../invoice/logoLayout';
	import { resolveFooterLayout } from '../invoice/footerLayout';
	import { buildInvoiceQrString } from '../invoice/invoiceQr';
	import QrCode from './QrCode.svelte';

	interface Props {
		data: PrintableInvoiceData;
		qrValue?: string;
		/** Configuración del pie. Solo se aplica en la vista ticket. */
		footerLayout?: FooterLayout;
	}

	let { data, qrValue: qrValueProp, footerLayout }: Props = $props();

	const qrValue = $derived(qrValueProp ?? data.qr_code_data ?? buildInvoiceQrString(data));

	const activeTemplate = $derived(getTemplateKindFromPrintable(data));
	const resolvedFooter = $derived(
		footerLayout ??
			resolveFooterLayout(
				activeTemplate,
				getPaperKindForTemplate(activeTemplate),
				data.empresa.footer_layout
			)
	);

	const amountStyle = $derived(
		`font-size: ${resolvedFooter.amountSize}px; font-weight: ${resolvedFooter.amountBold ? 700 : 400};`
	);
	const qrPosition = $derived(resolvedFooter.qrPosition);

	/** Centrado: QR arriba del texto. Izquierda/derecha: QR y texto en la misma fila. */
	const ticketRowClass = $derived(
		qrPosition === 'center' ? 'flex-col items-center' : 'flex-row items-center gap-2'
	);
	const ticketQrFirst = $derived(qrPosition !== 'right');
	const legalTextClass = $derived(
		qrPosition === 'left'
			? 'min-w-0 flex-1 text-left'
			: qrPosition === 'right'
				? 'min-w-0 flex-1 text-right'
				: 'mt-1 w-full text-center'
	);
</script>

{#snippet ticketQr()}
	{#if qrValue}
		<QrCode value={qrValue} size={resolvedFooter.qrSize} class="bg-white" />
	{/if}
{/snippet}

{#if data.formato === 'TICKET'}
	<!-- FOOTER TICKET (80mm) -->
	<footer class="mt-2 flex flex-col gap-2 text-center">
		{#if data.totales.total_letras}
			<p style={amountStyle}>SON: {data.totales.total_letras}</p>
		{/if}

		<div class="flex w-full {ticketRowClass}">
			{#if ticketQrFirst}
				{@render ticketQr()}
			{/if}

			<div class="text-[10px] text-black {legalTextClass}">
				<p><strong>Representación impresa del Comprobante Electrónico.</strong></p>
				<p><strong>"Bienes transferidos en la Amazonía para ser consumidos en la misma"</strong></p>
				<p>
					Consulte su validéz en https://e-consulta.sunat.gob.pe/ol-ti-itconsvalicpe/ConsValiCpe.htm
				</p>
			</div>

			{#if !ticketQrFirst}
				{@render ticketQr()}
			{/if}
		</div>
	</footer>
{:else}
	<!-- FOOTER A4 (Info extra: QR, Hash, Letras) -->
	<div class="flex flex-1 flex-col gap-4">
		{#if data.totales.total_letras}
			<div class="text-sm">
				<span class="font-bold">SON:</span>
				{data.totales.total_letras}
			</div>
		{/if}

		<div class="mt-4 flex items-center gap-4">
			{#if qrValue}
				<QrCode value={qrValue} size={112} class="bg-white" />
			{/if}
			<div class="flex flex-col gap-1 text-xs text-black">
				<p>Bienes transferidos en la Amazonía para ser consumidos en la misma</p>
				{#if data.resolucion_sunat}
					<p>{data.resolucion_sunat}</p>
				{:else}
					<p>Representación impresa del Comprobante de Pago Electrónico.</p>
				{/if}
				<p>Consulte su comprobante en <strong>taxorium.app/consultas</strong></p>
			</div>
		</div>
	</div>
{/if}

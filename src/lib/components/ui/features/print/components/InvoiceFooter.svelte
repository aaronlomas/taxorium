<script lang="ts">
	import type { PrintableInvoiceData } from '../invoice/invoiceTypes';
	import { buildInvoiceQrString } from '../invoice/invoiceQr';
	import QrCode from './QrCode.svelte';

	interface Props {
		data: PrintableInvoiceData;
		qrValue?: string;
	}

	let { data, qrValue: qrValueProp }: Props = $props();

	const qrValue = $derived(
		qrValueProp ?? data.qr_code_data ?? buildInvoiceQrString(data)
	);
</script>

{#if data.formato === 'TICKET'}
	<!-- FOOTER TICKET (80mm) -->
	<footer class="mt-2 flex flex-col gap-2 text-center">
		{#if data.totales.total_letras}
			<p>SON: {data.totales.total_letras}</p>
		{/if}

		{#if qrValue}
			<QrCode value={qrValue} size={128} class="mx-auto bg-white" />
		{/if}

		<div class="mt-1 text-[10px] text-neutral-500">
			{#if data.hash_cpe}<p>Hash: {data.hash_cpe}</p>{/if}
			<p>Representación impresa del Comprobante Electrónico</p>
			<p>Consulte en taxorium.app/consultas</p>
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
			<div class="flex flex-col gap-1 text-xs text-neutral-500">
				{#if data.hash_cpe}
					<p><strong>Hash:</strong> {data.hash_cpe}</p>
				{/if}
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


<script lang="ts">
	import type { PrintableInvoiceData, SalesDataLayout } from '../invoice/invoiceTypes';
	import type { Snippet } from 'svelte';
	import { clienteTieneDocumento } from '$lib/features/customers';
	import { getPaperKindForTemplate, getTemplateKindFromPrintable } from '../invoice/logoLayout';
	import { resolveSalesDataLayout } from '../invoice/salesDataLayout';

	interface Props {
		data: PrintableInvoiceData;
		currencySymbol?: string;
		extraInfo?: Snippet<[PrintableInvoiceData]>;
		salesDataLayout?: SalesDataLayout;
	}

	let { data, currencySymbol = 'S/', extraInfo, salesDataLayout }: Props = $props();

	const activeTemplate = $derived(getTemplateKindFromPrintable(data));
	/** Clientes Varios no tiene DNI: no se imprime la fila del documento. */
	const conDocumento = $derived(clienteTieneDocumento(data.cliente.tipo_doc, data.cliente.num_doc));
	const resolvedSalesData = $derived(
		salesDataLayout ??
			resolveSalesDataLayout(
				activeTemplate,
				getPaperKindForTemplate(activeTemplate),
				data.empresa.sales_data_layout
			)
	);
	/** La información adicional solo aparece si el usuario escribió algo. */
	const observaciones = $derived(data.info_adicional?.trim() ?? '');

	const sectionStyle = $derived(
		`font-size: ${resolvedSalesData.size}px; font-weight: ${resolvedSalesData.bold ? 700 : 400};`
	);
	/** Las etiquetas A4 conservan su peso semibold cuando la negrita está desactivada. */
	const labelStyle = $derived(`font-weight: ${resolvedSalesData.bold ? 700 : 600};`);
	const observacionesTitleStyle = $derived(
		`font-size: ${resolvedSalesData.observacionesTitleSize}px; font-weight: ${resolvedSalesData.observacionesTitleBold ? 700 : activeTemplate === 'ticket' ? 500 : 600};`
	);
	const observacionesContentStyle = $derived(
		`font-size: ${resolvedSalesData.observacionesContentSize}px; font-weight: ${resolvedSalesData.observacionesContentBold ? 700 : 400};`
	);
</script>

{#if data.formato === 'TICKET'}
	<!-- DATOS CLIENTE Y EMISIÓN (TICKET 80mm) -->
	<section class="grid grid-cols-2 py-2 leading-tight" style={sectionStyle}>
		<p>Fecha de Emisión:</p>
		<p>{data.fecha_emision}</p>
		{#if data.tipo_cambio}
			<p>Tipo de Cambio:</p>
			<p>{data.tipo_cambio.toFixed(2)}</p>
		{/if}
		<p>Cliente:</p>
		<p>{data.cliente.nombre_o_razon_social}</p>
		{#if conDocumento}
			<p>{data.cliente.tipo_doc}:</p>
			<p>{data.cliente.num_doc}</p>
		{/if}
		{#if data.cliente.direccion}
			<p>Dirección:</p>
			<p>{data.cliente.direccion}</p>
		{/if}
		<p>Forma de Pago:</p>
		<p>{data.forma_pago ?? '-'}</p>
		{#if data.metadatos && data.metadatos.length > 0}
			{#each data.metadatos as meta}
				<p>{meta.label}:</p>
				<p>{meta.value}</p>
			{/each}
		{/if}
		{#if data.estado_pago}
			<p>Estado:</p>
			<p>{data.estado_pago}</p>
		{/if}
		{#if observaciones}
			<p class="col-span-2 mt-1 border-t border-neutral-400" style={observacionesTitleStyle}>
				Observaciones:
			</p>
			<p class="col-span-2 whitespace-pre-line" style={observacionesContentStyle}>
				{observaciones}
			</p>
		{/if}
		{#if extraInfo}
			{@render extraInfo(data)}
		{/if}
	</section>
{:else}
	<!-- DATOS DEL CLIENTE Y EMISIÓN (A4) -->
	<section class="mb-6 grid grid-cols-2 gap-4" style={sectionStyle}>
		<div>
			<h2 class="mb-2 border-b border-neutral-300 text-xs font-bold text-neutral-500 uppercase">
				Adquiriente
			</h2>
			<p>
				<span class="font-semibold" style={labelStyle}>Señor(es):</span>
				{data.cliente.nombre_o_razon_social}
			</p>
			{#if conDocumento}
				<p>
					<span class="font-semibold" style={labelStyle}>{data.cliente.tipo_doc}:</span>
					{data.cliente.num_doc}
				</p>
			{/if}
			{#if data.cliente.direccion}
				<p>
					<span class="font-semibold" style={labelStyle}>Dirección:</span>
					{data.cliente.direccion}
				</p>
			{/if}
			{#if observaciones}
				<p>
					<span style={observacionesTitleStyle}>Observaciones:</span>
					<span class="whitespace-pre-line" style={observacionesContentStyle}>{observaciones}</span>
				</p>
			{/if}
		</div>
		<div>
			<h2 class="mb-2 border-b border-neutral-300 text-xs font-bold text-neutral-500 uppercase">
				Detalles de Emisión
			</h2>
			<p>
				<span class="font-semibold" style={labelStyle}>Fecha de Emisión:</span>
				{data.fecha_emision}
			</p>
			<p><span class="font-semibold" style={labelStyle}>Moneda:</span> {currencySymbol}</p>
			{#if data.tipo_cambio}
				<p>
					<span class="font-semibold" style={labelStyle}>Tipo de Cambio:</span>
					{data.tipo_cambio.toFixed(2)}
				</p>
			{/if}
			{#if data.forma_pago}
				<p>
					<span class="font-semibold" style={labelStyle}>Forma de Pago:</span>
					{data.forma_pago}
				</p>
			{/if}
			{#if data.estado_pago}
				<p><span class="font-semibold" style={labelStyle}>Estado:</span> {data.estado_pago}</p>
			{/if}
			{#if data.metadatos && data.metadatos.length > 0}
				{#each data.metadatos as meta}
					<p><span class="font-semibold" style={labelStyle}>{meta.label}:</span> {meta.value}</p>
				{/each}
			{/if}
			{#if extraInfo}
				{@render extraInfo(data)}
			{/if}
		</div>
	</section>
{/if}

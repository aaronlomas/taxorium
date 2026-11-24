<script lang="ts">
	import type { PrintableInvoiceData } from '../invoice/invoiceTypes';
	import type { Snippet } from 'svelte';

	interface Props {
		data: PrintableInvoiceData;
		currencySymbol?: string;
		extraInfo?: Snippet<[PrintableInvoiceData]>;
	}

	let { data, currencySymbol = 'S/', extraInfo }: Props = $props();
</script>

{#if data.formato === 'TICKET'}
	<!-- DATOS CLIENTE Y EMISIÓN (TICKET 80mm) -->
	<section class="grid grid-cols-2 py-2 text-[11px] leading-tight">
		<p>Fecha de Emisión:</p>
		<p>{data.fecha_emision}</p>
		{#if data.tipo_cambio}
			<p>Tipo de Cambio:</p>
			<p>{data.tipo_cambio.toFixed(2)}</p>
		{/if}
		<p>Cliente:</p>
		<p>{data.cliente.nombre_o_razon_social}</p>
		<p>{data.cliente.tipo_doc}:</p>
		<p>{data.cliente.num_doc}</p>
		{#if data.cliente.direccion}
			<p>Dirección:</p>
			<p>{data.cliente.direccion}</p>
		{/if}
		<p>Forma de Pago:</p>
		<p>{data.forma_pago ?? '-'}</p>
		{#if data.estado_pago}
			<p>Estado:</p>
			<p>{data.estado_pago}</p>
		{/if}
		{#if data.metadatos && data.metadatos.length > 0}
			{#each data.metadatos as meta}
				<p>{meta.label}:</p>
				<p>{meta.value}</p>
			{/each}
		{/if}
		{#if extraInfo}
			{@render extraInfo(data)}
		{/if}
	</section>
{:else}
	<!-- DATOS DEL CLIENTE Y EMISIÓN (A4) -->
	<section class="mb-6 grid grid-cols-2 gap-4">
		<div>
			<h2 class="mb-2 border-b border-neutral-300 text-xs font-bold text-neutral-500 uppercase">
				Adquiriente
			</h2>
			<p><span class="font-semibold">Señor(es):</span> {data.cliente.nombre_o_razon_social}</p>
			<p><span class="font-semibold">{data.cliente.tipo_doc}:</span> {data.cliente.num_doc}</p>
			{#if data.cliente.direccion}
				<p><span class="font-semibold">Dirección:</span> {data.cliente.direccion}</p>
			{/if}
		</div>
		<div>
			<h2 class="mb-2 border-b border-neutral-300 text-xs font-bold text-neutral-500 uppercase">
				Detalles de Emisión
			</h2>
			<p><span class="font-semibold">Fecha de Emisión:</span> {data.fecha_emision}</p>
			<p><span class="font-semibold">Moneda:</span> {currencySymbol}</p>
			{#if data.tipo_cambio}
				<p><span class="font-semibold">Tipo de Cambio:</span> {data.tipo_cambio.toFixed(2)}</p>
			{/if}
			{#if data.forma_pago}
				<p><span class="font-semibold">Forma de Pago:</span> {data.forma_pago}</p>
			{/if}
			{#if data.estado_pago}
				<p><span class="font-semibold">Estado:</span> {data.estado_pago}</p>
			{/if}
			{#if data.metadatos && data.metadatos.length > 0}
				{#each data.metadatos as meta}
					<p><span class="font-semibold">{meta.label}:</span> {meta.value}</p>
				{/each}
			{/if}
			{#if extraInfo}
				{@render extraInfo(data)}
			{/if}
		</div>
	</section>
{/if}


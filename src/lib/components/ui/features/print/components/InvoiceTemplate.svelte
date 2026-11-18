<script lang="ts">
	import type {
		PrintableInvoiceData,
		LogoPosition,
		LogoShape,
		LogoSize,
		PrintTemplateKind,
		TextHeaderLayout
	} from '../invoice/invoiceTypes';
	import { buildInvoiceQrString } from '../invoice/invoiceQr';
	import {
		getEffectiveLogoDimensions,
		getPaperKindForTemplate,
		getTemplateKindFromPrintable,
		resolveLogoLayout
	} from '../invoice/logoLayout';
	import { resolveTextHeaderLayout } from '../invoice/textHeaderLayout';
	import QrCode from './QrCode.svelte';

	interface Props {
		/**
		 * Esta es la estructura JSON unificada que recibirás.
		 * Modifica el HTML de este componente libremente;
		 * la estructura de datos se mantendrá igual.
		 */
		data: PrintableInvoiceData;
		/** Plantilla del logo. Si se omite, se infiere del comprobante. */
		template?: PrintTemplateKind;
		/** Posición del logo. Si se omite, se usa el layout guardado en el comprobante. */
		logoPosition?: LogoPosition;
		/** Forma del logo. Si se omite, se usa el layout guardado en el comprobante. */
		logoShape?: LogoShape;
		/** Tamaño del logo. Si se omite, se usa el layout guardado en el comprobante. */
		logoSize?: LogoSize;
		/** Ancho personalizado en px. Si se omite, se usa el layout guardado. */
		logoWidth?: number;
		/** Alto personalizado en px. Si se omite, se usa el layout guardado. */
		logoHeight?: number;
		/** Configuración del encabezado de texto. Si se omite, se resuelve del comprobante. */
		textHeaderLayout?: TextHeaderLayout;
	}

	const {
		data,
		template,
		logoPosition: logoPositionProp,
		logoShape: logoShapeProp,
		logoSize: logoSizeProp,
		logoWidth: logoWidthProp,
		logoHeight: logoHeightProp,
		textHeaderLayout
	}: Props = $props();

	const activeTemplate = $derived(template ?? getTemplateKindFromPrintable(data));
	const fallbackLayout = $derived(resolveLogoLayout(activeTemplate, data.empresa.logo_layout));

	const logoPosition = $derived(logoPositionProp ?? fallbackLayout.position);
	const logoShape = $derived(logoShapeProp ?? fallbackLayout.shape);
	const logoSize = $derived(logoSizeProp ?? fallbackLayout.size);

	// Clases de forma y tamaño
	const shapeClass = $derived(
		logoShape === 'circle' ? 'rounded-full' : logoShape === 'square' ? 'rounded-none' : 'rounded-xl'
	);

	const sizeTopClass = $derived(
		logoSize === 'sm' ? 'w-14 h-14' : logoSize === 'lg' ? 'w-24 h-24' : 'w-18 h-18'
	);

	const sizeLeftClass = $derived(
		logoSize === 'sm' ? 'w-14 h-14' : logoSize === 'lg' ? 'w-20 h-20' : 'w-16 h-16'
	);

	const sizeBannerClass = $derived(
		logoSize === 'sm' ? 'h-12 w-full' : logoSize === 'lg' ? 'h-20 w-full' : 'h-16 w-full'
	);

	/**
	 * El ancho/alto que ve el usuario es el área visible del logo. El contenedor
	 * tiene 1px de borde por lado, así que se compensan esos 2px para que el
	 * área interior mida exactamente lo indicado por P/M/G o por los inputs.
	 */
	const LOGO_BORDER_PX = 2;

	const effectiveLogoDimensions = $derived(
		getEffectiveLogoDimensions(activeTemplate, logoPosition, logoSize, {
			width: logoWidthProp ?? fallbackLayout.width,
			height: logoHeightProp ?? fallbackLayout.height
		})
	);

	const logoBoxStyle = $derived(
		`width: ${effectiveLogoDimensions.width + LOGO_BORDER_PX}px; height: ${effectiveLogoDimensions.height + LOGO_BORDER_PX}px;`
	);

	/** El banner mantiene el ancho completo y solo toma el alto efectivo. */
	const logoBannerStyle = $derived(
		`height: ${effectiveLogoDimensions.height + LOGO_BORDER_PX}px; width: 100%;`
	);

	const resolvedTextHeader = $derived(
		textHeaderLayout ??
			resolveTextHeaderLayout(
				activeTemplate,
				getPaperKindForTemplate(activeTemplate),
				logoPosition,
				data.empresa.text_header_layout
			)
	);

	const titleTextStyle = $derived(
		`font-size: ${resolvedTextHeader.titleSize}px; letter-spacing: ${resolvedTextHeader.titleSpacing}px;`
	);
	const addressTextStyle = $derived(
		`font-size: ${resolvedTextHeader.addressSize}px; font-weight: ${resolvedTextHeader.addressBold ? 700 : 400};`
	);
	const rucTextStyle = $derived(
		`font-size: ${resolvedTextHeader.rucSize}px; font-weight: ${resolvedTextHeader.rucBold ? 700 : 400};`
	);
	const phoneTextStyle = $derived(
		`font-size: ${resolvedTextHeader.phoneSize}px; font-weight: ${resolvedTextHeader.phoneBold ? 700 : 400};`
	);

	// Clases de tamaño para la cabecera A4
	const sizeA4TopClass = $derived(
		logoSize === 'sm' ? 'w-16 h-16' : logoSize === 'lg' ? 'w-32 h-32' : 'w-24 h-24'
	);

	const sizeA4LeftClass = $derived(
		logoSize === 'sm' ? 'w-14 h-14' : logoSize === 'lg' ? 'w-24 h-24' : 'w-18 h-18'
	);

	const sizeA4BannerClass = $derived(
		logoSize === 'sm' ? 'h-16 w-full' : logoSize === 'lg' ? 'h-32 w-full' : 'h-24 w-full'
	);

	// ─── Documentos y totales ────────────────────────────────────────────────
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

	const qrValue = $derived(data.qr_code_data ?? (data.hash_cpe ? buildInvoiceQrString(data) : ''));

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
		// Si es una venta sin gravado ni IGV, el importe total corresponde a la operación exonerada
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

	const formatCurrency = (val: number | undefined, currency: string) => {
		const symbol = getCurrencySymbol(currency);
		return `${symbol} ${(val ?? 0).toFixed(2)}`;
	};
</script>

<!-- 
	==============================================================
	 ZONA DE DISEÑO DE COMPROBANTE (FACTURA / BOLETA / TICKET)
	==============================================================
-->

{#snippet a4Logo(sizeClass: string, isBanner = false)}
	<div
		class="flex shrink-0 items-center justify-center overflow-hidden border border-neutral-300 bg-white shadow-2xs {isBanner
			? 'rounded-lg'
			: shapeClass} {sizeClass}"
		style={isBanner ? logoBannerStyle : logoBoxStyle}
	>
		{#if data.empresa.logo_url}
			<img
				src={data.empresa.logo_url}
				alt="Logo de la empresa"
				class="h-full w-full {isBanner ? 'object-contain' : `object-cover ${shapeClass}`}"
				draggable="false"
			/>
		{:else}
			<div
				class="flex h-full w-full items-center justify-center bg-blue-50 text-xs font-bold tracking-widest text-blue-900 uppercase {isBanner
					? ''
					: shapeClass}"
			>
				{isBanner ? 'LOGO BANNER' : 'LOGO'}
			</div>
		{/if}
	</div>
{/snippet}

{#snippet companyInfo()}
	<h1 class="text-xl font-bold uppercase" style={titleTextStyle}>{data.empresa.razon_social}</h1>
	<div class="leading-tight text-neutral-600">
		<p style={addressTextStyle}>{data.empresa.direccion}</p>
		{#if data.empresa.telefono}<p style={phoneTextStyle}>Tel: {data.empresa.telefono}</p>{/if}
		{#if data.empresa.email}<p style={addressTextStyle}>Email: {data.empresa.email}</p>{/if}
	</div>
{/snippet}

{#if data.formato === 'TICKET'}
	<div
		class="print-container print-container-ticket relative mx-auto bg-white p-2 font-sans text-xs text-black"
		style="width: 80mm;"
	>
		<!-- CABECERA TICKET SEGÚN POSICIÓN SELECCIONADA -->
		<header class="relative">
			{#if logoPosition === 'top'}
				<!-- 1. OPCIÓN ARRIBA CENTRADO -->
				<div class="flex flex-col items-center gap-1.5 text-center">
					<div
						class="relative flex items-center justify-center overflow-hidden border border-neutral-300 bg-white shadow-2xs {shapeClass} {sizeTopClass}"
						style={logoBoxStyle}
					>
						{#if data.empresa.logo_url}
							<img
								src={data.empresa.logo_url}
								alt="Logo de la empresa"
								class="h-full w-full object-cover {shapeClass}"
								draggable="false"
							/>
						{:else}
							<div
								class="flex h-full w-full items-center justify-center bg-blue-50 text-[10px] font-bold text-blue-900 uppercase {shapeClass}"
							>
								LOGO
							</div>
						{/if}
					</div>

					<div class="leading-tight">
						<h1 class="text-sm font-bold uppercase" style={titleTextStyle}>
							{data.empresa.razon_social}
						</h1>
						<p style={addressTextStyle}>{data.empresa.direccion}</p>
						<p class="font-semibold" style={rucTextStyle}>RUC: {data.empresa.ruc}</p>
						{#if data.empresa.telefono}<p style={phoneTextStyle}>
								Tel: {data.empresa.telefono}
							</p>{/if}
					</div>
				</div>
			{:else if logoPosition === 'left'}
				<!-- 2. OPCIÓN IZQUIERDA CON TEXTOS AL LADO -->
				<div class="flex flex-row items-center gap-2.5 text-left">
					<div
						class="relative flex shrink-0 items-center justify-center overflow-hidden border border-neutral-300 bg-white shadow-2xs {shapeClass} {sizeLeftClass}"
						style={logoBoxStyle}
					>
						{#if data.empresa.logo_url}
							<img
								src={data.empresa.logo_url}
								alt="Logo de la empresa"
								class="h-full w-full object-cover {shapeClass}"
								draggable="false"
							/>
						{:else}
							<div
								class="flex h-full w-full items-center justify-center bg-blue-50 text-[10px] font-bold text-blue-900 uppercase {shapeClass}"
							>
								LOGO
							</div>
						{/if}
					</div>

					<div class="min-w-0 flex-1 leading-tight">
						<h1 class="text-xs leading-tight font-bold uppercase" style={titleTextStyle}>
							{data.empresa.razon_social}
						</h1>
						<p class="leading-tight text-neutral-800" style={addressTextStyle}>
							{data.empresa.direccion}
						</p>
						<p class="leading-tight font-semibold" style={rucTextStyle}>RUC: {data.empresa.ruc}</p>
						{#if data.empresa.telefono}
							<p class="leading-tight" style={phoneTextStyle}>Tel: {data.empresa.telefono}</p>
						{/if}
					</div>
				</div>
			{:else}
				<!-- 3. OPCIÓN BANNER ANCHO ARRIBA -->
				<div class="flex flex-col items-center gap-1.5 text-center">
					<div
						class="relative flex items-center justify-center overflow-hidden rounded-lg border border-neutral-300 bg-white shadow-2xs {sizeBannerClass}"
						style={logoBannerStyle}
					>
						{#if data.empresa.logo_url}
							<img
								src={data.empresa.logo_url}
								alt="Logo de la empresa"
								class="h-full w-full object-contain"
								draggable="false"
							/>
						{:else}
							<div
								class="flex h-full w-full items-center justify-center bg-blue-50 text-xs font-bold tracking-widest text-blue-900 uppercase"
							>
								LOGO BANNER
							</div>
						{/if}
					</div>

					<div class="leading-tight">
						<h1 class="text-sm font-bold uppercase" style={titleTextStyle}>
							{data.empresa.razon_social}
						</h1>
						<p style={addressTextStyle}>{data.empresa.direccion}</p>
						<p class="font-semibold" style={rucTextStyle}>RUC: {data.empresa.ruc}</p>
						{#if data.empresa.telefono}<p style={phoneTextStyle}>
								Tel: {data.empresa.telefono}
							</p>{/if}
					</div>
				</div>
			{/if}

			<!-- Recuadro de Tipo y Serie del Comprobante -->
			<p class="mt-2 border-y border-neutral-400 py-1 text-center uppercase">
				{data.tipo_comprobante}<br />
				<strong class="text-base font-bold">
					{data.serie_correlativo}
				</strong>
			</p>
		</header>

		<!-- DATOS CLIENTE -->
		<section class="grid grid-cols-2 py-2 text-[11px] leading-tight">
			<p>Fecha de Emisión:</p>
			{data.fecha_emision}
			{#if data.tipo_cambio}
				<p>Tipo de Cambio:</p>
				{data.tipo_cambio.toFixed(2)}
			{/if}
			<p>Cliente:</p>
			{data.cliente.nombre_o_razon_social}
			<p>{data.cliente.tipo_doc}:</p>
			{data.cliente.num_doc}
			{#if data.cliente.direccion}
				<p>Dirección:</p>
				{data.cliente.direccion}
			{/if}
			<p>Forma de Pago:</p>
			{data.forma_pago ?? '-'}
			{#if data.estado_pago}
				<p>Estado:</p>
				{data.estado_pago}
			{/if}
		</section>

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

		<!-- DETALLE ITEMS -->
		<section class="border-b border-neutral-400">
			<table class="w-full text-left">
				<thead>
					<tr class="border-y border-neutral-500 text-[11px]">
						<th class="text-center">CANT.</th>
						<th class="text-center">UND.</th>
						<th class="text-center">DESCRIPCIÓN</th>
						<th class="text-center">P.UNIT</th>
						<th class="text-center">TOTAL</th>
					</tr>
				</thead>
				<tbody>
					{#each data.items as item}
						<tr class="text-[11px]">
							<td class="py-1 align-top">{item.cantidad}</td>
							<td class="py-1 align-top">{item.unidad}</td>
							<td class="py-1 align-top">{item.descripcion}</td>
							<td class="py-1 align-top">{(item.precio_unitario ?? 0).toFixed(2)}</td>
							<td class="py-1 text-right align-top"
								>{formatCurrency(item.total, data.totales.moneda)}</td
							>
						</tr>
					{/each}
				</tbody>
			</table>
		</section>

		<!-- TOTALES TICKET -->
		<section>
			<table class="flex w-full justify-end border-b border-neutral-400 text-xs">
				<tbody>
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
					<tr class="grid grid-cols-[2fr_auto_1fr] gap-4 text-xs font-bold">
						<td class="text-left">IMPORTE TOTAL</td>
						<td class="text-right">{currencySymbol}</td>
						<td class="text-right">{(data.totales.total ?? 0).toFixed(2)}</td>
					</tr>
				</tbody>
			</table>
		</section>

		<!-- FOOTER TICKET -->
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
	</div>
{:else}
	<!-- VISTA COMPROBANTE A4 -->
	<div
		class="print-container print-container-a4 mx-auto max-w-4xl bg-white p-4 font-sans text-sm text-black shadow-lg"
	>
		<!-- CABECERA -->
		<header class="mb-6 border-b-2 border-neutral-200 pb-6">
			{#if logoPosition === 'banner'}
				<div class="mb-4 w-full">
					{@render a4Logo(sizeA4BannerClass, true)}
				</div>
			{/if}

			<div class="flex justify-between">
				{#if logoPosition === 'left'}
					<div class="flex max-w-sm items-center gap-3">
						{@render a4Logo(sizeA4LeftClass)}
						<div class="min-w-0 flex-1">
							{@render companyInfo()}
						</div>
					</div>
				{:else}
					<div class="flex max-w-sm flex-col gap-2">
						{#if logoPosition === 'top'}
							{@render a4Logo(sizeA4TopClass)}
						{/if}
						{@render companyInfo()}
					</div>
				{/if}

				<div class="min-w-62.5 rounded-lg border-2 border-neutral-800 p-4 text-center">
					<p class="mb-2 font-bold" style={rucTextStyle}>RUC: {data.empresa.ruc}</p>
					<p class="mb-2 bg-neutral-100 py-1 text-lg font-bold uppercase">
						{data.tipo_comprobante}
					</p>
					<p class="text-xl font-bold">{data.serie_correlativo}</p>
				</div>
			</div>
		</header>

		<!-- DATOS DEL CLIENTE Y EMISIÓN -->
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
			</div>
		</section>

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

		<!-- DETALLE DE ITEMS -->
		<section class="mb-6">
			<table class="w-full border-collapse text-left">
				<thead>
					<tr class="bg-neutral-800 text-white">
						<th class="w-16 px-3 py-2 text-center">Cant.</th>
						<th class="w-16 px-3 py-2 text-center">Und.</th>
						<th class="px-3 py-2">Descripción</th>
						<th class="w-28 px-3 py-2 text-right">P. Unitario</th>
						<th class="w-28 px-3 py-2 text-right">Total</th>
					</tr>
				</thead>
				<tbody>
					{#each data.items as item}
						<tr class="border-b border-neutral-200">
							<td class="px-3 py-2 text-center">{item.cantidad}</td>
							<td class="px-3 py-2 text-center text-xs text-neutral-500">{item.unidad}</td>
							<td class="px-3 py-2">{item.descripcion}</td>
							<td class="px-3 py-2 text-right"
								>{formatCurrency(item.precio_unitario, data.totales.moneda)}</td
							>
							<td class="px-3 py-2 text-right font-medium"
								>{formatCurrency(item.total, data.totales.moneda)}</td
							>
						</tr>
					{/each}
				</tbody>
			</table>
		</section>

		<!-- TOTALES Y FOOTER -->
		<section class="flex items-start justify-between gap-8">
			<!-- Info extra (QR, Hash, Letras) -->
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

			<!-- Tabla de Totales -->
			<div class="w-64">
				<table class="w-full text-sm">
					<tbody>
						{#if data.totales.descuento && data.totales.descuento > 0}
							<tr>
								<td class="py-1 text-right font-semibold">Descuentos:</td>
								<td class="py-1 text-right"
									>{formatCurrency(data.totales.descuento, data.totales.moneda)}</td
								>
							</tr>
						{/if}
						<tr>
							<td class="py-1 text-right font-semibold">Op. Gratuitas:</td>
							<td class="py-1 text-right"
								>{formatCurrency(data.totales.gratuito, data.totales.moneda)}</td
							>
						</tr>
						<tr>
							<td class="py-1 text-right font-semibold">Op. Inafectas:</td>
							<td class="py-1 text-right"
								>{formatCurrency(data.totales.inafecto, data.totales.moneda)}</td
							>
						</tr>
						<tr>
							<td class="py-1 text-right font-semibold">Op. Gravadas:</td>
							<td class="py-1 text-right"
								>{formatCurrency(data.totales.gravado, data.totales.moneda)}</td
							>
						</tr>
						<tr>
							<td class="py-1 text-right font-semibold">Op. Exoneradas:</td>
							<td class="py-1 text-right">{formatCurrency(totalExonerado, data.totales.moneda)}</td>
						</tr>
						<tr>
							<td class="py-1 text-right font-semibold">IGV (18%):</td>
							<td class="py-1 text-right"
								>{formatCurrency(data.totales.igv, data.totales.moneda)}</td
							>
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
		</section>
	</div>
{/if}

<style>
	@media print {
		:global(html),
		:global(body) {
			background: white !important;
			margin: 0 !important;
			padding: 0 !important;
		}
		.no-print {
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

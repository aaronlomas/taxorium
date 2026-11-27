<script lang="ts">
	import type {
		PrintableInvoiceData,
		LogoAlignX,
		LogoAlignY,
		LogoFit,
		LogoPosition,
		LogoShape,
		LogoSize,
		PrintTemplateKind,
		TextHeaderLayout,
		VoucherFringeLayout
	} from '../invoice/invoiceTypes';
	import {
		getEffectiveLogoDimensions,
		getPaperKindForTemplate,
		getTemplateKindFromPrintable,
		resolveLogoLayout
	} from '../invoice/logoLayout';
	import { resolveTextHeaderLayout } from '../invoice/textHeaderLayout';
	import { resolveVoucherFringeLayout } from '../invoice/voucherFringeLayout';

	interface Props {
		data: PrintableInvoiceData;
		template?: PrintTemplateKind;
		logoPosition?: LogoPosition;
		logoShape?: LogoShape;
		logoSize?: LogoSize;
		logoFit?: LogoFit;
		logoAlignX?: LogoAlignX;
		logoAlignY?: LogoAlignY;
		logoBordered?: boolean;
		logoWidth?: number;
		logoHeight?: number;
		textHeaderLayout?: TextHeaderLayout;
		voucherFringeLayout?: VoucherFringeLayout;
	}

	const {
		data,
		template,
		logoPosition: logoPositionProp,
		logoShape: logoShapeProp,
		logoSize: logoSizeProp,
		logoFit: logoFitProp,
		logoAlignX: logoAlignXProp,
		logoAlignY: logoAlignYProp,
		logoBordered: logoBorderedProp,
		logoWidth: logoWidthProp,
		logoHeight: logoHeightProp,
		textHeaderLayout,
		voucherFringeLayout
	}: Props = $props();

	const activeTemplate = $derived(template ?? getTemplateKindFromPrintable(data));
	const fallbackLayout = $derived(resolveLogoLayout(activeTemplate, data.empresa.logo_layout));

	const logoPosition = $derived(logoPositionProp ?? fallbackLayout.position);
	const logoShape = $derived(logoShapeProp ?? fallbackLayout.shape);
	const logoSize = $derived(logoSizeProp ?? fallbackLayout.size);
	const logoFit = $derived(logoFitProp ?? fallbackLayout.fit);
	const logoAlignX = $derived(logoAlignXProp ?? fallbackLayout.alignX);
	const logoAlignY = $derived(logoAlignYProp ?? fallbackLayout.alignY);
	const logoBordered = $derived(logoBorderedProp ?? fallbackLayout.bordered);

	const shapeClass = $derived(
		logoShape === 'circle' ? 'rounded-full' : logoShape === 'square' ? 'rounded-none' : 'rounded-xl'
	);

	const bannerShapeClass = $derived(logoShape === 'square' ? 'rounded-none' : 'rounded-lg');

	const borderClass = $derived(
		logoBordered ? 'border border-neutral-300 shadow-2xs' : 'border-0 shadow-none'
	);

	const logoFitClass = $derived(logoFit === 'fill' ? 'object-fill' : 'object-cover');

	const logoImageStyle = $derived(`object-position: ${logoAlignX} ${logoAlignY};`);

	const sizeTopClass = $derived(
		logoSize === 'sm' ? 'w-14 h-14' : logoSize === 'lg' ? 'w-24 h-24' : 'w-18 h-18'
	);

	const sizeLeftClass = $derived(
		logoSize === 'sm' ? 'w-14 h-14' : logoSize === 'lg' ? 'w-20 h-20' : 'w-16 h-16'
	);

	const sizeBannerClass = $derived(
		logoSize === 'sm' ? 'h-12 w-full' : logoSize === 'lg' ? 'h-20 w-full' : 'h-16 w-full'
	);

	const LOGO_BORDER_PX = 2;

	const effectiveBorderPx = $derived(logoBordered ? LOGO_BORDER_PX : 0);

	const effectiveLogoDimensions = $derived(
		getEffectiveLogoDimensions(activeTemplate, logoPosition, logoSize, {
			width: logoWidthProp ?? fallbackLayout.width,
			height: logoHeightProp ?? fallbackLayout.height
		})
	);

	const logoBoxStyle = $derived(
		`width: ${effectiveLogoDimensions.width + effectiveBorderPx}px; height: ${effectiveLogoDimensions.height + effectiveBorderPx}px;`
	);

	const logoBannerStyle = $derived(
		`height: ${effectiveLogoDimensions.height + effectiveBorderPx}px; width: 100%;`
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

	const resolvedFringe = $derived(
		voucherFringeLayout ??
			resolveVoucherFringeLayout(
				activeTemplate,
				getPaperKindForTemplate(activeTemplate),
				data.empresa.voucher_fringe_layout
			)
	);

	const tipoFringeStyle = $derived(
		`font-size: ${resolvedFringe.tipoSize}px; font-weight: ${resolvedFringe.tipoBold ? 700 : 400};`
	);
	const serieFringeStyle = $derived(
		`font-size: ${resolvedFringe.serieSize}px; font-weight: ${resolvedFringe.serieBold ? 700 : 400};`
	);

	const sizeA4TopClass = $derived(
		logoSize === 'sm' ? 'w-16 h-16' : logoSize === 'lg' ? 'w-32 h-32' : 'w-24 h-24'
	);

	const sizeA4LeftClass = $derived(
		logoSize === 'sm' ? 'w-14 h-14' : logoSize === 'lg' ? 'w-24 h-24' : 'w-18 h-18'
	);

	const sizeA4BannerClass = $derived(
		logoSize === 'sm' ? 'h-16 w-full' : logoSize === 'lg' ? 'h-32 w-full' : 'h-24 w-full'
	);
</script>

{#snippet logoBox(sizeClass: string, isBanner = false, placeholderTextSize = 'text-xs')}
	<div
		class="relative flex shrink-0 items-center justify-center overflow-hidden bg-white {borderClass} {isBanner
			? bannerShapeClass
			: shapeClass} {sizeClass}"
		style={isBanner ? logoBannerStyle : logoBoxStyle}
	>
		{#if data.empresa.logo_url}
			<img
				src={data.empresa.logo_url}
				alt="Logo de la empresa"
				class="block h-full w-full {logoFitClass} {isBanner ? bannerShapeClass : shapeClass}"
				style={logoImageStyle}
				draggable="false"
			/>
		{:else}
			<div
				class="flex h-full w-full items-center justify-center bg-blue-50 font-bold text-blue-900 uppercase {placeholderTextSize} {isBanner
					? 'tracking-widest'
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
	<!-- CABECERA TICKET (80mm) -->
	<header class="relative">
		{#if logoPosition === 'top'}
			<div class="flex flex-col items-center gap-1.5 text-center">
				{@render logoBox(sizeTopClass, false, 'text-[10px]')}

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
			<div class="flex flex-row items-center gap-2.5 text-left">
				{@render logoBox(sizeLeftClass, false, 'text-[10px]')}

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
			<div class="flex flex-col items-center gap-1.5 text-center">
				{@render logoBox(sizeBannerClass, true, 'text-xs')}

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
		<p class="mt-2 border-y border-neutral-400 py-1 text-center uppercase" style={tipoFringeStyle}>
			{data.tipo_comprobante}<br />
			<strong style={serieFringeStyle}>
				{data.serie_correlativo}
			</strong>
		</p>
	</header>
{:else}
	<!-- CABECERA A4 -->
	<header class="mb-6 border-b-2 border-neutral-200 pb-6">
		{#if logoPosition === 'banner'}
			<div class="mb-4 w-full">
				{@render logoBox(sizeA4BannerClass, true)}
			</div>
		{/if}

		<div class="flex justify-between">
			{#if logoPosition === 'left'}
				<div class="flex max-w-sm items-center gap-3">
					{@render logoBox(sizeA4LeftClass)}
					<div class="min-w-0 flex-1">
						{@render companyInfo()}
					</div>
				</div>
			{:else}
				<div class="flex max-w-sm flex-col gap-2">
					{#if logoPosition === 'top'}
						{@render logoBox(sizeA4TopClass)}
					{/if}
					{@render companyInfo()}
				</div>
			{/if}

			<div class="flex flex-col justify-center min-w-62.5 rounded-lg border-2 gap-2 border-neutral-800 p-4 text-center">
				<p class="font-bold" style={rucTextStyle}>RUC: {data.empresa.ruc}</p>
				<p class="bg-neutral-100 p-1 uppercase" style={tipoFringeStyle}>
					{data.tipo_comprobante}
				</p>
				<p style={serieFringeStyle}>{data.serie_correlativo}</p>
			</div>
		</div>
	</header>
{/if}

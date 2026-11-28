<script lang="ts">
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
	import { templateEditor } from '$lib/features/print';
	import SttsLogo from './SttsLogo.svelte';
	import SttsTextHeader from './SttsTextHeader.svelte';
	import SttsFringe from './SttsFringe.svelte';
	import SttsSalesData from './SttsSalesData.svelte';
	import SttsSalesDetails from './SttsSalesDetails.svelte';
	import SttsTotals from './SttsTotals.svelte';
	import SttsFooter from './SttsFooter.svelte';
	import Scroll from '$lib/components/core/primitives/Scroll.svelte';

	interface Props {
		data: PrintableInvoiceData;
		template: PrintTemplateKind;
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
		salesDataLayout?: SalesDataLayout;
		salesDetailsLayout?: SalesDetailsLayout;
		totalsLayout?: TotalsLayout;
		footerLayout?: FooterLayout;
	}

	let {
		data = $bindable(),
		template,
		logoPosition = $bindable('top' as LogoPosition),
		logoShape = $bindable('circle' as LogoShape),
		logoSize = $bindable('md' as LogoSize),
		logoFit = $bindable('cover' as LogoFit),
		logoAlignX = $bindable('center' as LogoAlignX),
		logoAlignY = $bindable('center' as LogoAlignY),
		logoBordered = $bindable(true),
		logoWidth = $bindable<number | undefined>(undefined),
		logoHeight = $bindable<number | undefined>(undefined),
		textHeaderLayout = $bindable<TextHeaderLayout>(),
		voucherFringeLayout = $bindable<VoucherFringeLayout>(),
		salesDataLayout = $bindable<SalesDataLayout>(),
		salesDetailsLayout = $bindable<SalesDetailsLayout>(),
		totalsLayout = $bindable<TotalsLayout>(),
		footerLayout = $bindable<FooterLayout>()
	}: Props = $props();

	const {
		showLogoSettings,
		showHeaderSettings,
		showFringeSettings,
		showSalesDataSettings,
		showSalesDetailsSettings,
		showTotalsSettings,
		showFooterSettings
	} = templateEditor;
</script>

<div class="flex h-full min-h-0 flex-col gap-1">
	<Scroll
		orientation="vertical"
		class="min-h-0 flex-1"
		contentClass="flex flex-col gap-1 pb-2"
		ariaLabel="Ajustes de plantilla"
	>
		{#if $showLogoSettings}
			<SttsLogo
				bind:data
				{template}
				bind:logoPosition
				bind:logoShape
				bind:logoSize
				bind:logoFit
				bind:logoAlignX
				bind:logoAlignY
				bind:logoBordered
				bind:logoWidth
				bind:logoHeight
			/>
		{/if}
		{#if $showHeaderSettings}
			<SttsTextHeader {data} {template} {logoPosition} bind:layout={textHeaderLayout} />
		{/if}
		{#if $showFringeSettings}
			<SttsFringe {data} {template} bind:layout={voucherFringeLayout} />
		{/if}
		{#if $showSalesDataSettings}
			<SttsSalesData {data} {template} bind:layout={salesDataLayout} />
		{/if}
		{#if $showSalesDetailsSettings}
			<SttsSalesDetails {data} {template} bind:layout={salesDetailsLayout} />
		{/if}
		{#if $showTotalsSettings}
			<SttsTotals {data} {template} bind:layout={totalsLayout} />
		{/if}
		{#if template === 'ticket' && $showFooterSettings}
			<SttsFooter {data} {template} bind:layout={footerLayout} />
		{/if}
	</Scroll>
</div>

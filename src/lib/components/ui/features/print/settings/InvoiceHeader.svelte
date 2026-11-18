<script lang="ts">
	import type {
		PrintableInvoiceData,
		LogoPosition,
		LogoShape,
		LogoSize,
		PrintTemplateKind,
		TextHeaderLayout
	} from '../invoice/invoiceTypes';
	import { templateEditor } from '$lib/features/print';
	import SttsLogo from './SttsLogo.svelte';
	import SttsTextHeader from './SttsTextHeader.svelte';

	interface Props {
		data: PrintableInvoiceData;
		template: PrintTemplateKind;
		logoPosition?: LogoPosition;
		logoShape?: LogoShape;
		logoSize?: LogoSize;
		logoWidth?: number;
		logoHeight?: number;
		textHeaderLayout?: TextHeaderLayout;
	}

	let {
		data = $bindable(),
		template,
		logoPosition = $bindable('top' as LogoPosition),
		logoShape = $bindable('circle' as LogoShape),
		logoSize = $bindable('md' as LogoSize),
		logoWidth = $bindable<number | undefined>(undefined),
		logoHeight = $bindable<number | undefined>(undefined),
		textHeaderLayout = $bindable<TextHeaderLayout>()
	}: Props = $props();

	const { showLogoSettings, showHeaderSettings } = templateEditor;
</script>

<div class="flex flex-col gap-1">
	{#if $showLogoSettings}
		<SttsLogo
			bind:data
			{template}
			bind:logoPosition
			bind:logoShape
			bind:logoSize
			bind:logoWidth
			bind:logoHeight
		/>
	{/if}
	{#if $showHeaderSettings}
		<SttsTextHeader {data} {template} {logoPosition} bind:layout={textHeaderLayout} />
	{/if}
</div>

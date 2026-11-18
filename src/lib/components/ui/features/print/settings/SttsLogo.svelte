<script lang="ts">
	import Tab from '../components/primitives/Tab.svelte';
	import PropertyInput from '../components/primitives/PropertyInput.svelte';
	import type {
		PrintableInvoiceData,
		LogoPosition,
		LogoShape,
		LogoSize,
		PrintTemplateKind
	} from '../invoice/invoiceTypes';
	import {
		getPresetDimensionsForTemplate,
		resolveLogoLayout,
		saveStoredLogoLayout
	} from '../invoice/logoLayout';

	interface Props {
		data: PrintableInvoiceData;
		/** Plantilla que se está editando; cada una guarda su propio layout. */
		template: PrintTemplateKind;
		logoPosition?: LogoPosition;
		logoShape?: LogoShape;
		logoSize?: LogoSize;
		logoWidth?: number;
		logoHeight?: number;
	}

	let {
		data = $bindable(),
		template,
		logoPosition = $bindable('top' as LogoPosition),
		logoShape = $bindable('circle' as LogoShape),
		logoSize = $bindable('md' as LogoSize),
		logoWidth = $bindable<number | undefined>(undefined),
		logoHeight = $bindable<number | undefined>(undefined)
	}: Props = $props();

	$effect(() => {
		const initial = resolveLogoLayout(template, data.empresa.logo_layout);
		logoPosition = initial.position;
		logoShape = initial.shape;
		logoSize = initial.size;
		logoWidth = initial.width;
		logoHeight = initial.height;
	});

	/** Tamaño estándar P/M/G de la plantilla y posición actuales. */
	const presetDimensions = $derived(
		getPresetDimensionsForTemplate(template, logoPosition, logoSize)
	);

	/** Los inputs muestran el preset mientras no exista un valor personalizado. */
	const displayedWidth = $derived(
		Number(logoWidth) > 0 ? Number(logoWidth) : presetDimensions.width
	);
	const displayedHeight = $derived(
		Number(logoHeight) > 0 ? Number(logoHeight) : presetDimensions.height
	);

	const saveLayout = (
		pos: LogoPosition,
		shp: LogoShape,
		sz: LogoSize,
		width: number | undefined,
		height: number | undefined
	) => {
		logoPosition = pos;
		logoShape = shp;
		logoSize = sz;
		logoWidth = width;
		logoHeight = height;

		const layoutData = {
			...(data.empresa.logo_layout ?? {}),
			position: pos,
			shape: shp,
			size: sz,
			width,
			height
		};

		data.empresa.logo_layout = layoutData;
		saveStoredLogoLayout(template, layoutData);
	};

	/** Elegir P/M/G desactiva el tamaño personalizado para que aplique el estándar. */
	const savePresetSize = (sz: LogoSize) => {
		saveLayout(logoPosition, logoShape, sz, undefined, undefined);
	};

	const persistCustomDimensions = (
		width: number | string | undefined,
		height: number | string | undefined
	) => {
		const nextWidth = Number(width) > 0 ? Number(width) : presetDimensions.width;
		const nextHeight = Number(height) > 0 ? Number(height) : presetDimensions.height;
		logoWidth = nextWidth;
		logoHeight = nextHeight;

		const layoutData = {
			...(data.empresa.logo_layout ?? {}),
			position: logoPosition,
			shape: logoShape,
			size: logoSize,
			width: nextWidth,
			height: nextHeight
		};

		data.empresa.logo_layout = layoutData;
		saveStoredLogoLayout(template, layoutData);
	};

	const positionTabs: { label: string; value: LogoPosition; title: string }[] = [
		{ label: 'Arriba', value: 'top', title: 'Logo arriba' },
		{ label: 'Izquierda', value: 'left', title: 'Logo a la izquierda' },
		{ label: 'Banner', value: 'banner', title: 'Banner horizontal' }
	];

	const shapeTabs: { label: string; value: LogoShape; title: string }[] = [
		{ label: 'Círculo', value: 'circle', title: 'Círculo' },
		{ label: 'Cuadrado', value: 'square', title: 'Cuadrado' },
		{ label: 'Redondo', value: 'rounded', title: 'Bordes redondeados' }
	];

	const sizeTabs: { label: string; value: LogoSize; title: string }[] = [
		{ label: 'P', value: 'sm', title: 'Pequeño' },
		{ label: 'M', value: 'md', title: 'Mediano' },
		{ label: 'G', value: 'lg', title: 'Grande' }
	];
</script>

<div
	class="mt-2 flex flex-col gap-1.5 rounded border border-brand-border bg-brand-bg-primary p-2 text-xs text-brand-text-sky shadow"
>
	<h1 class="text-end uppercase">Logo</h1>
	<div class="flex flex-col gap-1.5">
		<div>
			<div class="flex items-center text-brand-text-primary">
				<span class="font-bold">Posición de logo</span>
			</div>
			<Tab
				items={positionTabs}
				bind:value={logoPosition}
				onChange={(next) =>
					saveLayout(next as LogoPosition, logoShape, logoSize, logoWidth, logoHeight)}
			/>
		</div>

		{#if logoPosition !== 'banner'}
			<div>
				<div class="flex items-center text-brand-text-primary">
					<span class="font-bold">Forma</span>
				</div>
				<Tab
					items={shapeTabs}
					bind:value={logoShape}
					onChange={(next) =>
						saveLayout(logoPosition, next as LogoShape, logoSize, logoWidth, logoHeight)}
				/>
			</div>
		{/if}

		<div>
			<div class="flex items-center text-brand-text-primary">
				<span class="font-bold">Tamaño de logo</span>
			</div>
			<Tab
				items={sizeTabs}
				bind:value={logoSize}
				onChange={(next) => savePresetSize(next as LogoSize)}
			/>
		</div>

		<h1 class="font-bold text-brand-text-primary">Tamaño Personalizado</h1>
		<div class="grid grid-cols-2 gap-x-2">
			<PropertyInput
				label="Ancho"
				min={16}
				max={500}
				step={1}
				value={displayedWidth}
				disabled={logoPosition === 'banner'}
				onChange={(value) => persistCustomDimensions(value, displayedHeight)}
			/>
			<PropertyInput
				label="Alto"
				min={16}
				max={500}
				step={1}
				value={displayedHeight}
				onChange={(value) => persistCustomDimensions(displayedWidth, value)}
			/>
		</div>
	</div>
</div>

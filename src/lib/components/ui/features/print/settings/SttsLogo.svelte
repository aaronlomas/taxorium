<script lang="ts">
	import Tab from '../components/primitives/Tab.svelte';
	import PropertyInput from '../components/primitives/PropertyInput.svelte';
	import type {
		CompanyLogoLayout,
		PrintableInvoiceData,
		LogoAlignX,
		LogoAlignY,
		LogoFit,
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
		logoFit?: LogoFit;
		logoAlignX?: LogoAlignX;
		logoAlignY?: LogoAlignY;
		logoBordered?: boolean;
		logoWidth?: number;
		logoHeight?: number;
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
		logoHeight = $bindable<number | undefined>(undefined)
	}: Props = $props();

	$effect(() => {
		const initial = resolveLogoLayout(template, data.empresa.logo_layout);
		logoPosition = initial.position;
		logoShape = initial.shape;
		logoSize = initial.size;
		logoFit = initial.fit;
		logoAlignX = initial.alignX;
		logoAlignY = initial.alignY;
		logoBordered = initial.bordered;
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

	const persistLayout = (patch: Partial<CompanyLogoLayout>) => {
		const next: CompanyLogoLayout = {
			...(data.empresa.logo_layout ?? {}),
			position: logoPosition,
			shape: logoShape,
			size: logoSize,
			fit: logoFit,
			alignX: logoAlignX,
			alignY: logoAlignY,
			bordered: logoBordered,
			width: logoWidth,
			height: logoHeight,
			...patch
		};

		logoPosition = next.position ?? 'top';
		logoShape = next.shape ?? 'circle';
		logoSize = next.size ?? 'md';
		logoFit = next.fit ?? 'cover';
		logoAlignX = next.alignX ?? 'center';
		logoAlignY = next.alignY ?? 'center';
		logoBordered = next.bordered ?? true;
		logoWidth = next.width;
		logoHeight = next.height;

		data.empresa.logo_layout = next;
		saveStoredLogoLayout(template, next);
	};

	const positionTabs: { label: string; value: LogoPosition; hint: string }[] = [
		{ label: 'Arriba', value: 'top', hint: 'Logo arriba' },
		{ label: 'Izquierda', value: 'left', hint: 'Logo a la izquierda' },
		{ label: 'Banner', value: 'banner', hint: 'Banner horizontal' }
	];

	const shapeTabs = $derived([
		{
			label: 'Círculo',
			value: 'circle',
			hint: 'Círculo (no aplica a banner)',
			disabled: logoPosition === 'banner'
		},
		{ label: 'Cuadrado', value: 'square', hint: 'Bordes rectos' },
		{ label: 'Redondo', value: 'rounded', hint: 'Bordes redondeados' }
	]);

	const sizeTabs: { label: string; value: LogoSize; hint: string }[] = [
		{ label: 'P', value: 'sm', hint: 'Pequeño' },
		{ label: 'M', value: 'md', hint: 'Mediano' },
		{ label: 'G', value: 'lg', hint: 'Grande' }
	];

	const fitTabs: { label: string; value: LogoFit; hint: string }[] = [
		{ label: 'Llenar', value: 'cover', hint: 'Ocupa todo el contenedor manteniendo proporción' },
		{ label: 'Estirar', value: 'fill', hint: 'Ajusta el 100% del ancho y alto del contenedor' }
	];

	const alignYTabs = $derived([
		{ label: 'Arriba', value: 'top', hint: 'Enfocar parte superior', disabled: logoFit === 'fill' },
		{
			label: 'Centro',
			value: 'center',
			hint: 'Enfocar centro vertical',
			disabled: logoFit === 'fill'
		},
		{
			label: 'Abajo',
			value: 'bottom',
			hint: 'Enfocar parte inferior',
			disabled: logoFit === 'fill'
		}
	]);

	const alignXTabs = $derived([
		{ label: 'Izq.', value: 'left', hint: 'Enfocar lado izquierdo', disabled: logoFit === 'fill' },
		{
			label: 'Centro',
			value: 'center',
			hint: 'Enfocar centro horizontal',
			disabled: logoFit === 'fill'
		},
		{ label: 'Der.', value: 'right', hint: 'Enfocar lado derecho', disabled: logoFit === 'fill' }
	]);

	const borderTabs: { label: string; value: 'true' | 'false'; hint: string }[] = [
		{ label: 'Con borde', value: 'true', hint: 'Mostrar borde del contenedor' },
		{ label: 'Sin borde', value: 'false', hint: 'Ocultar borde del contenedor' }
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
				onChange={(next) => persistLayout({ position: next as LogoPosition })}
			/>
		</div>

		<div>
			<div class="flex items-center text-brand-text-primary">
				<span class="font-bold">Forma</span>
			</div>
			<Tab
				items={shapeTabs}
				value={logoPosition === 'banner' && logoShape === 'circle' ? 'rounded' : logoShape}
				onChange={(next) => persistLayout({ shape: next as LogoShape })}
			/>
		</div>

		<div>
			<div class="flex items-center text-brand-text-primary">
				<span class="font-bold">Ajuste</span>
			</div>
			<Tab
				items={fitTabs}
				bind:value={logoFit}
				onChange={(next) => persistLayout({ fit: next as LogoFit })}
			/>
		</div>

		<div>
			<div class="flex items-center text-brand-text-primary">
				<span class="font-bold">Enfoque vertical</span>
			</div>
			<Tab
				items={alignYTabs}
				bind:value={logoAlignY}
				onChange={(next) => persistLayout({ alignY: next as LogoAlignY })}
			/>
		</div>

		<div>
			<div class="flex items-center text-brand-text-primary">
				<span class="font-bold">Enfoque horizontal</span>
			</div>
			<Tab
				items={alignXTabs}
				bind:value={logoAlignX}
				onChange={(next) => persistLayout({ alignX: next as LogoAlignX })}
			/>
		</div>

		<div>
			<div class="flex items-center text-brand-text-primary">
				<span class="font-bold">Borde</span>
			</div>
			<Tab
				items={borderTabs}
				value={logoBordered ? 'true' : 'false'}
				onChange={(next) => persistLayout({ bordered: next === 'true' })}
			/>
		</div>

		<div>
			<div class="flex items-center text-brand-text-primary">
				<span class="font-bold">Tamaño de logo</span>
			</div>
			<Tab
				items={sizeTabs}
				bind:value={logoSize}
				onChange={(next) =>
					persistLayout({ size: next as LogoSize, width: undefined, height: undefined })}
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
				onChange={(value) =>
					persistLayout({
						width: Number(value) > 0 ? Number(value) : presetDimensions.width,
						height: displayedHeight
					})}
			/>
			<PropertyInput
				label="Alto"
				min={16}
				max={500}
				step={1}
				value={displayedHeight}
				onChange={(value) =>
					persistLayout({
						width: displayedWidth,
						height: Number(value) > 0 ? Number(value) : presetDimensions.height
					})}
			/>
		</div>
	</div>
</div>

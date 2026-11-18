<script lang="ts">
	import PropertyInput from '../components/primitives/PropertyInput.svelte';
	import Check from '$lib/components/core/primitives/actions/Check.svelte';
	import type {
		LogoPosition,
		PrintableInvoiceData,
		PrintTemplateKind,
		TextHeaderLayout
	} from '../invoice/invoiceTypes';
	import { getPaperKindForTemplate } from '../invoice/logoLayout';
	import { resolveTextHeaderLayout, saveStoredTextHeaderLayout } from '../invoice/textHeaderLayout';

	interface Props {
		data: PrintableInvoiceData;
		/** Plantilla que se está editando; cada una guarda su propio encabezado. */
		template: PrintTemplateKind;
		logoPosition: LogoPosition;
		layout?: TextHeaderLayout;
	}

	let { data, template, logoPosition, layout = $bindable<TextHeaderLayout>() }: Props = $props();

	/** Valor estándar de la plantilla/papel/posición actuales. */
	const fallback = $derived(
		resolveTextHeaderLayout(
			template,
			getPaperKindForTemplate(template),
			logoPosition,
			data.empresa.text_header_layout
		)
	);

	// Al cambiar de plantilla, posición o papel se carga la configuración de ese contexto.
	$effect(() => {
		layout = fallback;
	});

	/** Nunca undefined: mientras el effect inicial no corre, usa el estándar. */
	const current = $derived(layout ?? fallback);

	const update = (patch: Partial<TextHeaderLayout>) => {
		layout = { ...current, ...patch };
		saveStoredTextHeaderLayout(template, layout);
	};

	const updateSize = (
		key: 'titleSize' | 'addressSize' | 'rucSize' | 'phoneSize',
		value: number | string
	) => {
		const parsed = Number(value);
		if (Number.isFinite(parsed) && parsed > 0) update({ [key]: parsed });
	};

	/** "Separación" = letter-spacing: permite 0 y valores negativos. */
	const updateSpacing = (value: number | string) => {
		const parsed = Number(value);
		if (Number.isFinite(parsed)) update({ titleSpacing: parsed });
	};

	const updateBold = (key: 'addressBold' | 'rucBold' | 'phoneBold', event: Event) => {
		update({ [key]: (event.currentTarget as HTMLInputElement).checked });
	};
</script>

<div
	class="flex flex-col gap-1 rounded border border-brand-border bg-brand-bg-primary p-2 text-xs text-brand-text-sky shadow"
>
	<h1 class="text-end uppercase">Encabezado</h1>
	<div class="grid grid-cols-2 gap-x-2 rounded border border-brand-border p-2">
		<span class="col-span-2 font-bold text-brand-text-primary">Título de Empresa</span>
		<PropertyInput
			label="Tamaño"
			min={8}
			max={72}
			step={1}
			value={current.titleSize}
			onChange={(value) => updateSize('titleSize', value)}
		/>
		<PropertyInput
			label="Separación"
			min={-5}
			max={20}
			step={0.5}
			decimals={1}
			value={current.titleSpacing}
			onChange={updateSpacing}
		/>
	</div>
	<div class="grid grid-cols-2 items-start gap-x-2 rounded border border-brand-border p-2">
		<span class="col-span-2 font-bold text-brand-text-primary">Detalles de Empresa</span>
		<PropertyInput
			label="T. Dirección"
			min={6}
			max={48}
			step={1}
			value={current.addressSize}
			onChange={(value) => updateSize('addressSize', value)}
		/>
		<div class="flex justify-end">
			<Check
				label="Negrita"
				block={true}
				variant="cyan"
				class="self-end"
				checked={current.addressBold}
				onchange={(event) => updateBold('addressBold', event)}
			/>
		</div>
		<PropertyInput
			label="T. RUC"
			min={6}
			max={48}
			step={1}
			value={current.rucSize}
			onChange={(value) => updateSize('rucSize', value)}
		/>
		<div class="flex justify-end">
			<Check
				label="Negrita"
				block={true}
				variant="cyan"
				class="self-end"
				checked={current.rucBold}
				onchange={(event) => updateBold('rucBold', event)}
			/>
		</div>
		<PropertyInput
			label="T. Teléfono"
			min={6}
			max={48}
			step={1}
			value={current.phoneSize}
			onChange={(value) => updateSize('phoneSize', value)}
		/>
		<div class="flex justify-end">
			<Check
				label="Negrita"
				block={true}
				variant="cyan"
				class="self-end"
				checked={current.phoneBold}
				onchange={(event) => updateBold('phoneBold', event)}
			/>
		</div>
	</div>
</div>

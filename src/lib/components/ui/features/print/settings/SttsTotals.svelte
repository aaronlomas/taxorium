<script lang="ts">
	import PropertyInput from '../components/primitives/PropertyInput.svelte';
	import Check from '$lib/components/core/primitives/actions/Check.svelte';
	import type {
		PrintableInvoiceData,
		PrintTemplateKind,
		TotalsLayout
	} from '../invoice/invoiceTypes';
	import { getPaperKindForTemplate } from '../invoice/logoLayout';
	import {
		resolveTotalsLayout,
		saveStoredTotalsLayout,
		type TotalsSectionKey
	} from '../invoice/totalsLayout';

	interface Props {
		data: PrintableInvoiceData;
		/** Plantilla que se está editando; cada una guarda sus propios totales. */
		template: PrintTemplateKind;
		layout?: TotalsLayout;
	}

	let { data, template, layout = $bindable<TotalsLayout>() }: Props = $props();

	/** Valor estándar de la plantilla/papel actuales. */
	const fallback = $derived(
		resolveTotalsLayout(template, getPaperKindForTemplate(template), data.empresa.totals_layout)
	);

	// Al cambiar de plantilla o papel se carga la configuración de ese contexto.
	$effect(() => {
		layout = fallback;
	});

	/** Nunca undefined: mientras el effect inicial no corre, usa el estándar. */
	const current = $derived(layout ?? fallback);

	const SECTIONS: readonly { key: TotalsSectionKey; label: string }[] = [
		{ key: 'subtotal', label: 'Subtotal' },
		{ key: 'descuento', label: 'Descuentos' },
		{ key: 'gratuito', label: 'Gratuitas' },
		{ key: 'inafecto', label: 'Inafectas' },
		{ key: 'gravado', label: 'Gravadas' },
		{ key: 'exonerado', label: 'Exoneradas' },
		{ key: 'igv', label: 'IGV' },
		{ key: 'total', label: 'Importe' },
		{ key: 'icbper', label: 'ICBPER' }
	];

	const update = (patch: Partial<TotalsLayout>) => {
		const next: TotalsLayout = { ...current, ...patch };
		layout = next;
		data.empresa.totals_layout = next;
		saveStoredTotalsLayout(template, next);
	};

	const updateSize = (key: TotalsSectionKey, value: number | string) => {
		const parsed = Number(value);
		if (Number.isFinite(parsed) && parsed > 0) {
			update({ [`${key}Size`]: parsed } as Partial<TotalsLayout>);
		}
	};

	const updateBold = (key: TotalsSectionKey, event: Event) => {
		const checked = (event.currentTarget as HTMLInputElement).checked;
		update({ [`${key}Bold`]: checked } as Partial<TotalsLayout>);
	};
</script>

<div
	class="flex flex-col gap-1 rounded border border-brand-border bg-brand-bg-primary p-2 text-xs text-brand-text-sky shadow"
>
	<h1 class="text-end uppercase">Totales</h1>

	<div class="grid grid-cols-2 items-start gap-1 rounded border border-brand-border p-2">
		{#each SECTIONS as section (section.key)}
			<span class="col-span-2 font-bold text-brand-text-primary">{section.label}</span>
			<PropertyInput
				label="Tamaño"
				min={8}
				max={72}
				step={1}
				value={current[`${section.key}Size`]}
				onChange={(value) => updateSize(section.key, value)}
			/>
			<div class="flex justify-end">
				<Check
					label="Negrita"
					block={true}
					variant="cyan"
					class="self-end"
					checked={current[`${section.key}Bold`]}
					onchange={(event) => updateBold(section.key, event)}
				/>
			</div>
		{/each}
	</div>
</div>

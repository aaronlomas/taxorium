<script lang="ts">
	import PropertyInput from '../components/primitives/PropertyInput.svelte';
	import Check from '$lib/components/core/primitives/actions/Check.svelte';
	import type {
		PrintableInvoiceData,
		PrintTemplateKind,
		SalesDetailsLayout
	} from '../invoice/invoiceTypes';
	import { getPaperKindForTemplate } from '../invoice/logoLayout';
	import {
		resolveSalesDetailsLayout,
		saveStoredSalesDetailsLayout,
		type SalesDetailsSectionKey
	} from '../invoice/salesDetailsLayout';

	interface Props {
		data: PrintableInvoiceData;
		/** Plantilla que se está editando; cada una guarda su propio detalle. */
		template: PrintTemplateKind;
		layout?: SalesDetailsLayout;
	}

	let { data, template, layout = $bindable<SalesDetailsLayout>() }: Props = $props();

	/** Valor estándar de la plantilla/papel actuales. */
	const fallback = $derived(
		resolveSalesDetailsLayout(
			template,
			getPaperKindForTemplate(template),
			data.empresa.sales_details_layout
		)
	);

	// Al cambiar de plantilla o papel se carga la configuración de ese contexto.
	$effect(() => {
		layout = fallback;
	});

	/** Nunca undefined: mientras el effect inicial no corre, usa el estándar. */
	const current = $derived(layout ?? fallback);

	const SECTIONS: readonly { key: SalesDetailsSectionKey; label: string }[] = [
		{ key: 'columns', label: 'Columnas' },
		{ key: 'content', label: 'Contenido' }
	];

	const update = (patch: Partial<SalesDetailsLayout>) => {
		const next: SalesDetailsLayout = { ...current, ...patch };
		layout = next;
		data.empresa.sales_details_layout = next;
		saveStoredSalesDetailsLayout(template, next);
	};

	const updateSize = (key: SalesDetailsSectionKey, value: number | string) => {
		const parsed = Number(value);
		if (Number.isFinite(parsed) && parsed > 0) {
			update({ [`${key}Size`]: parsed } as Partial<SalesDetailsLayout>);
		}
	};

	const updateBold = (key: SalesDetailsSectionKey, event: Event) => {
		const checked = (event.currentTarget as HTMLInputElement).checked;
		update({ [`${key}Bold`]: checked } as Partial<SalesDetailsLayout>);
	};
</script>

<div
	class="flex flex-col gap-1 rounded border border-brand-border bg-brand-bg-primary p-2 text-xs text-brand-text-sky shadow"
>
	<h1 class="text-end uppercase">Detalle de Venta</h1>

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

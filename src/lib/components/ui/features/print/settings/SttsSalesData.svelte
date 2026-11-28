<script lang="ts">
	import PropertyInput from '../components/primitives/PropertyInput.svelte';
	import Check from '$lib/components/core/primitives/actions/Check.svelte';
	import type {
		PrintableInvoiceData,
		PrintTemplateKind,
		SalesDataLayout
	} from '../invoice/invoiceTypes';
	import { getPaperKindForTemplate } from '../invoice/logoLayout';
	import { resolveSalesDataLayout, saveStoredSalesDataLayout } from '../invoice/salesDataLayout';

	interface Props {
		data: PrintableInvoiceData;
		/** Plantilla que se está editando; cada una guarda sus propios datos. */
		template: PrintTemplateKind;
		layout?: SalesDataLayout;
	}

	let { data, template, layout = $bindable<SalesDataLayout>() }: Props = $props();

	/** Valor estándar de la plantilla/papel actuales. */
	const fallback = $derived(
		resolveSalesDataLayout(
			template,
			getPaperKindForTemplate(template),
			data.empresa.sales_data_layout
		)
	);

	// Al cambiar de plantilla o papel se carga la configuración de ese contexto.
	$effect(() => {
		layout = fallback;
	});

	/** Nunca undefined: mientras el effect inicial no corre, usa el estándar. */
	const current = $derived(layout ?? fallback);

	const update = (patch: Partial<SalesDataLayout>) => {
		const next: SalesDataLayout = { ...current, ...patch };
		layout = next;
		data.empresa.sales_data_layout = next;
		saveStoredSalesDataLayout(template, next);
	};

	const updateSize = (value: number | string) => {
		const parsed = Number(value);
		if (Number.isFinite(parsed) && parsed > 0) update({ size: parsed });
	};

	const updateBold = (event: Event) => {
		update({ bold: (event.currentTarget as HTMLInputElement).checked });
	};

	const updateObservacionesSize = (
		key: 'observacionesTitleSize' | 'observacionesContentSize',
		value: number | string
	) => {
		const parsed = Number(value);
		if (Number.isFinite(parsed) && parsed > 0) update({ [key]: parsed });
	};
</script>

<div
	class="flex flex-col gap-1 rounded border border-brand-border bg-brand-bg-primary p-2 text-xs text-brand-text-sky shadow"
>
	<h1 class="text-end uppercase">Datos</h1>

	<div class="grid grid-cols-2 items-start gap-1 rounded border border-brand-border p-2">
		<span class="col-span-2 font-bold text-brand-text-primary">Datos de Venta</span>
		<PropertyInput
			label="Tamaño"
			min={8}
			max={72}
			step={1}
			value={current.size}
			onChange={updateSize}
		/>
		<div class="flex justify-end">
			<Check
				label="Negrita"
				block={true}
				variant="cyan"
				class="self-end"
				checked={current.bold}
				onchange={updateBold}
			/>
		</div>
		<span class="col-span-2 font-bold text-brand-text-primary">Observaciones</span>
		<PropertyInput
			label="título"
			min={8}
			max={72}
			step={1}
			value={current.observacionesTitleSize}
			onChange={(value) => updateObservacionesSize('observacionesTitleSize', value)}
		/>
		<div class="flex justify-end">
			<Check
				label="Negrita"
				block={true}
				variant="cyan"
				class="self-end"
				checked={current.observacionesTitleBold}
				onchange={(event) =>
					update({ observacionesTitleBold: (event.currentTarget as HTMLInputElement).checked })}
			/>
		</div>
		<PropertyInput
			label="Contenido"
			min={8}
			max={72}
			step={1}
			value={current.observacionesContentSize}
			onChange={(value) => updateObservacionesSize('observacionesContentSize', value)}
		/>
		<div class="flex justify-end">
			<Check
				label="Negrita"
				block={true}
				variant="cyan"
				class="self-end"
				checked={current.observacionesContentBold}
				onchange={(event) =>
					update({ observacionesContentBold: (event.currentTarget as HTMLInputElement).checked })}
			/>
		</div>
	</div>
</div>

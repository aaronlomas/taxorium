<script lang="ts">
	import PropertyInput from '../components/primitives/PropertyInput.svelte';
	import Check from '$lib/components/core/primitives/actions/Check.svelte';
	import type {
		PrintableInvoiceData,
		PrintTemplateKind,
		VoucherFringeLayout
	} from '../invoice/invoiceTypes';
	import { getPaperKindForTemplate } from '../invoice/logoLayout';
	import {
		resolveVoucherFringeLayout,
		saveStoredVoucherFringeLayout
	} from '../invoice/voucherFringeLayout';

	interface Props {
		data: PrintableInvoiceData;
		/** Plantilla que se está editando; cada una guarda su propia franja. */
		template: PrintTemplateKind;
		layout?: VoucherFringeLayout;
	}

	let { data, template, layout = $bindable<VoucherFringeLayout>() }: Props = $props();

	/** Valor estándar de la plantilla/papel actuales. */
	const fallback = $derived(
		resolveVoucherFringeLayout(
			template,
			getPaperKindForTemplate(template),
			data.empresa.voucher_fringe_layout
		)
	);

	// Al cambiar de plantilla o papel se carga la configuración de ese contexto.
	$effect(() => {
		layout = fallback;
	});

	/** Nunca undefined: mientras el effect inicial no corre, usa el estándar. */
	const current = $derived(layout ?? fallback);

	const update = (patch: Partial<VoucherFringeLayout>) => {
		const next: VoucherFringeLayout = { ...current, ...patch };
		layout = next;
		data.empresa.voucher_fringe_layout = next;
		saveStoredVoucherFringeLayout(template, next);
	};

	const updateSize = (key: 'tipoSize' | 'serieSize', value: number | string) => {
		const parsed = Number(value);
		if (Number.isFinite(parsed) && parsed > 0) update({ [key]: parsed });
	};

	const updateBold = (key: 'tipoBold' | 'serieBold', event: Event) => {
		update({ [key]: (event.currentTarget as HTMLInputElement).checked });
	};
</script>

<div
	class="flex flex-col gap-1 rounded border border-brand-border bg-brand-bg-primary p-2 text-xs text-brand-text-sky shadow"
>
	<h1 class="text-end uppercase">Franja</h1>

	<div class="grid grid-cols-2 items-start gap-1 rounded border border-brand-border p-2">
		<span class="col-span-2 font-bold text-brand-text-primary">Nombre de Comprobante</span>
		<PropertyInput
			label="Tamaño"
			min={8}
			max={72}
			step={1}
			value={current.tipoSize}
			onChange={(value) => updateSize('tipoSize', value)}
		/>
		<div class="flex justify-end">
			<Check
				label="Negrita"
				block={true}
				variant="cyan"
				class="self-end"
				checked={current.tipoBold}
				onchange={(event) => updateBold('tipoBold', event)}
			/>
		</div>
		<span class="col-span-2 font-bold text-brand-text-primary">Serie y Número</span>
		<PropertyInput
			label="Tamaño"
			min={6}
			max={48}
			step={1}
			value={current.serieSize}
			onChange={(value) => updateSize('serieSize', value)}
		/>
		<div class="flex justify-end">
			<Check
				label="Negrita"
				block={true}
				variant="cyan"
				class="self-end"
				checked={current.serieBold}
				onchange={(event) => updateBold('serieBold', event)}
			/>
		</div>
	</div>
</div>

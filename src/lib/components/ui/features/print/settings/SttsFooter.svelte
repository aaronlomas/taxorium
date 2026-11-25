<script lang="ts">
	import PropertyInput from '../components/primitives/PropertyInput.svelte';
	import Tab, { type TabItem } from '../components/primitives/Tab.svelte';
	import Check from '$lib/components/core/primitives/actions/Check.svelte';
	import type {
		FooterLayout,
		PrintableInvoiceData,
		PrintTemplateKind,
		QrPosition
	} from '../invoice/invoiceTypes';
	import { getPaperKindForTemplate } from '../invoice/logoLayout';
	import { resolveFooterLayout, saveStoredFooterLayout } from '../invoice/footerLayout';

	interface Props {
		data: PrintableInvoiceData;
		/** El pie solo se configura en la plantilla ticket. */
		template: PrintTemplateKind;
		layout?: FooterLayout;
	}

	let { data, template, layout = $bindable<FooterLayout>() }: Props = $props();

	/** Valor estándar de la plantilla/papel actuales. */
	const fallback = $derived(
		resolveFooterLayout(template, getPaperKindForTemplate(template), data.empresa.footer_layout)
	);

	// Al cambiar de plantilla o papel se carga la configuración de ese contexto.
	$effect(() => {
		layout = fallback;
	});

	/** Nunca undefined: mientras el effect inicial no corre, usa el estándar. */
	const current = $derived(layout ?? fallback);

	const update = (patch: Partial<FooterLayout>) => {
		const next: FooterLayout = { ...current, ...patch };
		layout = next;
		data.empresa.footer_layout = next;
		saveStoredFooterLayout(template, next);
	};

	const updateSize = (key: 'amountSize' | 'qrSize', value: number | string) => {
		const parsed = Number(value);
		if (Number.isFinite(parsed) && parsed > 0) update({ [key]: parsed });
	};

	const updateBold = (event: Event) => {
		update({ amountBold: (event.currentTarget as HTMLInputElement).checked });
	};

	const qrPositionTabs: readonly TabItem[] = [
		{ label: 'Izquierda', value: 'left', title: 'QR a la izquierda' },
		{ label: 'Centro', value: 'center', title: 'QR centrado' },
		{ label: 'Derecha', value: 'right', title: 'QR a la derecha' }
	];
</script>

<div
	class="flex flex-col gap-1 rounded border border-brand-border bg-brand-bg-primary p-2 text-xs text-brand-text-sky shadow"
>
	<h1 class="text-end uppercase">Pie de página</h1>

	<div class="grid grid-cols-2 items-start gap-1 rounded border border-brand-border p-2">
		<span class="col-span-2 font-bold text-brand-text-primary">Importe en letras</span>
		<PropertyInput
			label="Tamaño"
			min={8}
			max={72}
			step={1}
			value={current.amountSize}
			onChange={(value) => updateSize('amountSize', value)}
		/>
		<div class="flex justify-end">
			<Check
				label="Negrita"
				block={true}
				variant="cyan"
				class="self-end"
				checked={current.amountBold}
				onchange={updateBold}
			/>
		</div>
		<span class="col-span-2 font-bold text-brand-text-primary">Posición Código QR</span>
		<Tab
			items={qrPositionTabs}
			value={current.qrPosition}
			onChange={(value) => update({ qrPosition: value as QrPosition })}
			class="col-span-2"
		/>
		<span class="col-span-2 font-bold text-brand-text-primary">Tamaño Código QR</span>
		<PropertyInput
			label="Tamaño"
			min={64}
			max={256}
			step={8}
			value={current.qrSize}
			onChange={(value) => updateSize('qrSize', value)}
		/>
	</div>
</div>

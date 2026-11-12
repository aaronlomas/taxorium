<script lang="ts">
	import { onMount } from 'svelte';
	import Modal from '$lib/components/core/primitives/feedback/Modal.svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import Fecha from '$lib/components/core/primitives/forms/InputDate.svelte';
	import Input from '$lib/components/core/primitives/forms/Input.svelte';
	import Number from '$lib/components/core/primitives/forms/Number.svelte';
	import Select from '$lib/components/core/primitives/forms/Select.svelte';

	import {
		purchaseClient,
		purchasesStore,
		editingPurchase,
		type CreatePurchasePayload
	} from '$lib/features/purchase';
	import {
		catalogoStore,
		monedasOptions,
		tiposComprobanteOperacionOptions
	} from '$lib/features/catalogos';
	import { vendorsStore, type Vendor } from '$lib/features/vendors';
	import { taxoLog } from '$lib/features/taxoLog';

	let { isOpen = $bindable(false), onClose }: { isOpen: boolean; onClose: () => void } = $props();

	function todayIso(): string {
		const d = new Date();
		const yyyy = d.getFullYear();
		const mm = String(d.getMonth() + 1).padStart(2, '0');
		const dd = String(d.getDate()).padStart(2, '0');
		return `${yyyy}-${mm}-${dd}`;
	}

	// Form state
	let fechaEmision = $state(todayIso());
	let proveedorId = $state<number | ''>('');
	let tipoComprobante = $state('01');
	let serie = $state('F001');
	let numero = $state('');
	let moneda = $state('PEN');
	let tipoCambio = $state<number | string>('1.00');
	let gravado = $state<number | string>('0.00');
	let igv = $state<number | string>('0.00');
	let error = $state('');
	let loading = $state(false);

	const esDolar = $derived(moneda === 'USD');
	const total = $derived((window.Number(gravado) || 0) + (window.Number(igv) || 0));

	let proveedoresOptions = $derived(
		$vendorsStore.map((v: Vendor) => ({
			value: v.id,
			label: `${v.numero_documento} - ${v.nombre}`
		}))
	);

	onMount(() => {
		catalogoStore.load();
		vendorsStore.load();
	});

	$effect(() => {
		if ($editingPurchase) {
			fechaEmision = $editingPurchase.fecha_emision || todayIso();
			proveedorId = $editingPurchase.proveedor_id;
			tipoComprobante = $editingPurchase.tipo_comprobante || '01';
			serie = $editingPurchase.serie || 'F001';
			numero = $editingPurchase.numero || '';
			moneda = $editingPurchase.moneda || 'PEN';
			tipoCambio = $editingPurchase.tipo_cambio ?? 1;
			gravado = $editingPurchase.gravado ?? 0;
			igv = $editingPurchase.igv ?? 0;
			error = '';
		} else if (isOpen) {
			resetForm();
		}
	});

	function resetForm() {
		fechaEmision = todayIso();
		proveedorId = '';
		tipoComprobante = '01';
		serie = 'F001';
		numero = '';
		moneda = 'PEN';
		tipoCambio = '1.00';
		gravado = '0.00';
		igv = '0.00';
		error = '';
	}

	async function handleSubmit() {
		if (!fechaEmision) {
			error = 'La fecha de emisión es requerida';
			return;
		}
		if (proveedorId === '') {
			error = 'Seleccione un proveedor';
			return;
		}
		if (!serie.trim() || !numero.trim()) {
			error = 'La serie y el número son requeridos';
			return;
		}

		error = '';
		loading = true;

		try {
			const payload: CreatePurchasePayload = {
				fecha_emision: fechaEmision,
				proveedor_id: window.Number(proveedorId),
				tipo_comprobante: tipoComprobante,
				serie: serie.trim(),
				numero: numero.trim(),
				moneda: moneda || 'PEN',
				tipo_cambio: esDolar ? window.Number(tipoCambio) || 1 : 1,
				gravado: window.Number(gravado) || 0,
				igv: window.Number(igv) || 0,
				total: total
			};

			if ($editingPurchase) {
				await purchaseClient.updatePurchase($editingPurchase.id, payload);
				taxoLog.info(`Compra ${payload.serie}-${payload.numero} actualizada`, 'compras');
			} else {
				await purchaseClient.createPurchase(payload);
				taxoLog.info(`Compra ${payload.serie}-${payload.numero} registrada`, 'compras');
			}

			$editingPurchase = null;
			resetForm();
			await purchasesStore.load();
			onClose();
		} catch (err: any) {
			const msg = err?.message ?? 'Error al guardar la compra';
			error = msg;
			taxoLog.error(msg, 'compras');
		} finally {
			loading = false;
		}
	}

	function handleCloseModal() {
		$editingPurchase = null;
		resetForm();
		onClose();
	}

	const CURRENCY_SYMBOL: Record<string, string> = {
		PEN: 'S/.',
		USD: '$',
		EUR: '€'
	};
</script>

<Modal
	bind:isOpen
	onClose={handleCloseModal}
	title={$editingPurchase ? 'Editar Compra' : 'Registrar Compra'}
>
	<div class="grid w-lg grid-cols-2 gap-2 p-3">
		<Fecha id="fechaEmision" label="Fecha de Emisión" bind:value={fechaEmision} />

		<Select
			id="proveedor"
			label="Proveedor"
			placeholder="Seleccionar proveedor..."
			required
			options={proveedoresOptions}
			bind:value={proveedorId}
		/>

		<Select
			id="tipoComprobante"
			label="Tipo de Documento"
			options={$tiposComprobanteOperacionOptions}
			bind:value={tipoComprobante}
		/>

		<div class="grid grid-cols-2 gap-2">
			<Input id="serie" label="Serie" required bind:value={serie} />
			<Input id="numero" label="Número" required bind:value={numero} />
		</div>

		<Select id="moneda" label="Moneda" options={$monedasOptions} bind:value={moneda} />

		<Number
			id="tipoCambio"
			label="Tipo de Cambio"
			step={0.01}
			decimals={2}
			min={0}
			disabled={!esDolar}
			bind:value={tipoCambio}
		/>

		<Number id="gravado" label="Gravado" step={0.01} decimals={2} min={0} bind:value={gravado} />

		<Number id="igv" label="I.G.V." step={0.01} decimals={2} min={0} bind:value={igv} />

		<div
			class="col-span-2 flex items-center justify-between rounded-sm border border-brand-border bg-brand-bg-secondary px-3 py-2 text-sm"
		>
			<span class="text-brand-text-secondary">TOTAL</span>
			<span class="font-medium text-brand-text-primary">
				{CURRENCY_SYMBOL[moneda] ?? 'S/.'}
				{total.toFixed(2)}
			</span>
		</div>
	</div>

	{#if error}
		<div class="px-3 pb-1 text-xs text-red-400">
			{error}
		</div>
	{/if}

	<div class="flex items-center justify-end gap-3 p-2">
		<Button type="button" variant="outline" onclick={handleCloseModal}>Cancelar</Button>
		<Button type="button" variant="primary" onclick={handleSubmit} disabled={loading}>
			{loading ? 'Guardando...' : $editingPurchase ? 'Actualizar' : 'Guardar'}
		</Button>
	</div>
</Modal>

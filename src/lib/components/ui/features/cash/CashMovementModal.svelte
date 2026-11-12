<script lang="ts">
	import Modal from '$lib/components/core/primitives/feedback/Modal.svelte';
	import Select from '$lib/components/core/primitives/forms/Select.svelte';
	import NumberInput from '$lib/components/core/primitives/forms/Number.svelte';
	import Input from '$lib/components/core/primitives/forms/Input.svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import { cashStore } from '$lib/features/cash';
	import { sellerAuth } from '$lib/features/sellerAuth';
	import { auth } from '$lib/features/auth';
	import { IconTrendingUp, IconTrendingDown } from '@tabler/icons-svelte';

	interface Props {
		isOpen: boolean;
		onClose: () => void;
		sesionId: number;
		tipoDefault?: 'ingreso' | 'egreso';
	}

	let {
		isOpen = $bindable(false),
		onClose,
		sesionId,
		tipoDefault = 'ingreso'
	}: Props = $props();

	let tipo = $state<'ingreso' | 'egreso'>('ingreso');
	let metodoPago = $state('Efectivo');
	let monto = $state<number | string>('');
	let motivo = $state('');
	let cargando = $state(false);
	let error = $state<string | null>(null);

	$effect(() => {
		if (isOpen) {
			tipo = tipoDefault;
			metodoPago = 'Efectivo';
			monto = '';
			motivo = '';
			error = null;
			cargando = false;
		}
	});

	const tiposOpciones = [
		{ value: 'ingreso', label: '➕ Ingreso (Entrada de dinero)' },
		{ value: 'egreso', label: '➖ Egreso (Salida / Gasto de caja)' }
	];

	const metodosOpciones = [
		{ value: 'Efectivo', label: 'Efectivo (Cajón de dinero)' },
		{ value: 'Tarjeta', label: 'Tarjeta / POS' },
		{ value: 'Billetera Digital', label: 'Billetera Digital (Yape / Plin)' },
		{ value: 'Transferencia', label: 'Transferencia Bancaria' }
	];

	async function handleSubmit() {
		const valMonto = Number(monto);
		if (!Number.isFinite(valMonto) || valMonto <= 0) {
			error = 'Ingrese un monto válido mayor a 0.';
			return;
		}

		if (!motivo.trim()) {
			error = 'Debe especificar el motivo del movimiento.';
			return;
		}

		cargando = true;
		error = null;

		try {
			const usuario = $sellerAuth?.nombres || $sellerAuth?.usuario || $auth?.user?.email || 'Administrador';
			await cashStore.registrarMovimiento({
				sesion_id: sesionId,
				tipo,
				origen: 'manual',
				metodo_pago: metodoPago,
				monto: valMonto,
				motivo: motivo.trim(),
				usuario
			});

			onClose();
		} catch (e) {
			error = e instanceof Error ? e.message : String(e);
		} finally {
			cargando = false;
		}
	}
</script>

<Modal bind:isOpen {onClose} title={tipo === 'ingreso' ? 'Registrar Ingreso a Caja' : 'Registrar Egreso de Caja'}>
	<div class="grid w-130 max-w-full gap-4 p-4 text-sm">
		<!-- Selector de tipo visual -->
		<div class="grid grid-cols-2 gap-2">
			<button
				type="button"
				class="flex items-center justify-center gap-2 rounded-md border p-2.5 font-medium transition-colors {tipo ===
				'ingreso'
					? 'border-emerald-500 bg-emerald-950/40 text-emerald-300'
					: 'border-brand-border bg-brand-bg-secondary text-brand-text-secondary hover:text-white'}"
				onclick={() => (tipo = 'ingreso')}
			>
				<IconTrendingUp size={18} class="text-emerald-400" />
				<span>Ingreso</span>
			</button>

			<button
				type="button"
				class="flex items-center justify-center gap-2 rounded-md border p-2.5 font-medium transition-colors {tipo ===
				'egreso'
					? 'border-rose-500 bg-rose-950/40 text-rose-300'
					: 'border-brand-border bg-brand-bg-secondary text-brand-text-secondary hover:text-white'}"
				onclick={() => (tipo = 'egreso')}
			>
				<IconTrendingDown size={18} class="text-rose-400" />
				<span>Egreso / Gasto</span>
			</button>
		</div>

		<div>
			<Select
				id="metodoMovimiento"
				label="Método o Medio"
				options={metodosOpciones}
				bind:value={metodoPago}
			/>
		</div>

		<div>
			<NumberInput
				id="montoMovimiento"
				label="Importe (S/)"
				bind:value={monto}
				min={0.01}
				step={0.5}
			/>
		</div>

		<div>
			<Input
				id="motivoMovimiento"
				label="Motivo o Concepto"
				placeholder={tipo === 'ingreso' ? 'Ej. Aporte de cambio extra, cobro menor' : 'Ej. Compra de insumos de limpieza, pago de flete'}
				bind:value={motivo}
			/>
		</div>

		{#if error}
			<div class="rounded border border-red-500/30 bg-red-950/30 px-3 py-2 text-xs text-red-300">
				⚠ {error}
			</div>
		{/if}

		<div class="flex items-center justify-end gap-2 border-t border-brand-border pt-3">
			<Button variant="outline" onclick={onClose} disabled={cargando}>
				{#snippet children()}
					Cancelar
				{/snippet}
			</Button>

			<Button
				variant={tipo === 'ingreso' ? 'primary' : 'outline'}
				onclick={handleSubmit}
				disabled={cargando}
			>
				{#snippet children()}
					{cargando ? 'Guardando...' : tipo === 'ingreso' ? 'Registrar Ingreso' : 'Registrar Salida'}
				{/snippet}
			</Button>
		</div>
	</div>
</Modal>


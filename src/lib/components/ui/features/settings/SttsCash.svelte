<script lang="ts">
	import { onMount } from 'svelte';
	import { cashStore, cajasStore } from '$lib/features/cash';
	import Switch from '$lib/components/core/primitives/actions/Switch.svelte';
	import { IconCashRegister, IconCheck, IconInfoCircle } from '@tabler/icons-svelte';

	let guardadoExitoso = $state(false);
	let showInfo = $state(false);

	let moduloCajaActivo = $derived($cashStore.moduloActivo);
	let cajas = $derived($cajasStore);

	onMount(async () => {
		await cashStore.load();
		await cajasStore.load();
	});

	async function toggleModuloCaja(valor: boolean) {
		await cashStore.setModuloActivo(valor);
		showInfo = true;
		guardadoExitoso = true;
		setTimeout(() => {
			guardadoExitoso = false;
		}, 3000);
	}
</script>

<div class="flex flex-col gap-2 text-sm text-brand-text-primary">
	<div class="flex flex-wrap items-center justify-between gap-2">
		<div class="flex items-center gap-1.5">
			<h1 class="font-bold text-brand-text-secondary">CONTROL DE CAJA</h1>
			<button
				type="button"
				class="cursor-pointer text-brand-text-secondary transition-colors hover:text-brand-text-primary"
				onclick={() => (showInfo = !showInfo)}
				title="Ver información del modo de caja"
			>
				<IconInfoCircle size={15} />
			</button>
		</div>
	</div>

	<div class="flex w-full flex-col gap-3 bg-brand-bg-primary p-3">
		<div class="flex items-start justify-between gap-4">
			<div class="flex items-center gap-3">
				<div
					class="flex size-9 items-center justify-center rounded bg-emerald-500/10 text-emerald-500"
				>
					<IconCashRegister size={20} />
				</div>
				<div>
					<p class="text-sm font-semibold text-brand-text-primary">
						Exigir Apertura de Turno y Arqueo Diario
					</p>
					<p class="text-xs text-brand-text-secondary">
						Al habilitarse, el punto de venta valida que exista una caja abierta antes de emitir
						comprobantes.
					</p>
				</div>
			</div>

			<div class="flex items-center gap-2">
				{#if guardadoExitoso}
					<span class="flex items-center gap-1 text-xs text-emerald-500 transition-opacity">
						<IconCheck size={14} /> Guardado
					</span>
				{/if}
				<Switch
					checked={moduloCajaActivo}
					onChange={(valor) => toggleModuloCaja(valor)}
					label={moduloCajaActivo ? 'Habilitado' : 'Deshabilitado'}
					size="md"
				/>
			</div>
		</div>

		{#if cajas.length > 0}
			<div class="flex flex-wrap items-center gap-2 border-t border-brand-border/40 pt-1">
				<span class="text-xs font-medium text-brand-text-secondary"
					>Cajas / Puestos configurados:</span
				>
				{#each cajas as caja (caja.id)}
					<span
						class="rounded border border-brand-border bg-brand-bg-secondary px-2 py-0.5 text-xs text-brand-text-primary"
					>
						{caja.nombre}
					</span>
				{/each}
			</div>
		{/if}
	</div>
</div>

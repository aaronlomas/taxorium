<script lang="ts">
	import NumberInput from '$lib/components/core/primitives/forms/Number.svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import { IconAlertTriangle } from '@tabler/icons-svelte';
	import { icbperStore, ICBPER_TASA_DEFAULT } from '$lib/features/settings';

	let tasa = $state(ICBPER_TASA_DEFAULT);
	let guardando = $state(false);
	let guardado = $state(false);

	// Mantiene el input sincronizado con la tarifa cargada desde SQLite.
	$effect(() => {
		tasa = $icbperStore;
	});

	async function guardar() {
		guardando = true;
		guardado = false;
		await icbperStore.setTasa(Number(tasa));
		guardando = false;
		guardado = true;
		setTimeout(() => (guardado = false), 2500);
	}
</script>

<div class="flex flex-col gap-1 bg-brand-bg-secondary p-2">
	<div class="flex flex-col text-sm">
		<h1 class="font-semibold">- IMPUESTOS</h1>
		<p class="text-amber-400 flex items-center gap-1">
			<IconAlertTriangle size={14} />
			No se recomienda alterar los valores de esta sección, a menos que se tenga conocimiento de la normativa vigente.</p
		>
	</div>
	<!-- SECCIÓN ICBPER -->
	<div class="flex flex-col gap-2">
		<!-- TITULO -->
		<!--CARD ICBPER -->
		<div class="w-full bg-brand-bg-primary p-2">
			<p class="text-sm">
				Impuesto a la bolsa plástica (ICBPER), Tributo 7152 - SUNAT
			</p>

			<div class="flex items-end gap-3">
				<div class="w-40">
					<NumberInput
						id="icbperTasa"
						label="Tarifa por bolsa (S/)"
						bind:value={tasa}
						step={0.1}
						min={0}
					/>
				</div>
				<Button variant="primary" onclick={guardar} disabled={guardando}>
					{#snippet children()}
						{guardando ? 'Guardando...' : 'Guardar'}
					{/snippet}
				</Button>
			</div>

			{#if guardado}
				<p class="mt-2 text-xs text-emerald-400">Tarifa guardada correctamente.</p>
			{/if}
		</div>
	</div>
</div>

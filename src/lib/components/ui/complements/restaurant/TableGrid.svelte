<script lang="ts">
	import type { Ambiente, Mesa, MesaEstado } from '$lib/features/complements/restaurant/types';
	import TableCard from './TableCard.svelte';

	interface Props {
		ambientes: Ambiente[];
		mesaSeleccionada: Mesa | null;
		onselectmesa: (mesa: Mesa) => void;
	}

	let { ambientes, mesaSeleccionada, onselectmesa }: Props = $props();

	let ambienteActivoId = $state<number | 'todos'>('todos');
	let filtroEstado = $state<MesaEstado | 'todos'>('todos');

	// Ambientes filtrados
	let mesasFiltradas = $derived.by(() => {
		const todasLasMesas = ambientes
			.filter((a) => ambienteActivoId === 'todos' || a.id === ambienteActivoId)
			.flatMap((a) => a.mesas);

		if (filtroEstado === 'todos') {
			return todasLasMesas;
		}
		return todasLasMesas.filter((m) => m.estado === filtroEstado);
	});

	// Conteo de estados
	let conteos = $derived.by(() => {
		const todas = ambientes.flatMap((a) => a.mesas);
		return {
			total: todas.length,
			libres: todas.filter((m) => m.estado === 'libre').length,
			ocupadas: todas.filter((m) => m.estado === 'ocupada').length,
			porCobrar: todas.filter((m) => m.estado === 'cuenta_solicitada').length,
			sucias: todas.filter((m) => m.estado === 'sucia').length
		};
	});
</script>

<div
	class="flex min-h-full flex-1 flex-col gap-4 bg-brand-bg-primary p-2 text-brand-text-secondary"
>
	<!-- Barra superior: Selector de Ambientes y Filtros de Estado -->
	<div class="flex flex-wrap items-center justify-between gap-3 border-b border-brand-border p-2">
		<!-- Pestañas de Ambientes -->
		<div class="flex flex-wrap items-center gap-1.5">
			<button
				type="button"
				class={[
					'cursor-pointer rounded-md px-3 py-1.5 text-xs font-medium transition-colors',
					ambienteActivoId === 'todos'
						? 'bg-blue-900 text-white shadow-sm'
						: 'bg-brand-bg-secondary hover:text-white'
				]}
				onclick={() => (ambienteActivoId = 'todos')}
			>
				Todos los ambientes
			</button>
			{#each ambientes as ambiente (ambiente.id)}
				<button
					type="button"
					class={[
						'cursor-pointer rounded-md px-3 py-1.5 text-xs font-medium transition-colors',
						ambienteActivoId === ambiente.id
							? 'bg-blue-900 text-white shadow-sm'
							: 'bg-brand-bg-secondary hover:text-white'
					]}
					onclick={() => (ambienteActivoId = ambiente.id)}
				>
					{ambiente.nombre} ({ambiente.mesas.length})
				</button>
			{/each}
		</div>

		<!-- Chips de filtro de estado rápido -->
		<div class="flex items-center gap-1.5 text-xs">
			<button
				type="button"
				class={[
					'cursor-pointer rounded-full bg-brand-bg-secondary px-2.5 py-1 transition-colors',
					filtroEstado === 'todos' ? 'font-semibold text-sky-300' : 'hover:text-sky-300'
				]}
				onclick={() => (filtroEstado = 'todos')}
			>
				Todas: {conteos.total}
			</button>
			<button
				type="button"
				class={[
					'cursor-pointer rounded-full bg-brand-bg-secondary px-2.5 py-1 transition-colors',
					filtroEstado === 'libre'
						? 'font-semibold text-emerald-400'
						: 'border-brand-border hover:text-emerald-400'
				]}
				onclick={() => (filtroEstado = 'libre')}
			>
				Libres: {conteos.libres}
			</button>
			<button
				type="button"
				class={[
					'cursor-pointer rounded-full bg-brand-bg-secondary px-2.5 py-1 transition-colors',
					filtroEstado === 'ocupada'
						? 'font-semibold text-sky-400'
						: 'border-brand-border hover:text-sky-400'
				]}
				onclick={() => (filtroEstado = 'ocupada')}
			>
				Ocupadas: {conteos.ocupadas}
			</button>
			<button
				type="button"
				class={[
					'cursor-pointer rounded-full bg-brand-bg-secondary px-2.5 py-1 transition-colors',
					filtroEstado === 'cuenta_solicitada'
						? 'font-semibold text-amber-400'
						: 'hover:text-amber-400'
				]}
				onclick={() => (filtroEstado = 'cuenta_solicitada')}
			>
				Por cobrar: {conteos.porCobrar}
			</button>
			<button
				type="button"
				class={[
					'cursor-pointer rounded-full bg-brand-bg-secondary px-2.5 py-1 transition-colors',
					filtroEstado === 'sucia' ? 'font-semibold text-rose-400' : 'hover:text-rose-400'
				]}
				onclick={() => (filtroEstado = 'sucia')}
			>
				Sucias: {conteos.sucias}
			</button>
		</div>
	</div>

	<!-- Grilla de Mesas -->
	{#if mesasFiltradas.length === 0}
		<div
			class="flex flex-col items-center justify-center rounded-lg border border-dashed border-brand-border bg-brand-bg-secondary/40 p-12 text-center text-brand-text-secondary"
		>
			<p class="text-sm font-medium text-brand-text-primary">No se encontraron mesas</p>
			<p class="mt-1 text-xs">Intenta cambiando el filtro o agrega mesas en configuración.</p>
		</div>
	{:else}
		<div class="grid grid-cols-[repeat(auto-fill,minmax(130px,1fr))] gap-3">
			{#each mesasFiltradas as mesa (mesa.id)}
				<TableCard
					{mesa}
					selected={mesaSeleccionada?.id === mesa.id}
					onclick={() => onselectmesa(mesa)}
				/>
			{/each}
		</div>
	{/if}
</div>

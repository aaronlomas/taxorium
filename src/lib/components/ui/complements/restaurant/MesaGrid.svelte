<script lang="ts">
	import type { Ambiente, Mesa, MesaEstado } from '$lib/features/complements/restaurant/types';
	import MesaCard from './MesaCard.svelte';
	import { Button } from '$lib/components/core/primitives';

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

<div class="flex flex-col gap-4">
	<!-- Barra superior: Selector de Ambientes y Filtros de Estado -->
	<div class="flex flex-wrap items-center justify-between gap-3 border-b border-brand-border pb-3">
		<!-- Pestañas de Ambientes -->
		<div class="flex flex-wrap items-center gap-1.5">
			<button
				type="button"
				class={[
					'px-3 py-1.5 text-xs font-medium rounded-md transition-colors cursor-pointer',
					ambienteActivoId === 'todos'
						? 'bg-blue-900 text-white shadow-sm'
						: 'bg-brand-bg-secondary text-brand-text-secondary hover:text-white hover:bg-brand-bg-primary'
				]}
				onclick={() => (ambienteActivoId = 'todos')}
			>
				Todos los ambientes
			</button>
			{#each ambientes as ambiente (ambiente.id)}
				<button
					type="button"
					class={[
						'px-3 py-1.5 text-xs font-medium rounded-md transition-colors cursor-pointer',
						ambienteActivoId === ambiente.id
							? 'bg-blue-900 text-white shadow-sm'
							: 'bg-brand-bg-secondary text-brand-text-secondary hover:text-white hover:bg-brand-bg-primary'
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
					'px-2.5 py-1 rounded-full transition-colors cursor-pointer border',
					filtroEstado === 'todos'
						? 'border-sky-400 bg-sky-950/40 text-sky-300 font-semibold'
						: 'border-brand-border text-slate-400 hover:text-slate-200'
				]}
				onclick={() => (filtroEstado = 'todos')}
			>
				Todas ({conteos.total})
			</button>
			<button
				type="button"
				class={[
					'px-2.5 py-1 rounded-full transition-colors cursor-pointer border',
					filtroEstado === 'libre'
						? 'border-emerald-400 bg-emerald-950/40 text-emerald-300 font-semibold'
						: 'border-brand-border text-slate-400 hover:text-emerald-400'
				]}
				onclick={() => (filtroEstado = 'libre')}
			>
				Libres ({conteos.libres})
			</button>
			<button
				type="button"
				class={[
					'px-2.5 py-1 rounded-full transition-colors cursor-pointer border',
					filtroEstado === 'ocupada'
						? 'border-sky-400 bg-sky-950/40 text-sky-300 font-semibold'
						: 'border-brand-border text-slate-400 hover:text-sky-400'
				]}
				onclick={() => (filtroEstado = 'ocupada')}
			>
				Ocupadas ({conteos.ocupadas})
			</button>
			<button
				type="button"
				class={[
					'px-2.5 py-1 rounded-full transition-colors cursor-pointer border',
					filtroEstado === 'cuenta_solicitada'
						? 'border-amber-400 bg-amber-950/40 text-amber-300 font-semibold'
						: 'border-brand-border text-slate-400 hover:text-amber-400'
				]}
				onclick={() => (filtroEstado = 'cuenta_solicitada')}
			>
				Por cobrar ({conteos.porCobrar})
			</button>
			<button
				type="button"
				class={[
					'px-2.5 py-1 rounded-full transition-colors cursor-pointer border',
					filtroEstado === 'sucia'
						? 'border-rose-400 bg-rose-950/40 text-rose-300 font-semibold'
						: 'border-brand-border text-slate-400 hover:text-rose-400'
				]}
				onclick={() => (filtroEstado = 'sucia')}
			>
				Sucias ({conteos.sucias})
			</button>
		</div>
	</div>

	<!-- Grilla de Mesas -->
	{#if mesasFiltradas.length === 0}
		<div class="flex flex-col items-center justify-center p-12 text-center rounded-lg border border-dashed border-brand-border bg-brand-bg-secondary/40">
			<svg class="size-10 text-slate-500 mb-2" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
				<path d="M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H20v20H6.5a2.5 2.5 0 0 1-2.5-2.5Z" />
			</svg>
			<p class="text-sm font-medium text-slate-300">No se encontraron mesas</p>
			<p class="text-xs text-slate-500 mt-1">Intenta cambiando el filtro o agrega mesas en configuración.</p>
		</div>
	{:else}
		<div class="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-4 lg:grid-cols-5 xl:grid-cols-6 gap-3">
			{#each mesasFiltradas as mesa (mesa.id)}
				<MesaCard
					{mesa}
					selected={mesaSeleccionada?.id === mesa.id}
					onclick={() => onselectmesa(mesa)}
				/>
			{/each}
		</div>
	{/if}
</div>


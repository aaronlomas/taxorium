<script lang="ts">
	import { onMount } from 'svelte';
	import { IconAdjustments, IconHistory } from '@tabler/icons-svelte';
	import Table, { row, cell, headCell } from '$lib/components/core/primitives/data/Table.svelte';
	import Hint from '$lib/components/core/primitives/data/Hint.svelte';
	import StockStatusControls from './StockStatusControls.svelte';
	import { stockStore, type StockStatus } from '$lib/features/inventory';
	import { catalogoStore, getUnitDisplay } from '$lib/features/catalogos';
	import { exportData, type ExportFormat } from '$lib/utilities/formats/export';
	import { taxoLog } from '$lib/features/taxoLog';

	interface Props {
		onOpenInbound: () => void;
		onOpenOutbound: () => void;
		onOpenAdjustment: (item?: StockStatus) => void;
		onViewKardex: (item: StockStatus) => void;
	}

	let { onOpenInbound, onOpenOutbound, onOpenAdjustment, onViewKardex }: Props = $props();

	// Configuración de columnas visibles con persistencia
	let columnas = $state([
		{ id: 'codigo_interno', key: 'codigo_interno', label: 'Cód. Interno', checked: true },
		{ id: 'nombre', key: 'nombre', label: 'Producto', checked: true },
		{ id: 'codigo_unidad', key: 'codigo_unidad', label: 'Unidad', checked: true },
		{ id: 'categoria', key: 'categoria', label: 'Categoría', checked: false },
		{ id: 'stock_actual', key: 'stock_actual', label: 'Stock Actual', checked: true },
		{ id: 'stock_minimo', key: 'stock_minimo', label: 'Stock Mínimo', checked: true },
		{ id: 'costo_unitario', key: 'costo_unitario', label: 'Costo Compra', checked: true },
		{ id: 'valorizado', key: 'valorizado', label: 'Valorizado', checked: true },
		{ id: 'estado', key: 'estado', label: 'Estado', checked: true }
	]);

	let columnasVisibles = $derived(columnas.filter((c) => c.checked));

	let searchTerm = $state('');
	let filtroEstado = $state('');
	let order = $state<'asc' | 'desc'>('asc');

	onMount(() => {
		stockStore.load();
		catalogoStore.load();
	});

	// Filtrado de stock por texto y estado
	let stockFiltrado = $derived.by(() => {
		const filtrados = $stockStore.filter((item) => {
			// Filtro por estado
			if (filtroEstado === 'alerta' && !item.alerta_stock) return false;
			if (filtroEstado === 'agotado' && item.stock_actual > 0) return false;
			if (filtroEstado === 'optimo' && (item.alerta_stock || item.stock_actual <= 0)) return false;

			// Filtro por texto
			if (!searchTerm.trim()) return true;
			const term = searchTerm.toLowerCase();

			return (
				item.nombre.toLowerCase().includes(term) ||
				(item.codigo_interno && item.codigo_interno.toLowerCase().includes(term)) ||
				(item.categoria && item.categoria.toLowerCase().includes(term)) ||
				(item.marca && item.marca.toLowerCase().includes(term))
			);
		});

		return [...filtrados].sort((a, b) => {
			const comparison = a.nombre.localeCompare(b.nombre, 'es', { sensitivity: 'base' });
			return order === 'asc' ? comparison : comparison * -1;
		});
	});

	async function handleExport(format: ExportFormat) {
		const savedPath = await exportData(
			stockFiltrado,
			columnasVisibles,
			'estado_inventario',
			format
		);
		if (savedPath) {
			taxoLog.info(`Reporte de inventario exportado en: ${savedPath}`, 'inventario');
		}
	}
</script>

<div class="flex flex-1 flex-col gap-2 p-2">
	<!-- Barra de controles y filtros -->
	<StockStatusControls
		bind:columnas
		bind:searchTerm
		bind:filtroEstado
		bind:order
		{onOpenInbound}
		{onOpenOutbound}
		onOpenAdjustment={() => onOpenAdjustment()}
		onExport={handleExport}
	/>

	<!-- Tabla de estado de stock -->
	<Table>
		{#snippet head()}
			<tr>
				{#if columnas.find((c) => c.id === 'codigo_interno')?.checked}
					{#snippet hCod()}
						Cód. Interno
					{/snippet}
					{@render headCell({ children: hCod })}
				{/if}

				{#if columnas.find((c) => c.id === 'nombre')?.checked}
					{#snippet hNombre()}
						Producto
					{/snippet}
					{@render headCell({ children: hNombre })}
				{/if}

				{#if columnas.find((c) => c.id === 'codigo_unidad')?.checked}
					{#snippet hUnidad()}
						Unidad
					{/snippet}
					{@render headCell({ children: hUnidad })}
				{/if}

				{#if columnas.find((c) => c.id === 'categoria')?.checked}
					{#snippet hCat()}
						Categoría
					{/snippet}
					{@render headCell({ children: hCat })}
				{/if}

				{#if columnas.find((c) => c.id === 'stock_minimo')?.checked}
					{#snippet hMin()}
						Stock Mínimo
					{/snippet}
					{@render headCell({ children: hMin })}
				{/if}

				{#if columnas.find((c) => c.id === 'stock_actual')?.checked}
					{#snippet hStock()}
						Stock Actual
					{/snippet}
					{@render headCell({ children: hStock })}
				{/if}

				{#if columnas.find((c) => c.id === 'costo_unitario')?.checked}
					{#snippet hCosto()}
						Costo Unit.
					{/snippet}
					{@render headCell({ children: hCosto })}
				{/if}

				{#if columnas.find((c) => c.id === 'valorizado')?.checked}
					{#snippet hValor()}
						Valorizado
					{/snippet}
					{@render headCell({ children: hValor })}
				{/if}

				{#if columnas.find((c) => c.id === 'estado')?.checked}
					{#snippet hEstado()}
						Estado
					{/snippet}
					{@render headCell({ children: hEstado })}
				{/if}

				{#snippet hAcciones()}
					Acciones
				{/snippet}
				{@render headCell({ children: hAcciones })}
			</tr>
		{/snippet}

		{#snippet body()}
			{#if stockFiltrado.length === 0}
				<tr>
					<td
						colspan={columnasVisibles.length + 1}
						class="py-8 text-center text-sm text-neutral-500"
					>
						No se encontraron productos registrados en el inventario.
					</td>
				</tr>
			{:else}
				{#each stockFiltrado as item (item.producto_id)}
					{#snippet rowData()}
						{#if columnas.find((c) => c.id === 'codigo_interno')?.checked}
							{#snippet cCod()}
								<span class="font-mono text-xs text-brand-text-secondary">
									{item.codigo_interno ?? '-'}
								</span>
							{/snippet}
							{@render cell({ children: cCod })}
						{/if}

						{#if columnas.find((c) => c.id === 'nombre')?.checked}
							{#snippet cNombre()}
								<div class="text-left font-medium text-brand-text-primary">
									{item.nombre}
								</div>
							{/snippet}
							{@render cell({ children: cNombre })}
						{/if}

						{#if columnas.find((c) => c.id === 'codigo_unidad')?.checked}
							{#snippet cUnidad()}
								<span class="text-xs text-brand-text-secondary">
									{getUnitDisplay(item.codigo_unidad)}
								</span>
							{/snippet}
							{@render cell({ children: cUnidad })}
						{/if}

						{#if columnas.find((c) => c.id === 'categoria')?.checked}
							{#snippet cCat()}
								<span class="text-xs text-brand-text-secondary">
									{item.categoria ?? '-'}
								</span>
							{/snippet}
							{@render cell({ children: cCat })}
						{/if}

						{#if columnas.find((c) => c.id === 'stock_minimo')?.checked}
							{#snippet cMin()}
								<span class="text-xs text-brand-text-secondary">
									{item.stock_minimo.toFixed(2)}
								</span>
							{/snippet}
							{@render cell({ children: cMin })}
						{/if}

						{#if columnas.find((c) => c.id === 'stock_actual')?.checked}
							{#snippet cStock()}
								<span
									class="font-mono text-sm font-semibold {item.stock_actual <= 0
										? 'text-rose-400'
										: item.alerta_stock
											? 'text-amber-400'
											: 'text-emerald-400'}"
								>
									{item.stock_actual.toFixed(2)}
								</span>
							{/snippet}
							{@render cell({ children: cStock })}
						{/if}

						{#if columnas.find((c) => c.id === 'costo_unitario')?.checked}
							{#snippet cCosto()}
								<span class="text-xs text-brand-text-secondary">
									S/ {item.costo_unitario.toFixed(2)}
								</span>
							{/snippet}
							{@render cell({ children: cCosto })}
						{/if}

						{#if columnas.find((c) => c.id === 'valorizado')?.checked}
							{#snippet cValor()}
								<span class="font-mono text-xs font-medium text-brand-text-primary">
									S/ {item.valorizado.toFixed(2)}
								</span>
							{/snippet}
							{@render cell({ children: cValor })}
						{/if}

						{#if columnas.find((c) => c.id === 'estado')?.checked}
							{#snippet cEstado()}
								{#if item.stock_actual <= 0}
									<span
										class="rounded-md border border-rose-500/20 bg-rose-500/10 px-2 py-0.5 text-xs font-medium text-rose-400"
									>
										Agotado
									</span>
								{:else if item.alerta_stock}
									<span
										class="rounded-md border border-amber-500/20 bg-amber-500/10 px-2 py-0.5 text-xs font-medium text-amber-400"
									>
										Bajo Stock
									</span>
								{:else}
									<span
										class="rounded-md border border-emerald-500/20 bg-emerald-500/10 px-2 py-0.5 text-xs font-medium text-emerald-400"
									>
										Óptimo
									</span>
								{/if}
							{/snippet}
							{@render cell({ children: cEstado })}
						{/if}

						{#snippet cAcciones()}
							<div class="flex items-center justify-center gap-1.5 py-1">
								<Hint text="Ver historial de Kardex" side="left">
									<button
										type="button"
										onclick={() => onViewKardex(item)}
										class="cursor-pointer rounded-lg p-1.5 text-sky-400 hover:bg-sky-500/10"
									>
										<IconHistory size={16} />
									</button>
								</Hint>
								<Hint text="Ajustar stock físico" side="left">
									<button
										type="button"
										onclick={() => onOpenAdjustment(item)}
										class="cursor-pointer rounded-lg p-1.5 text-amber-400 hover:bg-amber-500/10"
									>
										<IconAdjustments size={16} />
									</button>
								</Hint>
							</div>
						{/snippet}
						{@render cell({ children: cAcciones })}
					{/snippet}
					{@render row({ children: rowData })}
				{/each}
			{/if}
		{/snippet}
	</Table>
</div>

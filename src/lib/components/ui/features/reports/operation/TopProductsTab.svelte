<script lang="ts">
	import { IconTrophy } from '@tabler/icons-svelte';
	import { topProductosStore } from '$lib/features/reports';
	import { getUnitDisplay } from '$lib/features/catalogos';
	import { exportData, type ExportFormat } from '$lib/utilities/formats/export';
	import { taxoLog } from '$lib/features/taxoLog';
	import TopProductsControls from './TopProductsControls.svelte';
	import TopProductsTable from './TopProductsTable.svelte';
	import type { CheckItem } from '$lib/components/core/primitives/data/TableFilter.svelte';

	interface Props {
		fechaInicio: string;
		fechaFin: string;
	}

	let { fechaInicio, fechaFin }: Props = $props();

	interface ColumnConfig extends CheckItem {
		key: string;
	}

	let columnas = $state<ColumnConfig[]>([
		{ id: 'pos', key: 'pos', label: '#', checked: true },
		{ id: 'nombre', key: 'nombre', label: 'Producto', checked: true },
		{ id: 'codigo_interno', key: 'codigo_interno', label: 'Cód. Interno', checked: true },
		{ id: 'codigo_unidad', key: 'codigo_unidad', label: 'Unidad', checked: true },
		{ id: 'cantidad_vendida', key: 'cantidad_vendida', label: 'Cant. Vendida', checked: true },
		{ id: 'ingresos_totales', key: 'ingresos_totales', label: 'Ingresos Totales', checked: true }
	]);

	let columnasVisibles = $derived(columnas.filter((c) => c.checked));
	let searchTerm = $state('');

	let maxIngresos = $derived(
		$topProductosStore.length > 0
			? Math.max(...$topProductosStore.map((p) => p.ingresos_totales))
			: 1
	);

	let filasFiltradas = $derived(
		$topProductosStore.filter((p) => {
			if (!searchTerm.trim()) return true;
			const t = searchTerm.toLowerCase();
			return (
				p.nombre.toLowerCase().includes(t) ||
				(p.codigo_interno && p.codigo_interno.toLowerCase().includes(t))
			);
		})
	);

	async function handleExport(format: ExportFormat) {
		const path = await exportData(filasFiltradas, columnasVisibles, 'top_productos', format);
		if (path) taxoLog.info(`Reporte exportado: ${path}`, 'reportes');
	}

	function soles(val: number) {
		return `S/ ${val.toLocaleString('es-PE', { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`;
	}
</script>

<div class="grid h-full min-h-0 grid-rows-[auto_auto_1fr] gap-1">
	{#if $topProductosStore.length >= 3}
		<div class="grid grid-cols-1 gap-2 bg-brand-bg-primary p-2 sm:grid-cols-3">
			{#each $topProductosStore.slice(0, 3) as item, i (item.producto_id)}
				<div
					class="flex items-center gap-3 rounded-xl border border-brand-border bg-brand-bg-secondary p-3"
				>
					<div
						class="flex h-10 w-10 shrink-0 items-center justify-center rounded-lg font-bold {i === 0
							? 'border border-amber-500/30 bg-amber-500/20 text-amber-300'
							: i === 1
								? 'border border-slate-300/30 bg-slate-300/20 text-slate-200'
								: 'border border-amber-700/30 bg-amber-700/20 text-amber-600'}"
					>
						<IconTrophy size={18} />
					</div>
					<div class="min-w-0 flex-1">
						<p class="truncate text-xs font-semibold text-brand-text-primary" title={item.nombre}>
							{item.nombre}
						</p>
						<p class="text-xs text-brand-text-secondary">
							{item.cantidad_vendida}
							{getUnitDisplay(item.codigo_unidad)} •
							<span class="font-mono text-emerald-400">{soles(item.ingresos_totales)}</span>
						</p>
					</div>
				</div>
			{/each}
		</div>
	{/if}

	<TopProductsControls bind:columnas bind:searchTerm onExport={handleExport} />
	<TopProductsTable {filasFiltradas} {columnas} {columnasVisibles} {maxIngresos} />
</div>

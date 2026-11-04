<script lang="ts">
	import { ventasPeriodoStore, type AgrupacionPeriodo } from '$lib/features/reports';
	import { exportData, type ExportFormat } from '$lib/utilities/formats/export';
	import { taxoLog } from '$lib/features/taxoLog';
	import type { CheckItem } from '$lib/components/core/primitives/data/TableFilter.svelte';
	import SalesPeriodControls from './SalesPeriodControls.svelte';
	import SalesPeriodTable from './SalesPeriodTable.svelte';

	interface Props {
		fechaInicio: string;
		fechaFin: string;
	}

	let { fechaInicio, fechaFin }: Props = $props();

	interface ColumnConfig extends CheckItem {
		key: string;
	}

	let columnas = $state<ColumnConfig[]>([
		{ id: 'periodo', key: 'periodo', label: 'Período', checked: true },
		{ id: 'documentos', key: 'documentos', label: 'Documentos', checked: true },
		{ id: 'gravado', key: 'gravado', label: 'Base Imponible', checked: true },
		{ id: 'igv', key: 'igv', label: 'IGV', checked: true },
		{ id: 'total', key: 'total', label: 'Total', checked: true }
	]);

	let columnasVisibles = $derived(columnas.filter((c) => c.checked));
	let agrupacion = $state<AgrupacionPeriodo>('mes');
	let searchTerm = $state('');

	let totalDocumentos = $derived($ventasPeriodoStore.reduce((s, r) => s + r.documentos, 0));
	let totalGravado = $derived($ventasPeriodoStore.reduce((s, r) => s + r.gravado, 0));
	let totalIgv = $derived($ventasPeriodoStore.reduce((s, r) => s + r.igv, 0));
	let totalGeneral = $derived($ventasPeriodoStore.reduce((s, r) => s + r.total, 0));

	let filasFiltradas = $derived(
		$ventasPeriodoStore.filter((r) => {
			if (!searchTerm.trim()) return true;
			return r.periodo.toLowerCase().includes(searchTerm.toLowerCase());
		})
	);

	function cargar() {
		ventasPeriodoStore.load(fechaInicio, fechaFin, agrupacion);
	}

	async function handleExport(format: ExportFormat) {
		const path = await exportData(filasFiltradas, columnasVisibles, 'ventas_periodo', format);
		if (path) taxoLog.info(`Reporte exportado: ${path}`, 'reportes');
	}

	function soles(val: number) {
		return `S/ ${val.toLocaleString('es-PE', { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`;
	}
</script>

<div class="grid h-full min-h-0 grid-rows-[auto_auto_1fr] gap-1">
	<div class="grid grid-cols-2 gap-2 bg-brand-bg-primary p-2 md:grid-cols-4">
		<div class="rounded-xl border border-brand-border bg-brand-bg-secondary p-3">
			<p class="text-xs text-brand-text-secondary">Documentos Emitidos</p>
			<p class="font-mono text-lg font-bold text-brand-text-primary">{totalDocumentos}</p>
		</div>
		<div class="rounded-xl border border-brand-border bg-brand-bg-secondary p-3">
			<p class="text-xs text-brand-text-secondary">Base Imponible</p>
			<p class="font-mono text-lg font-bold text-sky-400">{soles(totalGravado)}</p>
		</div>
		<div class="rounded-xl border border-brand-border bg-brand-bg-secondary p-3">
			<p class="text-xs text-brand-text-secondary">IGV (18%)</p>
			<p class="font-mono text-lg font-bold text-amber-400">{soles(totalIgv)}</p>
		</div>
		<div class="rounded-xl border border-brand-border bg-brand-bg-secondary p-3">
			<p class="text-xs text-brand-text-secondary">Total Vendido</p>
			<p class="font-mono text-lg font-bold text-emerald-400">{soles(totalGeneral)}</p>
		</div>
	</div>

	<SalesPeriodControls
		bind:columnas
		bind:agrupacion
		bind:searchTerm
		onReload={cargar}
		onExport={handleExport}
	/>
	<SalesPeriodTable {filasFiltradas} {columnas} {columnasVisibles} />
</div>

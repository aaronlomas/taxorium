<script lang="ts">
	import { IconArrowDownLeft, IconArrowUpRight } from '@tabler/icons-svelte';
	import { rotacionKardexStore } from '$lib/features/reports';
	import { exportData, type ExportFormat } from '$lib/utilities/formats/export';
	import { taxoLog } from '$lib/features/taxoLog';
	import KardexRotationControls from './KardexRotationControls.svelte';
	import KardexRotationTable from './KardexRotationTable.svelte';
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
		{ id: 'nombre', key: 'nombre', label: 'Producto', checked: true },
		{ id: 'codigo_interno', key: 'codigo_interno', label: 'Cód. Interno', checked: true },
		{ id: 'codigo_unidad', key: 'codigo_unidad', label: 'Unidad', checked: true },
		{ id: 'stock_actual', key: 'stock_actual', label: 'Stock Actual', checked: true },
		{ id: 'total_entradas', key: 'total_entradas', label: 'Entradas', checked: true },
		{ id: 'total_salidas', key: 'total_salidas', label: 'Salidas (Ventas)', checked: true },
		{ id: 'rotacion', key: 'rotacion', label: 'Rotación', checked: true }
	]);

	let columnasVisibles = $derived(columnas.filter((c) => c.checked));
	let searchTerm = $state('');

	let totalEntradas = $derived($rotacionKardexStore.reduce((s, r) => s + r.total_entradas, 0));
	let totalSalidas = $derived($rotacionKardexStore.reduce((s, r) => s + r.total_salidas, 0));

	let filasFiltradas = $derived(
		$rotacionKardexStore.filter((p) => {
			if (!searchTerm.trim()) return true;
			const t = searchTerm.toLowerCase();
			return (
				p.nombre.toLowerCase().includes(t) ||
				(p.codigo_interno && p.codigo_interno.toLowerCase().includes(t))
			);
		})
	);

	function calcularRotacion(salidas: number, stock: number): { nivel: string; clase: string } {
		if (stock <= 0 && salidas > 0)
			return {
				nivel: 'Muy Alta (Sin Stock)',
				clase: 'text-amber-400 bg-amber-500/10 border-amber-500/20'
			};
		if (salidas === 0)
			return {
				nivel: 'Sin Rotación',
				clase: 'text-neutral-400 bg-neutral-500/10 border-neutral-500/20'
			};
		const ratio = salidas / (stock + salidas);
		if (ratio > 0.5)
			return { nivel: 'Alta', clase: 'text-emerald-400 bg-emerald-500/10 border-emerald-500/20' };
		if (ratio > 0.2)
			return { nivel: 'Media', clase: 'text-sky-400 bg-sky-500/10 border-sky-500/20' };
		return { nivel: 'Baja', clase: 'text-rose-400 bg-rose-500/10 border-rose-500/20' };
	}

	function cargar() {
		rotacionKardexStore.load(fechaInicio, fechaFin);
	}

	async function handleExport(format: ExportFormat) {
		const datosExport = filasFiltradas.map((r) => ({
			...r,
			rotacion: calcularRotacion(r.total_salidas, r.stock_actual).nivel
		}));
		const path = await exportData(datosExport, columnasVisibles, 'rotacion_kardex', format);
		if (path) taxoLog.info(`Reporte de rotación de kardex exportado: ${path}`, 'reportes');
	}
</script>

<div class="flex flex-1 flex-col gap-1">
	<div class="grid grid-cols-2 gap-2 bg-brand-bg-primary p-2 sm:grid-cols-4">
		<div class="rounded-xl border border-brand-border bg-brand-bg-secondary p-3">
			<div class="flex items-center gap-1.5 text-xs text-brand-text-secondary">
				<IconArrowDownLeft size={16} class="text-sky-400" />
				<span>Total Entradas</span>
			</div>
			<p class="font-mono text-lg font-bold text-sky-400">
				{totalEntradas.toLocaleString('es-PE')}
			</p>
		</div>
		<div class="rounded-xl border border-brand-border bg-brand-bg-secondary p-3">
			<div class="flex items-center gap-1.5 text-xs text-brand-text-secondary">
				<IconArrowUpRight size={16} class="text-emerald-400" />
				<span>Total Salidas (Ventas)</span>
			</div>
			<p class="font-mono text-lg font-bold text-emerald-400">
				{totalSalidas.toLocaleString('es-PE')}
			</p>
		</div>
		<div class="rounded-xl border border-brand-border bg-brand-bg-secondary p-3">
			<p class="text-xs text-brand-text-secondary">Artículos Evaluados</p>
			<p class="font-mono text-lg font-bold text-brand-text-primary">
				{$rotacionKardexStore.length}
			</p>
		</div>
		<div class="rounded-xl border border-brand-border bg-brand-bg-secondary p-3">
			<p class="text-xs text-brand-text-secondary">Artículos con Movimiento</p>
			<p class="font-mono text-lg font-bold text-amber-400">
				{$rotacionKardexStore.filter((r) => r.total_entradas > 0 || r.total_salidas > 0).length}
			</p>
		</div>
	</div>

	<KardexRotationControls bind:columnas bind:searchTerm onReload={cargar} onExport={handleExport} />
	<KardexRotationTable {filasFiltradas} {columnas} {columnasVisibles} />
</div>

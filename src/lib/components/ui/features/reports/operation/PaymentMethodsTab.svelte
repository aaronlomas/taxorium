<script lang="ts">
	import { ventasMetodoPagoStore } from '$lib/features/reports';
	import { exportData, type ExportFormat } from '$lib/utilities/formats/export';
	import { taxoLog } from '$lib/features/taxoLog';
	import PaymentMethodsControls from './PaymentMethodsControls.svelte';
	import PaymentMethodsTable from './PaymentMethodsTable.svelte';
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
		{ id: 'metodo', key: 'metodo', label: 'Método de Pago', checked: true },
		{ id: 'transacciones', key: 'transacciones', label: 'Transacciones', checked: true },
		{ id: 'total', key: 'total', label: 'Monto Cobrado', checked: true },
		{ id: 'porcentaje', key: 'porcentaje', label: '% del Total', checked: true }
	]);

	let columnasVisibles = $derived(columnas.filter((c) => c.checked));
	let searchTerm = $state('');

	let totalGeneral = $derived($ventasMetodoPagoStore.reduce((s, r) => s + r.total, 0));
	let totalTransacciones = $derived(
		$ventasMetodoPagoStore.reduce((s, r) => s + r.transacciones, 0)
	);

	let filasFiltradas = $derived(
		$ventasMetodoPagoStore.filter((m) => {
			if (!searchTerm.trim()) return true;
			return m.metodo.toLowerCase().includes(searchTerm.toLowerCase());
		})
	);

	function cargar() {
		ventasMetodoPagoStore.load(fechaInicio, fechaFin);
	}

	async function handleExport(format: ExportFormat) {
		const datosConPorcentaje = filasFiltradas.map((r) => ({
			...r,
			porcentaje: totalGeneral > 0 ? ((r.total / totalGeneral) * 100).toFixed(2) + '%' : '0%'
		}));
		const path = await exportData(
			datosConPorcentaje,
			columnasVisibles,
			'ventas_metodos_pago',
			format
		);
		if (path) taxoLog.info(`Reporte de métodos de pago exportado: ${path}`, 'reportes');
	}

	function soles(val: number) {
		return `S/ ${val.toLocaleString('es-PE', { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`;
	}
</script>

<div class="grid h-full min-h-0 grid-rows-[auto_auto_1fr] gap-1">
	<div class="grid grid-cols-2 gap-2 bg-brand-bg-primary p-2 sm:grid-cols-4">
		<div class="rounded-xl border border-brand-border bg-brand-bg-secondary p-3">
			<p class="text-xs text-brand-text-secondary">Total Cobrado</p>
			<p class="font-mono text-lg font-bold text-emerald-400">{soles(totalGeneral)}</p>
		</div>
		<div class="rounded-xl border border-brand-border bg-brand-bg-secondary p-3">
			<p class="text-xs text-brand-text-secondary">Total Operaciones</p>
			<p class="font-mono text-lg font-bold text-brand-text-primary">{totalTransacciones}</p>
		</div>
		<div class="rounded-xl border border-brand-border bg-brand-bg-secondary p-3">
			<p class="text-xs text-brand-text-secondary">Métodos Utilizados</p>
			<p class="font-mono text-lg font-bold text-sky-400">{$ventasMetodoPagoStore.length}</p>
		</div>
		<div class="rounded-xl border border-brand-border bg-brand-bg-secondary p-3">
			<p class="text-xs text-brand-text-secondary">Ticket Promedio</p>
			<p class="font-mono text-lg font-bold text-amber-400">
				{totalTransacciones > 0 ? soles(totalGeneral / totalTransacciones) : soles(0)}
			</p>
		</div>
	</div>

	<PaymentMethodsControls bind:columnas bind:searchTerm onReload={cargar} onExport={handleExport} />
	<PaymentMethodsTable {filasFiltradas} {columnas} {columnasVisibles} {totalGeneral} />
</div>

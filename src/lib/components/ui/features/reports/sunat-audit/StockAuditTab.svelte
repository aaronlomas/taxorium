<script lang="ts">
	import {
		IconAlertTriangle,
		IconShieldExclamation,
		IconCheck,
		IconAlertCircle
	} from '@tabler/icons-svelte';
	import { auditoriaStockStore } from '$lib/features/reports';
	import { exportData, type ExportFormat } from '$lib/utilities/formats/export';
	import { taxoLog } from '$lib/features/taxoLog';
	import type { CheckItem } from '$lib/components/core/primitives/data/TableFilter.svelte';
	import Notifier from '$lib/components/core/primitives/feedback/Notifier.svelte';
	import StockAuditControls from './StockAuditControls.svelte';
	import StockAuditTable from './StockAuditTable.svelte';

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
		{ id: 'stock_minimo', key: 'stock_minimo', label: 'Stock Mínimo', checked: true },
		{ id: 'cantidad_vendida', key: 'cantidad_vendida', label: 'Vendido (Período)', checked: true },
		{
			id: 'estado_consistencia',
			key: 'estado_consistencia',
			label: 'Diagnóstico Auditoría',
			checked: true
		}
	]);

	let columnasVisibles = $derived(columnas.filter((c) => c.checked));
	let searchTerm = $state('');
	let filtroEstado = $state('');
	let showInfo = $state(true);

	const DIAGNOSTICO_CONFIG = {
		critico: {
			label: 'Crítico (Stock Negativo)',
			clase: 'text-rose-400 bg-rose-500/10 border-rose-500/30'
		},
		agotado: {
			label: 'Agotado (0 unidades)',
			clase: 'text-amber-400 bg-amber-500/10 border-amber-500/30'
		},
		bajo: { label: 'Bajo Mínimo', clase: 'text-yellow-400 bg-yellow-500/10 border-yellow-500/30' },
		correcto: {
			label: 'Conforme',
			clase: 'text-emerald-400 bg-emerald-500/10 border-emerald-500/30'
		}
	};

	let totalCriticos = $derived(
		$auditoriaStockStore.filter((r) => r.estado_consistencia === 'critico').length
	);
	let totalAgotados = $derived(
		$auditoriaStockStore.filter((r) => r.estado_consistencia === 'agotado').length
	);
	let totalBajos = $derived(
		$auditoriaStockStore.filter((r) => r.estado_consistencia === 'bajo').length
	);
	let totalConformes = $derived(
		$auditoriaStockStore.filter((r) => r.estado_consistencia === 'correcto').length
	);

	let filasFiltradas = $derived(
		$auditoriaStockStore.filter((r) => {
			if (filtroEstado && r.estado_consistencia !== filtroEstado) return false;
			if (!searchTerm.trim()) return true;
			const t = searchTerm.toLowerCase();
			return (
				r.nombre.toLowerCase().includes(t) ||
				(r.codigo_interno && r.codigo_interno.toLowerCase().includes(t))
			);
		})
	);

	function cargar() {
		auditoriaStockStore.load(fechaInicio, fechaFin);
	}

	async function handleExport(format: ExportFormat) {
		const datosExport = filasFiltradas.map((r) => ({
			...r,
			diagnostico: DIAGNOSTICO_CONFIG[r.estado_consistencia]?.label ?? r.estado_consistencia
		}));
		const path = await exportData(
			datosExport,
			columnasVisibles,
			'auditoria_consistencia_stock',
			format
		);
		if (path) taxoLog.info(`Reporte de consistencia de stock exportado: ${path}`, 'reportes');
	}
</script>

<div class="flex h-full min-h-0 flex-col gap-1">
	<div class="grid grid-cols-2 gap-2 bg-brand-bg-primary p-2 sm:grid-cols-4">
		<div class="rounded-xl border border-rose-500/20 bg-rose-500/5 p-3">
			<div class="flex items-center gap-1.5 text-xs text-rose-400">
				<IconAlertTriangle size={16} />
				<span>Stock Negativo (Crítico)</span>
			</div>
			<p class="font-mono text-xl font-bold text-rose-400">{totalCriticos}</p>
		</div>
		<div class="rounded-xl border border-amber-500/20 bg-amber-500/5 p-3">
			<div class="flex items-center gap-1.5 text-xs text-amber-400">
				<IconAlertCircle size={16} />
				<span>Agotados (Cero)</span>
			</div>
			<p class="font-mono text-xl font-bold text-amber-400">{totalAgotados}</p>
		</div>
		<div class="rounded-xl border border-yellow-500/20 bg-yellow-500/5 p-3">
			<div class="flex items-center gap-1.5 text-xs text-yellow-400">
				<IconAlertCircle size={16} />
				<span>Bajo Mínimo</span>
			</div>
			<p class="font-mono text-xl font-bold text-yellow-400">{totalBajos}</p>
		</div>
		<div class="rounded-xl border border-emerald-500/20 bg-emerald-500/5 p-3">
			<div class="flex items-center gap-1.5 text-xs text-emerald-400">
				<IconCheck size={16} />
				<span>Stock Conforme</span>
			</div>
			<p class="font-mono text-xl font-bold text-emerald-400">{totalConformes}</p>
		</div>
	</div>

	<div class="grid min-h-0 flex-1 grid-rows-[auto_1fr] gap-1">
		<StockAuditControls
			bind:columnas
			bind:searchTerm
			bind:filtroEstado
			onReload={cargar}
			onExport={handleExport}
		/>
		<div class="min-h-0 overflow-hidden">
			<StockAuditTable {filasFiltradas} {columnas} {columnasVisibles} />
		</div>
	</div>

	<Notifier bind:isOpen={showInfo} title="Alerta de auditoría SUNAT" tone="danger">
		Se detectaron {totalCriticos} productos con stock negativo. Vender sin stock descalibra el Kardex
		Permanente valorizado y genera inconsistencias tributarias ante una fiscalización física de SUNAT.
		Realiza un ajuste de entrada o regularización de inventario.
	</Notifier>
</div>

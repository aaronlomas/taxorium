<script lang="ts">
	import { IconShieldCheck, IconAlertTriangle, IconClock, IconX } from '@tabler/icons-svelte';
	import { estadoCpeStore } from '$lib/features/reports';
	import type { EstadoCpe } from '$lib/features/reports/types';
	import { exportData } from '$lib/utilities/formats/export';
	import { taxoLog } from '$lib/features/taxoLog';
	import type { CheckItem } from '$lib/components/core/primitives/data/TableFilter.svelte';
	import CpeStatusControls from './CpeStatusControls.svelte';
	import CpeStatusTable from './CpeStatusTable.svelte';

	interface Props {
		fechaInicio: string;
		fechaFin: string;
	}

	let { fechaInicio, fechaFin }: Props = $props();

	interface ColumnConfig extends CheckItem {
		key: string;
	}

	let columnas = $state<ColumnConfig[]>([
		{ id: 'fecha_de_emision', key: 'fecha_de_emision', label: 'Fecha', checked: true },
		{ id: 'numero_comprobante', key: 'numero_comprobante', label: 'N° Comprobante', checked: true },
		{ id: 'cliente', key: 'cliente', label: 'Cliente', checked: true },
		{ id: 'total', key: 'total', label: 'Total', checked: true },
		{ id: 'estado_validez', key: 'estado_validez', label: 'Estado Doc.', checked: true },
		{ id: 'estado_sunat', key: 'estado_sunat', label: 'Estado SUNAT', checked: true },
		{ id: 'codigo_cdr', key: 'codigo_cdr', label: 'Cód. CDR', checked: false },
		{ id: 'descripcion_cdr', key: 'descripcion_cdr', label: 'Descripción CDR', checked: true }
	]);

	let columnasVisibles = $derived(columnas.filter((c) => c.checked));
	let searchTerm = $state('');
	let filtroEstadoSunat = $state('');

	/** La validez manda: una anulación local no debe contarse como aceptada. */
	function esAnulado(cpe: EstadoCpe): boolean {
		return cpe.estado_validez === 'anulado' || cpe.estado_sunat === 4;
	}

	function estadoVisual(cpe: EstadoCpe): number {
		return esAnulado(cpe) ? 4 : cpe.estado_sunat;
	}

	let contAceptados = $derived(
		$estadoCpeStore.filter((c) => !esAnulado(c) && c.estado_sunat === 2).length
	);
	let contPendientes = $derived(
		$estadoCpeStore.filter((c) => !esAnulado(c) && c.estado_sunat === 0).length
	);
	let contRechazados = $derived(
		$estadoCpeStore.filter((c) => !esAnulado(c) && c.estado_sunat === 3).length
	);
	let contAnulados = $derived($estadoCpeStore.filter((c) => esAnulado(c)).length);

	let filasFiltradas = $derived(
		$estadoCpeStore.filter((c) => {
			if (filtroEstadoSunat !== '' && estadoVisual(c) !== Number(filtroEstadoSunat)) return false;
			if (!searchTerm.trim()) return true;
			const t = searchTerm.toLowerCase();
			return (
				c.numero_comprobante.toLowerCase().includes(t) ||
				c.cliente.toLowerCase().includes(t) ||
				(c.descripcion_cdr && c.descripcion_cdr.toLowerCase().includes(t))
			);
		})
	);

	function cargar() {
		estadoCpeStore.load(fechaInicio, fechaFin);
	}

	async function handleExport() {
		const path = await exportData(filasFiltradas, columnasVisibles, 'estado_cpe_sunat');
		if (path) taxoLog.info(`Reporte CPE exportado: ${path}`, 'reportes');
	}
</script>

<div class="grid h-full min-h-0 grid-rows-[auto_auto_1fr] gap-1">
	<div class="grid grid-cols-2 gap-2 bg-brand-bg-primary p-2 md:grid-cols-4">
		<div class="rounded-xl border border-emerald-500/20 bg-emerald-500/5 p-3">
			<div class="flex items-center gap-2">
				<IconShieldCheck size={18} class="text-emerald-400" />
				<p class="text-xs text-emerald-400">Aceptados SUNAT</p>
			</div>
			<p class="font-mono text-xl font-bold text-emerald-400">{contAceptados}</p>
		</div>
		<div class="rounded-xl border border-amber-500/20 bg-amber-500/5 p-3">
			<div class="flex items-center gap-2">
				<IconClock size={18} class="text-amber-400" />
				<p class="text-xs text-amber-400">Pendientes de Envío</p>
			</div>
			<p class="font-mono text-xl font-bold text-amber-400">{contPendientes}</p>
		</div>
		<div class="rounded-xl border border-rose-500/20 bg-rose-500/5 p-3">
			<div class="flex items-center gap-2">
				<IconAlertTriangle size={18} class="text-rose-400" />
				<p class="text-xs text-rose-400">Rechazados</p>
			</div>
			<p class="font-mono text-xl font-bold text-rose-400">{contRechazados}</p>
		</div>
		<div class="rounded-xl border border-neutral-500/20 bg-neutral-500/5 p-3">
			<div class="flex items-center gap-2">
				<IconX size={18} class="text-neutral-400" />
				<p class="text-xs text-neutral-400">Anulados / Baja</p>
			</div>
			<p class="font-mono text-xl font-bold text-neutral-400">{contAnulados}</p>
		</div>
	</div>

	<CpeStatusControls
		bind:columnas
		bind:searchTerm
		bind:filtroEstadoSunat
		onReload={cargar}
		onExport={handleExport}
	/>
	<CpeStatusTable {filasFiltradas} {columnas} {columnasVisibles} />
</div>

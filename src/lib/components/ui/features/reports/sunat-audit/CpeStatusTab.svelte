<script lang="ts">
	import {
		IconShieldCheck,
		IconAlertTriangle,
		IconAlertCircle,
		IconClock,
		IconRefresh,
		IconX
	} from '@tabler/icons-svelte';
	import { estadoCpeStore } from '$lib/features/reports';
	import type { EstadoCpe } from '$lib/features/reports/types';
	import {
		ESTADO_SUNAT,
		estadoSunatEfectivo,
		esEstadoAnulado
	} from '$lib/features/vouchers/estadoSunat';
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
		return esEstadoAnulado(cpe.estado_sunat, cpe.estado_validez);
	}

	function estadoVisual(cpe: EstadoCpe): number {
		return estadoSunatEfectivo(cpe.estado_sunat, cpe.estado_validez);
	}

	let contAceptados = $derived(
		$estadoCpeStore.filter((c) => !esAnulado(c) && estadoVisual(c) === ESTADO_SUNAT.ACEPTADO).length
	);
	let contObservados = $derived(
		$estadoCpeStore.filter((c) => !esAnulado(c) && estadoVisual(c) === ESTADO_SUNAT.OBSERVADO)
			.length
	);
	let contPendientes = $derived(
		$estadoCpeStore.filter((c) => !esAnulado(c) && estadoVisual(c) === ESTADO_SUNAT.PENDIENTE)
			.length
	);
	let contEnProceso = $derived(
		$estadoCpeStore.filter((c) => !esAnulado(c) && estadoVisual(c) === ESTADO_SUNAT.EN_PROCESO)
			.length
	);
	let contRechazados = $derived(
		$estadoCpeStore.filter((c) => !esAnulado(c) && estadoVisual(c) === ESTADO_SUNAT.RECHAZADO)
			.length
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
	<div class="grid grid-cols-2 gap-2 bg-brand-bg-primary p-2 md:grid-cols-3 xl:grid-cols-6">
		<div class="rounded-xl border border-emerald-500/20 bg-emerald-500/5 p-3">
			<div class="flex items-center gap-2">
				<IconShieldCheck size={18} class="text-emerald-400" />
				<p class="text-xs text-emerald-400">Aceptados SUNAT</p>
			</div>
			<p class="font-mono text-xl font-bold text-emerald-400">{contAceptados}</p>
		</div>
		<div class="rounded-xl border border-orange-500/20 bg-orange-500/5 p-3">
			<div class="flex items-center gap-2">
				<IconAlertCircle size={18} class="text-orange-400" />
				<p class="text-xs text-orange-400">Observados</p>
			</div>
			<p class="font-mono text-xl font-bold text-orange-400">{contObservados}</p>
		</div>
		<div class="rounded-xl border border-amber-500/20 bg-amber-500/5 p-3">
			<div class="flex items-center gap-2">
				<IconClock size={18} class="text-amber-400" />
				<p class="text-xs text-amber-400">Pendientes de Envío</p>
			</div>
			<p class="font-mono text-xl font-bold text-amber-400">{contPendientes}</p>
		</div>
		<div class="rounded-xl border border-sky-500/20 bg-sky-500/5 p-3">
			<div class="flex items-center gap-2">
				<IconRefresh size={18} class="text-sky-400" />
				<p class="text-xs text-sky-400">En proceso</p>
			</div>
			<p class="font-mono text-xl font-bold text-sky-400">{contEnProceso}</p>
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

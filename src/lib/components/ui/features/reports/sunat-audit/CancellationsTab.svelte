<script lang="ts">
	import { IconFileAlert } from '@tabler/icons-svelte';
	import { anulacionesCpeStore } from '$lib/features/reports';
	import { exportData, type ExportFormat } from '$lib/utilities/formats/export';
	import { taxoLog } from '$lib/features/taxoLog';
	import type { CheckItem } from '$lib/components/core/primitives/data/TableFilter.svelte';
	import Notifier from '$lib/components/core/primitives/feedback/Notifier.svelte';
	import CancellationsControls from './CancellationsControls.svelte';
	import CancellationsTable from './CancellationsTable.svelte';

	interface Props {
		fechaInicio: string;
		fechaFin: string;
	}

	let { fechaInicio, fechaFin }: Props = $props();

	interface ColumnConfig extends CheckItem {
		key: string;
	}

	let columnas = $state<ColumnConfig[]>([
		{ id: 'fecha_anulacion', key: 'fecha_anulacion', label: 'Fecha Anulación', checked: true },
		{ id: 'numero_comprobante', key: 'numero_comprobante', label: 'Comprobante', checked: true },
		{ id: 'cliente', key: 'cliente', label: 'Cliente', checked: true },
		{ id: 'total', key: 'total', label: 'Monto Anulado', checked: true },
		{ id: 'tipo', key: 'tipo', label: 'Mecanismo', checked: true },
		{ id: 'motivo', key: 'motivo', label: 'Motivo / Sustento', checked: true },
		{ id: 'ticket', key: 'ticket', label: 'Ticket / ID', checked: true }
	]);

	let columnasVisibles = $derived(columnas.filter((c) => c.checked));
	let searchTerm = $state('');
	let showInfo = $state(true);
	let totalMontoAnulado = $derived($anulacionesCpeStore.reduce((s, r) => s + r.total, 0));

	let filasFiltradas = $derived(
		$anulacionesCpeStore.filter((r) => {
			if (!searchTerm.trim()) return true;
			const t = searchTerm.toLowerCase();
			return (
				r.numero_comprobante.toLowerCase().includes(t) ||
				r.cliente.toLowerCase().includes(t) ||
				r.motivo.toLowerCase().includes(t)
			);
		})
	);

	function cargar() {
		anulacionesCpeStore.load(fechaInicio, fechaFin);
	}

	async function handleExport(format: ExportFormat) {
		const path = await exportData(
			filasFiltradas,
			columnasVisibles,
			'auditoria_anulaciones_cpe',
			format
		);
		if (path) taxoLog.info(`Reporte de anulaciones exportado: ${path}`, 'reportes');
	}

	function soles(val: number) {
		return `S/ ${val.toLocaleString('es-PE', { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`;
	}
</script>

<div class="flex h-full min-h-0 flex-col gap-1">
	<div class="grid grid-cols-2 gap-2 bg-brand-bg-primary p-2 sm:grid-cols-3">
		<div class="rounded-xl border border-brand-border bg-brand-bg-secondary p-3">
			<p class="text-xs text-brand-text-secondary">Comprobantes Anulados</p>
			<p class="font-mono text-lg font-bold text-rose-400">{$anulacionesCpeStore.length}</p>
		</div>
		<div class="rounded-xl border border-brand-border bg-brand-bg-secondary p-3">
			<p class="text-xs text-brand-text-secondary">Monto Total Anulado</p>
			<p class="font-mono text-lg font-bold text-rose-400">{soles(totalMontoAnulado)}</p>
		</div>
		<div class="rounded-xl border border-brand-border bg-brand-bg-secondary p-3">
			<p class="text-xs text-brand-text-secondary">Con Comunicación de Baja</p>
			<p class="font-mono text-lg font-bold text-sky-400">
				{$anulacionesCpeStore.filter((r) => r.ticket || r.tipo === 'baja').length}
			</p>
		</div>
	</div>

	<div class="grid min-h-0 flex-1 grid-rows-[auto_1fr] gap-1">
		<CancellationsControls
			bind:columnas
			bind:searchTerm
			onReload={cargar}
			onExport={handleExport}
		/>
		<div class="min-h-0 overflow-hidden">
			<CancellationsTable {filasFiltradas} {columnas} {columnasVisibles} />
		</div>
	</div>

	<Notifier bind:isOpen={showInfo} title="Auditoría Tributaria SUNAT" tone="warning">
		Todas las anulaciones y notas de crédito requieren sustento justificado (Catálogo 09 SUNAT).
		Conserva este registro para conciliación en declaraciones mensuales.
	</Notifier>
</div>

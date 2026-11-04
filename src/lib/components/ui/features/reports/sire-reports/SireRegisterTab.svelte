<script lang="ts">
	import { IconFileSpreadsheet } from '@tabler/icons-svelte';
	import { sireStore } from '$lib/features/reports';
	import { exportData, type ExportFormat } from '$lib/utilities/formats/export';
	import { taxoLog } from '$lib/features/taxoLog';
	import type { CheckItem } from '$lib/components/core/primitives/data/TableFilter.svelte';
	import Notifier from '$lib/components/core/primitives/feedback/Notifier.svelte';
	import SireRegisterControls from './SireRegisterControls.svelte';
	import SireRegisterTable from './SireRegisterTable.svelte';

	interface Props {
		fechaInicio: string;
		fechaFin: string;
	}

	let { fechaInicio, fechaFin }: Props = $props();

	interface ColumnConfig extends CheckItem {
		key: string;
	}

	let columnas = $state<ColumnConfig[]>([
		{ id: 'fecha_de_emision', key: 'fecha_de_emision', label: 'Fecha Emisión', checked: true },
		{ id: 'numero_comprobante', key: 'numero_comprobante', label: 'N° Comprobante', checked: true },
		{ id: 'cliente', key: 'cliente', label: 'Cliente / Adquiriente', checked: true },
		{ id: 'moneda', key: 'moneda', label: 'Moneda', checked: true },
		{ id: 'gravado', key: 'gravado', label: 'Base Imponible', checked: true },
		{ id: 'igv', key: 'igv', label: 'IGV (18%)', checked: true },
		{ id: 'total', key: 'total', label: 'Total Comprobante', checked: true },
		{ id: 'estado_validez', key: 'estado_validez', label: 'Estado', checked: true }
	]);

	let columnasVisibles = $derived(columnas.filter((c) => c.checked));
	let searchTerm = $state('');
	let showInfo = $state(true);
	let totalGravado = $derived($sireStore.reduce((s, r) => s + r.gravado, 0));
	let totalIgv = $derived($sireStore.reduce((s, r) => s + r.igv, 0));
	let totalGeneral = $derived($sireStore.reduce((s, r) => s + r.total, 0));

	let filasFiltradas = $derived(
		$sireStore.filter((r) => {
			if (!searchTerm.trim()) return true;
			const t = searchTerm.toLowerCase();
			return r.numero_comprobante.toLowerCase().includes(t) || r.cliente.toLowerCase().includes(t);
		})
	);

	function cargar() {
		sireStore.load(fechaInicio, fechaFin);
	}

	async function handleExport(format: ExportFormat) {
		const path = await exportData(filasFiltradas, columnasVisibles, 'registro_ventas_sire', format);
		if (path) taxoLog.info(`Registro de ventas SIRE exportado: ${path}`, 'reportes');
	}

	function soles(val: number) {
		return `S/ ${val.toLocaleString('es-PE', { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`;
	}
</script>

<div class="flex h-full min-h-0 flex-col gap-1">
	<div class="grid grid-cols-3 gap-2 bg-brand-bg-primary p-2">
		<div class="rounded-xl border border-brand-border bg-brand-bg-secondary p-3 text-center">
			<p class="text-xs text-brand-text-secondary">Base Imponible (Gravado)</p>
			<p class="font-mono text-base font-bold text-sky-400">{soles(totalGravado)}</p>
		</div>
		<div class="rounded-xl border border-brand-border bg-brand-bg-secondary p-3 text-center">
			<p class="text-xs text-brand-text-secondary">IGV Total (18%)</p>
			<p class="font-mono text-base font-bold text-amber-400">{soles(totalIgv)}</p>
		</div>
		<div class="rounded-xl border border-brand-border bg-brand-bg-secondary p-3 text-center">
			<p class="text-xs text-brand-text-secondary">Total Facturado</p>
			<p class="font-mono text-base font-bold text-emerald-400">{soles(totalGeneral)}</p>
		</div>
	</div>

	<div class="grid min-h-0 flex-1 grid-rows-[auto_1fr] gap-1">
		<SireRegisterControls bind:columnas bind:searchTerm onReload={cargar} onExport={handleExport} />
		<div class="min-h-0 overflow-hidden">
			<SireRegisterTable {filasFiltradas} {columnas} {columnasVisibles} />
		</div>
	</div>

	<Notifier bind:isOpen={showInfo} title="Formato SIRE / RVIE" tone="info">
		<strong>Registro de Ventas e Ingresos Electrónico:</strong> Estructura estandarizada con fecha, serie,
		correlativo, base imponible gravada, IGV y total. Permite conciliación cruzada inmediata con la propuesta
		de SUNAT en Excel (.xlsx) y CSV.
	</Notifier>
</div>

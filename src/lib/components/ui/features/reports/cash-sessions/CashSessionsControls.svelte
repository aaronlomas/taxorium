<script lang="ts">
	import { IconCalendar, IconDatabaseExport, IconRefresh } from '@tabler/icons-svelte';
	import TableToolbar from '$lib/components/core/primitives/data/TableToolbar.svelte';
	import TableFilter, {
		type CheckItem
	} from '$lib/components/core/primitives/data/TableFilter.svelte';
	import Search from '$lib/components/core/primitives/data/Search.svelte';
	import CashSessionsDateModal from './CashSessionsDateModal.svelte';

	interface ColumnConfig extends CheckItem {
		key: string;
	}

	interface Props {
		columnas: ColumnConfig[];
		searchTerm: string;
		fechaInicio: string;
		fechaFin: string;
		order?: 'asc' | 'desc';
		onReload: (fechaInicio?: string, fechaFin?: string) => void;
		onExport: () => void;
	}

	let {
		columnas = $bindable(),
		searchTerm = $bindable(''),
		fechaInicio = $bindable(''),
		fechaFin = $bindable(''),
		order = $bindable('desc'),
		onReload,
		onExport
	}: Props = $props();

	let modalFechasAbierto = $state(false);
	let filtroFechasActivo = $derived(Boolean(fechaInicio || fechaFin));

	function aplicarFechas(desde: string, hasta: string) {
		fechaInicio = desde;
		fechaFin = hasta;
		onReload(desde, hasta);
	}

	function limpiarFechas() {
		fechaInicio = '';
		fechaFin = '';
		onReload('', '');
	}
</script>

<TableToolbar>
	{#snippet actions()}
		<button
			type="button"
			onclick={() => onReload()}
			class="flex cursor-pointer items-center gap-1.5 rounded-xl border border-brand-border bg-brand-bg-secondary px-3 py-1.5 text-xs font-medium text-brand-text-secondary hover:bg-brand-bg-hover hover:text-brand-text-primary"
		>
			<IconRefresh size={16} />
			<span>Recargar</span>
		</button>
		<button
			type="button"
			onclick={() => (modalFechasAbierto = true)}
			class="flex cursor-pointer items-center gap-1.5 rounded-xl border px-3 py-1.5 text-xs font-medium {filtroFechasActivo
				? 'border-brand-border-sky bg-brand-bg-secondary text-brand-text-primary'
				: 'border-brand-border bg-brand-bg-secondary text-brand-text-secondary hover:bg-brand-bg-hover hover:text-brand-text-primary'}"
			title={filtroFechasActivo
				? `Filtro activo: ${fechaInicio || 'inicio'} — ${fechaFin || 'fin'}`
				: 'Filtrar por rango de fechas'}
		>
			<IconCalendar size={16} />
			<span>Fechas</span>
		</button>
		<button
			type="button"
			class="group flex cursor-pointer items-center gap-1.5 rounded-xl border border-brand-border bg-brand-bg-secondary px-3 py-1.5 text-xs font-medium text-brand-text-secondary hover:bg-brand-bg-hover hover:text-brand-text-primary"
			onclick={onExport}
		>
			<IconDatabaseExport size={16} />
			<span>Exportar</span>
		</button>
		<TableFilter bind:items={columnas} storageKey="reporte_sesiones_caja_v1" />
		<TableFilter
			label={order === 'asc' ? 'Creciente' : 'Decreciente'}
			{order}
			onOrderChange={(next) => {
				order = next;
			}}
		/>
	{/snippet}

	{#snippet filters()}
		<Search bind:value={searchTerm} placeholder="Buscar sesión de caja..." />
	{/snippet}
</TableToolbar>

<CashSessionsDateModal
	bind:isOpen={modalFechasAbierto}
	{fechaInicio}
	{fechaFin}
	onApply={aplicarFechas}
	onClear={limpiarFechas}
	onClose={() => (modalFechasAbierto = false)}
/>

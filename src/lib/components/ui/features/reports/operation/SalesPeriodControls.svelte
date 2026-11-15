<script lang="ts">
	import { IconDatabaseExport, IconRefresh } from '@tabler/icons-svelte';
	import TableToolbar from '$lib/components/core/primitives/data/TableToolbar.svelte';
	import TableFilter, {
		type CheckItem
	} from '$lib/components/core/primitives/data/TableFilter.svelte';
	import Search from '$lib/components/core/primitives/data/Search.svelte';
	import Select from '$lib/components/core/primitives/forms/Select.svelte';
	import type { AgrupacionPeriodo } from '$lib/features/reports';

	interface ColumnConfig extends CheckItem {
		key: string;
	}

	interface Props {
		columnas: ColumnConfig[];
		agrupacion: AgrupacionPeriodo;
		searchTerm: string;
		order?: 'asc' | 'desc';
		onReload: () => void;
		onExport: () => void;
	}

	let {
		columnas = $bindable(),
		agrupacion = $bindable('mes'),
		searchTerm = $bindable(''),
		order = $bindable('desc'),
		onReload,
		onExport
	}: Props = $props();

	const AGRUPACION_OPTIONS = [
		{ value: 'dia', label: 'Por día' },
		{ value: 'semana', label: 'Por semana' },
		{ value: 'mes', label: 'Por mes' },
		{ value: 'anio', label: 'Por año' }
	];
</script>

<TableToolbar>
	{#snippet actions()}
		<div class="w-36">
			<Select bind:value={agrupacion} options={AGRUPACION_OPTIONS} />
		</div>
		<button
			type="button"
			onclick={onReload}
			class="flex cursor-pointer items-center gap-1.5 rounded-xl border border-brand-border bg-brand-bg-secondary px-3 py-1.5 text-xs font-medium text-brand-text-secondary hover:bg-brand-bg-hover hover:text-brand-text-primary"
		>
			<IconRefresh size={16} />
			<span>Recargar</span>
		</button>
		<button
			type="button"
			class="group flex cursor-pointer items-center gap-1.5 rounded-xl border border-brand-border bg-brand-bg-secondary px-3 py-1.5 text-xs font-medium text-brand-text-secondary hover:bg-brand-bg-hover hover:text-brand-text-primary"
			onclick={onExport}
		>
			<IconDatabaseExport size={16} />
			<span>Exportar</span>
		</button>
		<TableFilter bind:items={columnas} storageKey="reporte_ventas_periodo_v2" />
		<TableFilter
			label={order === 'asc' ? 'Creciente' : 'Decreciente'}
			{order}
			onOrderChange={(next) => {
				order = next;
			}}
		/>
	{/snippet}

	{#snippet filters()}
		<Search bind:value={searchTerm} placeholder="Buscar período..." />
	{/snippet}
</TableToolbar>

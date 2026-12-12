<script lang="ts">
	import { IconDatabaseExport, IconRefresh } from '@tabler/icons-svelte';
	import TableToolbar from '$lib/components/core/primitives/data/TableToolbar.svelte';
	import TableFilter, {
		type CheckItem
	} from '$lib/components/core/primitives/data/TableFilter.svelte';
	import Search from '$lib/components/core/primitives/data/Search.svelte';
	import Select from '$lib/components/core/primitives/forms/Select.svelte';

	interface ColumnConfig extends CheckItem {
		key: string;
	}

	interface Props {
		columnas: ColumnConfig[];
		searchTerm: string;
		filtroEstado: string;
		order?: 'asc' | 'desc';
		onReload: () => void;
		onExport: () => void;
	}

	let {
		columnas = $bindable(),
		searchTerm = $bindable(''),
		filtroEstado = $bindable(''),
		order = $bindable('desc'),
		onReload,
		onExport
	}: Props = $props();

	const FILTRO_ESTADO_OPTIONS = [
		{ value: '', label: 'Todos los estados' },
		{ value: 'critico', label: 'Crítico (Stock Negativo)' },
		{ value: 'agotado', label: 'Agotado (Stock Cero)' },
		{ value: 'bajo', label: 'Bajo Mínimo' },
		{ value: 'correcto', label: 'Stock Correcto' }
	];
</script>

<TableToolbar>
	{#snippet actions()}
		<div class="w-52">
			<Select bind:value={filtroEstado} options={FILTRO_ESTADO_OPTIONS} />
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
		<TableFilter bind:items={columnas} storageKey="reporte_auditoria_stock_v1" />
		<TableFilter
			label={order === 'asc' ? 'Creciente' : 'Decreciente'}
			{order}
			onOrderChange={(next) => {
				order = next;
			}}
		/>
	{/snippet}

	{#snippet filters()}
		<Search bind:value={searchTerm} placeholder="Buscar producto o código..." />
	{/snippet}
</TableToolbar>

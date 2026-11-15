<script lang="ts">
	import { IconDatabaseExport } from '@tabler/icons-svelte';
	import TableToolbar from '$lib/components/core/primitives/data/TableToolbar.svelte';
	import TableFilter, {
		type CheckItem
	} from '$lib/components/core/primitives/data/TableFilter.svelte';
	import Search from '$lib/components/core/primitives/data/Search.svelte';

	interface ColumnConfig extends CheckItem {
		key: string;
	}

	interface Props {
		columnas: ColumnConfig[];
		searchTerm: string;
		order?: 'asc' | 'desc';
		onExport: () => void;
	}

	let {
		columnas = $bindable(),
		searchTerm = $bindable(''),
		order = $bindable('desc'),
		onExport
	}: Props = $props();
</script>

<TableToolbar>
	{#snippet actions()}
		<button
			type="button"
			class="group flex cursor-pointer items-center gap-1.5 rounded-xl border border-brand-border bg-brand-bg-secondary px-3 py-1.5 text-xs font-medium text-brand-text-secondary hover:bg-brand-bg-hover hover:text-brand-text-primary"
			onclick={onExport}
		>
			<IconDatabaseExport size={16} />
			<span>Exportar</span>
		</button>
		<TableFilter bind:items={columnas} storageKey="reporte_top_productos_v2" />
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

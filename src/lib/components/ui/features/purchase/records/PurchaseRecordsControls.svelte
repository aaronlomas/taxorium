<script lang="ts">
	import { IconDatabaseExport, IconPlus } from '@tabler/icons-svelte';
	import TableFilter, {
		type CheckItem
	} from '$lib/components/core/primitives/data/TableFilter.svelte';
	import TableToolbar from '$lib/components/core/primitives/data/TableToolbar.svelte';
	import Search from '$lib/components/core/primitives/data/Search.svelte';
	import Select from '$lib/components/core/primitives/forms/Select.svelte';
	import Hint from '$lib/components/core/primitives/feedback/Hint.svelte';

	interface ColumnConfig extends CheckItem {
		key: string;
	}

	interface Props {
		columnas: ColumnConfig[];
		searchTerm: string;
		searchBy: string;
		order?: 'asc' | 'desc';
		onAdd: () => void;
		onExport: () => void;
	}

	let {
		columnas = $bindable(),
		searchTerm = $bindable(''),
		searchBy = $bindable(''),
		order = $bindable('desc'),
		onAdd,
		onExport
	}: Props = $props();

	const SEARCH_OPTIONS = [
		{ value: '', label: 'Todos' },
		{ value: 'proveedor', label: 'Proveedor' },
		{ value: 'comprobante', label: 'Comprobante' },
		{ value: 'fecha', label: 'Fecha' }
	];

	const SEARCH_PLACEHOLDERS: Record<string, string> = {
		proveedor: 'Buscar proveedor...',
		comprobante: 'Buscar serie o número...',
		fecha: 'Buscar fecha (YYYY-MM-DD)...'
	};
</script>

<TableToolbar>
	{#snippet actions()}
		<Hint text="Registrar Compra" side="bottom" align="start">
			<button
				class="flex cursor-pointer gap-2 rounded-xl border border-brand-border bg-brand-bg-secondary px-3 py-1 hover:bg-brand-bg-hover"
				onclick={onAdd}
			>
				<IconPlus size={20} />
			</button>
		</Hint>
		<button
			class="flex cursor-pointer items-center gap-2 rounded-xl border border-brand-border bg-brand-bg-secondary px-3 py-1 hover:bg-brand-bg-hover"
			onclick={onExport}
		>
			<IconDatabaseExport size={20} />Exportar
		</button>
		<TableFilter bind:items={columnas} storageKey="compras_lista" />
		<TableFilter
			label={order === 'asc' ? 'Creciente' : 'Decreciente'}
			{order}
			onOrderChange={(next) => {
				order = next;
			}}
		/>
	{/snippet}

	{#snippet filters()}
		<div class="w-30">
			<Select placeholder="Buscar por:" options={SEARCH_OPTIONS} bind:value={searchBy} />
		</div>
		<Search
			bind:value={searchTerm}
			placeholder={SEARCH_PLACEHOLDERS[searchBy] ?? 'Buscar compra...'}
		/>
	{/snippet}
</TableToolbar>

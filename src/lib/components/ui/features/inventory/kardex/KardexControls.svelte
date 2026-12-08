<script lang="ts">
	import { IconDatabaseExport, IconRefresh } from '@tabler/icons-svelte';
	import TableToolbar from '$lib/components/core/primitives/data/TableToolbar.svelte';
	import TableFilter, {
		type CheckItem
	} from '$lib/components/core/primitives/data/TableFilter.svelte';
	import Search from '$lib/components/core/primitives/data/Search.svelte';
	import Select from '$lib/components/core/primitives/forms/Select.svelte';
	import Hint from '$lib/components/core/primitives/feedback/Hint.svelte';

	interface ColumnConfig extends CheckItem {
		key: string;
	}

	interface Props {
		columnas: ColumnConfig[];
		searchTerm: string;
		filtroTipo: string;
		order?: 'asc' | 'desc';
		onRefresh: () => void;
		onExport: () => void;
	}

	let {
		columnas = $bindable(),
		searchTerm = $bindable(''),
		filtroTipo = $bindable(''),
		order = $bindable('desc'),
		onRefresh,
		onExport
	}: Props = $props();

	const TIPO_OPTIONS = [
		{ value: '', label: 'Todos los movimientos' },
		{ value: 'entrada', label: 'Solo Entradas (+)' },
		{ value: 'salida', label: 'Solo Salidas (-)' },
		{ value: 'ajuste', label: 'Solo Ajustes (±)' }
	];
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
		<Hint text="Recargar Movimientos" side="bottom" align="start">
			<button
				type="button"
				class="flex cursor-pointer items-center gap-1.5 rounded-xl border border-brand-border bg-brand-bg-secondary px-3 py-1.5 text-xs font-medium text-brand-text-secondary hover:bg-brand-bg-hover hover:text-brand-text-primary"
				onclick={onRefresh}
			>
				<IconRefresh size={16} />
				<span>Actualizar</span>
			</button>
		</Hint>
	{/snippet}

	{#snippet filters()}
		<div class="flex flex-wrap items-center gap-2">
			<TableFilter bind:items={columnas} storageKey="kardex_movements_v1" />
			<TableFilter
				label={order === 'asc' ? 'Creciente' : 'Decreciente'}
				{order}
				onOrderChange={(next) => {
					order = next;
				}}
			/>
			<div class="w-48">
				<Select bind:value={filtroTipo} options={TIPO_OPTIONS} placeholder="Tipo de movimiento" />
			</div>

			<Search bind:value={searchTerm} placeholder="Buscar por producto, motivo o descripción..." />
		</div>
	{/snippet}
</TableToolbar>

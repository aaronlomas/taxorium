<script lang="ts">
	import {
		IconDatabaseImport,
		IconDatabaseExport,
		IconPlus,
		IconFileSpreadsheet,
		IconUpload
	} from '@tabler/icons-svelte';
	import TableFilter, {
		type CheckItem
	} from '$lib/components/core/primitives/data/TableFilter.svelte';
	import TableToolbar from '$lib/components/core/primitives/data/TableToolbar.svelte';
	import Search from '$lib/components/core/primitives/data/Search.svelte';
	import Select from '$lib/components/core/primitives/forms/Select.svelte';
	import Hint from '$lib/components/core/primitives/feedback/Hint.svelte';
	import Dropdown from '$lib/components/core/primitives/navigation/dropdown/Dropdown.svelte';
	import DropdownItem from '$lib/components/core/primitives/navigation/dropdown/DropdownItem.svelte';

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
		onDownloadTemplate: () => void;
		onImport: () => void;
	}

	let {
		columnas = $bindable(),
		searchTerm = $bindable(''),
		searchBy = $bindable(''),
		order = $bindable('asc'),
		onAdd,
		onExport,
		onDownloadTemplate,
		onImport
	}: Props = $props();

	const SEARCH_OPTIONS = [
		{ value: '', label: 'Todos' },
		{ value: 'nombre', label: 'Descripción' },
		{ value: 'categoria', label: 'Categoría' },
		{ value: 'marca', label: 'Marca' }
	];
</script>

<TableToolbar>
	{#snippet actions()}
		<Hint text="Agregar Producto" side="bottom" align="start">
			<button
				class="flex cursor-pointer gap-2 rounded-xl border border-brand-border bg-brand-bg-secondary px-3 py-1 hover:bg-brand-bg-hover"
				onclick={onAdd}
			>
				<IconPlus size={20} />
			</button>
		</Hint>
		<Dropdown
			side="bottom"
			align="start"
			aria-label="Opciones de importación"
			class="flex cursor-pointer items-center gap-2 rounded-xl border border-brand-border bg-brand-bg-secondary px-3 py-1 hover:bg-brand-bg-hover"
			menuClass="w-48 overflow-hidden rounded-md"
		>
			{#snippet trigger()}
				<IconDatabaseImport size={20} />Importar
			{/snippet}
			{#snippet menu()}
				<DropdownItem onclick={onDownloadTemplate}>
					<IconFileSpreadsheet size={16} />
					Extraer Formato
				</DropdownItem>
				<DropdownItem onclick={onImport}>
					<IconUpload size={16} />
					Importar
				</DropdownItem>
			{/snippet}
		</Dropdown>
		<button
			class="flex cursor-pointer items-center gap-2 rounded-xl border border-brand-border bg-brand-bg-secondary px-3 py-1 hover:bg-brand-bg-hover"
			onclick={onExport}
		>
			<IconDatabaseExport size={20} />Exportar
		</button>
		<TableFilter bind:items={columnas} storageKey="productos" />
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
			placeholder={searchBy === 'nombre'
				? 'Buscar descripción...'
				: searchBy === 'categoria'
					? 'Buscar categoría...'
					: searchBy === 'marca'
						? 'Buscar marca...'
						: 'Buscar producto...'}
		/>
	{/snippet}
</TableToolbar>

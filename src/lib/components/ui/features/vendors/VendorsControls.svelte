<script lang="ts">
	import { IconDatabaseImport, IconDatabaseExport, IconPlus } from '@tabler/icons-svelte';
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
		order = $bindable('asc'),
		onAdd,
		onExport
	}: Props = $props();

	const SEARCH_OPTIONS = [
		{ value: '', label: 'Todos' },
		{ value: 'numero_documento', label: 'N° Documento' },
		{ value: 'nombre', label: 'Razón Social / Nombre' },
		{ value: 'nombre_comercial', label: 'Nombre Comercial' },
		{ value: 'direccion', label: 'Dirección' },
		{ value: 'telefono', label: 'Teléfono' },
		{ value: 'correo', label: 'Correo' }
	];
</script>

<TableToolbar>
	{#snippet actions()}
		<Hint text="Agregar Proveedor" side="bottom" align="start">
			<button
				class="flex cursor-pointer gap-2 rounded-xl border border-brand-border bg-brand-bg-secondary px-3 py-1 hover:bg-brand-bg-hover"
				onclick={onAdd}
			>
				<IconPlus size={20} />
			</button>
		</Hint>
		<button
			class="flex cursor-pointer gap-2 rounded-xl border border-brand-border bg-brand-bg-secondary px-3 py-1 hover:bg-brand-bg-hover"
		>
			<IconDatabaseImport size={20} />Importar
		</button>
		<button
			class="flex cursor-pointer items-center gap-2 rounded-xl border border-brand-border bg-brand-bg-secondary px-3 py-1 hover:bg-brand-bg-hover"
			onclick={onExport}
		>
			<IconDatabaseExport size={20} />Exportar
		</button>
		<TableFilter bind:items={columnas} storageKey="proveedores" />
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
			placeholder={searchBy === 'numero_documento'
				? 'Buscar N° documento...'
				: searchBy === 'nombre'
					? 'Buscar razón social...'
					: searchBy === 'nombre_comercial'
						? 'Buscar nombre comercial...'
						: searchBy === 'direccion'
							? 'Buscar dirección...'
							: searchBy === 'telefono'
								? 'Buscar teléfono...'
								: searchBy === 'correo'
									? 'Buscar correo...'
									: 'Buscar proveedor...'}
		/>
	{/snippet}
</TableToolbar>

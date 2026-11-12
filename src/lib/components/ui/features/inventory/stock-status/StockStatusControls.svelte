<script lang="ts">
	import { IconPlus, IconMinus, IconAdjustments, IconDatabaseExport } from '@tabler/icons-svelte';
	import TableToolbar from '$lib/components/core/primitives/data/TableToolbar.svelte';
	import TableFilter, {
		type CheckItem
	} from '$lib/components/core/primitives/data/TableFilter.svelte';
	import Search from '$lib/components/core/primitives/data/Search.svelte';
	import Select from '$lib/components/core/primitives/forms/Select.svelte';
	import Hint from '$lib/components/core/primitives/data/Hint.svelte';
	import Dropdown from '$lib/components/core/primitives/navigation/dropdown/Dropdown.svelte';
	import DropdownItem from '$lib/components/core/primitives/navigation/dropdown/DropdownItem.svelte';
	import type { ExportFormat } from '$lib/utilities/formats/export';

	interface ColumnConfig extends CheckItem {
		key: string;
	}

	interface Props {
		columnas: ColumnConfig[];
		searchTerm: string;
		filtroEstado: string;
		order?: 'asc' | 'desc';
		onOpenInbound: () => void;
		onOpenOutbound: () => void;
		onOpenAdjustment: () => void;
		onExport: (format: ExportFormat) => void;
	}

	let {
		columnas = $bindable(),
		searchTerm = $bindable(''),
		filtroEstado = $bindable(''),
		order = $bindable('asc'),
		onOpenInbound,
		onOpenOutbound,
		onOpenAdjustment,
		onExport
	}: Props = $props();

	// Opciones de filtrado rápido por estado de stock
	const ESTADO_OPTIONS = [
		{ value: '', label: 'Todos los estados' },
		{ value: 'alerta', label: 'Bajo stock / Alerta' },
		{ value: 'agotado', label: 'Sin existencias (0 o negativo)' },
		{ value: 'optimo', label: 'Stock óptimo' }
	];
</script>

<TableToolbar>
	{#snippet actions()}
		<!-- Botón para registrar Entrada -->
		<Hint text="Registrar Entrada de Mercadería" side="bottom" align="start">
			<button
				type="button"
				class="flex cursor-pointer items-center gap-1.5 rounded-xl border border-brand-border bg-brand-bg-secondary px-3 py-1.5 text-xs font-medium text-emerald-400 hover:bg-brand-bg-hover hover:text-emerald-300"
				onclick={onOpenInbound}
			>
				<IconPlus size={16} />
				<span>Entrada</span>
			</button>
		</Hint>

		<!-- Botón para registrar Salida -->
		<Hint text="Registrar Salida / Merma" side="bottom" align="start">
			<button
				type="button"
				class="flex cursor-pointer items-center gap-1.5 rounded-xl border border-brand-border bg-brand-bg-secondary px-3 py-1.5 text-xs font-medium text-rose-400 hover:bg-brand-bg-hover hover:text-rose-300"
				onclick={onOpenOutbound}
			>
				<IconMinus size={16} />
				<span>Salida</span>
			</button>
		</Hint>

		<!-- Botón para registrar Ajuste Físico -->
		<Hint text="Ajuste de Inventario / Conteo Físico" side="bottom" align="start">
			<button
				type="button"
				class="flex cursor-pointer items-center gap-1.5 rounded-xl border border-brand-border bg-brand-bg-secondary px-3 py-1.5 text-xs font-medium text-sky-400 hover:bg-brand-bg-hover hover:text-sky-300"
				onclick={onOpenAdjustment}
			>
				<IconAdjustments size={16} />
				<span>Ajuste</span>
			</button>
		</Hint>

		<!-- Exportar reporte -->
		<Dropdown
			class="group flex cursor-pointer items-center gap-1.5 rounded-xl border border-brand-border bg-brand-bg-secondary px-3 py-1.5 text-xs font-medium text-brand-text-secondary hover:bg-brand-bg-hover hover:text-brand-text-primary"
		>
			{#snippet trigger()}
				<IconDatabaseExport size={16} />
				<span>Exportar</span>
			{/snippet}
			{#snippet menu()}
				<DropdownItem onclick={() => onExport('xlsx')}>Excel (.xlsx)</DropdownItem>
				<DropdownItem onclick={() => onExport('csv-comma')}>CSV (,)</DropdownItem>
				<DropdownItem onclick={() => onExport('csv-semicolon')}>CSV (;)</DropdownItem>
			{/snippet}
		</Dropdown>
	{/snippet}

	{#snippet filters()}
		<TableFilter bind:items={columnas} storageKey="stock_status_v1" />
		<TableFilter
			label={order === 'asc' ? 'Creciente' : 'Decreciente'}
			{order}
			onOrderChange={(next) => {
				order = next;
			}}
		/>
		<div class="flex flex-wrap items-center gap-2">
			<!-- Selector de filtro de estado -->
			<div class="w-44">
				<Select bind:value={filtroEstado} options={ESTADO_OPTIONS} placeholder="Estado de stock" />
			</div>

			<!-- Búsqueda por texto libre -->
			<Search bind:value={searchTerm} placeholder="Buscar por código, producto, categoría..." />

			<!-- Personalización de columnas -->
		</div>
	{/snippet}
</TableToolbar>

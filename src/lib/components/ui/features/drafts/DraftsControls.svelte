<script lang="ts">
	import { IconPlus, IconRefresh } from '@tabler/icons-svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import Hint from '$lib/components/core/primitives/feedback/Hint.svelte';
	import Search from '$lib/components/core/primitives/data/Search.svelte';
	import TableFilter, {
		type CheckItem
	} from '$lib/components/core/primitives/data/TableFilter.svelte';
	import TableToolbar from '$lib/components/core/primitives/data/TableToolbar.svelte';
	import Select from '$lib/components/core/primitives/forms/Select.svelte';
	import type { BorradorEstado, BorradorTipo } from '$lib/core/drafts/types';
	import { OPCIONES_BUSQUEDA, OPCIONES_ESTADO, OPCIONES_TIPO } from './opciones';

	type BusquedaPor = 'todos' | 'numero' | 'cliente' | 'documento';
	type Orden = 'asc' | 'desc';

	interface Props {
		columnas: CheckItem[];
		busqueda: string;
		busquedaPor: BusquedaPor;
		filtroTipo: BorradorTipo | 'todos';
		filtroEstado: BorradorEstado | 'todos';
		orden: Orden;
		loading: boolean;
		onNuevo: () => void;
		onRefrescar: () => void;
	}

	let {
		columnas = $bindable(),
		busqueda = $bindable(''),
		busquedaPor = $bindable('todos'),
		filtroTipo = $bindable('todos'),
		filtroEstado = $bindable('todos'),
		orden = $bindable('asc'),
		loading = false,
		onNuevo,
		onRefrescar
	}: Props = $props();

	const placeholders: Record<BusquedaPor, string> = {
		todos: 'Buscar por número, cliente o documento...',
		numero: 'Buscar por número...',
		cliente: 'Buscar por cliente...',
		documento: 'Buscar por documento...'
	};

	function aplicarPreset(tipo: BorradorTipo | 'todos', estado: BorradorEstado | 'todos') {
		filtroTipo = tipo;
		filtroEstado = estado;
	}
</script>

<TableToolbar>
	{#snippet actions()}
		<Hint text="Nueva cotización, proforma o pedido" side="bottom" align="start">
			<Button variant="primary" size="sm" double onclick={onNuevo}>
				<IconPlus size={14} />
				Nuevo documento
			</Button>
		</Hint>

		<Hint text="Actualizar lista" side="bottom">
			<Button
				variant="outline"
				size="sm"
				aria-label="Actualizar lista"
				disabled={loading}
				onclick={onRefrescar}
			>
				<IconRefresh size={14} class={loading ? 'animate-spin' : ''} />
			</Button>
		</Hint>

		<TableFilter storageKey="borradores_v1" bind:items={columnas} />
		<TableFilter
			label={orden === 'asc' ? 'Creciente' : 'Decreciente'}
			order={orden}
			onOrderChange={(siguiente) => (orden = siguiente)}
		/>
	{/snippet}

	{#snippet filters()}
		<div class="flex flex-wrap items-end gap-2">
			<div class="w-32">
				<Select options={OPCIONES_TIPO} bind:value={filtroTipo} placeholder="Tipo" />
			</div>
			<div class="w-32">
				<Select options={OPCIONES_ESTADO} bind:value={filtroEstado} placeholder="Estado" />
			</div>
			<div class="w-36">
				<Select options={OPCIONES_BUSQUEDA} bind:value={busquedaPor} placeholder="Buscar por" />
			</div>
		</div>
		<Search bind:value={busqueda} placeholder={placeholders[busquedaPor]} />
	{/snippet}
</TableToolbar>

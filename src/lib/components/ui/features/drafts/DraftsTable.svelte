<script lang="ts">
	import { IconEye, IconPrinter, IconTrash } from '@tabler/icons-svelte';
	import Hint from '$lib/components/core/primitives/feedback/Hint.svelte';
	import Table, { cell, headCell, row } from '$lib/components/core/primitives/data/Table.svelte';
	import type { CheckItem } from '$lib/components/core/primitives/data/TableFilter.svelte';
	import Badge from '$lib/components/core/primitives/feedback/Badge.svelte';
	import type { Borrador } from '$lib/core/drafts/types';
	import { fechaCorta, formatearMonto, varianteEstado, varianteTipo } from './opciones';

	interface Props {
		items: Borrador[];
		columnas: CheckItem[];
		loading: boolean;
		onVer: (item: Borrador) => void;
		onAprobar: (item: Borrador) => void;
		onEliminar: (item: Borrador) => void;
		onImprimir?: (item: Borrador) => void;
	}

	let { items, columnas, loading, onVer, onEliminar, onImprimir }: Props = $props();

	const columnasVisibles = $derived(columnas.filter((columna) => columna.checked));
</script>

<Table>
	{#snippet head()}
		<tr>
			{#each columnasVisibles as columna (columna.id)}
				{#snippet encabezado()}
					{columna.label}
				{/snippet}
				{@render headCell({ children: encabezado })}
			{/each}
			{#snippet encabezadoAcciones()}
				Acciones
			{/snippet}
			{@render headCell({ children: encabezadoAcciones })}
		</tr>
	{/snippet}

	{#snippet body()}
		{#if loading && items.length === 0}
			<tr>
				{#snippet mensaje()}
					Cargando documentos comerciales...
				{/snippet}
				{@render cell({
					children: mensaje,
					colspan: columnasVisibles.length + 1,
					class: 'py-8 text-brand-text-secondary'
				})}
			</tr>
		{:else if items.length === 0}
			<tr>
				{#snippet mensaje()}
					No se encontraron documentos con los filtros aplicados.
				{/snippet}
				{@render cell({
					children: mensaje,
					colspan: columnasVisibles.length + 1,
					class: 'py-8 text-brand-text-secondary'
				})}
			</tr>
		{:else}
			{#each items as item (item.id)}
				{#snippet fila()}
					{#each columnasVisibles as columna (columna.id)}
						{#snippet contenido()}
							{#if columna.id === 'numero'}
								<span class="font-mono font-semibold text-brand-text-primary">{item.numero}</span>
							{:else if columna.id === 'tipo'}
								<Badge variant={varianteTipo(item.tipo)}>{item.tipo.toUpperCase()}</Badge>
							{:else if columna.id === 'cliente'}
								<div class="flex flex-col items-start">
									<span class="font-medium text-brand-text-primary">{item.cliente_nombre}</span>
									{#if item.cliente_num_doc}
										<span class="text-xs text-brand-text-secondary">{item.cliente_num_doc}</span>
									{/if}
								</div>
							{:else if columna.id === 'fecha_emision'}
								<span class="text-brand-text-secondary">{fechaCorta(item.fecha_emision)}</span>
							{:else if columna.id === 'fecha_vencimiento'}
								<span class="text-brand-text-secondary">{fechaCorta(item.fecha_vencimiento)}</span>
							{:else if columna.id === 'total'}
								<span class="font-mono font-bold text-emerald-400">
									{formatearMonto(item.total)}
								</span>
							{:else if columna.id === 'estado'}
								<Badge variant={varianteEstado(item.estado)}>{item.estado.toUpperCase()}</Badge>
							{/if}
						{/snippet}
						{@render cell({
							children: contenido,
							class: columna.id === 'total' ? 'text-right' : 'text-left'
						})}
					{/each}

					{#snippet acciones()}
						<div class="flex items-center justify-center gap-1">
							<Hint text={`Ver detalle de ${item.numero}`} side="left">
								<button
									class="flex cursor-pointer items-center justify-center rounded-sm border border-blue-500/40 p-1.5 text-blue-400 transition-colors hover:bg-blue-500/10 disabled:opacity-50"
									onclick={() => onVer(item)}
								>
									<IconEye size={14} />
								</button>
							</Hint>
							{#if onImprimir}
								<Hint text={`Imprimir documento ${item.numero}`} side="left">
									<button
										class="flex cursor-pointer items-center justify-center rounded-sm border border-emerald-500/40 p-1.5 text-emerald-400 transition-colors hover:bg-emerald-500/10 disabled:opacity-50"
										onclick={() => onImprimir(item)}
									>
										<IconPrinter size={14} />
									</button>
								</Hint>
							{/if}
							<Hint text={`Eliminar ${item.numero}`} side="left">
								<button
									class="flex cursor-pointer items-center justify-center rounded-sm border border-red-500/40 p-1.5 text-red-400 transition-colors hover:bg-red-500/10 disabled:opacity-50"
									onclick={() => onEliminar(item)}
								>
									<IconTrash size={14} />
								</button>
							</Hint>
						</div>
					{/snippet}
					{@render cell({ children: acciones })}
				{/snippet}
				{@render row({ children: fila })}
			{/each}
		{/if}
	{/snippet}
</Table>

<script lang="ts" module>
	import type { Snippet } from 'svelte';
	import Scroll from '$lib/components/core/primitives/Scroll.svelte';

	export interface RowProps {
		children: Snippet;
		class?: string;
	}

	export interface CellProps {
		children: Snippet;
		colspan?: number;
		class?: string;
	}

	export interface HeadCellProps {
		children: Snippet;
		class?: string;
		colspan?: number;
	}

	// Exportamos los snippets reutilizables para las celdas y filas
	export { row, cell, headCell };
</script>

<script lang="ts">
	interface Props {
		head?: Snippet;
		body?: Snippet;
		children?: Snippet;
		/** Aplica un alto fijo de 380px (max-h-65) con scroll al contenedor de la tabla. */
		sm?: boolean;
		/** Clases aplicadas al contenedor con borde */
		containerClass?: string;
		/** Clases aplicadas a la tabla div[role="table"] */
		class?: string;
		/** Clases aplicadas a la cabecera div[role="rowgroup"] */
		headClass?: string;
		/** Clases aplicadas al cuerpo div[role="rowgroup"] */
		bodyClass?: string;
		/** Permite desactivar el wrapper de Scroll si se requiere */
		scroll?: boolean;
	}

	let {
		head,
		body,
		children,
		sm = false,
		containerClass = '',
		class: className = '',
		headClass = '',
		bodyClass = '',
		scroll = true
	}: Props = $props();
</script>

<!-- Definición interna de snippets con soporte para clases y sin etiquetas table/tr/td/th -->
{#snippet row({ children, class: rowClass = '' }: RowProps)}
	<div role="row" class="table-row transition-colors {rowClass}">
		{@render children()}
	</div>
{/snippet}

{#snippet cell({
	children,
	colspan,
	class: cellClass = ''
}: CellProps)}
	<div
		role="cell"
		data-colspan={colspan}
		class="table-cell px-3 text-sm align-middle {cellClass}"
	>
		{@render children()}
	</div>
{/snippet}

{#snippet headCell({
	children,
	class: headCellClass = '',
	colspan
}: HeadCellProps)}
	<div
		role="columnheader"
		data-colspan={colspan}
		class="table-cell px-2 py-2 text-sm font-semibold text-brand-text-sky align-middle {headCellClass}"
	>
		{@render children()}
	</div>
{/snippet}

<!-- Contenedor -->
{#snippet tableContent()}
	<div class="rounded-md border border-brand-border bg-brand-bg-primary {sm ? 'max-h-65' : ''} {containerClass}">
		<div
			data-taxo-table
			role="table"
			class="table w-full bg-brand-bg-primary text-center {className}"
		>
			{#if head}
				<div
					role="rowgroup"
					class="table-header-group sticky top-0 border-b border-brand-border bg-brand-bg-secondary text-brand-text-secondary {headClass}"
				>
					{@render head()}
				</div>
			{/if}

			{#if body}
				<div
					role="rowgroup"
					class="table-row-group divide-y divide-brand-border text-brand-text-primary {bodyClass}"
				>
					{@render body()}
				</div>
			{:else if children}
				{@render children()}
			{/if}
		</div>
	</div>
{/snippet}

{#if scroll}
	<Scroll orientation="both" class="min-h-0 min-w-0">
		{@render tableContent()}
	</Scroll>
{:else}
	{@render tableContent()}
{/if}

<style>
	/* Compatibilidad con componentes legados que usan tr/td/th en sus snippets y soporte para colspan */
	:global([data-taxo-table] tr) {
		display: table-row;
	}
	:global([data-taxo-table] td) {
		display: table-cell;
		vertical-align: middle;
	}
	:global([data-taxo-table] th) {
		display: table-cell;
		vertical-align: middle;
	}

	/* Fila completa cuando existe colspan (e.g. estado vacío o mensaje central) */
	:global([data-taxo-table] tr:has([data-colspan])),
	:global([data-taxo-table] div[role="row"]:has([data-colspan])),
	:global([data-taxo-table] tr:has(td[colspan])) {
		display: flex;
		width: 100%;
	}
	:global([data-taxo-table] [data-colspan]),
	:global([data-taxo-table] td[colspan]) {
		display: block;
		width: 100%;
		text-align: center;
	}
</style>

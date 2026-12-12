<script lang="ts">
	import type { HTMLTextareaAttributes } from 'svelte/elements';
	import { IconMaximize, IconX } from '@tabler/icons-svelte';

	interface Props extends HTMLTextareaAttributes {
		label?: string;
		error?: string;
		value?: string;
		containerClass?: string;
		disabled?: boolean;
		rows?: number;
		placeholder?: string;
	}

	let {
		label,
		error,
		value = $bindable(''),
		required = false,
		disabled = false,
		rows = 4,
		placeholder = '',
		class: className = '',
		containerClass = '',
		id = crypto.randomUUID(),
		...rest
	}: Props = $props();

	let isExpanded = $state(false);

	// Posición del panel expandido. Se redondea a píxeles enteros al arrastrar
	// para evitar que el texto se vea borroso por transformaciones fraccionarias.
	let position = $state({ x: 0, y: 0 });
	let isDragging = $state(false);
	let startCoords = { x: 0, y: 0 };

	function abrirExpandido() {
		if (disabled) return;
		position = { x: 0, y: 0 };
		isExpanded = true;
	}

	function handlePointerDown(event: PointerEvent) {
		if (event.button !== 0) return;

		isDragging = true;
		startCoords = {
			x: event.clientX - position.x,
			y: event.clientY - position.y
		};
		(event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
	}

	function handlePointerMove(event: PointerEvent) {
		if (!isDragging) return;

		position = {
			x: Math.round(event.clientX - startCoords.x),
			y: Math.round(event.clientY - startCoords.y)
		};
	}

	function handlePointerUp(event: PointerEvent) {
		if (!isDragging) return;
		isDragging = false;
		(event.currentTarget as HTMLElement).releasePointerCapture(event.pointerId);
	}
</script>

<div class="grid w-full {containerClass}">
	{#if label}
		<label for={id} class="block text-sm text-brand-text-primary">
			{label}{#if required}<span class="text-red-500"> *</span>{/if}
		</label>
	{/if}

	<!-- Contenedor principal compacto (100% intacto y protegido en h-8.5) -->
	<div
		class="
      relative flex h-8.5 w-full items-center rounded-sm border border-brand-border bg-brand-bg-secondary text-sm
      transition-colors
      focus-within:border-brand-border-sky
      {error ? 'border-red-500 focus-within:border-red-500' : ''}
      {disabled ? 'cursor-not-allowed opacity-50' : ''}
      {className}
    "
	>
		<textarea
			{id}
			bind:value
			{required}
			{disabled}
			{rows}
			{placeholder}
			class="flex h-full w-full resize-none items-start border-none bg-transparent px-2 py-1.5 text-sm leading-tight text-brand-text-primary ring-0 outline-none placeholder:text-brand-text-secondary focus:ring-0 focus:outline-none {disabled
				? 'cursor-not-allowed'
				: ''}"
			{...rest}></textarea>

		<!-- Botón para abrir el modal de expansión -->
		<button
			type="button"
			onclick={abrirExpandido}
			aria-label="Expandir textarea"
			class="flex h-full shrink-0 items-center px-2 text-brand-text-secondary hover:text-brand-text-primary focus:outline-none {disabled
				? 'cursor-not-allowed'
				: ''}"
		>
			<IconMaximize class="size-4" />
		</button>
	</div>

	{#if error}
		<span class="mt-1 text-xs text-red-500">{error}</span>
	{/if}
</div>

<!-- MODAL / TEXTAREA GRANDE FLOTANTE -->
{#if isExpanded}
	<div class="fixed inset-0 z-50 flex items-center justify-center">
		<div
			class="expanded-panel flex w-fit max-w-[92vw] flex-col gap-2 rounded-sm border border-brand-border bg-brand-bg-primary p-2 shadow-2xl"
			style="transform: translate3d({Math.round(position.x)}px, {Math.round(position.y)}px, 0);"
		>
			<!-- Cabecera del modal: arrastrable con el mouse -->
			<!-- svelte-ignore a11y_no_static_element_interactions -->
			<div
				class="flex cursor-grab touch-none items-center justify-between select-none active:cursor-grabbing"
				onpointerdown={handlePointerDown}
				onpointermove={handlePointerMove}
				onpointerup={handlePointerUp}
				onpointercancel={handlePointerUp}
			>
				<span class="text-sm font-medium text-brand-text-primary">
					{label || 'Expandir texto'}
				</span>
				<button
					type="button"
					onclick={() => (isExpanded = false)}
					onpointerdown={(e) => e.stopPropagation()}
					aria-label="Cerrar"
					class="cursor-pointer text-brand-text-secondary hover:text-brand-text-primary focus:outline-none"
				>
					<IconX size={14} />
				</button>
			</div>

			<!-- Textarea grande: redimensionable en ambos ejes -->
			<textarea
				bind:value
				{disabled}
				{placeholder}
				rows={8}
				class="h-60 max-h-[70vh] min-h-32 w-80 max-w-[85vw] min-w-64 resize rounded-sm border border-dashed border-brand-border bg-brand-bg-secondary p-3 text-sm text-brand-text-primary outline-none focus:border-brand-border-sky focus:ring-0"
				{...rest}></textarea>

			<!-- Pie del modal -->
			<div class="flex justify-end">
				<button
					type="button"
					onclick={() => (isExpanded = false)}
					class="rounded-sm bg-brand-border-sky px-4 py-1.5 text-xs font-medium text-white hover:opacity-90"
				>
					Aceptar
				</button>
			</div>
		</div>
	</div>
{/if}

<style>
	/* Promueve el panel a su propia capa para que el arrastre no pixele el texto. */
	.expanded-panel {
		will-change: transform;
		backface-visibility: hidden;
	}
</style>

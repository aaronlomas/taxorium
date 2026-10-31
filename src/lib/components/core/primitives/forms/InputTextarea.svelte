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
			onclick={() => !disabled && (isExpanded = true)}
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
			class="flex gap-2 w-80 flex-col rounded-sm border border-brand-border bg-brand-bg-primary p-2 shadow-2xl"
		>
			<!-- Cabecera del modal -->
			<div class="flex items-center justify-between">
				<span class="text-sm font-medium text-brand-text-primary">
					{label || 'Expandir texto'}
				</span>
				<button
					type="button"
					onclick={() => (isExpanded = false)}
					aria-label="Cerrar"
					class="text-brand-text-secondary hover:text-brand-text-primary focus:outline-none"
				>
					<IconX size={14} />
				</button>
			</div>

			<!-- Textarea grande y redimensionable libremente -->
    
			<textarea
				bind:value
				{disabled}
				{placeholder}
				rows={8}
				class="h-60 max-h-[60vh] min-h-32 w-full resize-y rounded-sm border border-dashed border-brand-border bg-brand-bg-secondary p-3 text-sm text-brand-text-primary outline-none focus:border-brand-border-sky focus:ring-0"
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

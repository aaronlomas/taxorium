<script lang="ts">
	import type { HTMLInputAttributes } from 'svelte/elements';
	import type { Snippet } from 'svelte';

	interface Props extends HTMLInputAttributes {
		label?: string;
		error?: string;
		value?: string;
		/** Input structure type */
		variant?: 'simple' | 'double' | 'triple';
		/** Initial icon (Required only in 'triple') */
		icon?: Snippet;
		/**Show and hide icon (Required in 'double' and 'triple') */
		action?: Snippet;
		containerClass?: string;
		disabled?: boolean;
	}

	let {
		label,
		error,
		value = $bindable(''),
		variant = 'simple',
		icon,
		action,
		required = false,
		disabled = false,
		class: className = '',
		containerClass = '',
		id = crypto.randomUUID(),
		...rest
	}: Props = $props();

	// Layout: Mapping based on the variant chosen
	const variants = {
		simple: 'grid-cols-1',
		double: 'grid-cols-[1fr_auto]',
		triple: 'grid-cols-[auto_1fr_auto]'
	};
</script>

<div class="grid w-full {containerClass}">
	{#if label}
		<label for={id} class="block text-sm text-brand-text-secondary">
			{label}{#if required}<span class="text-red-500"> *</span>{/if}
		</label>
	{/if}

	<!-- Base Container -->
	<div
		class="
      grid w-full items-center rounded-sm border border-brand-border bg-brand-bg-secondary text-sm focus-within:border-brand-border-sky
      {variants[variant]}
      {error ? 'border-red-500' : ''} 
      {disabled ? 'cursor-not-allowed opacity-50' : ''}
      {className}
    "
	>
		{#if variant === 'triple' && icon}
			<div
				class="flex h-full shrink-0 items-center justify-center border-r border-brand-border px-2 text-brand-text-secondary"
			>
				{@render icon()}
			</div>
		{/if}

		<!-- 2. Simple input, to collect only informational data -->
		<input
			{id}
			bind:value
			{required}
			{disabled}
			class="border-none bg-transparent px-2 text-sm leading-none text-brand-text-primary placeholder:text-brand-text-secondary outline-none focus:ring-0 {disabled
				? 'cursor-not-allowed'
				: ''}"
			{...rest}
		/>

		<!-- Action icon (Variants 'double' and 'triple') -->
		{#if (variant === 'double' || variant === 'triple') && action}
			<div class="flex items-center justify-center text-brand-text-secondary">
				{@render action()}
			</div>
		{/if}
	</div>

	{#if error}
		<span class="mt-1 text-xs text-red-500">{error}</span>
	{/if}
</div>

<style>
	input {
		height: 30px;
	}
</style>

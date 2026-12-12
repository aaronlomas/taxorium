<script lang="ts">
	import type { HTMLInputAttributes } from 'svelte/elements';
	import type { Snippet } from 'svelte';
	import { validateField, type ValidationName } from '$lib/components/core/validation';

	type Variant = 'simple' | 'double' | 'triple';

	interface Props extends HTMLInputAttributes {
		label?: string;
		error?: string;
		value?: string;
		/** Input structure type */
		variant?: Variant;
		/** Initial icon (Required only in 'triple') */
		icon?: Snippet;
		/**Show and hide icon (Required in 'double' and 'triple') */
		action?: Snippet;
		containerClass?: string;
		disabled?: boolean;
		/**
		 * Regla de validación declarativa. El input valida al perder el foco y
		 * muestra automáticamente el icono de estado y el mensaje de error.
		 * Ej: `validation="ruc"`.
		 */
		validation?: ValidationName;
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
		validation,
		onblur,
		oninput,
		...rest
	}: Props = $props();

	type ValidationState = 'idle' | 'valid' | 'invalid';

	let validationState = $state<ValidationState>('idle');
	let validationMessage = $state('');

	// Layout: Mapping based on the variant chosen
	const variants: Record<Variant, string> = {
		simple: 'grid-cols-1',
		double: 'grid-cols-[1fr_auto]',
		triple: 'grid-cols-[auto_1fr_auto]'
	};

	const messageId = $derived(`${id}-validation`);

	// Si el formulario cambia la regla (por ejemplo, RUC -> DNI), se descarta
	// el estado anterior para no mostrar un ✓/✗ que ya no corresponde.
	$effect(() => {
		void validation;
		validationState = 'idle';
		validationMessage = '';
	});

	function handleBlur(event: FocusEvent & { currentTarget: EventTarget & HTMLInputElement }) {
		if (validation) {
			const raw = event.currentTarget.value;

			if (raw.trim() === '') {
				validationState = 'idle';
				validationMessage = '';
			} else {
				const result = validateField(validation, raw);
				validationState = result.valid ? 'valid' : 'invalid';
				validationMessage = result.valid ? '' : result.message;
			}
		}

		onblur?.(event);
	}

	function handleInput(event: Event & { currentTarget: EventTarget & HTMLInputElement }) {
		// Al editar se limpia el estado anterior y se vuelve a validar en blur.
		if (validation && validationState !== 'idle') {
			validationState = 'idle';
			validationMessage = '';
		}

		oninput?.(event);
	}
</script>

<div class="grid w-full {containerClass}">
	{#if label}
		<label for={id} class="block text-sm font-medium text-brand-text-secondary">
			{label}{#if required}<span class="text-red-500"> *</span>{/if}
		</label>
	{/if}

	<!-- Base Container -->
	<div
		class="
      grid w-full items-center rounded-sm border bg-brand-bg-secondary text-sm focus-within:border-brand-border-sky
      {variants[variant]}
      {validationState === 'invalid'
			? 'border-red-500/60 focus-within:border-red-500'
			: validationState === 'valid'
				? 'border-emerald-500/60 focus-within:border-emerald-500'
				: 'border-brand-border'}
      {error ? 'border-red-500 focus-within:border-red-500' : ''} 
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
			aria-invalid={validationState === 'invalid' ? 'true' : undefined}
			aria-describedby={validationState === 'invalid' ? messageId : undefined}
			class="border-none bg-transparent px-2 text-sm leading-none text-brand-text-primary outline-none placeholder:text-brand-text-secondary focus:ring-0 {disabled
				? 'cursor-not-allowed'
				: ''}"
			{...rest}
			onblur={handleBlur}
			oninput={handleInput}
		/>

		<!-- Estado de validación y action icon (Variants 'double' and 'triple') -->
		{#if (variant === 'double' || variant === 'triple') && action}
			<div class="flex items-center justify-center gap-1 px-1.5 text-brand-text-secondary">
				{@render action()}
			</div>
		{/if}
	</div>

	{#if error}
		<span class="mt-1 text-xs text-red-500">{error}</span>
	{:else if validationMessage}
		<span id={messageId} class="mt-1 text-xs text-red-500">{validationMessage}</span>
	{/if}
</div>

<style>
	input {
		height: 30px;
	}
</style>

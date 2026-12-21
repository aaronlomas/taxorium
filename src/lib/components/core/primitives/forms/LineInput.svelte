<script lang="ts">
	interface Props {
		value?: string;
		placeholder?: string;
		readonly?: boolean;
		disabled?: boolean;
		noEdit?: boolean;
		onenter?: () => void;
		textClass?: string;
		class?: string;
	}

	let {
		value = $bindable(''),
		placeholder = '',
		readonly = false,
		disabled = false,
		noEdit = false,
		onenter,
		textClass = 'text-brand-text-primary',
		class: className = ''
	}: Props = $props();

	function handleKeydown(event: KeyboardEvent) {
		if (event.key === 'Enter' && !readonly && !noEdit) {
			event.preventDefault();
			onenter?.();
		}
	}
</script>

<div
	class="relative flex h-4.5 min-w-0 flex-1 items-center ring-brand-border {noEdit
		? 'cursor-default'
		: 'focus-within:ring-2'} {disabled
		? 'cursor-not-allowed opacity-50'
		: ''} {textClass} {className}"
>
	<input
		bind:value
		type="text"
		{placeholder}
		readonly={readonly || noEdit}
		{disabled}
		tabindex={noEdit ? -1 : 0}
		aria-label={placeholder || 'Comando'}
		spellcheck="false"
		autocomplete="off"
		autocapitalize="off"
		onkeydown={handleKeydown}
		class="line-input h-full w-full bg-transparent outline-none focus:ring-0 focus:outline-none {noEdit
			? 'cursor-default text-xs'
			: 'cursor-text'}"
	/>
</div>

<style>
	.line-input {
		font-family: 'Roboto';
		font-weight: inherit;
		font-style: inherit;
		font-variant: inherit;
		font-feature-settings: inherit;
		font-variation-settings: inherit;
		letter-spacing: 1px;
		word-spacing: inherit;
		text-transform: inherit;
		text-indent: 0;
		margin: 0;
		padding: 0;
		border: 0;
		box-shadow: none;
		appearance: none;
	}

	.line-input:not(.text-xs) {
		font-size: 12px;
	}

	.line-input::selection {
		background: rgba(96, 165, 250, 0.32);
	}

	@keyframes caret-blink {
		0%,
		49% {
			opacity: 1;
		}
		50%,
		99% {
			opacity: 0;
		}
		100% {
			opacity: 1;
		}
	}

	.cursor-blink {
		animation: caret-blink 1.06s linear infinite;
	}
</style>

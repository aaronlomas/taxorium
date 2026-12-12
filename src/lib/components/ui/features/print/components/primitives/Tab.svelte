<script lang="ts">
	import Hint from '$lib/components/core/primitives/feedback/Hint.svelte';

	export interface TabItem {
		label: string;
		value: string;
		hint?: string;
		disabled?: boolean;
	}

	interface Props {
		items: readonly TabItem[];
		value?: string;
		onChange?: (value: string) => void;
		class?: string;
		size?: 'sm' | 'md';
		fullWidth?: boolean;
	}

	let {
		items,
		value = $bindable(''),
		onChange,
		class: className = '',
		size = 'sm',
		fullWidth = false
	}: Props = $props();

	const buttonClass = $derived(size === 'sm' ? 'px-2 py-0.5 text-[10px]' : 'px-3 py-1 text-xs');

	function handleSelect(item: TabItem) {
		if (item.disabled) return;
		value = item.value;
		onChange?.(item.value);
	}
</script>

<div
	class="grid gap-0.5 border border-brand-border bg-brand-bg-primary p-0.5 {className}"
	class:w-full={fullWidth}
	style={`grid-template-columns: repeat(${Math.max(items.length, 1)}, minmax(0, 1fr));`}
>
	{#each items as item (item.value)}
		<Hint
			text={item.hint ?? item.label}
			containerClass="min-w-0 {item.disabled ? 'cursor-not-allowed' : ''}"
		>
			<button
				type="button"
				class="w-full font-bold transition-colors {buttonClass} {value === item.value
					? 'bg-cyan-500 text-black'
					: 'bg-brand-bg-secondary text-brand-text-secondary hover:text-brand-text-primary'} {item.disabled
					? 'pointer-events-none opacity-40'
					: 'cursor-pointer'}"
				onclick={() => handleSelect(item)}
				aria-pressed={value === item.value}
				disabled={item.disabled}
			>
				{item.label}
			</button>
		</Hint>
	{/each}
</div>

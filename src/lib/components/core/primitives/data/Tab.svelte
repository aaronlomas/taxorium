<script lang="ts">
	import Hint from '../feedback/Hint.svelte';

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
		layout?: 'grid' | 'flex';
	}

	let {
		items,
		value = $bindable(''),
		onChange,
		class: className = '',
		size = 'sm',
		fullWidth = false,
		layout = 'grid'
	}: Props = $props();

	const buttonClass = $derived(size === 'sm' ? 'px-2 py-0.5 text-[10px]' : 'px-3 py-1 text-xs');

	function handleSelect(item: TabItem) {
		if (item.disabled) return;
		value = item.value;
		onChange?.(item.value);
	}
</script>

<div
	class="{layout === 'flex'
		? 'flex flex-wrap items-center'
		: 'grid'} gap-0.5 border border-brand-border bg-brand-bg-primary p-0.5 {className}"
	class:w-full={fullWidth}
	style={layout === 'grid'
		? `grid-template-columns: repeat(${Math.max(items.length, 1)}, minmax(0, 1fr));`
		: undefined}
>
	{#each items as item (item.value)}
		<Hint text={item.hint ?? item.label} side="bottom" containerClass="min-w-0">
			<button
				type="button"
				class="w-full cursor-pointer font-bold transition-colors {buttonClass} {value === item.value
					? 'bg-blue-500 text-brand-text-white'
					: 'bg-brand-bg-secondary text-brand-text-secondary hover:text-brand-text-primary'} {item.disabled
					? 'transform-gpu cursor-not-allowed opacity-40'
					: ''}"
				onclick={() => handleSelect(item)}
				aria-pressed={value === item.value}
				disabled={item.disabled}
			>
				{item.label}
			</button>
		</Hint>
	{/each}
</div>

<script lang="ts">
	import type { HTMLButtonAttributes } from 'svelte/elements';

	interface Props extends Omit<HTMLButtonAttributes, 'children'> {
		checked?: boolean;
		disabled?: boolean;
		size?: 'sm' | 'md' | 'lg';
		label?: string;
		description?: string;
		class?: string;
		onChange?: (checked: boolean) => void | Promise<void>;
	}

	let {
		checked = $bindable(false),
		disabled = false,
		size = 'md',
		label,
		description,
		class: className = '',
		onChange,
		id = crypto.randomUUID(),
		...rest
	}: Props = $props();

	const trackSizes: Record<NonNullable<Props['size']>, string> = {
		sm: 'h-4 w-7',
		md: 'h-5 w-9',
		lg: 'h-6 w-11'
	};

	const thumbSizes: Record<NonNullable<Props['size']>, string> = {
		sm: 'size-3',
		md: 'size-4',
		lg: 'size-5'
	};

	async function handleToggle() {
		if (disabled) return;
		checked = !checked;
		await onChange?.(checked);
	}
</script>

<div class="inline-flex items-center gap-2">
	{#if label || description}
		<div class="flex min-w-0 flex-col">
			{#if label}
				<span class="text-xs font-medium text-brand-text-secondary">{label}</span>
			{/if}
			{#if description}
				<span class="text-[11px] text-brand-text-secondary">{description}</span>
			{/if}
		</div>
	{/if}

	<button
		type="button"
		{id}
		role="switch"
		aria-checked={checked}
		aria-label={label ?? 'Toggle'}
		{disabled}
		onclick={handleToggle}
		class={[
			'relative inline-flex shrink-0 cursor-pointer rounded-full border-2 border-transparent transition-colors duration-200 ease-in-out focus:outline-none focus-visible:ring-2 focus-visible:ring-brand-text-sky focus-visible:ring-offset-2 focus-visible:ring-offset-brand-bg-primary',
			checked ? 'bg-brand-text-sky' : 'bg-brand-bg-secondary',
			trackSizes[size],
			disabled ? 'cursor-not-allowed opacity-50' : '',
			className
		]}
		{...rest}
	>
		<span
			class={[
				'pointer-events-none inline-block rounded-full bg-brand-bg-primary shadow ring-0 transition duration-200 ease-in-out',
				thumbSizes[size],
				checked ? 'translate-x-full' : 'translate-x-0'
			]}
		></span>
	</button>
</div>

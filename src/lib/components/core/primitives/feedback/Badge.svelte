<script lang="ts">
	import type { Snippet } from 'svelte';
	import type { HTMLAttributes } from 'svelte/elements';

	export type BadgeVariant = 'basic' | 'info' | 'success' | 'warning' | 'alert';

	interface Props extends HTMLAttributes<HTMLSpanElement> {
		children?: Snippet;
		variant?: BadgeVariant;
		point?: boolean;
		textClass?: string;
		class?: string;
	}

	let {
		children,
		variant = 'basic',
		point = false,
		textClass = '',
		class: className = '',
		...rest
	}: Props = $props();

	const variantStyles: Record<BadgeVariant, string> = {
		basic: 'bg-brand-bg-secondary text-brand-text-secondary border-brand-border',
		info: 'bg-blue-500/15 text-blue-400 border-blue-500/30',
		success: 'bg-emerald-500/15 text-emerald-400 border-emerald-500/30',
		warning: 'bg-amber-500/15 text-amber-400 border-amber-500/30',
		alert: 'bg-red-500/15 text-red-400 border-red-500/30'
	};

	const pointColorStyles: Record<BadgeVariant, string> = {
		basic: 'text-brand-text-secondary',
		info: 'text-blue-400',
		success: 'text-emerald-400',
		warning: 'text-amber-400',
		alert: 'text-red-400'
	};
</script>

<span
	{...rest}
	class="inline-flex items-center {point
		? `justify-center p-1 ${pointColorStyles[variant]}`
		: `rounded border px-2 py-1 text-xs leading-none font-semibold ${variantStyles[variant]}`} {textClass} {className}"
>
	{#if point}
		<span aria-hidden="true" class="block size-1.5 rounded-full bg-current"></span>
	{:else}
		{@render children?.()}
	{/if}
</span>

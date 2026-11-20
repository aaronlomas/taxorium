<script lang="ts">
	import type { Snippet } from 'svelte';
	import type { HTMLAttributes } from 'svelte/elements';

	export type BadgeVariant = 'basic' | 'info' | 'success' | 'warning' | 'alert';

	interface Props extends HTMLAttributes<HTMLSpanElement> {
		children?: Snippet;
		variant?: BadgeVariant;
		textClass?: string;
		class?: string;
	}

	let {
		children,
		variant = 'basic',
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
</script>

<span
	{...rest}
	class="inline-flex items-center rounded border px-2 py-1 text-xs font-semibold leading-none {variantStyles[
		variant
	]} {textClass} {className}"
>
	{@render children?.()}
</span>


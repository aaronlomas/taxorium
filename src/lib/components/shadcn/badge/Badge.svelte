<script lang="ts">
	import { cn } from '$lib/utils';
	import type { Snippet } from 'svelte';

	type Variant = 'default' | 'secondary' | 'destructive' | 'outline';

	let {
		class: className = '',
		variant = 'default',
		children,
		...restProps
	}: { class?: string; variant?: Variant; children?: Snippet; [key: string]: unknown } = $props();

	const variantClasses: Record<Variant, string> = {
		default: 'bg-primary text-primary-foreground hover:bg-primary/80',
		secondary: 'bg-secondary text-secondary-foreground hover:bg-secondary/80',
		destructive: 'bg-destructive text-destructive-foreground hover:bg-destructive/80',
		outline: 'text-foreground border border-input hover:bg-accent hover:text-accent-foreground'
	};
</script>

<div
	class={cn(
		'focus:ring-ring inline-flex items-center rounded-full border px-2.5 py-0.5 text-xs font-semibold transition-colors focus:ring-2 focus:ring-offset-2 focus:outline-none',
		variantClasses[variant],
		className
	)}
	{...restProps}
>
	{@render children?.()}
</div>


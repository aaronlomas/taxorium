<script lang="ts">
	import { cn } from '$lib/utils';
	import type { Snippet } from 'svelte';

	let {
		class: className = '',
		children,
		...restProps
	}: { class?: string; children?: Snippet; [key: string]: unknown } = $props();
</script>

<div class={cn('font-semibold leading-none tracking-tight', className)} {...restProps}>
	{@render children?.()}
</div>


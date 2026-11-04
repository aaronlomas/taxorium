<script lang="ts">
	import { cn } from '$lib/utils';

	let {
		class: className = '',
		value = 0,
		max = 100,
		...restProps
	}: { class?: string; value?: number; max?: number; [key: string]: unknown } = $props();

	const percentage = $derived(Math.min(100, Math.max(0, (value / max) * 100)));
</script>

<div
	role="progressbar"
	aria-valuemin={0}
	aria-valuemax={max}
	aria-valuenow={value}
	class={cn('bg-secondary relative h-2 w-full overflow-hidden rounded-full', className)}
	{...restProps}
>
	<div
		class="bg-primary h-full w-full flex-1 transition-all"
		style="transform: translateX(-{100 - percentage}%)"
	></div>
</div>


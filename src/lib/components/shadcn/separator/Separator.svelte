<script lang="ts">
	import { cn } from '$lib/utils';

	let {
		class: className = '',
		orientation = 'horizontal',
		...restProps
	}: { class?: string; orientation?: 'horizontal' | 'vertical'; [key: string]: unknown } =
		$props();
</script>

<div
	role="none"
	class={cn(
		'bg-border shrink-0',
		orientation === 'horizontal' ? 'h-1 w-full' : 'h-full w-1',
		className
	)}
	{...restProps}
></div>


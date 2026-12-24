<script lang="ts">
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import GlobalToaster from '$lib/components/ui/GlobalToaster.svelte';
	import { esMovil } from '$lib/features/platform';

	let { children } = $props();

	$effect(() => {
		if (!$esMovil) void goto(resolve('/app'));
	});
</script>

{#if $esMovil}
	<div
		class="h-dvh w-full overflow-hidden bg-brand-bg-primary font-sans text-brand-text-primary"
		style="padding-top: var(--safe-top, env(safe-area-inset-top, 0px)); padding-bottom: var(--safe-bottom, env(safe-area-inset-bottom, 0px)); padding-left: var(--safe-left, env(safe-area-inset-left, 0px)); padding-right: var(--safe-right, env(safe-area-inset-right, 0px));"
	>
		{@render children()}
		<GlobalToaster />
	</div>
{/if}

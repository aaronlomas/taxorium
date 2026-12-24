<script lang="ts">
	import { onMount, onDestroy } from 'svelte';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { isMaximized, initWindowState, destroyWindowState } from '$lib/features/window';
	import { esMovil } from '$lib/features/platform';
	import TitleBar from '$lib/components/ui/app-shell/TitleBar.svelte';
	import ResizeBorder from '$lib/components/ui/app-shell/ResizeBorder.svelte';
	import EventBar from '$lib/components/event-bar/EventBar.svelte';

	let { children } = $props();

	$effect(() => {
		if ($esMovil) void goto(resolve('/m'));
	});

	onMount(async () => {
		if ($esMovil) return;
		await initWindowState();
	});

	onDestroy(destroyWindowState);
</script>

{#if !$esMovil}
	<div
		class="flex h-screen w-full flex-col overflow-hidden border border-brand-border bg-brand-bg-primary {$isMaximized
			? ''
			: 'rounded-md'}"
	>
		<ResizeBorder />
		<TitleBar />
		<div class="relative min-h-0 w-full flex-1 overflow-hidden">
			{@render children()}
		</div>
		<EventBar />
	</div>
{/if}

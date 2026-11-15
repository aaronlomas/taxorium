<script lang="ts">
	import TitleBar from '$lib/components/ui/app-shell/TitleBar.svelte';
	import ResizeBorder from '$lib/components/ui/app-shell/ResizeBorder.svelte';

	let { children } = $props();
</script>

<div class="flex h-screen w-full flex-col overflow-hidden bg-brand-bg-primary rounded-md">
	<div class="print-window-chrome">
		<ResizeBorder />
		<TitleBar />
	</div>
	<div class="relative min-h-0 w-full flex-1 overflow-hidden">
		{@render children()}
	</div>
</div>

<style>
	@media print {
		.print-window-chrome {
			display: none !important;
		}
	}
</style>

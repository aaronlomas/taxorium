<script lang="ts">
	import SttsCompanyView from './SttsCompanyView.svelte';
	import SttsTaxorium from './SttsTaxorium.svelte';
	import SttsSupport from './SttsSupport.svelte';
	import Scroll from '$lib/components/core/primitives/Scroll.svelte';
</script>

<Scroll orientation="vertical" class="min-h-0 flex-1">
	<div class="flex flex-col gap-2 text-brand-text-secondary">
		<SttsCompanyView />
		<SttsTaxorium />
		<SttsSupport />
	</div>
</Scroll>

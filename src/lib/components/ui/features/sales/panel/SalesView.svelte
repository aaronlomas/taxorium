<script lang="ts">
	import PanelVentas from './SalesPanel.svelte';
	import TableSales from './TableSales.svelte';
	import SalesDetails from './SalesDetails.svelte';
	import Scroll from '$lib/components/core/primitives/Scroll.svelte';
</script>

<Scroll orientation="vertical" class="min-h-0">
	<div class="flex flex-col gap-1">
		<PanelVentas />
		<TableSales />
		<SalesDetails />
	</div>
</Scroll>

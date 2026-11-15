<script lang="ts">
	import SttsNetwork from './SttsNetwork.svelte';
	import SttsPrinters from './SttsPrinters.svelte';
</script>

<div class="flex w-full flex-col gap-4 bg-brand-bg-primary p-2">
	<h1 class="border-b border-brand-border pb-2 text-base font-semibold text-brand-text-primary">
		Configuración del Sistema
	</h1>

	<SttsNetwork />
	<SttsPrinters />
</div>

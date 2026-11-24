<script lang="ts">
	import SttsNetwork from './SttsNetwork.svelte';
	import SttsPrinters from './SttsPrinters.svelte';
	import SttsSupport from './SttsSupport.svelte';
</script>

<div class="flex w-full flex-col gap-4 bg-brand-bg-primary p-2">
	<h1
		class="border-b border-brand-border text-base font-bold text-brand-text-primary uppercase"
	>
		Configuración del Sistema
	</h1>

	<SttsNetwork />
	<SttsSupport />
	<SttsPrinters />
</div>

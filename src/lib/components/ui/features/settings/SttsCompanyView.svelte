<script lang="ts">
	import SttsTaxes from './SttsTaxes.svelte';
	import SttsSeries from './SttsSeries.svelte';
	import SttsInfrastructure from './SttsInfrastructure.svelte';
	import SttsCash from './SttsCash.svelte';
</script>

<div class="flex flex-col gap-2 w-full p-2 bg-brand-bg-primary">
	<h1 class="border-b border-brand-border text-brand-text-primary uppercase font-bold">
		Configuración Avanzada de Negocio
	</h1>
	<SttsSeries />
	<SttsInfrastructure />
	<SttsTaxes />
	<SttsCash />
</div>

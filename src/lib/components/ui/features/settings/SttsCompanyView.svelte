<script lang="ts">
	import SttsTaxes from './SttsTaxes.svelte';
	import SttsSeries from './SttsSeries.svelte';
	import SttsInfrastructure from './SttsInfrastructure.svelte';
	import SttsCash from './SttsCash.svelte';
	import SttsFactiliza from './SttsFactiliza.svelte';
</script>

<div class="flex w-full flex-col gap-2 bg-brand-bg-primary p-2">
	<h1 class="border-b border-brand-border font-bold text-brand-text-primary uppercase">
		Configuración Avanzada de Negocio
	</h1>
	<SttsSeries />
	<SttsInfrastructure />
	<SttsTaxes />
	<SttsFactiliza />
	<SttsCash />
</div>

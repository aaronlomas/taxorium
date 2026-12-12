<script lang="ts">
	import ActivationPanel from '$lib/components/ui/features/auth/setups/ActivationPanel.svelte';
	import ProfilePanel from '$lib/components/ui/features/account/ProfilePanel.svelte';
	import { licenseStore, licenseValid } from '$lib/features/license';

	// El panel de activación solo se muestra cuando ya se leyó el lease local
	// y el dispositivo todavía no tiene una licencia válida.
	let mostrarActivacion = $derived($licenseStore.initialized && !$licenseValid);
</script>

<!--
	Vista de cuenta: se muestra al usuario para consultar o editar sus datos.
	Compone las interfaces de views/account/ y decide si corresponde activar la licencia.
-->
<div class="grid h-full content-start gap-1">
	<ProfilePanel />
	{#if mostrarActivacion}
		<ActivationPanel />
	{/if}
</div>

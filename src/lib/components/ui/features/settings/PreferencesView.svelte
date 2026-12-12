<script lang="ts">
	import Switch from '$lib/components/core/primitives/actions/Switch.svelte';
	import { barraLateralDerecha } from '$lib/features/settings';
</script>

<div class="flex w-full flex-col gap-2 bg-brand-bg-primary p-2">
	<h1 class="border-b border-brand-border font-bold text-brand-text-primary uppercase">
		Esctructura de interfaz
	</h1>

	<div
		class="flex items-center justify-between gap-4 rounded-md border border-brand-border bg-brand-bg-primary p-2"
	>
		<div class="flex min-w-0 flex-col gap-0.5">
			<span class="text-sm font-semibold text-brand-text-primary">Barra lateral a la derecha</span>
			<span class="text-xs text-brand-text-secondary">
				Mueve la barra lateral al lado derecho de la ventana.
			</span>
		</div>
		<Switch
			checked={$barraLateralDerecha}
			onChange={(derecha) => barraLateralDerecha.setDerecha(derecha)}
			size="sm"
			aria-label="Mover la barra lateral a la derecha"
		/>
	</div>
</div>

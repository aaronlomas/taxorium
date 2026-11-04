<script lang="ts">
	import type { Snippet } from 'svelte';
	import Scroll from '$lib/components/core/primitives/Scroll.svelte';

	interface Props {
		children?: Snippet;
	}

	let { children }: Props = $props();
</script>

<!--
	La barra de pestañas no debe ocupar el alto disponible (el Scroll mide h-full).
	El wrapper con alto automático y shrink-0 la mantiene en su altura de contenido
	y deja el resto del espacio para la vista activa.
-->
<div class="shrink-0">
	<Scroll
		orientation="horizontal"
		class="bg-brand-bg-secondary px-1 select-none"
		contentClass="flex items-center"
    sm
	>
		{@render children?.()}
	</Scroll>
</div>

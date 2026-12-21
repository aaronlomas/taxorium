<script lang="ts">
	import Modal from '$lib/components/core/primitives/feedback/Modal.svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import IconoTx from '$lib/components/core/primitives/icon/IconoTx.svelte';
	import { info } from '$lib/features/info';

	interface Props {
		isOpen: boolean;
		onClose: () => void;
	}

	let { isOpen = $bindable(), onClose }: Props = $props();
</script>

<Modal bind:isOpen {onClose} title="Acerca de Taxorium">
	<div class="flex w-80 flex-col items-center gap-4 p-6 text-center text-brand-text-primary">
		<IconoTx size={48} />

		<div class="flex flex-col gap-0.5 text-center">
			<h2 class="text-lg font-semibold">Taxorium</h2>
			<p class="text-xs text-brand-text-secondary">Sistema de Facturación Electrónica</p>
		</div>

		<div
			class="w-full overflow-hidden rounded bg-brand-bg-secondary p-2 text-start text-brand-text-primary"
		>
			<div class="grid gap-1 text-xs">
				<span class="font-medium">Versión: v{info.version}</span>
				<span class="font-medium">Tauri: v{info.tauriVersion}</span>
				<span class="font-medium">Svelte: v{info.svelteVersion}</span>
				<span class="font-medium">OS: {info.os}</span>
				<span class="font-medium">Origen: Debian 13 (Linux)</span>
			</div>
		</div>

		<div class="w-full rounded bg-brand-bg-secondary p-2 text-start">
			<p class="text-[11px] font-semibold text-brand-text-primary">Fuente</p>
			<p class="text-[11px] text-brand-text-secondary">Roboto</p>
			<p class="text-[11px] text-brand-text-secondary">Copyright 2011 The Roboto Project Authors</p>
			<p class="text-[11px] text-brand-text-secondary">
				Licensed under the Apache License, Version 2.0.
			</p>
		</div>

		<Button variant="outline" onclick={onClose}>Cerrar</Button>
	</div>
</Modal>

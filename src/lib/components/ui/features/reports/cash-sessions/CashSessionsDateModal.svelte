<script lang="ts">
	import Modal from '$lib/components/core/primitives/feedback/Modal.svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import { InputDate } from '$lib/components/core/primitives';

	interface Props {
		isOpen: boolean;
		fechaInicio: string;
		fechaFin: string;
		onApply: (fechaInicio: string, fechaFin: string) => void;
		onClear: () => void;
		onClose: () => void;
	}

	let {
		isOpen = $bindable(false),
		fechaInicio,
		fechaFin,
		onApply,
		onClear,
		onClose
	}: Props = $props();

	let desde = $state('');
	let hasta = $state('');

	// Sincroniza el borrador cada vez que se abre el modal.
	$effect(() => {
		if (isOpen) {
			desde = fechaInicio;
			hasta = fechaFin;
		}
	});

	function aplicar() {
		onApply(desde, hasta);
		onClose();
	}

	function limpiar() {
		desde = '';
		hasta = '';
		onClear();
		onClose();
	}
</script>

<Modal bind:isOpen {onClose} title="Rango de fechas">
	<div class="flex w-sm flex-col gap-3 p-3">
		<p class="text-xs text-brand-text-secondary">
			Filtra las sesiones de caja por su fecha de apertura.
		</p>
		<div class="grid grid-cols-2 gap-2">
			<InputDate label="Desde" bind:value={desde} />
			<InputDate label="Hasta" bind:value={hasta} />
		</div>
		<div class="flex justify-end gap-2">
			<Button variant="outline" size="sm" onclick={limpiar}>Limpiar</Button>
			<Button variant="primary" size="sm" onclick={aplicar}>Aplicar</Button>
		</div>
	</div>
</Modal>

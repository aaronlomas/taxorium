<script lang="ts">
	import Modal from '$lib/components/core/primitives/feedback/Modal.svelte';
	import Input from '$lib/components/core/primitives/forms/Input.svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import { cajasStore } from '$lib/features/cash';

	interface Props {
		isOpen: boolean;
		onClose: () => void;
		onCreated?: (nombre: string) => void;
	}

	let { isOpen = $bindable(false), onClose, onCreated }: Props = $props();

	let nombre = $state('');
	let loading = $state(false);
	let error = $state('');

	$effect(() => {
		if (isOpen) {
			nombre = '';
			error = '';
			loading = false;
		}
	});

	async function handleSubmit(e: SubmitEvent) {
		e.preventDefault();
		const nombreTrim = nombre.trim();
		if (!nombreTrim) {
			error = 'El nombre o código de la caja es obligatorio.';
			return;
		}

		loading = true;
		error = '';

		try {
			const nuevaCaja = await cajasStore.create(nombreTrim);
			onCreated?.(nuevaCaja.nombre);
			onClose();
		} catch (err: any) {
			error = err?.message || String(err) || 'Error al crear la caja.';
		} finally {
			loading = false;
		}
	}
</script>

<Modal bind:isOpen {onClose} title="Nueva Caja / Punto de Venta">
	<form onsubmit={handleSubmit} class="flex w-[360px] flex-col gap-4 p-4 text-brand-text-primary">
		<div class="flex flex-col gap-1">
			<Input
				id="nombreNuevaCaja"
				label="Nombre o Código de Caja"
				bind:value={nombre}
				placeholder="Ej. CAJA-4, Mostrador 1"
				required
			/>
			<span class="text-[11px] text-brand-text-secondary">
				Identificador único para asignar a vendedores y aperturar turnos.
			</span>
		</div>

		{#if error}
			<p class="rounded border border-red-500/20 bg-red-500/10 px-3 py-2 text-xs text-red-400">
				{error}
			</p>
		{/if}

		<div class="mt-2 flex items-center justify-end gap-2 border-t border-brand-border pt-3">
			<Button type="button" variant="outline" onclick={onClose} disabled={loading}>
				Cancelar
			</Button>
			<Button type="submit" disabled={loading}>
				{loading ? 'Guardando...' : 'Crear Caja'}
			</Button>
		</div>
	</form>
</Modal>


<script lang="ts">
	import Modal from '$lib/components/core/primitives/feedback/Modal.svelte';
	import Input from '$lib/components/core/primitives/forms/Input.svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';

	interface Props {
		isOpen: boolean;
		onClose: () => void;
		mode: 'export' | 'import';
		onSubmit: (passphrase: string) => void | Promise<void>;
	}

	let { isOpen = $bindable(), onClose, mode, onSubmit }: Props = $props();

	let passphrase = $state('');
	let confirmacion = $state('');
	let error = $state('');
	let loading = $state(false);

	async function handleSubmit(event: SubmitEvent) {
		event.preventDefault();
		error = '';

		const frase = passphrase.trim();
		if (!frase) {
			error = 'La frase de respaldo es obligatoria.';
			return;
		}

		if (frase.length < 12) {
			error = 'La frase de respaldo debe tener al menos 12 caracteres.';
			return;
		}

		if (mode === 'export' && confirmacion.trim() !== frase) {
			error = 'La confirmación no coincide con la frase de respaldo.';
			return;
		}

		loading = true;
		try {
			await onSubmit(frase);
			onClose();
		} catch (e) {
			error = String(e);
		} finally {
			loading = false;
		}
	}
</script>

<Modal
	bind:isOpen
	{onClose}
	title={mode === 'export' ? 'Proteger copia de seguridad' : 'Restaurar copia de seguridad'}
>
	<form onsubmit={handleSubmit} class="flex w-95 flex-col gap-3 p-4 text-brand-text-primary">
		<span class="text-xs text-brand-text-secondary">
			{#if mode === 'export'}
				Esta frase se usa para cifrar la copia de seguridad (.bk-tx). Guárdala en un lugar seguro:
				sin ella no será posible restaurar la copia.
			{:else}
				Ingresa la frase de respaldo que definiste al generar esta copia de seguridad.
			{/if}
		</span>

		<Input
			type="password"
			label="Frase de respaldo"
			bind:value={passphrase}
			required
			autocomplete={mode === 'export' ? 'new-password' : 'current-password'}
			disabled={loading}
		/>

		{#if mode === 'export'}
			<Input
				type="password"
				label="Confirmar frase"
				bind:value={confirmacion}
				required
				autocomplete="new-password"
				disabled={loading}
			/>
		{/if}

		{#if error}
			<p class="rounded border border-red-500/20 bg-red-500/10 px-3 py-2 text-xs text-red-400">
				{error}
			</p>
		{/if}

		<div class="mt-2 flex items-center justify-end gap-2 border-t border-brand-border pt-3">
			<Button type="button" variant="outline" onclick={onClose} disabled={loading}>Cancelar</Button>
			<Button type="submit" disabled={loading}>
				{loading ? 'Procesando...' : mode === 'export' ? 'Generar copia' : 'Restaurar'}
			</Button>
		</div>
	</form>
</Modal>

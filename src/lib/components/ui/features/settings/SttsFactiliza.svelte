<script lang="ts">
	import { onMount } from 'svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import Input from '$lib/components/core/primitives/forms/Input.svelte';
	import { configStore } from '$lib/integrations/tauri/nodeConfig';
	import { extractErrorMessage } from '$lib/utilities/errors';
	import { factilizaTokenConfigurado, guardarFactilizaToken } from '$lib/integrations/factiliza';
	import { IconCheck, IconKey, IconTrash } from '@tabler/icons-svelte';

	const esServidor = $derived($configStore.role === 'server');

	let token = $state('');
	let configurado = $state(false);
	let guardando = $state(false);
	let mensaje = $state('');
	let error = $state('');

	onMount(() => {
		if (!esServidor) return;
		factilizaTokenConfigurado()
			.then((valor) => (configurado = valor))
			.catch(() => (configurado = false));
	});

	async function guardar() {
		if (!token.trim()) {
			error = 'Ingresa el token de Factiliza.';
			return;
		}

		guardando = true;
		error = '';
		mensaje = '';
		try {
			await guardarFactilizaToken(token.trim());
			token = '';
			configurado = true;
			mensaje = 'Token guardado. Las consultas de DNI/RUC/CE ya están habilitadas.';
			setTimeout(() => (mensaje = ''), 4000);
		} catch (e) {
			error = extractErrorMessage(e);
		} finally {
			guardando = false;
		}
	}

	async function quitar() {
		guardando = true;
		error = '';
		mensaje = '';
		try {
			await guardarFactilizaToken('');
			configurado = false;
			token = '';
			mensaje = 'Token eliminado. Las consultas quedarán deshabilitadas.';
			setTimeout(() => (mensaje = ''), 4000);
		} catch (e) {
			error = extractErrorMessage(e);
		} finally {
			guardando = false;
		}
	}
</script>

{#if esServidor}
	<div class="flex flex-col gap-2 text-sm text-brand-text-primary">
		<h1 class="font-bold text-brand-text-secondary">CONSULTA DE DOCUMENTOS (FACTILIZA)</h1>

		<div class="flex w-full flex-col gap-3 bg-brand-bg-primary p-3">
			<div class="flex items-start gap-3">
				<div
					class="flex size-9 shrink-0 items-center justify-center rounded bg-blue-500/10 text-blue-400"
				>
					<IconKey size={20} />
				</div>
				<div class="flex flex-col gap-1">
					<p class="text-xs text-brand-text-secondary">
						Permite completar nombres y direcciones al escribir un DNI, RUC o carné de extranjería.
						El token vive solo en este servidor; las cajas consultan a través de la red local.
					</p>
					<span
						class="w-fit rounded border px-2 py-0.5 text-xs {configurado
							? 'border-emerald-500/30 bg-emerald-500/10 text-emerald-400'
							: 'border-amber-500/30 bg-amber-500/10 text-amber-400'}"
					>
						{configurado ? 'Token configurado' : 'Token no configurado'}
					</span>
				</div>
			</div>

			<div class="flex flex-wrap items-end gap-2 border-t border-brand-border/40 pt-2">
				<div class="min-w-64 flex-1">
					<Input
						id="factilizaToken"
						label="Token de Factiliza"
						type="password"
						autocomplete="new-password"
						placeholder={configurado ? 'Pega un token nuevo para reemplazarlo' : 'Pega el token'}
						bind:value={token}
					/>
				</div>
				<Button variant="primary" onclick={guardar} disabled={guardando || !token.trim()}>
					{guardando ? 'Guardando...' : 'Guardar token'}
				</Button>
				{#if configurado}
					<Button variant="danger" onclick={quitar} disabled={guardando}>
						<IconTrash size={14} /> Quitar
					</Button>
				{/if}
			</div>

			{#if mensaje}
				<p class="flex items-center gap-1 text-xs text-emerald-400">
					<IconCheck size={14} />
					{mensaje}
				</p>
			{/if}
			{#if error}
				<p class="text-xs text-brand-text-error">{error}</p>
			{/if}
		</div>
	</div>
{/if}

<script lang="ts">
	import {
		IconDeviceMobile,
		IconSearch,
		IconServer,
		IconPlugConnected,
		IconRefresh
	} from '@tabler/icons-svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import Input from '$lib/components/core/primitives/forms/Input.svelte';
	import Scroll from '$lib/components/core/primitives/Scroll.svelte';
	import { Hint } from '$lib/components/core/primitives/feedback';
	import { configStore } from '$lib/integrations/tauri/nodeConfig';
	import {
		descubrirServidores,
		normalizarDireccionServidor,
		probarServidor,
		type ServidorDescubierto
	} from '$lib/core/red/nodos';

	interface Props {
		onConnected?: () => void;
		titulo?: string;
		descripcion?: string;
	}

	let {
		onConnected,
		titulo = 'Conectar esta caja',
		descripcion = 'Ingresa los datos del Servidor Principal en la red local. Esta app funciona como caja/terminal cliente.'
	}: Props = $props();

	let serverIp = $state('');
	let serverToken = $state('');
	let serverId = $state<string | null>(null);
	let error = $state('');
	let buscando = $state(false);
	let encontrados = $state<ServidorDescubierto[]>([]);
	let probando = $state(false);
	let conexionOk = $state(false);
	let mensajeConexion = $state('');

	function limpiarConexion() {
		conexionOk = false;
		mensajeConexion = '';
	}

	async function buscarEnRed() {
		buscando = true;
		error = '';
		encontrados = await descubrirServidores();
		buscando = false;
	}

	function usarServidor(servidor: ServidorDescubierto) {
		serverIp = `${servidor.ip}:${servidor.puerto}`;
		serverId = servidor.id || null;
		error = '';
		limpiarConexion();
		void verificarConexion();
	}

	async function verificarConexion() {
		const normalizada = normalizarDireccionServidor(serverIp);
		if (!normalizada) {
			error = 'Ingrese la dirección del servidor principal.';
			conexionOk = false;
			mensajeConexion = '';
			return;
		}

		probando = true;
		error = '';
		mensajeConexion = '';
		try {
			const resultado = await probarServidor(normalizada, serverToken);
			conexionOk = resultado.ok;
			if (resultado.ok) {
				serverId = resultado.servidor?.id ?? serverId;
			}
			mensajeConexion = resultado.mensaje;
			if (!resultado.ok) {
				error = resultado.mensaje;
			}
		} finally {
			probando = false;
		}
	}

	async function conectar() {
		if (!serverIp.trim()) {
			error = 'Por favor, ingrese la dirección del servidor principal.';
			return;
		}
		if (!serverToken.trim()) {
			error = 'Ingrese el código de acceso que muestra el servidor principal.';
			return;
		}

		const normalizada = normalizarDireccionServidor(serverIp);
		if (!normalizada) {
			error = 'La dirección del servidor no es válida.';
			return;
		}

		try {
			error = '';
			if (!conexionOk) {
				await verificarConexion();
				if (!conexionOk) return;
			}
			await configStore.setConfig('client', normalizada, serverToken.trim(), serverId);
			onConnected?.();
		} catch (e) {
			console.error(e);
			error = 'Error al guardar la configuración del cliente.';
		}
	}
</script>

<div class="flex h-full min-h-0 flex-col">
	<Scroll orientation="vertical" class="h-full min-h-0 flex-1">
		<div class="flex min-h-full flex-col gap-4 p-4">
			<header class="flex flex-col items-center gap-2 pt-4 pb-2 text-center">
				<div
					class="flex size-16 items-center justify-center rounded-full bg-blue-500/10 text-blue-400"
				>
					<IconDeviceMobile size={32} />
				</div>
				<h1 class="text-xl font-bold text-brand-text-primary">{titulo}</h1>
				<p class="max-w-sm text-sm text-brand-text-secondary">{descripcion}</p>
			</header>

			{#if error}
				<div
					class="rounded-lg border border-red-500/20 bg-red-500/10 p-3 text-sm text-red-400"
					role="alert"
				>
					{error}
				</div>
			{/if}

			<div
				class="flex flex-col gap-3 rounded-xl border border-brand-border bg-brand-bg-primary p-4"
			>
				<Input
					id="mobile-server-ip"
					label="Dirección del Servidor Principal"
					bind:value={serverIp}
					placeholder="192.168.1.100:3000"
					autocomplete="off"
					oninput={limpiarConexion}
				/>

				<Input
					id="mobile-server-token"
					label="Código de acceso"
					bind:value={serverToken}
					placeholder="XXXX-XXXX-XXXX-XXXX"
					autocomplete="off"
					oninput={limpiarConexion}
				/>

				<Hint text="Busca servidores de Taxorium en la red local" containerClass="w-full">
					<Button
						type="button"
						variant="outline"
						class="w-full"
						onclick={buscarEnRed}
						disabled={buscando}
					>
						<IconSearch size={16} />
						{buscando ? 'Buscando...' : 'Buscar en la red'}
					</Button>
				</Hint>

				{#if buscando}
					<p class="text-center text-sm text-brand-text-secondary">Buscando servidores...</p>
				{/if}

				{#if encontrados.length > 0}
					<div class="flex flex-col gap-2">
						<p class="text-xs font-medium text-brand-text-secondary">Servidores encontrados</p>
						{#each encontrados as servidor (servidor.id || `${servidor.ip}:${servidor.puerto}`)}
							<button
								type="button"
								onclick={() => usarServidor(servidor)}
								class="flex w-full items-center gap-3 rounded-xl border border-brand-border bg-brand-bg-secondary p-3 text-left transition-colors active:bg-brand-bg-hover"
							>
								<div
									class="flex size-9 shrink-0 items-center justify-center rounded-full bg-emerald-500/10 text-emerald-400"
								>
									<IconServer size={18} />
								</div>
								<div class="min-w-0 flex-1">
									<p class="truncate text-sm font-medium text-brand-text-primary">
										{servidor.ip}:{servidor.puerto}
									</p>
									<p class="truncate text-xs text-brand-text-secondary">
										Versión {servidor.version}
									</p>
								</div>
							</button>
						{/each}
					</div>
				{/if}

				{#if mensajeConexion}
					<div
						class="flex items-start gap-2 rounded-lg border p-3 text-sm {conexionOk
							? 'border-emerald-500/20 bg-emerald-500/10 text-emerald-400'
							: 'border-red-500/20 bg-red-500/10 text-red-400'}"
						role="status"
					>
						<IconPlugConnected size={16} class="mt-0.5 shrink-0" />
						<span>{mensajeConexion}</span>
					</div>
				{/if}

				<div class="flex flex-col gap-2 pt-1">
					<Button
						type="button"
						variant="outline"
						class="w-full"
						onclick={verificarConexion}
						disabled={probando}
					>
						<IconRefresh size={16} />
						{probando ? 'Probando...' : 'Probar conexión'}
					</Button>
					<Button
						type="button"
						variant="primary"
						class="w-full"
						onclick={conectar}
						disabled={probando}
					>
						Conectar
					</Button>
				</div>
			</div>

			<p class="text-center text-xs text-brand-text-secondary">
				El puerto 3000 se agrega automáticamente si no lo incluyes.
			</p>
		</div>
	</Scroll>
</div>

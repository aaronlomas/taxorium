<script lang="ts">
	import { goto } from '$app/navigation';
	import { configStore } from '$lib/integrations/tauri/nodeConfig';
	import { IconServer, IconDeviceDesktop, IconSearch, IconCheck } from '@tabler/icons-svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import Input from '$lib/components/core/primitives/forms/Input.svelte';
	import { Hint } from '$lib/components/core/primitives/feedback';
	import {
		descubrirServidores,
		normalizarDireccionServidor,
		obtenerIpsLocales,
		probarServidor,
		type ServidorDescubierto
	} from '$lib/core/red/nodos';

	let step = $state(1);
	let serverIp = $state('');
	let serverToken = $state('');
	let error = $state('');

	let buscando = $state(false);
	let encontrados = $state<ServidorDescubierto[]>([]);
	let ipsLocales = $state<string[]>([]);
	let probando = $state(false);
	let conexionOk = $state(false);
	let mensajeConexion = $state('');

	async function selectServer() {
		try {
			await configStore.setConfig('server');
			await configStore.initServerDb();
			goto('/app');
		} catch (e) {
			error = 'Error al configurar como servidor principal';
			console.error(e);
		}
	}

	async function selectClient() {
		step = 2;
		error = '';
		await Promise.all([buscarEnRed(), cargarIpsLocales()]);
	}

	async function cargarIpsLocales() {
		ipsLocales = await obtenerIpsLocales();
	}

	async function buscarEnRed() {
		buscando = true;
		error = '';
		encontrados = await descubrirServidores();
		buscando = false;
	}

	function usarServidor(servidor: ServidorDescubierto) {
		serverIp = `${servidor.ip}:${servidor.puerto}`;
		conexionOk = false;
		mensajeConexion = '';
		void verificarConexion();
	}

	async function verificarConexion() {
		const normalizada = normalizarDireccionServidor(serverIp);
		if (!normalizada) {
			error = 'Ingrese la dirección del servidor principal.';
			conexionOk = false;
			return;
		}

		probando = true;
		error = '';
		mensajeConexion = '';

		const resultado = await probarServidor(normalizada, serverToken);
		probando = false;

		conexionOk = resultado.ok;
		mensajeConexion = resultado.mensaje;
		if (!resultado.ok) {
			error = resultado.mensaje;
		}
	}

	async function saveClient() {
		if (!serverIp.trim()) {
			error = 'Por favor, ingrese la IP del servidor';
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

		// Se exige una prueba exitosa antes de guardar: así el error aparece
		// aquí y no varios pasos después, cuando el cajero ya está esperando.
		if (!conexionOk) {
			await verificarConexion();
			if (!conexionOk) return;
		}

		try {
			await configStore.setConfig('client', normalizada, serverToken);
			goto('/app');
		} catch (e) {
			error = 'Error al guardar la configuración del cliente';
			console.error(e);
		}
	}
</script>

<svelte:head>
	<title>Configuración de Red - Taxorium</title>
</svelte:head>

<div
	class="flex h-full w-full flex-col items-center justify-center bg-brand-bg-secondary text-brand-text-primary"
>
	<div class="w-full max-w-3xl space-y-4">
		<div class="space-y-2 text-center">
			<h1 class="text-3xl font-bold tracking-tight">Bienvenido a Taxorium</h1>
			<p class="text-brand-text-secondary">
				Para comenzar, necesitamos configurar el rol de esta computadora en tu red.
			</p>
		</div>

		{#if error}
			<div class="rounded-lg border border-red-500/20 bg-red-500/10 p-4 text-center text-red-400">
				{error}
			</div>
		{/if}

		{#if step === 1}
			<div class="mt-8 grid grid-cols-1 gap-6 md:grid-cols-2">
				<!-- Servidor Principal -->
				<button
					onclick={selectServer}
					class="group flex h-full items-start justify-center gap-2 rounded-2xl border-2 border-brand-border bg-brand-bg-primary p-8 text-left hover:border-blue-500"
				>
					<div class="flex h-20 items-center justify-center">
						<div
							class="flex size-20 items-center justify-center rounded-full bg-blue-500/10 transition-transform group-hover:scale-110"
						>
							<IconServer class="size-10 text-blue-500" />
						</div>
					</div>

					<div class="flex h-full flex-col items-start justify-start">
						<h3 class="text-xl font-bold">Servidor</h3>
						<p class="text-sm text-brand-text-secondary">
							Elija ésta opción si usted será el administrador, todos los datos se almacenarán aquí.
						</p>
					</div>
				</button>

				<!-- Cliente / Terminal -->
				<button
					onclick={selectClient}
					class="group flex h-full items-start justify-center gap-2 rounded-2xl border-2 border-brand-border bg-brand-bg-primary p-8 text-left hover:border-emerald-500"
				>
					<div class="flex h-20 w-full items-center justify-center">
						<div
							class="flex size-20 items-center justify-center rounded-full bg-emerald-500/10 transition-transform group-hover:scale-110"
						>
							<IconDeviceDesktop class="size-10 text-emerald-500" />
						</div>
					</div>

					<div class="flex h-full flex-col justify-start">
						<h3 class="text-xl font-bold">Caja / Terminal</h3>
						<p class="text-sm text-brand-text-secondary">
							Este dispositivo actuará como CAJA, y se conectará al Servidor Principal para
							sincronizar datos, todo contenido generado desde aquí, se guardará en el servidor.
						</p>
					</div>
				</button>
			</div>
		{:else if step === 2}
			<div
				class="mx-auto mt-8 max-w-xl rounded-2xl border border-brand-border bg-brand-bg-primary p-8"
			>
				<h3 class="mb-4 text-xl font-bold">Conectar al Servidor Principal</h3>
				<p class="mb-6 text-sm text-brand-text-secondary">
					Esta caja necesita la dirección del equipo donde están los datos (el
					<strong class="text-brand-text-primary">Servidor Principal</strong>), no la de esta caja.
					Si no la conoce, Taxorium la busca por la red local.
				</p>

				<div class="space-y-4">
					<div class="space-y-2">
						<div class="flex items-center justify-between gap-2">
							<span class="text-sm font-medium text-brand-text-primary"
								>Dirección del Servidor Principal</span
							>
							<Button
								type="button"
								variant="outline"
								size="sm"
								onclick={buscarEnRed}
								disabled={buscando}
							>
								<IconSearch size={14} />
								{buscando ? 'Buscando...' : 'Buscar en la red'}
							</Button>
						</div>
						<Input
							id="ip"
							type="text"
							bind:value={serverIp}
							placeholder="192.168.1.100:3000"
							oninput={() => {
								conexionOk = false;
								mensajeConexion = '';
							}}
						/>
						<Hint
							text="Escriba la IP del servidor. El puerto 3000 se agrega solo si no lo incluye."
						>
							{#snippet children()}
								<span class="text-xs text-brand-text-secondary">
									Ejemplo: 192.168.1.100:3000. El puerto 3000 se agrega automáticamente.
								</span>
							{/snippet}
						</Hint>
					</div>

					<div class="space-y-2">
						<span class="text-sm font-medium text-brand-text-primary"
							>Código de acceso del Servidor Principal</span
						>
						<Input
							id="token"
							type="text"
							bind:value={serverToken}
							placeholder="XXXX-XXXX-XXXX-XXXX"
							autocomplete="off"
							oninput={() => {
								conexionOk = false;
								mensajeConexion = '';
							}}
						/>
						<Hint
							text="El servidor principal lo muestra en Configuración → Red y Puntos de Venta. Sirve para que solo esta caja pueda leer los datos del negocio."
						>
							{#snippet children()}
								<span class="text-xs text-brand-text-secondary">
									Cópielo desde el servidor principal. Sin este código la caja no puede conectarse.
								</span>
							{/snippet}
						</Hint>
					</div>

					{#if ipsLocales.length > 0}
						<div class="rounded-lg border border-brand-border bg-brand-bg-secondary p-3">
							<p class="text-xs text-brand-text-secondary">
								Esta caja se identifica en la red como
								<span class="font-mono text-brand-text-primary">{ipsLocales.join(', ')}</span>. Esa
								dirección es la que debe registrar en el servidor, en Configuración → Red y Puntos
								de Venta.
							</p>
						</div>
					{/if}

					{#if encontrados.length > 0}
						<div class="space-y-2">
							<span class="text-sm font-medium text-brand-text-primary"
								>Servidores encontrados en la red</span
							>
							{#each encontrados as servidor (servidor.ip)}
								<button
									type="button"
									onclick={() => usarServidor(servidor)}
									class="flex w-full items-center justify-between rounded-lg border border-brand-border bg-brand-bg-secondary px-3 py-2 text-left hover:border-emerald-500"
								>
									<span class="font-mono text-sm text-brand-text-primary">
										{servidor.ip}:{servidor.puerto}
									</span>
									<span class="text-xs text-brand-text-secondary">
										Taxorium {servidor.version}
									</span>
								</button>
							{/each}
						</div>
					{:else if buscando}
						<p class="text-sm text-brand-text-secondary">Buscando servidores en la red local...</p>
					{/if}

					{#if mensajeConexion}
						<div
							class="rounded-lg border px-3 py-2 text-sm {conexionOk
								? 'border-emerald-500/20 bg-emerald-500/10 text-emerald-400'
								: 'border-red-500/20 bg-red-500/10 text-red-400'}"
						>
							<span class="flex items-center gap-2">
								{#if conexionOk}
									<IconCheck size={16} />
								{/if}
								{mensajeConexion}
							</span>
						</div>
					{/if}

					<div class="flex gap-4 pt-4">
						<Button type="button" variant="outline" onclick={() => (step = 1)} class="flex-1">
							Atrás
						</Button>
						<Button
							type="button"
							variant="secondary"
							onclick={verificarConexion}
							disabled={probando}
							class="flex-1"
						>
							{probando ? 'Probando...' : 'Probar conexión'}
						</Button>
						<Button
							type="button"
							variant="primary"
							onclick={saveClient}
							disabled={probando}
							class="flex-1"
						>
							Conectar
						</Button>
					</div>
				</div>
			</div>
		{/if}
	</div>
</div>

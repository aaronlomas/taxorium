<script lang="ts">
	import { onDestroy, onMount } from 'svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import Input from '$lib/components/core/primitives/forms/Input.svelte';
	import { sellersStore } from '$lib/features/sellers';
	import { sellerAuth } from '$lib/features/sellerAuth';
	import { configStore } from '$lib/integrations/tauri/nodeConfig';
	import { extractErrorMessage } from '$lib/utilities/errors';
	import { realtimeStatus } from '$lib/features/realtime';
	import { chatStore } from './store';
	import type { ChatMensaje, OpcionMencion } from './types';

	let texto = $state('');
	let enviando = $state(false);
	let error = $state('');
	let exito = $state('');
	let indiceSugerencia = $state(0);
	let mencionInicio = $state(-1);
	let mencionTexto = $state('');

	const esCaja = $derived($configStore.role === 'client');

	/** Identidad usada para filtrar y enviar mensajes. */
	const emisor = $derived(
		($sellerAuth?.usuario ?? '').trim() || ($configStore.role === 'server' ? 'Administrador' : '')
	);

	const puedeEscribir = $derived(emisor.length > 0 && !enviando);

	const etiquetaEstado = $derived(
		$realtimeStatus === 'connected'
			? 'Activo'
			: $realtimeStatus === 'connecting'
				? 'Conectando'
				: 'Reconectando'
	);

	const vendedores = $derived(
		$sellersStore.filter((vendedor) => vendedor.activo !== false && vendedor.usuario !== emisor)
	);

	const sugerencias = $derived.by(() => {
		if (mencionInicio < 0) return [];

		const fragmento = mencionTexto.toLowerCase();
		const opciones: OpcionMencion[] = [
			{ usuario: 'todos', etiqueta: 'Todos los vendedores', esTodos: true },
			...vendedores.map((vendedor) => ({
				usuario: vendedor.usuario,
				etiqueta:
					[vendedor.nombres, vendedor.apellidos].filter(Boolean).join(' ') || vendedor.usuario
			}))
		];

		return opciones
			.filter(
				(opcion) =>
					!fragmento ||
					opcion.usuario.toLowerCase().includes(fragmento) ||
					opcion.etiqueta.toLowerCase().includes(fragmento)
			)
			.slice(0, 8);
	});

	$effect(() => {
		if (emisor) chatStore.iniciar(emisor);
	});

	function scrollAlFinal(node: HTMLDivElement) {
		$effect(() => {
			void $chatStore.mensajes.length;
			node.scrollTop = node.scrollHeight;
		});
	}

	onMount(() => {
		sellersStore.load();
	});

	onDestroy(() => {
		// En el servidor el chat solo se consume mientras el panel está abierto.
		// En una caja, el layout mantiene la suscripción para recibir notificaciones.
		if ($configStore.role === 'server') chatStore.detener();
	});

	function fmt(fecha: string): string {
		const date = new Date(fecha.replace(' ', 'T'));
		if (Number.isNaN(date.getTime())) return fecha;
		return date.toLocaleString('es-PE', { hour12: false });
	}

	function actualizarMencion(valor: string, posicion: number) {
		const antes = valor.slice(0, posicion);
		const coincidencia = /(?:^|\s)@(\S*)$/.exec(antes);

		if (!coincidencia) {
			mencionInicio = -1;
			mencionTexto = '';
			return;
		}

		mencionInicio = antes.length - coincidencia[1].length - 1;
		mencionTexto = coincidencia[1];
		indiceSugerencia = 0;
	}

	function handleInput(event: Event) {
		const input = event.currentTarget as HTMLInputElement;
		texto = input.value;
		actualizarMencion(input.value, input.selectionStart ?? input.value.length);
	}

	function elegirSugerencia(opcion: OpcionMencion) {
		if (mencionInicio < 0) return;
		const fin = mencionInicio + 1 + mencionTexto.length;
		texto = `${texto.slice(0, mencionInicio)}@${opcion.usuario} ${texto.slice(fin)}`;
		mencionInicio = -1;
		mencionTexto = '';
	}

	function handleKeydown(event: KeyboardEvent) {
		if (sugerencias.length > 0) {
			if (event.key === 'ArrowDown') {
				event.preventDefault();
				indiceSugerencia = (indiceSugerencia + 1) % sugerencias.length;
				return;
			}
			if (event.key === 'ArrowUp') {
				event.preventDefault();
				indiceSugerencia = (indiceSugerencia - 1 + sugerencias.length) % sugerencias.length;
				return;
			}
			if (event.key === 'Enter' || event.key === 'Tab') {
				event.preventDefault();
				elegirSugerencia(sugerencias[indiceSugerencia]);
				return;
			}
			if (event.key === 'Escape') {
				event.preventDefault();
				mencionInicio = -1;
				mencionTexto = '';
				return;
			}
		}

		if (event.key === 'Enter' && !event.shiftKey) {
			event.preventDefault();
			void enviar();
		}
	}

	function interpretarMensaje(): { destino: string; mensaje: string } | null {
		const coincidencia = /^\s*@(\S+)\s+([\s\S]+)$/.exec(texto.trim());
		if (!coincidencia) {
			error = 'Escribe @vendedor o @todos seguido del mensaje. Ejemplo: @max Hola';
			return null;
		}

		const destinoTexto = coincidencia[1];
		const mensaje = coincidencia[2].trim();
		if (!mensaje) {
			error = 'Escribe el mensaje después de la mención.';
			return null;
		}

		const minusculas = destinoTexto.toLowerCase();
		if (minusculas === 'todos' || minusculas === 'all') {
			return { destino: 'todos', mensaje };
		}

		const vendedor = vendedores.find((candidato) => candidato.usuario.toLowerCase() === minusculas);
		if (!vendedor && vendedores.length > 0) {
			error = `El vendedor @${destinoTexto} no existe o no está activo.`;
			return null;
		}

		// Si la lista aún no se cargó, el backend valida y devuelve el usuario
		// canónico antes de guardar el mensaje.
		return { destino: vendedor?.usuario ?? destinoTexto, mensaje };
	}

	async function enviar() {
		if (enviando) return;
		if (!emisor) {
			error = esCaja
				? 'Inicia sesión como vendedor para usar el chat.'
				: 'No se pudo identificar al remitente.';
			return;
		}

		error = '';
		exito = '';
		const interpretado = interpretarMensaje();
		if (!interpretado) return;

		enviando = true;
		try {
			await chatStore.enviar({
				emisor,
				destino: interpretado.destino,
				mensaje: interpretado.mensaje
			});
			texto = '';
			exito = 'Mensaje enviado.';
			setTimeout(() => (exito = ''), 3000);
		} catch (e) {
			error = extractErrorMessage(e);
		} finally {
			enviando = false;
		}
	}

	function mensajeDestino(mensaje: ChatMensaje): string {
		return mensaje.destino === 'todos' ? 'Todos' : `@${mensaje.destino}`;
	}
</script>

<div
	class="flex h-[60vh] w-208 max-w-[80vw] flex-col bg-brand-bg-primary text-sm text-brand-text-primary"
>
	<div class="flex items-start justify-between gap-3 border-b border-brand-border px-3 py-2">
		<div>
			<p class="text-xs leading-snug text-brand-text-secondary">Escriba '@' para mencionar.</p>
		</div>
		<div
			class="inline-flex items-center gap-1 rounded border px-2 py-0.5 text-[11px] {$realtimeStatus ===
			'connected'
				? 'border-emerald-500/30 bg-emerald-500/10'
				: 'border-amber-500/30 bg-amber-500/10'}"
		>
			<span
				class={$realtimeStatus === 'connected'
					? 'text-brand-text-success'
					: 'text-brand-text-warning'}
			>
				{etiquetaEstado}:
			</span>
			<span>{emisor || 'Sin sesión'}</span>
		</div>
	</div>

	<div
		{@attach scrollAlFinal}
		class="min-h-0 flex-1 divide-y divide-brand-border/60 overflow-auto bg-brand-bg-primary"
	>
		{#if $chatStore.cargando && $chatStore.mensajes.length === 0}
			<p class="p-3 text-xs text-brand-text-secondary">Cargando mensajes...</p>
		{:else if $chatStore.mensajes.length === 0}
			<p class="p-3 text-xs text-brand-text-secondary">No hay mensajes todavía...</p>
		{:else}
			{#each $chatStore.mensajes as mensaje (mensaje.id)}
				<div class="px-3 py-2">
					<div class="flex flex-wrap items-center gap-x-2 text-[11px]">
						<span class="font-semibold text-brand-text-primary">{mensaje.emisor}</span>
						<span class="text-brand-text-secondary">→ {mensajeDestino(mensaje)}</span>
						<span class="ml-auto font-mono text-[10px] text-brand-text-secondary">
							{fmt(mensaje.fecha)}
						</span>
					</div>
					<p class="mt-0.5 text-xs wrap-break-word whitespace-pre-wrap text-brand-text-primary">
						{mensaje.mensaje}
					</p>
				</div>
			{/each}
		{/if}
	</div>

	<div class="relative border-t border-brand-border p-2">
		{#if sugerencias.length > 0}
			<div
				class="absolute right-2 bottom-full left-2 z-20 max-h-56 overflow-auto rounded-sm border border-brand-border bg-brand-bg-primary shadow-xl"
			>
				{#each sugerencias as opcion, indice (opcion.usuario)}
					<button
						type="button"
						onmousedown={(event) => event.preventDefault()}
						onclick={() => elegirSugerencia(opcion)}
						class="flex w-full cursor-pointer items-center gap-2 px-2 py-1.5 text-left text-xs {indice ===
						indiceSugerencia
							? 'bg-brand-bg-hover text-brand-text-primary'
							: 'text-brand-text-secondary hover:bg-brand-bg-secondary'}"
					>
						<span class="font-mono text-brand-text-sky">@{opcion.usuario}</span>
						<span class="truncate">{opcion.etiqueta}</span>
					</button>
				{/each}
			</div>
		{/if}

		<div class="flex items-start gap-2">
			<div class="min-w-0 flex-1">
				<Input
					id="chatMensaje"
					bind:value={texto}
					oninput={handleInput}
					onkeydown={handleKeydown}
					placeholder="@usuario"
					disabled={!puedeEscribir}
					autocomplete="off"
				/>
			</div>
			<Button variant="primary" onclick={enviar} disabled={!puedeEscribir || !texto.trim()}>
				{enviando ? 'Enviando...' : 'Enviar'}
			</Button>
		</div>

		{#if error}
			<p class="mt-1 text-xs text-brand-text-error">{error}</p>
		{:else if exito}
			<p class="mt-1 text-xs text-emerald-400">{exito}</p>
		{:else if $chatStore.error}
			<p class="mt-1 text-xs text-brand-text-error">{$chatStore.error}</p>
		{:else if !emisor}
			<p class="mt-1 text-xs text-brand-text-warning">Inicia sesión para enviar mensajes.</p>
		{/if}
	</div>
</div>

<script lang="ts">
	import { onMount, tick } from 'svelte';
	import { IconRefresh, IconSend } from '@tabler/icons-svelte';
	import { Button, Hint, Input, Scroll } from '$lib/components/core/primitives';
	import {
		construirDestinatarios,
		interpretarMensajeChat,
		parteLocalUsuario
	} from '$lib/components/ui/features/chat/menciones';
	import { chatStore } from '$lib/components/ui/features/chat/store';
	import type { ChatMensaje, OpcionMencion } from '$lib/components/ui/features/chat/types';
	import { sellerAuth } from '$lib/features/sellerAuth';
	import { sellersStore } from '$lib/features/sellers';
	import { extractErrorMessage } from '$lib/utilities/errors';

	let texto = $state('');
	let enviando = $state(false);
	let error = $state('');
	let exito = $state('');
	let refrescando = $state(false);
	let indiceSugerencia = $state(0);
	let mencionInicio = $state(-1);
	let mencionTexto = $state('');

	const emisor = $derived(($sellerAuth?.usuario ?? '').trim());

	const vendedores = $derived(
		$sellersStore.filter(
			(vendedor) =>
				vendedor.activo !== false &&
				vendedor.usuario.toLowerCase() !== emisor.toLowerCase() &&
				vendedor.usuario.toLowerCase() !== 'administrador'
		)
	);

	const destinatariosBase = $derived([
		{ usuario: 'Administrador', etiqueta: 'Administrador', caja: 'Admin' },
		...vendedores.map((vendedor) => ({
			usuario: vendedor.usuario,
			etiqueta:
				[vendedor.nombres, vendedor.apellidos].filter(Boolean).join(' ') ||
				parteLocalUsuario(vendedor.usuario),
			caja: vendedor.dominio?.trim() || null
		}))
	]);

	const destinatarios = $derived(construirDestinatarios(destinatariosBase));

	const opcionesMencion = $derived<OpcionMencion[]>([
		{ usuario: 'todos', etiqueta: 'Todos los vendedores', esTodos: true },
		...destinatarios.map((destinatario) => ({
			usuario: destinatario.usuario,
			etiqueta: destinatario.etiqueta,
			mencion: destinatario.mencion
		}))
	]);

	const sugerencias = $derived.by(() => {
		if (mencionInicio < 0) return [];

		const fragmento = mencionTexto.toLowerCase();
		return opcionesMencion
			.filter(
				(opcion) =>
					!fragmento ||
					(opcion.mencion ?? opcion.usuario).toLowerCase().includes(fragmento) ||
					opcion.usuario.toLowerCase().includes(fragmento) ||
					opcion.etiqueta.toLowerCase().includes(fragmento)
			)
			.slice(0, 6);
	});

	onMount(() => {
		void sellersStore.load();
		if (emisor) {
			chatStore.iniciar(emisor);
			void chatStore.cargar(emisor);
		}
		chatStore.iniciarLectura();
		return () => chatStore.detenerLectura();
	});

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

	function manejarInput(event: Event) {
		const input = event.currentTarget as HTMLInputElement;
		texto = input.value;
		actualizarMencion(input.value, input.selectionStart ?? input.value.length);
	}

	function elegirSugerencia(opcion: OpcionMencion) {
		if (mencionInicio < 0) return;
		const mencion = opcion.mencion ?? opcion.usuario;
		const fin = mencionInicio + 1 + mencionTexto.length;
		texto = `${texto.slice(0, mencionInicio)}@${mencion} ${texto.slice(fin)}`;
		mencionInicio = -1;
		mencionTexto = '';
		indiceSugerencia = 0;
		void tick().then(() => document.getElementById('mobile-chat-mensaje')?.focus());
	}

	async function enviar() {
		if (enviando) return;
		if (!emisor) {
			error = 'No se pudo identificar al remitente.';
			return;
		}

		const interpretado = interpretarMensajeChat(texto, destinatarios);
		if (!interpretado.ok) {
			error = interpretado.error;
			return;
		}

		enviando = true;
		error = '';
		exito = '';
		try {
			await chatStore.enviar({
				emisor,
				destino: interpretado.destino,
				mensaje: interpretado.mensaje,
				es_mencion: interpretado.esMencion
			});
			texto = '';
			mencionInicio = -1;
			mencionTexto = '';
			indiceSugerencia = 0;
			exito = 'Mensaje enviado.';
		} catch (e) {
			error = extractErrorMessage(e);
		} finally {
			enviando = false;
		}
	}

	async function refrescar() {
		if (!emisor || refrescando) return;
		refrescando = true;
		try {
			await chatStore.cargar(emisor);
		} catch (e) {
			error = extractErrorMessage(e);
		} finally {
			refrescando = false;
		}
	}

	function responder(mensaje: ChatMensaje) {
		const remitente = mensaje.emisor.trim();
		if (!remitente || remitente.toLowerCase() === 'todos') return;
		if (remitente.toLowerCase() === emisor.toLowerCase()) return;

		const destinatario = destinatarios.find(
			(candidato) => candidato.usuario.toLowerCase() === remitente.toLowerCase()
		);
		const mencion = destinatario?.mencion ?? parteLocalUsuario(remitente);
		const resto = texto.replace(/^\s*@\S+\s*/, '').trim();
		texto = resto ? `@${mencion} ${resto}` : `@${mencion} `;
		mencionInicio = -1;
		mencionTexto = '';
		error = '';
		exito = '';
	}

	function esMensajeParaMi(mensaje: ChatMensaje): boolean {
		if (!emisor) return false;
		const destinoMensaje = mensaje.destino.trim().toLowerCase();
		const yo = emisor.trim().toLowerCase();
		if (destinoMensaje === 'todos') return false;
		if (mensaje.emisor.trim().toLowerCase() === yo) return false;
		return destinoMensaje === yo;
	}

	function esMensajeParaTodos(mensaje: ChatMensaje): boolean {
		return mensaje.es_mencion === true && mensaje.destino.trim().toLowerCase() === 'todos';
	}

	function mensajeDestino(mensaje: ChatMensaje): string {
		return mensaje.destino === 'todos' ? 'Todos' : `@${mensaje.destino}`;
	}

	function fmtHora(fecha: string): string {
		const date = new Date(fecha.replace(' ', 'T'));
		if (Number.isNaN(date.getTime())) return fecha;
		return date.toLocaleTimeString('es-PE', { hour: '2-digit', minute: '2-digit' });
	}

	function manejarKeydown(event: KeyboardEvent) {
		if (event.isComposing) return;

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
</script>

<div class="flex h-full min-h-0 flex-col">
	<header class="flex shrink-0 items-center justify-between gap-2 p-3 pb-2">
		<div class="flex min-w-0 flex-col">
			<h1 class="text-base font-semibold text-brand-text-primary">Chat</h1>
			<span class="text-xs text-brand-text-secondary">Mensajes del equipo</span>
		</div>
		<Hint text="Actualizar mensajes" side="bottom" align="end">
			<Button
				variant="outline"
				size="sm"
				aria-label="Actualizar mensajes"
				onclick={refrescar}
				disabled={refrescando}
			>
				<IconRefresh size={16} class={refrescando ? 'animate-spin' : ''} />
			</Button>
		</Hint>
	</header>

	<Scroll
		orientation="vertical"
		class="min-h-0 flex-1"
		contentClass="flex flex-col gap-2 p-3 pt-0"
		ariaLabel="Mensajes del equipo"
	>
		{#if $chatStore.cargando && $chatStore.mensajes.length === 0}
			<p class="text-xs text-brand-text-secondary">Cargando mensajes...</p>
		{:else if $chatStore.mensajes.length === 0}
			<p class="text-xs text-brand-text-secondary">No hay mensajes para mostrar.</p>
		{:else}
			{#each $chatStore.mensajes as mensaje (mensaje.id)}
				{@const paraMi = esMensajeParaMi(mensaje)}
				{@const paraTodos = esMensajeParaTodos(mensaje)}
				<button
					type="button"
					onclick={() => responder(mensaje)}
					class="flex w-full flex-col border border-brand-border p-2.5 text-left {paraTodos
						? 'border-l-2 border-l-purple-400 bg-purple-500/10'
						: paraMi
							? 'border-l-2 border-l-brand-text-success bg-brand-bg-emerald/10'
							: 'bg-brand-bg-primary'}"
				>
					<div class="flex flex-wrap items-center gap-x-2 gap-y-0.5">
						<span class="text-xs font-semibold text-brand-text-primary">
							{mensaje.emisor}
						</span>
						<span class="text-xs text-brand-text-secondary">
							→ {mensajeDestino(mensaje)}
						</span>
						<span class="ml-auto text-[10px] text-brand-text-secondary">
							{fmtHora(mensaje.fecha)}
						</span>
					</div>
					<p class="text-xs wrap-break-word whitespace-pre-wrap text-brand-text-primary">
						{mensaje.mensaje}
					</p>
				</button>
			{/each}
		{/if}
	</Scroll>

	<div
		class="relative flex shrink-0 flex-col gap-2 border-t border-brand-border bg-brand-bg-primary p-3"
	>
		{#if sugerencias.length > 0}
			<div
				class="absolute right-3 bottom-full left-3 z-20 max-h-48 overflow-auto rounded-sm border border-brand-border bg-brand-bg-primary shadow-xl"
			>
				{#each sugerencias as opcion, indice (opcion.usuario)}
					<button
						type="button"
						onmousedown={(event) => event.preventDefault()}
						onclick={() => elegirSugerencia(opcion)}
						class="flex w-full items-center gap-2 px-3 py-2 text-left text-xs {indice ===
						indiceSugerencia
							? 'bg-brand-bg-hover text-brand-text-primary'
							: 'text-brand-text-secondary hover:bg-brand-bg-secondary'}"
					>
						<span class="text-brand-text-sky">@{opcion.mencion ?? opcion.usuario}</span>
						<span class="truncate">{opcion.etiqueta}</span>
					</button>
				{/each}
			</div>
		{/if}

		<div class="flex items-end gap-2">
			<div class="min-w-0 flex-1">
				<Input
					id="mobile-chat-mensaje"
					bind:value={texto}
					oninput={manejarInput}
					placeholder="Escribe un mensaje o @meciona..."
					autocomplete="off"
					onkeydown={manejarKeydown}
				/>
			</div>
			<Button
				variant="primary"
				onclick={enviar}
				disabled={enviando || !texto.trim() || !emisor}
				aria-label="Enviar mensaje"
			>
				<IconSend size={16} />
			</Button>
		</div>

		{#if error}
			<p class="text-xs text-brand-text-error">{error}</p>
		{:else if exito}
			<p class="text-xs text-brand-text-success">{exito}</p>
		{:else if $chatStore.error}
			<p class="text-xs text-brand-text-error">{$chatStore.error}</p>
		{/if}
	</div>
</div>

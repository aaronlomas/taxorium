<script lang="ts">
	import { onDestroy } from 'svelte';

	interface Props {
		value?: string;
		placeholder?: string;
		readonly?: boolean;
		disabled?: boolean;
		noEdit?: boolean;
		onenter?: () => void;
		textClass?: string;
		class?: string;
	}

	let {
		value = $bindable(''),
		placeholder = '',
		readonly = false,
		disabled = false,
		noEdit = false,
		onenter,
		textClass = 'text-brand-text-primary',
		class: className = ''
	}: Props = $props();

	let inputEl = $state<HTMLInputElement>();
	let mirrorEl = $state<HTMLSpanElement>();

	let focused = $state(false);
	let cursorX = $state(0);
	let scrollLeft = $state(0);
	let typing = $state(false);

	let typingTimer: number | undefined;
	let frame: number | undefined;

	// Posición del caret: en una selección "backward" el foco está al inicio.
	function caretIndex(input: HTMLInputElement) {
		return input.selectionDirection === 'backward'
			? (input.selectionStart ?? input.value.length)
			: (input.selectionEnd ?? input.value.length);
	}

	// Mide el ancho del texto previo al caret con un espejo que comparte la
	// tipografía de la capa visible. Así el cursor cae sobre el texto real.
	function syncCursor() {
		if (!inputEl || !mirrorEl) return;

		mirrorEl.textContent = inputEl.value.slice(0, caretIndex(inputEl));
		scrollLeft = Math.round(inputEl.scrollLeft);

		const caretX = mirrorEl.getBoundingClientRect().width - scrollLeft;
		const maxX = Math.max(0, inputEl.clientWidth - 2);
		cursorX = Math.min(Math.max(caretX, 0), maxX);
	}

	// Un solo frame por cambio evita mediciones intermedias inconsistentes.
	function scheduleSync() {
		if (frame !== undefined) return;
		frame = window.requestAnimationFrame(() => {
			frame = undefined;
			syncCursor();
		});
	}

	// Mientras se escribe se pausa el parpadeo para que el cursor sea visible.
	function markTyping() {
		typing = true;
		window.clearTimeout(typingTimer);
		typingTimer = window.setTimeout(() => {
			typing = false;
			typingTimer = undefined;
		}, 500);
	}

	function handleInput() {
		markTyping();
		scheduleSync();
	}

	function handleKeydown(event: KeyboardEvent) {
		if (event.key === 'Enter') {
			if (!readonly) {
				event.preventDefault();
				onenter?.();
			}
			return;
		}
		markTyping();
		scheduleSync();
	}

	function handleInteraction() {
		markTyping();
		scheduleSync();
	}

	function handleFocus() {
		if (noEdit) {
			inputEl?.blur();
			return;
		}
		focused = true;
		markTyping();
		scheduleSync();
	}

	function handleBlur() {
		focused = false;
		typing = false;
		window.clearTimeout(typingTimer);
		typingTimer = undefined;
	}

	// Sincroniza el cursor cuando el valor cambia desde el componente padre.
	$effect(() => {
		void value;
		if (!focused && inputEl && inputEl.scrollLeft !== 0) {
			inputEl.scrollLeft = 0;
		}
		scheduleSync();
	});

	// Al terminar de cargar las fuentes cambian las métricas: se remide el caret.
	$effect(() => {
		if (!inputEl) return;
		void document.fonts?.ready.then(scheduleSync);
	});

	onDestroy(() => {
		window.clearTimeout(typingTimer);
		if (frame !== undefined) window.cancelAnimationFrame(frame);
	});
</script>

<div
	role="presentation"
	onclick={() => !disabled && !noEdit && inputEl?.focus()}
	class="relative flex h-4.5 min-w-0 flex-1 items-center ring-brand-border select-text {noEdit
		? 'cursor-default'
		: 'focus-within:ring-2'} {disabled
		? 'cursor-not-allowed opacity-50'
		: noEdit
			? 'cursor-default'
			: 'cursor-text'} {textClass} {className}"
>
	<div class="relative flex h-full w-full items-center overflow-hidden">
		<!-- Espejo invisible para medir la posición exacta del caret en px -->
		<span
			bind:this={mirrorEl}
			aria-hidden="true"
			class="line-mirror pointer-events-none invisible absolute top-0 left-0 whitespace-pre"
		></span>

		<!-- Capa 1 (z-0): input nativo transparente (teclado, portapapeles, IME y selección) -->
		<input
			bind:this={inputEl}
			bind:value
			type="text"
			readonly={readonly || noEdit}
			{disabled}
			tabindex={noEdit ? -1 : 0}
			aria-label={placeholder || 'Comando'}
			aria-placeholder={placeholder}
			spellcheck="false"
			autocomplete="off"
			autocapitalize="off"
			oninput={handleInput}
			onkeydown={handleKeydown}
			onkeyup={handleInteraction}
			onpointerdown={handleInteraction}
			onpointerup={handleInteraction}
			onselect={scheduleSync}
			onscroll={scheduleSync}
			onfocus={handleFocus}
			onblur={handleBlur}
			class="line-input relative z-0 h-full w-full outline-none focus:ring-0 focus:outline-none"
		/>

		<!-- Capa 2 (z-10): texto visible alineado por el mismo line-height que el input -->
		<div
			aria-hidden="true"
			class="pointer-events-none absolute inset-0 z-10 flex items-center overflow-hidden"
		>
			<span
				class="line-visual relative whitespace-pre {value ? '' : 'text-neutral-600'}"
				style:left="{-scrollLeft}px"
			>
				{value || placeholder}
			</span>
		</div>

		<!-- Capa 3 (z-20): cursor virtual estilo VS Code del mismo alto que el casillero -->
		{#if focused && !disabled && !noEdit}
			<span
				aria-hidden="true"
				class="pointer-events-none absolute inset-y-0 z-20 w-0.5 bg-current"
				class:vscode-cursor-blink={!typing}
				style:left="{cursorX}px"
			></span>
		{/if}
	</div>
</div>

<style>
	/* El input, el texto visible y el espejo comparten tipografía y line-height
	   para que caret, selección y texto caigan exactamente en el mismo lugar. */
	.line-input[type='text'],
	.line-visual,
	.line-mirror {
		font-family: sans-serif;
		font-size: inherit;
		font-weight: inherit;
		font-style: inherit;
		font-variant: inherit;
		font-feature-settings: inherit;
		font-variation-settings: inherit;
		letter-spacing: inherit;
		word-spacing: inherit;
		line-height: 18px;
		text-transform: inherit;
		text-indent: 0;
	}

	.line-input[type='text'] {
		height: 100%;
		margin: 0;
		padding: 0 2px 0 0;
		border: 0;
		background: transparent;
		box-shadow: none;
		color: transparent;
		caret-color: transparent;
		appearance: none;
		outline: none;
	}

	.line-input[type='text']::selection {
		background: rgba(96, 165, 250, 0.32);
		color: transparent;
	}

	.line-visual {
		padding: 0 2px 0 0;
	}

	@keyframes vscode-caret-blink {
		0%,
		49% {
			opacity: 1;
		}
		50%,
		99% {
			opacity: 0;
		}
		100% {
			opacity: 1;
		}
	}

	.vscode-cursor-blink {
		animation: vscode-caret-blink 1.06s linear infinite;
	}
</style>

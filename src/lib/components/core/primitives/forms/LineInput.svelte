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
	let stageEl = $state<HTMLDivElement>();
	let visualEl = $state<HTMLSpanElement>();
	let mirrorEl = $state<HTMLSpanElement>();

	let focused = $state(false);
	let cursorX = $state(0);
	let scrollLeft = $state(0);
	let opticalOffsetY = $state(0);
	let isTyping = $state(false);

	let typingTimer: number | undefined;
	let rafId: number | undefined;

	function pulseTyping() {
		isTyping = true;
		if (typingTimer !== undefined) window.clearTimeout(typingTimer);
		typingTimer = window.setTimeout(() => {
			isTyping = false;
			typingTimer = undefined;
		}, 500);
	}

	function computeOpticalOffsetY(el: HTMLElement): number {
		const cs = window.getComputedStyle(el);
		const canvas = document.createElement('canvas');
		const ctx = canvas.getContext('2d');
		if (!ctx) return 0;

		ctx.font = `${cs.fontStyle} ${cs.fontWeight} ${cs.fontSize} ${cs.fontFamily}`;
		const metrics = ctx.measureText('H');

		if (
			typeof metrics.fontBoundingBoxAscent === 'number' &&
			typeof metrics.fontBoundingBoxDescent === 'number' &&
			typeof metrics.actualBoundingBoxAscent === 'number'
		) {
			const topHeadroom = metrics.fontBoundingBoxAscent - metrics.actualBoundingBoxAscent;
			const bottomHeadroom = metrics.fontBoundingBoxDescent;
			const shift = (bottomHeadroom - topHeadroom) / 2;
			const clamped = Math.max(-4, Math.min(4, shift));
			return Math.round(clamped);
		}

		return 0;
	}

	function measureLayout() {
		if (!inputEl || !mirrorEl || !stageEl) return;

		const liveValue = inputEl.value;
		const caretIndex =
			inputEl.selectionDirection === 'backward'
				? (inputEl.selectionStart ?? liveValue.length)
				: (inputEl.selectionEnd ?? liveValue.length);

		mirrorEl.textContent = liveValue.slice(0, caretIndex);
		const textWidth = mirrorEl.getBoundingClientRect().width;
		const currentScroll = inputEl.scrollLeft;
		scrollLeft = currentScroll;

		const rawX = textWidth - currentScroll;
		const maxX = Math.max(0, stageEl.clientWidth - 2);
		cursorX = Math.max(0, Math.min(rawX, maxX));
	}

	function scheduleSync() {
		if (rafId !== undefined) window.cancelAnimationFrame(rafId);
		rafId = window.requestAnimationFrame(() => {
			rafId = undefined;
			measureLayout();
		});
	}

	function handleInput() {
		pulseTyping();
		measureLayout();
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
		pulseTyping();
		scheduleSync();
	}

	function handlePointerOrSelection() {
		pulseTyping();
		scheduleSync();
	}

	function handleFocus() {
		if (noEdit) {
			inputEl?.blur();
			return;
		}
		focused = true;
		pulseTyping();
		scheduleSync();
	}

	function handleBlur() {
		focused = false;
		isTyping = false;
		if (typingTimer !== undefined) {
			window.clearTimeout(typingTimer);
			typingTimer = undefined;
		}
	}

	// Calcula la compensación óptica respecto a la altura real de las letras (cap-height)
	$effect(() => {
		if (!visualEl) return;
		const target = visualEl;
		opticalOffsetY = computeOpticalOffsetY(target);

		let cancelled = false;
		void document.fonts?.ready.then(() => {
			if (!cancelled) {
				opticalOffsetY = computeOpticalOffsetY(target);
				measureLayout();
			}
		});

		return () => {
			cancelled = true;
		};
	});

	// Si `value` cambia desde el componente padre, sincroniza scroll y cursor
	$effect(() => {
		void value;
		if (!focused && inputEl && inputEl.scrollLeft !== 0) {
			inputEl.scrollLeft = 0;
		}
		scheduleSync();
	});

	onDestroy(() => {
		if (typingTimer !== undefined) window.clearTimeout(typingTimer);
		if (rafId !== undefined) window.cancelAnimationFrame(rafId);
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
	<div bind:this={stageEl} class="relative flex h-full w-full items-center overflow-hidden">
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
			onkeyup={handlePointerOrSelection}
			onpointerdown={handlePointerOrSelection}
			onpointerup={handlePointerOrSelection}
			onselect={measureLayout}
			onscroll={measureLayout}
			onfocus={handleFocus}
			onblur={handleBlur}
			style="font: inherit; letter-spacing: inherit; line-height: 18px; color: transparent; background: transparent; border: 0; margin: 0; box-shadow: none;"
			class="line-input relative z-0 m-0 h-full w-full appearance-none border-0 bg-transparent p-0 pr-0.5 text-transparent caret-transparent shadow-none outline-none focus:ring-0 focus:outline-none"
		/>

		<!-- Capa 2 (z-10): texto visible centrado ópticamente sobre la selección -->
		<div
			aria-hidden="true"
			class="pointer-events-none absolute inset-0 z-10 flex items-center overflow-hidden"
		>
			<span
				bind:this={visualEl}
				class="line-visual relative whitespace-pre {value ? '' : 'text-neutral-600'}"
				style:left="{-Math.round(scrollLeft)}px"
				style:top="{opticalOffsetY}px"
			>
				{value || placeholder}
			</span>
		</div>

		<!-- Capa 3 (z-20): cursor virtual estilo VS Code del mismo alto que el casillero -->
		{#if focused && !disabled && !noEdit}
			<span
				aria-hidden="true"
				class="pointer-events-none absolute inset-y-0 z-20 w-0.5 bg-current"
				class:vscode-cursor-blink={!isTyping}
				style:left="{cursorX}px"
			></span>
		{/if}
	</div>
</div>

<style>
	.line-input[type='text'],
	.line-visual,
	.line-mirror {
		font-family: inherit;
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

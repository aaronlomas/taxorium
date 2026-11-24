<script lang="ts">
	/**
	 * @component Scroll
	 * @description Contenedor con scroll personalizado: scrollbar nativo oculto,
	 * barra visual pura controlada por estado Svelte. Compacta (4px), tipo escritorio.
	 */
	import type { Snippet } from 'svelte';

	interface Props {
		children?: Snippet;
		/** Clases del contenedor externo (layout: flex-1, padding, etc.). */
		class?: string;
		/** Clases del área desplazable interior (por ejemplo, padding del scroll). */
		viewportClass?: string;
		/** Clases del contenido renderizado dentro del área desplazable. */
		contentClass?: string;
		orientation?: 'vertical' | 'horizontal' | 'both';
		maxHeight?: string;
		maxWidth?: string;
		sm?: boolean;
		/** Etiqueta accesible de la región desplazable. */
		ariaLabel?: string;
		onscroll?: (e: Event) => void;
	}

	let {
		children,
		class: className = '',
		viewportClass = '',
		contentClass = '',
		orientation = 'vertical',
		maxHeight,
		maxWidth,
		sm = false,
		ariaLabel = 'Área desplazable',
		onscroll
	}: Props = $props();

	// ── Referencias DOM ───────────────────────────────────────────────────────
	let scrollEl = $state<HTMLDivElement | null>(null);
	let contentEl = $state<HTMLDivElement | null>(null);
	// ID estable entre servidor y cliente (y disponible en webviews antiguas).
	const scrollId = $props.id();

	// ── Estado medido ─────────────────────────────────────────────────────────
	let scrollLeft = $state(0);
	let scrollTop = $state(0);
	let clientW = $state(0);
	let clientH = $state(0);
	let scrollW = $state(0);
	let scrollH = $state(0);

	// ── Visibilidad de scrollbars ─────────────────────────────────────────────
	const showH = $derived(
		(orientation === 'horizontal' || orientation === 'both') && scrollW > clientW
	);
	const showV = $derived(
		(orientation === 'vertical' || orientation === 'both') && scrollH > clientH
	);

	// ── Dimensiones del thumb (nunca mayor que el área visible) ───────────────
	const MIN_THUMB = 24;

	const thumbW = $derived(
		scrollW > 0 ? Math.min(clientW, Math.max(MIN_THUMB, (clientW / scrollW) * clientW)) : 0
	);
	const thumbX = $derived(
		scrollW > clientW && clientW > thumbW
			? (scrollLeft / (scrollW - clientW)) * (clientW - thumbW)
			: 0
	);

	const thumbH = $derived(
		scrollH > 0 ? Math.min(clientH, Math.max(MIN_THUMB, (clientH / scrollH) * clientH)) : 0
	);
	const thumbY = $derived(
		scrollH > clientH && clientH > thumbH
			? (scrollTop / (scrollH - clientH)) * (clientH - thumbH)
			: 0
	);

	// ── Estado de arrastre ────────────────────────────────────────────────────
	let draggingH = $state(false);
	let draggingV = $state(false);
	let hovered = $state(false);
	let dragStartX = $state(0);
	let dragStartScrollLeft = $state(0);
	let dragStartY = $state(0);
	let dragStartScrollTop = $state(0);

	// ── Medición ──────────────────────────────────────────────────────────────
	function measure() {
		if (!scrollEl) return;
		clientW = scrollEl.clientWidth;
		clientH = scrollEl.clientHeight;
		scrollW = scrollEl.scrollWidth;
		scrollH = scrollEl.scrollHeight;
		scrollLeft = scrollEl.scrollLeft;
		scrollTop = scrollEl.scrollTop;
	}

	function onScroll(e: Event) {
		if (!scrollEl) return;
		scrollLeft = scrollEl.scrollLeft;
		scrollTop = scrollEl.scrollTop;
		scrollW = scrollEl.scrollWidth;
		scrollH = scrollEl.scrollHeight;
		onscroll?.(e);
	}

	function onWheel(e: WheelEvent) {
		if (orientation === 'horizontal' && scrollEl && showH) {
			if (Math.abs(e.deltaY) > Math.abs(e.deltaX)) {
				scrollEl.scrollLeft += e.deltaY;
				e.preventDefault();
			}
		}
	}

	$effect(() => {
		if (!scrollEl) return;
		measure();
		const ro = new ResizeObserver(measure);
		ro.observe(scrollEl);
		if (contentEl) ro.observe(contentEl);

		// Los cambios de contenido que no alteran el tamaño de la caja (nuevos
		// nodos, texto, etc.) también pueden modificar scrollWidth/scrollHeight.
		const mo = new MutationObserver(measure);
		if (contentEl) mo.observe(contentEl, { childList: true, subtree: true, characterData: true });

		return () => {
			ro.disconnect();
			mo.disconnect();
		};
	});

	// ── Arrastre del thumb (mouse, lápiz y táctil mediante Pointer Events) ─────
	function startDragH(e: PointerEvent) {
		e.preventDefault();
		draggingH = true;
		dragStartX = e.clientX;
		dragStartScrollLeft = scrollEl?.scrollLeft ?? 0;
		(e.currentTarget as HTMLElement).setPointerCapture?.(e.pointerId);
	}

	function startDragV(e: PointerEvent) {
		e.preventDefault();
		draggingV = true;
		dragStartY = e.clientY;
		dragStartScrollTop = scrollEl?.scrollTop ?? 0;
		(e.currentTarget as HTMLElement).setPointerCapture?.(e.pointerId);
	}

	$effect(() => {
		if (!draggingH && !draggingV) return;

		function onMove(e: PointerEvent) {
			if (!scrollEl) return;
			if (draggingH && thumbW < clientW) {
				const dx = e.clientX - dragStartX;
				const ratio = (scrollW - clientW) / (clientW - thumbW);
				scrollEl.scrollLeft = Math.min(
					scrollW - clientW,
					Math.max(0, dragStartScrollLeft + dx * ratio)
				);
			}
			if (draggingV && thumbH < clientH) {
				const dy = e.clientY - dragStartY;
				const ratio = (scrollH - clientH) / (clientH - thumbH);
				scrollEl.scrollTop = Math.min(
					scrollH - clientH,
					Math.max(0, dragStartScrollTop + dy * ratio)
				);
			}
		}

		function onUp() {
			draggingH = false;
			draggingV = false;
		}

		window.addEventListener('pointermove', onMove);
		window.addEventListener('pointerup', onUp);
		window.addEventListener('pointercancel', onUp);
		return () => {
			window.removeEventListener('pointermove', onMove);
			window.removeEventListener('pointerup', onUp);
			window.removeEventListener('pointercancel', onUp);
		};
	});

	// ── Click en la pista (centrar posición) ──────────────────────────────────
	function clickTrackH(e: MouseEvent) {
		if (!scrollEl || e.target !== e.currentTarget) return;
		const rect = (e.currentTarget as HTMLElement).getBoundingClientRect();
		const clickPos = e.clientX - rect.left;
		const maxScroll = scrollW - clientW;
		const maxTrack = clientW - thumbW;
		if (maxTrack <= 0) return;
		const targetThumbX = clickPos - thumbW / 2;
		const ratio = Math.max(0, Math.min(1, targetThumbX / maxTrack));
		scrollEl.scrollLeft = ratio * maxScroll;
	}

	function clickTrackV(e: MouseEvent) {
		if (!scrollEl || e.target !== e.currentTarget) return;
		const rect = (e.currentTarget as HTMLElement).getBoundingClientRect();
		const clickPos = e.clientY - rect.top;
		const maxScroll = scrollH - clientH;
		const maxTrack = clientH - thumbH;
		if (maxTrack <= 0) return;
		const targetThumbY = clickPos - thumbH / 2;
		const ratio = Math.max(0, Math.min(1, targetThumbY / maxTrack));
		scrollEl.scrollTop = ratio * maxScroll;
	}

	// ── Accesibilidad por teclado ─────────────────────────────────────────────
	function onKeyDownH(e: KeyboardEvent) {
		if (!scrollEl) return;
		const step = 40;
		if (e.key === 'ArrowLeft') {
			scrollEl.scrollLeft -= step;
			e.preventDefault();
		} else if (e.key === 'ArrowRight') {
			scrollEl.scrollLeft += step;
			e.preventDefault();
		}
	}

	function onKeyDownV(e: KeyboardEvent) {
		if (!scrollEl) return;
		const step = 40;
		if (e.key === 'ArrowUp') {
			scrollEl.scrollTop -= step;
			e.preventDefault();
		} else if (e.key === 'ArrowDown') {
			scrollEl.scrollTop += step;
			e.preventDefault();
		} else if (e.key === 'PageUp') {
			scrollEl.scrollTop -= clientH;
			e.preventDefault();
		} else if (e.key === 'PageDown') {
			scrollEl.scrollTop += clientH;
			e.preventDefault();
		}
	}

	// ── Clases de overflow y recorte ─────────────────────────────────────────
	const overflowClass = $derived(
		{
			vertical: 'overflow-y-auto overflow-x-hidden',
			horizontal: 'overflow-x-auto overflow-y-hidden',
			both: 'overflow-auto'
		}[orientation]
	);

	const style = $derived(
		[maxHeight ? `max-height: ${maxHeight};` : '', maxWidth ? `max-width: ${maxWidth};` : '']
			.filter(Boolean)
			.join(' ')
	);
</script>

<div
	class="relative flex h-full min-h-0 w-full flex-col {className}"
	style={style || undefined}
	role="presentation"
	onpointerenter={() => (hovered = true)}
	onpointerleave={() => (hovered = false)}
>
	<div
		bind:this={scrollEl}
		id={scrollId}
		class="no-scrollbar h-full min-h-0 w-full min-w-0 flex-1 {overflowClass} overscroll-contain {viewportClass}"
		onscroll={onScroll}
		onwheel={onWheel}
		role="region"
		aria-label={ariaLabel}
		tabindex="-1"
	>
		<div
			bind:this={contentEl}
			class="min-w-0 {orientation === 'horizontal' ? 'w-max min-w-full' : ''} {contentClass}"
		>
			{@render children?.()}
		</div>
	</div>

	<!-- Barra horizontal personalizada -->
	{#if showH}
		<div
			class="scrollbar-track absolute right-0 bottom-0 left-0 z-25 {sm
				? 'h-1'
				: 'h-1.5'} bg-transparent transition-opacity duration-150 {showV
				? sm
					? 'right-1'
					: 'right-1.5'
				: ''} {hovered || draggingH ? 'opacity-100' : 'opacity-0'}"
			onclick={clickTrackH}
			role="presentation"
		>
			<div
				class="absolute bottom-px left-0 touch-none {sm
					? 'h-1 w-1'
					: 'h-1.5'} transition-colors duration-100 outline-none select-none {draggingH
					? 'bg-brand-bg-scroll'
					: 'bg-brand-bg-scroll focus-visible:bg-brand-bg-scroll'}"
				style="width: {Math.round(thumbW)}px; transform: translate3d({Math.round(thumbX)}px, 0, 0);"
				onpointerdown={startDragH}
				onkeydown={onKeyDownH}
				role="scrollbar"
				aria-controls={scrollId}
				aria-orientation="horizontal"
				aria-label="Desplazamiento horizontal"
				aria-valuenow={Math.round(scrollLeft)}
				aria-valuemin={0}
				aria-valuemax={Math.round(scrollW - clientW)}
				tabindex="0"
			></div>
		</div>
	{/if}

	<!-- Barra vertical personalizada -->
	{#if showV}
		<div
			class="scrollbar-track absolute top-0 right-0 bottom-0 z-25 {sm
				? 'w-1'
				: 'w-1.5'} bg-transparent transition-opacity duration-150 {hovered || draggingV
				? 'opacity-100'
				: 'opacity-0'}"
			onclick={clickTrackV}
			role="presentation"
		>
			<div
				class="absolute top-0 touch-none {sm
					? 'w-1'
					: 'w-1.5'} transition-colors duration-100 outline-none select-none {draggingV
					? 'bg-brand-bg-scroll'
					: 'bg-brand-bg-scroll focus-visible:bg-brand-bg-blue'}"
				style="height: {Math.round(thumbH)}px; transform: translate3d(0, {Math.round(
					thumbY
				)}px, 0);"
				onpointerdown={startDragV}
				onkeydown={onKeyDownV}
				role="scrollbar"
				aria-controls={scrollId}
				aria-orientation="vertical"
				aria-label="Desplazamiento vertical"
				aria-valuenow={Math.round(scrollTop)}
				aria-valuemin={0}
				aria-valuemax={Math.round(scrollH - clientH)}
				tabindex="0"
			></div>
		</div>
	{/if}
</div>

<style>
	/* Único CSS puro donde Tailwind no tiene alcance: pseudo-elementos del motor del navegador */
	.no-scrollbar {
		scrollbar-width: none !important;
		-ms-overflow-style: none !important;
	}
	.no-scrollbar::-webkit-scrollbar {
		display: none !important;
		width: 0 !important;
		height: 0 !important;
		background: transparent !important;
		-webkit-appearance: none !important;
	}
	.no-scrollbar::-webkit-scrollbar-thumb,
	.no-scrollbar::-webkit-scrollbar-track,
	.no-scrollbar::-webkit-scrollbar-corner {
		display: none !important;
		width: 0 !important;
		height: 0 !important;
		background: transparent !important;
	}

	/* En pantallas táctiles no hay hover: las barras deben permanecer visibles. */
	@media (pointer: coarse) {
		.scrollbar-track {
			opacity: 1 !important;
		}
	}
</style>

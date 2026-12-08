<script lang="ts">
	/**
	 * @component Hint
	 * @description Tooltip con los estilos de la aplicación. Reemplaza al atributo `title`
	 * nativo, cuyo render depende del tema del sistema operativo y rompe el modo oscuro.
	 * Se monta en `document.body` con posicionamiento fijo para evitar cortes por contenedores
	 * con `overflow-hidden` y adapta su ubicación ante colisiones con la ventana.
	 * Aparece al pasar el cursor y al enfocar con teclado vía :focus-visible, por lo que
	 * un click con mouse no lo deja pegado.
	 */
	import type { Snippet } from 'svelte';
	import { computeHintPosition, type HintAlign, type HintSide } from './hintPosition';

	interface Props {
		/** Texto a mostrar dentro del hint. */
		text: string;
		/**
		 * Lado preferido respecto al elemento.
		 * Con `'auto'` (por defecto) elige automáticamente el lado con mejor espacio disponible.
		 */
		side?: HintSide;
		/**
		 * Alineación preferida sobre el eje perpendicular a `side`.
		 * Con `'auto'` (por defecto) centra y se ajusta para no salir de la ventana.
		 */
		align?: HintAlign;
		/**
		 * Adapta lado y desplazamiento si el hint colisiona con los bordes de la ventana.
		 * Desactivar (`false`) para forzar estrictamente `side` y `align` manuales.
		 */
		avoidCollisions?: boolean;
		/** Contenido que envuelve el hint (botón, icono, enlace...). */
		children: Snippet;
		/** Milisegundos de espera antes de mostrar el hint. */
		delay?: number;
		containerClass?: string;
		class?: string;
	}

	let {
		text,
		side = 'auto',
		align = 'auto',
		avoidCollisions = true,
		children,
		delay = 0,
		containerClass = '',
		class: className = ''
	}: Props = $props();

	let triggerEl = $state<HTMLSpanElement | null>(null);
	let tooltipEl = $state<HTMLSpanElement | null>(null);
	let open = $state(false);
	let positioned = $state(false);
	let coords = $state<{ x: number; y: number }>({ x: 0, y: 0 });

	let hoverActive = false;
	let focusActive = false;
	let delayTimer: ReturnType<typeof setTimeout> | null = null;

	function clearDelayTimer() {
		if (delayTimer !== null) {
			clearTimeout(delayTimer);
			delayTimer = null;
		}
	}

	function syncVisibility() {
		const wantsOpen = (hoverActive || focusActive) && text.trim().length > 0;
		clearDelayTimer();

		if (!wantsOpen) {
			open = false;
			positioned = false;
			return;
		}

		if (open) return;

		if (delay <= 0) {
			positioned = false;
			open = true;
			return;
		}

		delayTimer = setTimeout(() => {
			delayTimer = null;
			if (hoverActive || focusActive) {
				positioned = false;
				open = true;
			}
		}, delay);
	}

	function handlePointerEnter() {
		hoverActive = true;
		syncVisibility();
	}

	function handlePointerLeave() {
		hoverActive = false;
		syncVisibility();
	}

	function handlePointerDown() {
		hoverActive = false;
		focusActive = false;
		syncVisibility();
	}

	function handleFocusIn(event: FocusEvent) {
		const target = event.target;
		if (target instanceof Element) {
			try {
				focusActive = target.matches(':focus-visible');
			} catch {
				focusActive = false;
			}
		} else {
			focusActive = false;
		}
		syncVisibility();
	}

	function handleFocusOut() {
		focusActive = false;
		syncVisibility();
	}

	function recalculatePosition() {
		if (!triggerEl || !tooltipEl || typeof window === 'undefined') return;

		const triggerRect = triggerEl.getBoundingClientRect();
		const viewport = { width: window.innerWidth, height: window.innerHeight };

		// Si el elemento disparador dejó de ser visible o salió del viewport, cerramos el hint.
		if (
			(triggerRect.width === 0 && triggerRect.height === 0) ||
			triggerRect.bottom < 0 ||
			triggerRect.top > viewport.height ||
			triggerRect.right < 0 ||
			triggerRect.left > viewport.width
		) {
			open = false;
			positioned = false;
			return;
		}

		const tooltipRect = tooltipEl.getBoundingClientRect();
		const next = computeHintPosition({
			trigger: triggerRect,
			tooltip: { width: tooltipRect.width, height: tooltipRect.height },
			viewport,
			side,
			align,
			avoidCollisions
		});

		coords = { x: next.x, y: next.y };
		positioned = true;
	}

	function attachTrigger(node: HTMLSpanElement) {
		triggerEl = node;
		node.addEventListener('pointerenter', handlePointerEnter);
		node.addEventListener('pointerleave', handlePointerLeave);
		node.addEventListener('pointerdown', handlePointerDown);
		node.addEventListener('focusin', handleFocusIn);
		node.addEventListener('focusout', handleFocusOut);

		return () => {
			node.removeEventListener('pointerenter', handlePointerEnter);
			node.removeEventListener('pointerleave', handlePointerLeave);
			node.removeEventListener('pointerdown', handlePointerDown);
			node.removeEventListener('focusin', handleFocusIn);
			node.removeEventListener('focusout', handleFocusOut);
			if (triggerEl === node) triggerEl = null;
		};
	}

	function portalToBody(node: HTMLElement) {
		if (typeof document === 'undefined') return;
		document.body.appendChild(node);
		return () => {
			node.remove();
		};
	}

	$effect(() => {
		if (!open || !tooltipEl || !triggerEl) return;

		// Dependencias reactivas para recalcular si cambian en vivo mientras está abierto.
		void text;
		void side;
		void align;
		void avoidCollisions;

		recalculatePosition();

		const onViewportChange = () => recalculatePosition();
		const onKeyDown = (event: KeyboardEvent) => {
			if (event.key === 'Escape') {
				hoverActive = false;
				focusActive = false;
				clearDelayTimer();
				open = false;
				positioned = false;
			}
		};

		window.addEventListener('scroll', onViewportChange, { capture: true, passive: true });
		window.addEventListener('resize', onViewportChange, { passive: true });
		window.addEventListener('keydown', onKeyDown);

		return () => {
			window.removeEventListener('scroll', onViewportChange, true);
			window.removeEventListener('resize', onViewportChange);
			window.removeEventListener('keydown', onKeyDown);
		};
	});

	$effect(() => {
		return () => {
			clearDelayTimer();
		};
	});
</script>

<!-- ELEMENTO QUE DISPARA EL HINT -->
<span {@attach attachTrigger} class="group relative inline-flex {containerClass}">
	{@render children()}
</span>

{#if open && text.trim()}
	<span
		bind:this={tooltipEl}
		{@attach portalToBody}
		role="tooltip"
		style="left: {coords.x}px; top: {coords.y}px;"
		class="pointer-events-none fixed z-9999 w-max max-w-60 rounded-sm border
			border-brand-border bg-brand-bg-primary px-2 py-1 text-xs whitespace-pre-line text-brand-text-secondary italic
			shadow transition-opacity duration-100
			{positioned ? 'visible opacity-100' : 'invisible opacity-0'}
			{className}"
	>
		{text}
	</span>
{/if}

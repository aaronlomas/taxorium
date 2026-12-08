<script lang="ts">
	import type { Snippet } from 'svelte';

	type Props = {
		isOpen: boolean;
		onClose: () => void;
		/**
		 * `default` — modal centrado sobre un backdrop oscuro semitransparente.
		 * `fullscreen` — backdrop opaco con blur, para pantallas de acceso
		 *   (login/activación) que ocupan toda la ventana.
		 */
		variant?: 'default' | 'fullscreen';
		/**
		 * Permite cerrar con el ✕ del header y con la tecla Escape.
		 * Poner en false para modales obligatorios (ej. login de caja).
		 */
		closable?: boolean;
		children?: Snippet;
	} & (
		| {
				title: string;
				/** Botones o contenido de acciones para el header. */
				btn?: Snippet;
		  }
		| {
				title?: string;
				/** Botones o contenido de acciones para el header (alternativa al título). */
				btn: Snippet;
		  }
	);

	let {
		isOpen = $bindable(),
		onClose,
		title,
		btn,
		variant = 'default',
		closable = true,
		children
	}: Props = $props();

	const hasHeaderContent = $derived(Boolean(title?.trim()) || !!btn);

	// Estado para las coordenadas de arrastre
	let position = $state({ x: 0, y: 0 });
	let isDragging = $state(false);
	let startCoords = { x: 0, y: 0 };

	function handleKeydown(event: KeyboardEvent) {
		if (closable && event.key === 'Escape') {
			onClose();
		}
	}

	// Inicio del arrastre (al hacer clic/toque en la barra superior)
	function handlePointerDown(event: PointerEvent) {
		// Solo permitir arrastre con el botón principal (clic izquierdo / toque)
		if (event.button !== 0) return;

		const target = event.target;
		if (
			target instanceof HTMLElement &&
			target.closest('button, a, input, select, textarea, [role="button"]')
		) {
			return;
		}

		isDragging = true;
		startCoords = {
			x: event.clientX - position.x,
			y: event.clientY - position.y
		};

		// Capturar el puntero para mantener el rastreo aunque el ratón salga de la barra
		(event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
	}

	// Movimiento
	function handlePointerMove(event: PointerEvent) {
		if (!isDragging) return;

		position = {
			x: Math.round(event.clientX - startCoords.x),
			y: Math.round(event.clientY - startCoords.y)
		};
	}

	// Fin del arrastre
	function handlePointerUp(event: PointerEvent) {
		if (!isDragging) return;
		isDragging = false;
		(event.currentTarget as HTMLElement).releasePointerCapture(event.pointerId);
	}

	// Reiniciar la posición cuando se abre el modal
	$effect(() => {
		if (isOpen) {
			position = { x: 0, y: 0 };
		}
	});

	$effect(() => {
		if (isOpen && !hasHeaderContent) {
			console.warn('[Modal] Se requiere al menos `title` o `btn`.');
		}
	});
</script>

<svelte:window onkeydown={handleKeydown} />

{#if isOpen}
	<!-- Backdrop -->
	<div
		class="modal fixed inset-0 z-50 flex items-center justify-center font-sans text-sm leading-normal transition-opacity"
		role="dialog"
		aria-modal="true"
	>
		<!-- Contenedor principal del Modal -->
		<div
			class="relative flex size-auto max-h-[90vh] flex-col rounded-md border border-brand-border bg-brand-bg-primary text-slate-100 shadow-2xl transition-shadow {variant ===
			'fullscreen'
				? 'max-w-2xl'
				: 'max-w-4xl'}"
			style="transform: translate3d({position.x}px, {position.y}px, 0);"
		>
			<!-- Barra Superior / Header para arrastrar -->
			<!-- svelte-ignore a11y_no_static_element_interactions -->
			<div
				class="flex shrink-0 cursor-grab items-center justify-between border-b border-brand-border bg-brand-bg-secondary px-2 py-1 select-none active:cursor-grabbing"
				onpointerdown={handlePointerDown}
				onpointermove={handlePointerMove}
				onpointerup={handlePointerUp}
			>
				<div class="flex min-w-0 items-center gap-2">
					{#if title?.trim()}
						<span class="text-sm font-medium text-brand-text-sky">{title}</span>
					{/if}
					{#if btn}
						{@render btn()}
					{/if}
				</div>
				{#if closable}
					<button
						type="button"
						onclick={onClose}
						onpointerdown={(e) => e.stopPropagation()}
						class="cursor-pointer rounded px-1 text-sm leading-none text-brand-text-primary hover:text-red-700"
						aria-label="Cerrar modal"
					>
						✕
					</button>
				{/if}
			</div>

			<!-- Contenido principal -->

			{@render children?.()}
		</div>
	</div>
{/if}

<style>
	.modal {
		will-change: transform;
		transform: translateZ(0);
		backface-visibility: hidden;
		-webkit-backface-visibility: hidden;
		-moz-backface-visibility: hidden;
		-o-backface-visibility: hidden;
		-ms-backface-visibility: hidden;
	}
</style>

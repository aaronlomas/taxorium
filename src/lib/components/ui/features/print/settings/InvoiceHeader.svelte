<script lang="ts">
	import type { PrintableInvoiceData, LogoPosition, LogoShape, LogoSize } from '../invoiceTypes';

	interface Props {
		data: PrintableInvoiceData;
		logoPosition?: LogoPosition;
		logoShape?: LogoShape;
		logoSize?: LogoSize;
	}

	let {
		data,
		logoPosition = $bindable('top' as LogoPosition),
		logoShape = $bindable('circle' as LogoShape),
		logoSize = $bindable('md' as LogoSize)
	}: Props = $props();

	const STORAGE_KEY = 'taxorium_ticket_logo_layout';

	const getInitialLayout = (layout: PrintableInvoiceData['empresa']['logo_layout']) => {
		if (layout?.position || layout?.shape || layout?.size) {
			return {
				position: (layout.position ?? 'top') as LogoPosition,
				shape: (layout.shape ?? 'circle') as LogoShape,
				size: (layout.size ?? 'md') as LogoSize
			};
		}
		if (typeof window !== 'undefined') {
			try {
				const saved = localStorage.getItem(STORAGE_KEY);
				if (saved) {
					const parsed = JSON.parse(saved);
					return {
						position: (parsed.position ?? 'top') as LogoPosition,
						shape: (parsed.shape ?? 'circle') as LogoShape,
						size: (parsed.size ?? 'md') as LogoSize
					};
				}
			} catch {
				// Ignorar error de acceso a localStorage
			}
		}
		return {
			position: 'top' as LogoPosition,
			shape: 'circle' as LogoShape,
			size: 'md' as LogoSize
		};
	};

	$effect(() => {
		const initial = getInitialLayout(data.empresa.logo_layout);
		logoPosition = initial.position;
		logoShape = initial.shape;
		logoSize = initial.size;
	});

	const saveLayout = (pos: LogoPosition, shp: LogoShape, sz: LogoSize) => {
		logoPosition = pos;
		logoShape = shp;
		logoSize = sz;

		const layoutData = {
			position: pos,
			shape: shp,
			size: sz
		};

		data.empresa.logo_layout = {
			...(data.empresa.logo_layout ?? {}),
			...layoutData
		};

		if (typeof window !== 'undefined') {
			try {
				localStorage.setItem(STORAGE_KEY, JSON.stringify(layoutData));
			} catch {
				// Ignorar error de persistencia
			}
		}
	};
</script>

<div
	class="mt-2 flex flex-col gap-1.5 rounded-lg border border-brand-border bg-brand-bg-primary p-2 text-[11px] text-neutral-800 shadow-2xs"
>
	<div class="flex items-center text-brand-text-primary">
		<span class="text-sm font-bold">Posición de logo</span>
	</div>

	<div class="flex flex-col gap-1.5">
		<!-- Posición (Arriba, Izquierda, Banner) -->
		<div class="grid grid-cols-3 gap-0.5 rounded border p-0.5">
			<button
				type="button"
				class="cursor-pointer rounded px-2 py-0.5 text-[10px] font-medium transition-colors {logoPosition ===
				'top'
					? 'bg-blue-600 text-white'
					: 'text-neutral-600 hover:text-white'}"
				onclick={() => saveLayout('top', logoShape, logoSize)}
			>
				Arriba
			</button>
			<button
				type="button"
				class="cursor-pointer rounded px-2 py-0.5 text-[10px] font-medium transition-colors {logoPosition ===
				'left'
					? 'bg-blue-600 text-white'
					: 'text-neutral-600 hover:text-white'}"
				onclick={() => saveLayout('left', logoShape, logoSize)}
			>
				Izquierda
			</button>
			<button
				type="button"
				class="cursor-pointer rounded px-2 py-0.5 text-[10px] font-medium transition-colors {logoPosition ===
				'banner'
					? 'bg-blue-600 text-white'
					: 'text-neutral-600 hover:text-white'}"
				onclick={() => saveLayout('banner', logoShape, logoSize)}
			>
				Banner
			</button>
		</div>

		<!-- Forma (Círculo, Cuadrado, Redondeado) -->
		{#if logoPosition !== 'banner'}
			<div class="grid grid-cols-3 gap-0.5 rounded border border-brand-border p-0.5">
				<button
					type="button"
					class="rounded cursor-pointer px-1.5 py-0.5 text-[10px] font-medium transition-colors {logoShape ===
					'circle'
						? 'bg-blue-600 text-white'
						: 'text-neutral-600 hover:text-white'}"
					onclick={() => saveLayout(logoPosition, 'circle', logoSize)}
					title="Círculo"
				>
					Círculo
				</button>
				<button
					type="button"
					class="rounded cursor-pointer px-1.5 py-0.5 text-[10px] font-medium transition-colors {logoShape ===
					'square'
						? 'bg-blue-600 text-white'
						: 'text-neutral-600 hover:text-white'}"
					onclick={() => saveLayout(logoPosition, 'square', logoSize)}
					title="Cuadrado"
				>
					Cuadrado
				</button>
				<button
					type="button"
					class="rounded cursor-pointer px-1.5 py-0.5 text-[10px] font-medium transition-colors {logoShape ===
					'rounded'
						? 'bg-blue-600 text-white'
						: 'text-neutral-600 hover:text-white'}"
					onclick={() => saveLayout(logoPosition, 'rounded', logoSize)}
					title="Bordes redondeados"
				>
					Redondo
				</button>
			</div>
		{/if}
      <h1 class='text-sm font-bold text-brand-text-primary'>Tamaño de logo</h1>
		<!-- Tamaño (P, M, G) -->
		<div class="grid grid-cols-3 gap-0.5 rounded border border-brand-border p-0.5">
			<button
				type="button"
				class="rounded cursor-pointer px-1.5 py-0.5 text-[10px] font-medium transition-colors {logoSize === 'sm'
					? 'bg-blue-600 text-white'
					: 'text-neutral-600 hover:bg-neutral-100'}"
				onclick={() => saveLayout(logoPosition, logoShape, 'sm')}
				title="Pequeño"
			>
				P
			</button>
			<button
				type="button"
				class="rounded cursor-pointer px-1.5 py-0.5 text-[10px] font-medium transition-colors {logoSize === 'md'
					? 'bg-blue-600 text-white'
					: 'text-neutral-600 hover:bg-neutral-100'}"
				onclick={() => saveLayout(logoPosition, logoShape, 'md')}
				title="Mediano"
			>
				M
			</button>
			<button
				type="button"
				class="rounded cursor-pointer px-1.5 py-0.5 text-[10px] font-medium transition-colors {logoSize === 'lg'
					? 'bg-blue-600 text-white'
					: 'text-neutral-600 hover:bg-neutral-100'}"
				onclick={() => saveLayout(logoPosition, logoShape, 'lg')}
				title="Grande"
			>
				G
			</button>
		</div>
	</div>
</div>

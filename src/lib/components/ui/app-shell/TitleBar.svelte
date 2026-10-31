<script lang="ts">
	import { IconMinus, IconArrowBadgeUp, IconX, IconArrowBadgeDown } from '@tabler/icons-svelte';
	import { getCurrentWindow } from '@tauri-apps/api/window';
	import IconoTx from '$lib/components/core/primitives/icon/IconoTx.svelte';
	import { isMaximized, refreshWindowState } from '$lib/features/window';

	const ventanaApp = getCurrentWindow();

	async function minimizar() {
		try {
			await ventanaApp.minimize();
		} catch (e) {
			console.error(e);
		}
	}

	async function alternarMaximizar() {
		try {
			await ventanaApp.toggleMaximize();
			await refreshWindowState();
		} catch (e) {
			console.error(e);
		}
	}

	async function cerrar() {
		try {
			await ventanaApp.close();
		} catch (e) {
			console.error(e);
		}
	}
</script>

<div
	class="flex h-8 shrink-0 items-center justify-between border-b border-brand-border bg-brand-bg-primary select-none"
>
	<!-- Región de arrastre: cubre toda la barra excepto los botones -->
	<div data-tauri-drag-region class="flex h-full flex-1 cursor-default items-center gap-2 px-4">
		<IconoTx size={16} class="pointer-events-none" />
	</div>

	<div class="flex h-full">
		<button
			class="flex h-full cursor-default items-center justify-center px-3.5 text-brand-text-secondary transition-colors hover:bg-brand-bg-secondary hover:text-brand-text-hover"
			onclick={minimizar}
			aria-label="Minimizar"
			type="button"
			tabindex="-1"
		>
			<IconMinus size={16} stroke={1.5} />
		</button>
		<button
			class="flex h-full cursor-default items-center justify-center px-3.5 text-brand-text-secondary transition-colors hover:bg-brand-bg-secondary hover:text-brand-text-hover"
			onclick={alternarMaximizar}
			aria-label={$isMaximized ? 'Restaurar' : 'Maximizar'}
			type="button"
			tabindex="-1"
		>
			{#if $isMaximized}
				<IconArrowBadgeDown size={20} stroke={1.5} />
			{:else}
				<IconArrowBadgeUp size={20} stroke={1.5} />
			{/if}
		</button>
		<button
			class="group flex h-full cursor-default items-center justify-center px-4 text-brand-text-secondary transition-colors hover:bg-red-500 hover:text-brand-text-hover"
			onclick={cerrar}
			aria-label="Cerrar"
			type="button"
			tabindex="-1"
		>
			<IconX
				size={16}
				stroke={1.5}
				class="text-brand-text-secondary transition-colors group-hover:text-brand-text-hover"
			/>
		</button>
	</div>
</div>

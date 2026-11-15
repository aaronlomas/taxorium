<script lang="ts">
	import { onMount } from 'svelte';
	import { createTypewriterLog } from './utilities/typewriter.ts';
	import Modal from '$lib/components/core/primitives/feedback/Modal.svelte';
	import Toast from '$lib/components/core/primitives/feedback/Toast.svelte';
	import Hint from '$lib/components/core/primitives/data/Hint.svelte';
	import {
		IconWindowMaximize,
		IconWindowMinimize,
		IconMoon,
		IconSun,
		IconBell,
		IconBellRinging,
		IconX,
		IconAlertCircle,
		IconInfoCircle,
		IconCheck,
		IconTrash
	} from '@tabler/icons-svelte';
	import { taxoLog, type LogEntry } from '$lib/features/taxoLog';
	import {
		notificationsStore,
		unreadNotificationsCount,
		type AppNotification
	} from '$lib/features/notifications';

	// Instanciamos el log animado con velocidad opcional (por defecto 25ms por carácter)
	const animatedLog = createTypewriterLog(20);

	let isOpen = $state(false);
	let listaLog: HTMLDivElement | undefined = $state();
	let isDark = $state(true);

	// Estado para el centro de notificaciones estilo VS Code
	let isNotifOpen = $state(false);
	let toastNotif = $state<AppNotification | null>(null);
	let lastNotifId = $state<string | null>(null);

	let totalEntradas = $derived($taxoLog.length);
	let unreadCount = $derived($unreadNotificationsCount);

	const levelClass: Record<LogEntry['level'], string> = {
		error: 'text-red-400',
		warn: 'text-yellow-400',
		info: 'text-green-400'
	};

	const levelLabel: Record<LogEntry['level'], string> = {
		error: 'ERR',
		warn: 'WARN',
		info: 'INFO'
	};

	const layerLabel: Record<LogEntry['layer'], string> = {
		rust_core: 'core',
		svelte_ui: 'ui',
		tauri_ipc: 'ipc'
	};

	function fmt(d: Date) {
		return d.toLocaleTimeString('es-PE', { hour12: false });
	}

	function applyTheme(mode: 'dark' | 'light') {
		if (typeof document === 'undefined') return;

		const root = document.documentElement;
		root.classList.toggle('dark', mode === 'dark');
		root.classList.toggle('light', mode === 'light');
		localStorage.setItem('taxorium-theme', mode);
		window.dispatchEvent(new CustomEvent('taxorium-theme-change', { detail: { mode } }));
		isDark = mode === 'dark';
	}

	function toggleTheme() {
		applyTheme(isDark ? 'light' : 'dark');
	}

	function toggleNotifications() {
		isNotifOpen = !isNotifOpen;
		if (isNotifOpen) {
			notificationsStore.markAllAsRead();
			toastNotif = null;
		}
	}

	onMount(() => {
		const savedTheme = localStorage.getItem('taxorium-theme');
		const prefersDark = window.matchMedia('(prefers-color-scheme: dark)').matches;
		const nextMode =
			savedTheme === 'light' || savedTheme === 'dark' ? savedTheme : prefersDark ? 'dark' : 'light';
		applyTheme(nextMode);
	});

	// Mantiene la vista del log siempre al final (mensajes más recientes)
	$effect(() => {
		if (totalEntradas >= 0 && isOpen && listaLog) {
			listaLog.scrollTop = listaLog.scrollHeight;
		}
	});

	// Monitorea la llegada de nuevas notificaciones para activar el popup toast
	$effect(() => {
		const items = $notificationsStore;
		if (items.length > 0) {
			const latest = items[0];
			if (latest.id !== lastNotifId) {
				lastNotifId = latest.id;
				if (!latest.read) {
					toastNotif = latest;
					// Auto-cierra el toast flotante tras 9 segundos si no fue interactuado
					setTimeout(() => {
						if (toastNotif?.id === latest.id) {
							toastNotif = null;
						}
					}, 9000);
				}
			}
		}
	});
</script>

<footer
	class="col-span-2 flex h-6 shrink-0 items-center gap-2 border-t border-brand-border bg-brand-bg-primary px-3 font-mono text-xs leading-none text-brand-text-primary"
>
	<span>Log:</span>
	<div class="w-full truncate">
		{#if $animatedLog.entry}
			<span class="truncate {$animatedLog.entry ? levelClass[$animatedLog.entry.level] : ''}">
				[{fmt($animatedLog.entry.timestamp)}] [{levelLabel[$animatedLog.entry.level]}] [{$animatedLog
					.entry.layer}] [{$animatedLog.entry.source}] {$animatedLog.text}
			</span>
		{:else}
			<span class="text-brand-text-secondary">Sin eventos</span>
		{/if}
	</div>
	<!-- BOTONES/CONTROLES/ACCIONES -->
	<div class="flex h-full items-center gap-x-2">
		<div class="flex items-center">
			<Hint text={isOpen ? 'Minimizar log' : 'Ver log completo'} side="top" align="center">
				<button
					type="button"
					onclick={() => (isOpen = !isOpen)}
					aria-label={isOpen ? 'Minimizar log' : 'Ver log completo'}
					class="flex cursor-pointer items-center text-brand-text-secondary hover:text-brand-text-primary"
				>
					{#if isOpen}
						<IconWindowMinimize size={18} />
					{:else}
						<IconWindowMaximize size={18} />
					{/if}
				</button>
			</Hint>
		</div>
		<div class="flex gap-x-2 border-l border-brand-border pl-2">
			<!-- Alternar Tema -->
			<Hint text={isDark ? 'Cambiar a tema claro' : 'Cambiar a tema oscuro'} side="top" align="end">
				<button
					type="button"
					onclick={toggleTheme}
					class="cursor-pointer text-brand-text-secondary hover:text-brand-text-primary"
				>
					{#if isDark}
						<IconSun size={18} />
					{:else}
						<IconMoon size={18} />
					{/if}
				</button>
			</Hint>

			<!-- Botón de Notificaciones estilo VS Code -->
			<div class="relative flex items-center">
				<Hint
					text={isNotifOpen ? 'Ocultar notificaciones' : 'Notificaciones'}
					side="top"
					align="end"
				>
					<button
						type="button"
						onclick={toggleNotifications}
						aria-label="Notificaciones"
						class="relative flex cursor-pointer items-center transition-colors {unreadCount > 0
							? 'text-blue-400 hover:text-blue-300'
							: 'text-brand-text-secondary hover:text-brand-text-primary'}"
					>
						{#if unreadCount > 0}
							<IconBellRinging size={18} class="animate-pulse text-blue-400" />
							<!-- Badge contador estilo VS Code -->
							<span
								class="absolute -top-1.5 -right-1.5 flex h-3.5 min-w-3.5 items-center justify-center rounded-full bg-blue-500 px-1 text-[9px] font-bold text-white shadow-xs"
							>
								{unreadCount > 9 ? '9+' : unreadCount}
							</span>
						{:else}
							<IconBell size={18} />
						{/if}
					</button>
				</Hint>
			</div>
		</div>
	</div>
</footer>

<!-- ============================================================ -->
<!-- POPUP EMERGENTE TOAST (reutilizable como primitiva) -->
<!-- ============================================================ -->
{#if toastNotif && !isNotifOpen}
	<Toast
		title={toastNotif.title}
		message={toastNotif.message}
		tone={toastNotif.type === 'error'
			? 'error'
			: toastNotif.type === 'warning'
				? 'warning'
				: toastNotif.type === 'success'
					? 'success'
					: 'info'}
		timestamp={toastNotif.timestamp}
		duration={9000}
		onClose={() => {
			toastNotif = null;
		}}
	/>
{/if}

<!-- ============================================================ -->
<!-- CENTRO DE NOTIFICACIONES COMPLETO (Al hacer clic en el botón) -->
<!-- ============================================================ -->
{#if isNotifOpen}
	<!-- Backdrop transparente para cerrar al pulsar fuera -->
	<!-- svelte-ignore a11y_click_events_have_key_events -->
	<!-- svelte-ignore a11y_no_static_element_interactions -->
	<div class="fixed inset-0 z-40" onclick={() => (isNotifOpen = false)}></div>

	<div
		class="fixed right-2 bottom-8 z-50 flex w-88 max-w-[92vw] flex-col overflow-hidden rounded-lg border border-brand-border bg-brand-bg-primary/98 font-sans shadow-2xl backdrop-blur-md sm:w-96"
	>
		<!-- Header del Centro de Notificaciones -->
		<div
			class="flex items-center justify-between border-b border-brand-border bg-brand-bg-primary px-3 py-1"
		>
			<div class="flex items-center gap-1.5">
				<IconBell class="size-4 text-brand-text-secondary" />
				<span class="text-xs font-bold text-brand-text-primary">Notificaciones</span>
				{#if $notificationsStore.length > 0}
					<span
						class="rounded bg-neutral-800 px-1.5 py-0.5 font-mono text-[10px] text-brand-text-secondary"
					>
						{$notificationsStore.length}
					</span>
				{/if}
			</div>
			<div class="flex items-center gap-1">
				{#if $notificationsStore.length > 0}
					<button
						type="button"
						onclick={() => notificationsStore.clear()}
						class="cursor-pointer rounded p-1 text-brand-text-secondary transition-colors hover:bg-brand-bg-secondary hover:text-brand-text-primary"
					>
						<IconTrash class="size-3.5" />
					</button>
				{/if}
				<button
					type="button"
					onclick={() => (isNotifOpen = false)}
					class="cursor-pointer rounded p-1 text-brand-text-secondary transition-colors hover:bg-brand-bg-secondary hover:text-brand-text-primary"
				>
					<IconX class="size-3.5" />
				</button>
			</div>
		</div>

		<!-- Lista de Notificaciones -->
		<div class="max-h-72 divide-y divide-brand-border/60 overflow-y-auto">
			{#if $notificationsStore.length === 0}
				<div class="p-6 text-center text-xs text-brand-text-secondary">
					<IconBell class="mx-auto mb-1 size-6 text-neutral-600 opacity-60" />
					No hay notificaciones
				</div>
			{:else}
				{#each $notificationsStore as notif (notif.id)}
					<div class="flex items-start gap-2.5 p-3 transition-colors hover:bg-neutral-800/30">
						<div class="mt-0.5 shrink-0">
							{#if notif.type === 'error'}
								<IconAlertCircle class="size-4 text-rose-400" />
							{:else if notif.type === 'warning'}
								<IconAlertCircle class="size-4 text-amber-400" />
							{:else if notif.type === 'success'}
								<IconCheck class="size-4 text-emerald-400" />
							{:else}
								<IconInfoCircle class="size-4 text-sky-400" />
							{/if}
						</div>
						<div class="min-w-0 flex-1 space-y-1">
							<div class="flex items-center justify-between gap-1">
								<span class="truncate text-[11px] font-semibold text-brand-text-primary">
									{notif.title}
								</span>
								<span class="shrink-0 font-mono text-[10px] text-brand-text-secondary">
									{fmt(notif.timestamp)}
								</span>
							</div>
							<p class="break-break text-xs leading-snug text-brand-text-secondary">
								{notif.message}
							</p>
						</div>
						<button
							type="button"
							onclick={() => notificationsStore.remove(notif.id)}
							class="cursor-pointer rounded p-0.5 text-neutral-500 transition-colors hover:text-neutral-300"
						>
							<IconX class="size-3" />
						</button>
					</div>
				{/each}
			{/if}
		</div>
	</div>
{/if}

<!-- VENTANA SECUNDARIA DEL LOG -->
<Modal bind:isOpen onClose={() => (isOpen = false)} title="Log del Sistema">
	<div
		bind:this={listaLog}
		class="h-[60vh] w-208 max-w-[80vw] overflow-auto bg-brand-bg-primary font-mono text-xs text-brand-text-primary"
	>
		{#if $taxoLog.length === 0}
			<p class="p-2 text-neutral-600">Sin eventos</p>
		{:else}
			{#each $taxoLog as entry (entry.id)}
				<div class="flex flex-wrap gap-x-2 border-b border-neutral-800/60 px-2 py-1.5">
					<span class="text-neutral-500">[{fmt(entry.timestamp)}]</span>
					<span class={levelClass[entry.level]}>[{levelLabel[entry.level]}]</span>
					<span class="text-neutral-500">[{layerLabel[entry.layer]}]</span>
					<span class="text-neutral-500">[{entry.source}]</span>
					<span class="wrap-break flex-1 whitespace-pre-wrap {levelClass[entry.level]}">
						{entry.message}
					</span>
				</div>
			{/each}
		{/if}
	</div>
</Modal>

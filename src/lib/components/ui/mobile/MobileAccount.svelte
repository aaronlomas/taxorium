<script lang="ts">
	import { onMount } from 'svelte';
	import {
		IconBuildingStore,
		IconLogout,
		IconMoon,
		IconServer,
		IconSun,
		IconUser
	} from '@tabler/icons-svelte';
	import { Badge, Button, Scroll, Switch } from '$lib/components/core/primitives';
	import { pluginsInstalados } from '$lib/core/plugins';
	import { sellerAuth } from '$lib/features/sellerAuth';
	import { etiquetaModulo, parseAccesos } from '$lib/features/sellers';
	import { configStore } from '$lib/integrations/tauri/nodeConfig';

	const accesos = $derived(parseAccesos($sellerAuth?.accesos));

	const nombreCompleto = $derived(
		[$sellerAuth?.nombres, $sellerAuth?.apellidos]
			.filter((parte) => Boolean(parte && parte.trim()))
			.join(' ')
			.trim() ||
			$sellerAuth?.usuario ||
			'Vendedor'
	);

	let esOscuro = $state(true);

	onMount(() => {
		const guardado = localStorage.getItem('taxorium-theme');
		if (guardado === 'dark' || guardado === 'light') {
			esOscuro = guardado === 'dark';
		} else {
			esOscuro =
				window.matchMedia('(prefers-color-scheme: dark)').matches ||
				document.documentElement.classList.contains('dark');
		}

		const handleThemeChange = (event: Event) => {
			const customEvent = event as CustomEvent<{ mode?: string }>;
			if (customEvent.detail?.mode === 'dark' || customEvent.detail?.mode === 'light') {
				esOscuro = customEvent.detail.mode === 'dark';
			}
		};
		window.addEventListener('taxorium-theme-change', handleThemeChange);

		return () => window.removeEventListener('taxorium-theme-change', handleThemeChange);
	});

	function aplicarTema(oscuro: boolean) {
		const mode = oscuro ? 'dark' : 'light';
		esOscuro = oscuro;
		document.documentElement.classList.toggle('dark', oscuro);
		document.documentElement.classList.toggle('light', !oscuro);
		localStorage.setItem('taxorium-theme', mode);
		window.dispatchEvent(new CustomEvent('taxorium-theme-change', { detail: { mode } }));
	}
</script>

<div class="flex h-full min-h-0 flex-col">
	<header class="shrink-0 px-3 pt-3 pb-2">
		<h1 class="text-base font-semibold text-brand-text-primary">Mi cuenta</h1>
	</header>

	<Scroll orientation="vertical" class="min-h-0 flex-1" contentClass="flex flex-col gap-3 p-4 pt-2">
		<section
			class="flex items-center gap-3 rounded-xl border border-brand-border bg-brand-bg-primary p-3"
		>
			<div
				class="flex size-10 shrink-0 items-center justify-center rounded-full bg-brand-bg-secondary text-brand-text-sky"
			>
				<IconUser size={20} />
			</div>
			<div class="flex min-w-0 flex-1 flex-col">
				<span class="truncate text-sm font-semibold text-brand-text-primary">
					{nombreCompleto}
				</span>
				<span class="truncate text-xs text-brand-text-secondary">
					{$sellerAuth?.usuario ?? 'Sin usuario'}
				</span>
			</div>
		</section>

		<section
			class="flex flex-col gap-2 rounded-xl border border-brand-border bg-brand-bg-primary p-3"
		>
			<h2 class="text-xs font-semibold tracking-wider text-brand-text-secondary uppercase">
				Estación de trabajo
			</h2>

			<div class="flex items-center justify-between gap-2 text-sm">
				<span class="flex items-center gap-2 text-brand-text-secondary">
					<IconBuildingStore size={16} />
					Caja asignada
				</span>
				<span class="text-right text-brand-text-primary">
					{$sellerAuth?.dominio || 'Sin asignar'}
				</span>
			</div>

			<div class="flex items-center justify-between gap-2 text-sm">
				<span class="flex items-center gap-2 text-brand-text-secondary">
					<IconServer size={16} />
					Servidor
				</span>
				<span class="font-mono text-xs text-brand-text-primary">
					{$configStore.server_ip || 'No configurado'}
				</span>
			</div>
		</section>

		<section
			class="flex flex-col gap-2 rounded-xl border border-brand-border bg-brand-bg-primary p-3"
		>
			<h2 class="text-xs font-semibold tracking-wider text-brand-text-secondary uppercase">
				Accesos
			</h2>

			{#if accesos.length === 0}
				<p class="text-sm text-brand-text-secondary">
					Sin restricciones: acceso a todos los módulos.
				</p>
			{:else}
				<div class="flex flex-wrap gap-1.5">
					{#each accesos as acceso (acceso)}
						<Badge variant="basic">{etiquetaModulo(acceso, $pluginsInstalados)}</Badge>
					{/each}
				</div>
			{/if}
		</section>

		<section
			class="flex flex-col gap-2 rounded-xl border border-brand-border bg-brand-bg-primary p-3"
		>
			<h2 class="text-xs font-semibold tracking-wider text-brand-text-secondary uppercase">
				Apariencia
			</h2>

			<div class="flex items-center justify-between gap-3">
				<span class="flex items-center gap-2 text-sm text-brand-text-secondary">
					{#if esOscuro}
						<IconMoon size={16} />
					{:else}
						<IconSun size={16} />
					{/if}
					{esOscuro ? 'Tema oscuro' : 'Tema claro'}
				</span>
				<Switch
					bind:checked={esOscuro}
					label={esOscuro ? 'Tema oscuro' : 'Tema claro'}
					description="Cambia la apariencia de la interfaz"
					onChange={(checked) => aplicarTema(checked)}
				/>
			</div>
		</section>

		<Button variant="danger" class="w-full" onclick={() => sellerAuth.logout()}>
			<IconLogout size={16} />
			Cerrar sesión
		</Button>
	</Scroll>
</div>

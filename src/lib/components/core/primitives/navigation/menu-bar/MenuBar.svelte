<script module lang="ts">
	export type MenuBarItem =
		| {
				type?: 'item';
				label: string;
				shortcut?: string;
				disabled?: boolean;
				onclick?: () => void;
				checked?: boolean;
				items?: MenuBarItem[];
		  }
		| { type: 'divider' }
		| { type: 'label'; label: string };

	export interface MenuBarEntry {
		label: string;
		disabled?: boolean;
		items: MenuBarItem[];
	}
</script>

<script lang="ts">
	/**
	 * @component MenuBar
	 * @description Barra horizontal de menús para una titlebar. Reproduce el
	 * comportamiento de VS Code: abre con click o flechas y permite cambiar de
	 * menú pasando el cursor cuando otro menú ya está abierto.
	 */
	import { tick } from 'svelte';
	import type { HTMLAttributes } from 'svelte/elements';
  import {IconChevronRight} from '@tabler/icons-svelte'
	interface Props extends HTMLAttributes<HTMLDivElement> {
		entries: MenuBarEntry[];
	}

	let { entries, class: className = '', ...rest }: Props = $props();

	let root = $state<HTMLDivElement>();
	let openIndex = $state<number | null>(null);
	let openSubmenuIndex = $state<number | null>(null);

	const menuItemSelector =
		'[role="menuitem"]:not([aria-disabled="true"]), [role="menuitemcheckbox"]:not([aria-disabled="true"]), [role="menuitemradio"]:not([aria-disabled="true"])';

	function isActionItem(item: MenuBarItem): item is Extract<MenuBarItem, { type?: 'item' }> {
		return item.type !== 'divider' && item.type !== 'label';
	}

	function hasSubmenu(item: MenuBarItem): item is Extract<MenuBarItem, { type?: 'item' }> & {
		items: MenuBarItem[];
	} {
		return isActionItem(item) && Array.isArray(item.items) && item.items.length > 0;
	}

	function isOpenable(index: number) {
		return index >= 0 && index < entries.length && !entries[index]?.disabled;
	}

	$effect(() => {
		if (openIndex === null) return;
		if (!isOpenable(openIndex)) openIndex = null;
	});

	$effect(() => {
		openIndex;
		openSubmenuIndex = null;
	});

	function getTrigger(index: number) {
		return root?.querySelector<HTMLButtonElement>(`[data-trigger-index="${index}"]`) ?? null;
	}

	function close(restoreFocus = false) {
		const previousIndex = openIndex;
		openIndex = null;
		openSubmenuIndex = null;
		if (restoreFocus && previousIndex !== null) {
			getTrigger(previousIndex)?.focus();
		}
	}

	function toggle(index: number) {
		if (!isOpenable(index)) return;
		openIndex = openIndex === index ? null : index;
	}

	function getOwnMenuItems(menu: HTMLElement) {
		return Array.from(menu.querySelectorAll<HTMLElement>(menuItemSelector)).filter(
			(item) => item.closest('[role="menu"]') === menu
		);
	}

	async function focusFirstItemInMenu(menu: HTMLElement | null) {
		if (!menu) return;
		const firstItem = getOwnMenuItems(menu)[0];
		if (firstItem) {
			firstItem.focus();
		} else {
			menu.focus();
		}
	}

	async function openAndFocusMenu(index: number) {
		if (!isOpenable(index)) return;
		openIndex = index;
		openSubmenuIndex = null;
		await tick();
		const menu = root?.querySelector<HTMLElement>(`[data-menu-index="${index}"]`);
		await focusFirstItemInMenu(menu ?? null);
	}

	function handleWindowClick(event: MouseEvent) {
		if (openIndex === null) return;
		const target = event.target;
		if (!(target instanceof Node) || !root?.contains(target)) close();
	}

	function handleWindowKeydown(event: KeyboardEvent) {
		if (event.key === 'Escape' && openIndex !== null) {
			event.preventDefault();
			close(true);
		}
	}

	function findNextEnabledIndex(from: number, direction: 1 | -1) {
		if (!entries.length) return null;
		let next = from;
		for (let offset = 0; offset < entries.length; offset++) {
			next = (next + direction + entries.length) % entries.length;
			if (!entries[next]?.disabled) return next;
		}
		return null;
	}

	function handleTriggerKeydown(event: KeyboardEvent, index: number) {
		if (event.key === 'ArrowDown' || event.key === 'Enter' || event.key === ' ') {
			event.preventDefault();
			void openAndFocusMenu(index);
			return;
		}

		if (event.key === 'Home') {
			event.preventDefault();
			const first = findNextEnabledIndex(-1, 1);
			if (first !== null) {
				getTrigger(first)?.focus();
				if (openIndex !== null) void openAndFocusMenu(first);
			}
			return;
		}

		if (event.key === 'End') {
			event.preventDefault();
			const last = findNextEnabledIndex(0, -1);
			if (last !== null) {
				getTrigger(last)?.focus();
				if (openIndex !== null) void openAndFocusMenu(last);
			}
			return;
		}

		if (event.key === 'ArrowLeft' || event.key === 'ArrowRight') {
			event.preventDefault();
			const direction = event.key === 'ArrowRight' ? 1 : -1;
			const next = findNextEnabledIndex(index, direction);
			if (next === null) return;
			getTrigger(next)?.focus();
			if (openIndex !== null) void openAndFocusMenu(next);
		}
	}

	function handleMenuKeydown(event: KeyboardEvent, index: number) {
		if (event.key === 'Tab') {
			close();
			return;
		}

		const menu = event.currentTarget as HTMLElement;
		const items = getOwnMenuItems(menu);
		const current = document.activeElement instanceof HTMLElement ? document.activeElement : null;
		const currentIndex = current ? items.indexOf(current) : -1;

		if (event.key === 'Home') {
			event.preventDefault();
			items[0]?.focus();
			return;
		}

		if (event.key === 'End') {
			event.preventDefault();
			items[items.length - 1]?.focus();
			return;
		}

		if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
			event.preventDefault();
			if (!items.length) return;
			const direction = event.key === 'ArrowDown' ? 1 : -1;
			const next =
				currentIndex === -1
					? direction === 1
						? 0
						: items.length - 1
					: (currentIndex + direction + items.length) % items.length;
			items[next]?.focus();
			return;
		}

		if (event.key === 'ArrowRight') {
			event.preventDefault();
			const submenuTrigger =
				current instanceof HTMLElement
					? current.closest<HTMLElement>('[data-submenu-trigger-index]')
					: null;
			if (submenuTrigger && menu.contains(submenuTrigger)) {
				const parts = submenuTrigger.dataset.submenuTriggerIndex?.split('-') ?? [];
				const itemIndex = Number(parts[1]);
				const item = entries[index]?.items[itemIndex];
				if (Number.isInteger(itemIndex) && item && hasSubmenu(item) && !item.disabled) {
					void openSubmenu(itemIndex, true);
					return;
				}
			}
			const next = findNextEnabledIndex(index, 1);
			if (next === null) return;
			getTrigger(next)?.focus();
			void openAndFocusMenu(next);
			return;
		}

		if (event.key === 'ArrowLeft') {
			event.preventDefault();
			const next = findNextEnabledIndex(index, -1);
			if (next === null) return;
			getTrigger(next)?.focus();
			void openAndFocusMenu(next);
		}
	}

	function runItem(item: Extract<MenuBarItem, { type?: 'item' }>) {
		if (item.disabled) return;
		try {
			item.onclick?.();
		} finally {
			if (item.checked === undefined) close();
		}
	}

	async function openSubmenu(itemIndex: number, focusFirst = false) {
		openSubmenuIndex = itemIndex;
		if (!focusFirst) return;
		await tick();
		const submenu = root?.querySelector<HTMLElement>(
			`[data-submenu-index="${openIndex}-${itemIndex}"]`
		);
		await focusFirstItemInMenu(submenu ?? null);
	}

	function closeSubmenu() {
		openSubmenuIndex = null;
	}

	function handleSubmenuTriggerKeydown(event: KeyboardEvent, itemIndex: number) {
		const item = openIndex === null ? null : entries[openIndex]?.items[itemIndex];
		if (!item || !hasSubmenu(item) || item.disabled) return;

		if (event.key === 'ArrowRight' || event.key === 'Enter' || event.key === ' ') {
			event.preventDefault();
			void openSubmenu(itemIndex, true);
		}

		if (event.key === 'ArrowLeft' && openSubmenuIndex === itemIndex) {
			event.preventDefault();
			closeSubmenu();
		}
	}

	function handleSubmenuKeydown(event: KeyboardEvent, itemIndex: number) {
		if (event.key === 'Tab') {
			close();
			return;
		}

		if (event.key === 'Escape') {
			event.preventDefault();
			closeSubmenu();
			const parentTrigger = root?.querySelector<HTMLElement>(
				`[data-submenu-trigger-index="${openIndex}-${itemIndex}"]`
			);
			parentTrigger?.focus();
			return;
		}

		if (event.key === 'ArrowLeft') {
			event.preventDefault();
			closeSubmenu();
			const parentTrigger = root?.querySelector<HTMLElement>(
				`[data-submenu-trigger-index="${openIndex}-${itemIndex}"]`
			);
			parentTrigger?.focus();
			return;
		}

		const menu = event.currentTarget as HTMLElement;
		const items = getOwnMenuItems(menu);
		const current = document.activeElement instanceof HTMLElement ? document.activeElement : null;
		const currentIndex = current ? items.indexOf(current) : -1;

		if (event.key === 'Home') {
			event.preventDefault();
			items[0]?.focus();
			return;
		}

		if (event.key === 'End') {
			event.preventDefault();
			items[items.length - 1]?.focus();
			return;
		}

		if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
			event.preventDefault();
			if (!items.length) return;
			const direction = event.key === 'ArrowDown' ? 1 : -1;
			const next =
				currentIndex === -1
					? direction === 1
						? 0
						: items.length - 1
					: (currentIndex + direction + items.length) % items.length;
			items[next]?.focus();
		}
	}

	function handleTriggerMouseEnter(index: number) {
		if (openIndex === null || openIndex === index || !isOpenable(index)) return;
		const focusInside = root?.contains(document.activeElement) ?? false;
		openIndex = index;
		if (focusInside) {
			getTrigger(index)?.focus();
		}
	}

	function getTriggerKey(entry: MenuBarEntry, index: number) {
		return `${entry.label}-${index}`;
	}

	function getItemKey(item: MenuBarItem, index: number) {
		if (item.type === 'divider') return `divider-${index}`;
		if (item.type === 'label') return `label-${item.label}-${index}`;
		return `item-${item.label}-${index}`;
	}
</script>

<svelte:window onclick={handleWindowClick} onkeydown={handleWindowKeydown} />

<div
	bind:this={root}
	role="menubar"
	class="relative flex h-full items-center {className}"
	{...rest}
>
	{#each entries as entry, index (getTriggerKey(entry, index))}
		<div class="relative flex h-full items-center text-brand-text-primary">
			<button
				type="button"
				role="menuitem"
				data-trigger-index={index}
				aria-haspopup="menu"
				aria-expanded={openIndex === index}
				aria-controls={`menubar-menu-${index}`}
				aria-disabled={entry.disabled ? 'true' : undefined}
				disabled={entry.disabled}
				class="h-full rounded px-1.5 text-xs transition-colors outline-none hover:bg-brand-bg-hover hover:text-brand-text-hover focus-visible:bg-brand-bg-hover focus-visible:text-brand-text-hover {openIndex ===
				index
					? 'bg-brand-bg-hover text-brand-text-hover'
					: ''}"
				onclick={() => toggle(index)}
				onkeydown={(event) => handleTriggerKeydown(event, index)}
				onmouseenter={() => handleTriggerMouseEnter(index)}
			>
				{entry.label}
			</button>

			{#if openIndex === index}
				<div
					id={`menubar-menu-${index}`}
					role="menu"
					tabindex="-1"
					data-menu-index={index}
					aria-label={entry.label}
					class="menu-bar-popup absolute top-full left-0 z-20 w-max px-1 border border-brand-border bg-brand-bg-primary py-1 text-xs text-brand-text-primary shadow-xl"
					onkeydown={(event) => handleMenuKeydown(event, index)}
				>
					{#each entry.items as item, itemIndex (getItemKey(item, itemIndex))}
						{#if item.type === 'divider'}
							<div role="separator" class="my-1 h-px bg-brand-border"></div>
						{:else if item.type === 'label'}
							<div
								class="px-3 py-1 text-[10px] font-semibold tracking-wide uppercase"
							>
								{item.label}
							</div>
						{:else if hasSubmenu(item)}
							<div
								class="relative"
								role="none"
								onmouseenter={() => {
									if (!item.disabled) openSubmenuIndex = itemIndex;
								}}
								onmouseleave={(event) => {
									const related = event.relatedTarget;
									if (
										openSubmenuIndex === itemIndex &&
										!(related instanceof Node && event.currentTarget.contains(related))
									) {
										openSubmenuIndex = null;
									}
								}}
							>
								<button
									type="button"
									role={item.checked !== undefined ? 'menuitemcheckbox' : 'menuitem'}
									aria-checked={item.checked !== undefined ? item.checked : undefined}
									data-submenu-trigger-index={`${index}-${itemIndex}`}
									aria-haspopup="menu"
									aria-expanded={openSubmenuIndex === itemIndex}
									aria-disabled={item.disabled ? 'true' : undefined}
									disabled={item.disabled}
									class="flex h-7 w-full cursor-pointer items-center justify-between gap-8 px-3 text-left transition-colors outline-none hover:bg-brand-bg-hover hover:text-brand-text-hover focus:bg-brand-bg-hover focus:text-brand-text-hover disabled:cursor-default disabled:text-brand-text-secondary disabled:opacity-50"
									onclick={() => {
										if (item.disabled) return;
										if (item.checked !== undefined) {
											item.onclick?.();
											return;
										}
										if (openSubmenuIndex === itemIndex) {
											openSubmenuIndex = null;
										} else {
											void openSubmenu(itemIndex, true);
										}
									}}
									onkeydown={(event) => handleSubmenuTriggerKeydown(event, itemIndex)}
								>
									<span class="flex items-center rounded gap-2">
										{#if item.checked}
											<span aria-hidden="true" class="w-3 text-brand-text-hover">✓</span>
										{:else}
											<span aria-hidden="true" class="w-3"></span>
										{/if}
										<span>{item.label}</span>
									</span>
									<div>
                    <IconChevronRight size={14}/>
                  </div>
								</button>

								{#if openSubmenuIndex === itemIndex}
									<div aria-hidden="true" class="absolute left-full top-0 h-full w-full"></div>
									<div
										role="menu"
										tabindex="-1"
										data-submenu-index={`${index}-${itemIndex}`}
										aria-label={item.label}
										class="menu-bar-popup absolute top-0 left-full z-20 ml-1 w-max px-1 border border-brand-border bg-brand-bg-primary py-1 text-xs text-brand-text-primary shadow-xl"
										onkeydown={(event) => handleSubmenuKeydown(event, itemIndex)}
									>
										{#each item.items as subItem, subItemIndex (getItemKey(subItem, subItemIndex))}
											{#if subItem.type === 'divider'}
												<div role="separator" class="my-1 h-px bg-brand-border"></div>
											{:else if subItem.type === 'label'}
												<div
													class="px-3 py-1 text-[10px] font-semibold tracking-wide uppercase"
												>
													{subItem.label}
												</div>
											{:else}
												<button
													type="button"
													role={subItem.checked !== undefined ? 'menuitemcheckbox' : 'menuitem'}
													aria-checked={subItem.checked !== undefined ? subItem.checked : undefined}
													aria-disabled={subItem.disabled ? 'true' : undefined}
													disabled={subItem.disabled}
													class="flex h-7 w-full cursor-pointer items-center justify-between gap-8 px-3 text-left transition-colors outline-none hover:bg-brand-bg-hover hover:text-brand-text-hover focus:bg-brand-bg-hover focus:text-brand-text-hover disabled:cursor-default disabled:text-brand-text-secondary disabled:opacity-50"
													onclick={() => runItem(subItem)}
												>
													<span class="flex items-center rounded gap-2">
														{#if subItem.checked}
															<span aria-hidden="true" class="w-3 text-brand-text-hover">✓</span>
														{:else}
															<span aria-hidden="true" class="w-3"></span>
														{/if}
														<span>{subItem.label}</span>
													</span>
													{#if subItem.shortcut}
														<span class="ml-6 text-[11px] text-brand-text-secondary">{subItem.shortcut}</span>
													{/if}
												</button>
											{/if}
										{/each}
									</div>
								{/if}
							</div>
						{:else}
							<button
								type="button"
								role={item.checked !== undefined ? 'menuitemcheckbox' : 'menuitem'}
								aria-checked={item.checked !== undefined ? item.checked : undefined}
								aria-disabled={item.disabled ? 'true' : undefined}
								disabled={item.disabled}
								class="flex h-7 w-full cursor-pointer items-center justify-between gap-8 px-3 text-left transition-colors outline-none hover:bg-brand-bg-hover hover:text-brand-text-hover focus:bg-brand-bg-hover focus:text-brand-text-hover disabled:cursor-default disabled:text-brand-text-secondary disabled:opacity-50"
								onclick={() => runItem(item)}
							>
								<span class="flex items-center rounded gap-2">
									{#if item.checked}
										<span aria-hidden="true" class="w-3 text-brand-text-hover">✓</span>
									{:else}
										<span aria-hidden="true" class="w-3"></span>
									{/if}
									<span>{item.label}</span>
								</span>
								{#if item.shortcut}
									<span class="ml-6 text-[11px] text-brand-text-secondary">{item.shortcut}</span>
								{/if}
							</button>
						{/if}
					{/each}
				</div>
			{/if}
		</div>
	{/each}
</div>

<style>
	.menu-bar-popup {
		box-shadow: 0 8px 24px #00000066;
		animation: menu-bar-in 0.1s ease-out;
	}

	@keyframes menu-bar-in {
		from {
			opacity: 0;
			transform: translateY(-2px) scale(0.985);
		}
		to {
			opacity: 1;
			transform: translateY(0) scale(1);
		}
	}
</style>

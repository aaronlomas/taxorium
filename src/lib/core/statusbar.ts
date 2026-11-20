import { writable } from 'svelte/store';
import type { ComponentType } from 'svelte';
import { taxorCommands } from './commands';

export type StatusBarAlignment = 'left' | 'right';
export type StatusBarTone = 'default' | 'info' | 'success' | 'warning' | 'error';

export interface StatusBarItemOptions {
	id: string;
	text: string;
	tooltip?: string;
	command?: string;
	onClick?: () => void;
	icon?: ComponentType;
	alignment?: StatusBarAlignment;
	priority?: number; // Valores mayores aparecen mas cerca de los bordes externos
	tone?: StatusBarTone;
	visible?: boolean;
}

export interface StatusBarItemHandle {
	readonly id: string;
	setText(text: string): this;
	setTooltip(tooltip?: string): this;
	setCommand(command?: string): this;
	setOnClick(onClick?: () => void): this;
	setIcon(icon?: ComponentType): this;
	setTone(tone: StatusBarTone): this;
	show(): void;
	hide(): void;
	dispose(): void;
}

export interface StatusBarState {
	left: StatusBarItemOptions[];
	right: StatusBarItemOptions[];
}

function createStatusBarRegistry() {
	const itemsMap = new Map<string, StatusBarItemOptions>();
	const { subscribe, set } = writable<StatusBarState>({ left: [], right: [] });

	function emit() {
		const all = Array.from(itemsMap.values()).filter((item) => item.visible !== false);
		const left = all
			.filter((item) => (item.alignment ?? 'left') === 'left')
			.sort((a, b) => (b.priority ?? 0) - (a.priority ?? 0));
		const right = all
			.filter((item) => item.alignment === 'right')
			.sort((a, b) => (b.priority ?? 0) - (a.priority ?? 0));
		set({ left, right });
	}

	return {
		subscribe,

		/**
		 * Registra o actualiza directamente un elemento en la barra de estado.
		 * Retorna funcion para desregistrar (dispose).
		 */
		register(options: StatusBarItemOptions): () => void {
			const finalOptions: StatusBarItemOptions = {
				alignment: 'left',
				priority: 0,
				tone: 'default',
				visible: true,
				...options
			};
			itemsMap.set(finalOptions.id, finalOptions);
			emit();

			return () => {
				itemsMap.delete(finalOptions.id);
				emit();
			};
		},

		/**
		 * Crea un handle mutable al estilo vscode.window.createStatusBarItem.
		 * Inicialmente invisible hasta invocar .show().
		 */
		createItem(id: string, initial?: Partial<StatusBarItemOptions>): StatusBarItemHandle {
			const state: StatusBarItemOptions = {
				id,
				text: '',
				alignment: 'left',
				priority: 0,
				tone: 'default',
				visible: false,
				...initial
			};
			itemsMap.set(id, state);
			emit();

			const handle: StatusBarItemHandle = {
				get id() {
					return id;
				},
				setText(text: string) {
					state.text = text;
					emit();
					return handle;
				},
				setTooltip(tooltip?: string) {
					state.tooltip = tooltip;
					emit();
					return handle;
				},
				setCommand(command?: string) {
					state.command = command;
					emit();
					return handle;
				},
				setOnClick(onClick?: () => void) {
					state.onClick = onClick;
					emit();
					return handle;
				},
				setIcon(icon?: ComponentType) {
					state.icon = icon;
					emit();
					return handle;
				},
				setTone(tone: StatusBarTone) {
					state.tone = tone;
					emit();
					return handle;
				},
				show() {
					state.visible = true;
					emit();
				},
				hide() {
					state.visible = false;
					emit();
				},
				dispose() {
					itemsMap.delete(id);
					emit();
				}
			};

			return handle;
		},

		/**
		 * Ejecuta la accion asociada a un elemento (onClick o taxorCommands).
		 */
		async trigger(id: string): Promise<void> {
			const item = itemsMap.get(id);
			if (!item) return;

			if (item.onClick) {
				item.onClick();
			}
			if (item.command) {
				await taxorCommands.execute(item.command);
			}
		},

		get(id: string): StatusBarItemOptions | undefined {
			return itemsMap.get(id);
		},

		dispose(id: string) {
			itemsMap.delete(id);
			emit();
		},

		clear() {
			itemsMap.clear();
			emit();
		}
	};
}

export const taxorStatusBar = createStatusBarRegistry();


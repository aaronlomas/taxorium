/**
 * Registro de comandos del core Taxor (estilo vscode.commands).
 *
 * Permite que cualquier modulo o plugin registre y ejecute comandos
 * del sistema sin acoplamiento directo entre modulos.
 *
 * Uso (registro — normalmente en el layout principal o en el plugin):
 *   taxorCommands.register('core.openVouchers', () => { ... });
 *
 * Uso (ejecucion — desde cualquier plugin o componente):
 *   await taxorCommands.execute('core.openVouchers');
 *   await taxorCommands.execute('core.openVouchers', { filtro: 'boleta' });
 */

type CommandHandler = (args?: unknown) => void | Promise<void>;

function createCommandRegistry() {
	const handlers = new Map<string, CommandHandler>();

	return {
		/**
		 * Registra un comando. Si ya existe un handler para ese ID lo reemplaza.
		 */
		register(id: string, handler: CommandHandler): () => void {
			handlers.set(id, handler);
			// Retorna una funcion para desregistrar el comando
			return () => handlers.delete(id);
		},

		/**
		 * Ejecuta un comando por ID. Lanza si el comando no esta registrado.
		 */
		async execute(id: string, args?: unknown): Promise<void> {
			const handler = handlers.get(id);
			if (!handler) {
				console.warn(`[taxor.commands] Comando no registrado: "${id}"`);
				return;
			}
			await handler(args);
		},

		/**
		 * Comprueba si un comando esta disponible.
		 */
		has(id: string): boolean {
			return handlers.has(id);
		},

		/**
		 * Lista todos los comandos registrados (util para debug).
		 */
		list(): string[] {
			return Array.from(handlers.keys());
		}
	};
}

export const taxorCommands = createCommandRegistry();


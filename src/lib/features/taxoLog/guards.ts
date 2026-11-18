import { taxoLog } from './store';

let installed = false;

/**
 * Registra los errores no capturados del frontend (capa `svelte_ui`) para que
 * lleguen al log central en lugar de perderse en la consola del webview.
 */
function isIgnorableUnhandledRejection(reason: unknown): boolean {
	if (reason === null || reason === undefined) return true;

	const flatten = (value: unknown): string => {
		if (value instanceof Error) {
			return `${value.name} ${value.message}`;
		}
		if (typeof value === 'string') {
			return value;
		}
		if (typeof value === 'object') {
			const candidate = value as { name?: unknown; message?: unknown };
			return `${candidate.name ?? ''} ${candidate.message ?? ''}`.trim();
		}
		return String(value);
	};

	const text = flatten(reason).trim();
	if (!text) return true;

	return /abort|aborted|cancelled|canceled|disposed|ignored/i.test(text);
}

export function initGlobalLogHandlers(): () => void {
	if (typeof window === 'undefined' || installed) return () => {};
	installed = true;

	const handleError = (event: ErrorEvent) => {
		taxoLog.log('error', event.message || 'Error no capturado en la interfaz', 'ui', {
			layer: 'svelte_ui',
			event: 'window_error',
			context: {
				filename: event.filename,
				lineno: event.lineno,
				colno: event.colno
			},
			error: event.error ?? event.message
		});
	};

	const handleRejection = (event: PromiseRejectionEvent) => {
		const reason = event.reason;
		if (isIgnorableUnhandledRejection(reason)) return;

		const reasonText =
			reason instanceof Error
				? reason.message
				: typeof reason === 'string'
					? reason
					: reason && typeof reason === 'object' && 'message' in reason
						? String((reason as { message?: unknown }).message)
						: JSON.stringify(reason);

		taxoLog.log(
			'error',
			`Promesa rechazada sin manejar${reasonText ? `: ${reasonText}` : ''}`,
			'ui',
			{
				layer: 'svelte_ui',
				event: 'unhandled_rejection',
				error: reason
			}
		);
	};

	window.addEventListener('error', handleError);
	window.addEventListener('unhandledrejection', handleRejection);

	return () => {
		window.removeEventListener('error', handleError);
		window.removeEventListener('unhandledrejection', handleRejection);
		installed = false;
	};
}

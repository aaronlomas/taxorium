import { describe, expect, it } from 'vitest';
import { construirDestinatarios, parteLocalUsuario } from './menciones';

describe('menciones de chat', () => {
	it('extrae la parte local de un usuario tipo correo', () => {
		expect(parteLocalUsuario('alex@gmail.com')).toBe('alex');
		expect(parteLocalUsuario('vendedor')).toBe('vendedor');
		expect(parteLocalUsuario('  ana@empresa.pe ')).toBe('ana');
	});

	it('oculta el dominio cuando la mención es única', () => {
		const [destinatario] = construirDestinatarios([
			{ usuario: 'alex@gmail.com', etiqueta: 'Alex' }
		]);
		expect(destinatario.mencion).toBe('alex');
		expect(destinatario.etiqueta).toBe('Alex');
	});

	it('usa el usuario completo cuando dos usuarios comparten la parte local', () => {
		const destinatarios = construirDestinatarios([
			{ usuario: 'alex@gmail.com', etiqueta: 'Alex' },
			{ usuario: 'alex@hotmail.com', etiqueta: 'Alex' }
		]);
		expect(destinatarios.map((d) => d.mencion)).toEqual(['alex@gmail.com', 'alex@hotmail.com']);
		expect(destinatarios[0].etiqueta).toContain('@alex@gmail.com');
		expect(destinatarios[1].etiqueta).toContain('@alex@hotmail.com');
	});

	it('desambigua etiquetas repetidas aunque las partes locales sean distintas', () => {
		const destinatarios = construirDestinatarios([
			{ usuario: 'ana1@empresa.pe', etiqueta: 'Ana' },
			{ usuario: 'ana2@empresa.pe', etiqueta: 'Ana' }
		]);
		expect(destinatarios.map((d) => d.mencion)).toEqual(['ana1', 'ana2']);
		expect(destinatarios.map((d) => d.etiqueta)).toEqual(['Ana (@ana1)', 'Ana (@ana2)']);
	});

	it('no deja que una mención choque con todos/all', () => {
		const [destinatario] = construirDestinatarios([
			{ usuario: 'todos@empresa.pe', etiqueta: 'Todos' }
		]);
		expect(destinatario.mencion).toBe('todos@empresa.pe');
	});
});

export { customerClient } from './api';
export { customersStore, editingCustomer } from './store';
export {
	exportCustomerImportTemplate,
	importCustomersFromFile,
	type CustomerImportIssue,
	type CustomerImportResult
} from './import';
export type { Customer, CreateCustomerPayload } from './types';
export {
	CLIENTES_VARIOS_TIPO_DOCUMENTO,
	CLIENTES_VARIOS_NUMERO_DOCUMENTO,
	CLIENTES_VARIOS_NOMBRE,
	esClienteVarios,
	clienteTieneDocumento
} from './constants';

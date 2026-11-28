export { default as InvoiceTemplate } from './components/InvoiceTemplate.svelte';
export { default as VoucherPreviewModal } from './components/VoucherPreviewModal.svelte';

// Componentes modulares expuestos del comprobante
export { default as InvoiceHeaderView } from './components/InvoiceHeaderView.svelte';
export { default as InvoiceCustomerInfo } from './components/InvoiceCustomerInfo.svelte';
export { default as InvoiceItemsTable } from './components/InvoiceItemsTable.svelte';
export { default as InvoiceTotals } from './components/InvoiceTotals.svelte';
export { default as InvoiceFooter } from './components/InvoiceFooter.svelte';

// Tipos
export type {
	PrintableInvoiceData,
	InvoiceMetadataItem,
	PrintCompanyData,
	PrintCustomerData,
	PrintItemData,
	PrintTotalsData,
	RelatedDocumentData,
	LogoPosition,
	LogoShape,
	LogoSize,
	PrintTemplateKind,
	TextHeaderLayout,
	VoucherFringeLayout,
	SalesDataLayout,
	FooterLayout,
	QrPosition
} from './invoice/invoiceTypes';

// Helpers de cálculo, formato y layouts de impresión
export { formatAmountInWords } from './invoice/amountToText';
export {
	readStoredLogoLayout,
	saveStoredLogoLayout,
	resolveLogoLayout,
	DEFAULT_LOGO_LAYOUT
} from './invoice/logoLayout';
export {
	readStoredTextHeaderLayout,
	saveStoredTextHeaderLayout,
	resolveTextHeaderLayout
} from './invoice/textHeaderLayout';
export {
	readStoredVoucherFringeLayout,
	saveStoredVoucherFringeLayout,
	resolveVoucherFringeLayout
} from './invoice/voucherFringeLayout';
export {
	readStoredSalesDataLayout,
	saveStoredSalesDataLayout,
	resolveSalesDataLayout
} from './invoice/salesDataLayout';
export {
	readStoredFooterLayout,
	saveStoredFooterLayout,
	resolveFooterLayout
} from './invoice/footerLayout';
export { resolveSedeDisplay, DEFAULT_SEDE_CODIGO, DEFAULT_SEDE_LABEL } from './invoice/sedeLabel';
export { formatPhoneLine } from './invoice/companyContact';

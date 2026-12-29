CREATE TABLE IF NOT EXISTS monedas (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    codigo TEXT NOT NULL UNIQUE,       -- PEN, USD
    descripcion TEXT NOT NULL,         -- Soles, Dólares
    simbolo TEXT NOT NULL,             -- S/, $
    activo BOOLEAN NOT NULL DEFAULT 1
);

CREATE TABLE IF NOT EXISTS sedes (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    codigo TEXT NOT NULL UNIQUE,
    label TEXT NOT NULL,
    activo BOOLEAN NOT NULL DEFAULT 1
);

CREATE TABLE IF NOT EXISTS series (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    codigo TEXT NOT NULL UNIQUE,
    tipo_documento TEXT NOT NULL,          -- '01' Factura, '03' Boleta, '07' NC, '08' ND, 'NV' Nota Venta
    descripcion TEXT NOT NULL DEFAULT '',  -- Nombre libre para identificar la serie
    numero_actual INTEGER NOT NULL DEFAULT 1 CHECK (numero_actual > 0),
    activo BOOLEAN NOT NULL DEFAULT 1
);

CREATE TABLE IF NOT EXISTS unidades (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    codigo TEXT NOT NULL UNIQUE,
    descripcion TEXT NOT NULL,
    simbolo TEXT
);
-- TABLAS DE CATÁLOGOS TRIBUTARIOS
CREATE TABLE IF NOT EXISTS afectaciones_venta (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    codigo TEXT NOT NULL UNIQUE,       -- '10', '20', etc.
    descripcion TEXT NOT NULL
);

INSERT OR IGNORE INTO afectaciones_venta (codigo, descripcion) VALUES
('10', 'Gravado - Op. Onerosa (IGV 18%)'),
('11', 'Gravado - Retiro (Transferencia Gratuita)'),
('20', 'Exonerado - Op. Onerosa (IGV 0%)'),
('21', 'Exonerado - Transferencia Gratuita'),
('30', 'Inafecto - Op. Onerosa (IGV 0%)'),
('31', 'Inafecto - Retiro (Transferencia Gratuita)'),
('40', 'Exportación de Bienes o Servicios');

CREATE TABLE IF NOT EXISTS afectaciones_compra (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    codigo TEXT NOT NULL UNIQUE,       -- 'GRAVADO_V_GRAVADO', etc.
    descripcion TEXT NOT NULL
);

-- TABLA 5 SUNAT: Tipos de Existencia (Kardex e Inventarios PLE / SIRE)
CREATE TABLE IF NOT EXISTS tipos_existencia (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    codigo TEXT NOT NULL UNIQUE,       -- '01' Mercadería, '02' Prod. Terminado, etc.
    descripcion TEXT NOT NULL
);

INSERT OR IGNORE INTO tipos_existencia (codigo, descripcion) VALUES
('01', 'Mercadería'),
('02', 'Producto terminado'),
('03', 'Materias primas'),
('04', 'Envases y embalajes'),
('05', 'Materiales auxiliares'),
('06', 'Suministros'),
('07', 'Repuestos'),
('08', 'Embalajes'),
('99', 'Otros');

CREATE TABLE IF NOT EXISTS productos (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    codigo_interno TEXT,
    codigo_unidad TEXT NOT NULL DEFAULT 'NIU',
    -- Unidad en la que se compra el producto (FK a unidades). Puede diferir de
    -- la unidad base/venta; por defecto igual a la unidad base.
    codigo_unidad_compra TEXT NOT NULL DEFAULT 'NIU',
    -- Cuántas unidades base (codigo_unidad) contiene 1 unidad de compra.
    -- Debe ser > 0 y valer 1 cuando la unidad de compra es la unidad base.
    factor_a_unidad_base REAL NOT NULL DEFAULT 1.0 CHECK (factor_a_unidad_base > 0),
    nombre TEXT NOT NULL,
    codigo_sunat TEXT,
    codigo_gsl TEXT,
    codigo_tipo_existencia TEXT NOT NULL DEFAULT '01',
    moneda TEXT NOT NULL DEFAULT 'PEN',
    precio_unitario_venta REAL NOT NULL DEFAULT 0,
    precio_unitario_compra REAL NOT NULL DEFAULT 0,
    stock_minimo REAL NOT NULL DEFAULT 1,
    afectacion_venta TEXT NOT NULL DEFAULT '20',
    afectacion_compra TEXT NOT NULL DEFAULT 'NO_GRAVADO',
    tiene_icbper BOOLEAN NOT NULL DEFAULT 0,
    marca TEXT,
    categoria TEXT,
    codigo_sede TEXT DEFAULT '0000',
    activo BOOLEAN NOT NULL DEFAULT 1,
    FOREIGN KEY(codigo_unidad) REFERENCES unidades(codigo),
    FOREIGN KEY(codigo_unidad_compra) REFERENCES unidades(codigo),
    FOREIGN KEY(codigo_tipo_existencia) REFERENCES tipos_existencia(codigo),
    FOREIGN KEY(codigo_sede) REFERENCES sedes(codigo),
    FOREIGN KEY(moneda) REFERENCES monedas(codigo),
    FOREIGN KEY(afectacion_venta) REFERENCES afectaciones_venta(codigo),
    FOREIGN KEY(afectacion_compra) REFERENCES afectaciones_compra(codigo),
    -- Si la unidad de compra es la unidad base, el factor debe ser exactamente 1.
    CHECK (codigo_unidad_compra <> codigo_unidad OR factor_a_unidad_base = 1.0)
);

-- Catálogo geográfico del Perú (INEI): departamentos, provincias y distritos.
-- Se usa para poblar los selectores de ubicación de clientes/proveedores.
CREATE TABLE IF NOT EXISTS ubigeos (
    codigo TEXT PRIMARY KEY,          -- UBIGEO INEI de 6 dígitos
    departamento TEXT NOT NULL,
    provincia TEXT NOT NULL,
    distrito TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_ubigeos_departamento ON ubigeos(departamento);
CREATE INDEX IF NOT EXISTS idx_ubigeos_provincia ON ubigeos(departamento, provincia);

CREATE TABLE IF NOT EXISTS clientes (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    tipo_documento TEXT NOT NULL,
    numero_documento TEXT NOT NULL UNIQUE,
    nombre TEXT NOT NULL,
    nombre_comercial TEXT,
    pais TEXT NOT NULL DEFAULT 'PERU',
    departamento TEXT,
    provincia TEXT,
    distrito TEXT,
    direccion TEXT,
    telefono TEXT,
    correo TEXT,
    activo BOOLEAN NOT NULL DEFAULT 1
);

-- Cliente genérico del sistema: no es una persona real. El guion evita inventar
-- un DNI/RUC falso y se normaliza a catálogo SUNAT 06 = '0' al generar el XML.
INSERT OR IGNORE INTO clientes (tipo_documento, numero_documento, nombre, pais, activo)
VALUES ('-', '-', 'CLIENTES VARIOS', 'PERU', 1);

CREATE TABLE IF NOT EXISTS proveedores (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    tipo_documento TEXT NOT NULL,
    numero_documento TEXT NOT NULL UNIQUE,
    nombre TEXT NOT NULL,
    nombre_comercial TEXT,
    pais TEXT NOT NULL DEFAULT 'PERU',
    departamento TEXT,
    provincia TEXT,
    distrito TEXT,
    direccion TEXT,
    telefono TEXT,
    correo TEXT,
    contacto TEXT,
    cuenta_bancaria TEXT,
    observaciones TEXT,
    activo BOOLEAN NOT NULL DEFAULT 1
);

CREATE TABLE IF NOT EXISTS vendedores (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    nombres TEXT,
    apellidos TEXT,
    usuario TEXT NOT NULL UNIQUE,
    clave_cifrada TEXT NOT NULL,
    accesos TEXT,
    dominio TEXT,
    activo BOOLEAN NOT NULL DEFAULT 1
);

-- ÍNDICES DE RENDIMIENTO
CREATE INDEX IF NOT EXISTS idx_productos_codigo_interno ON productos(codigo_interno);
CREATE INDEX IF NOT EXISTS idx_productos_sede ON productos(codigo_sede);
CREATE INDEX IF NOT EXISTS idx_clientes_num_doc ON clientes(numero_documento);
CREATE INDEX IF NOT EXISTS idx_proveedores_num_doc ON proveedores(numero_documento);

CREATE TABLE IF NOT EXISTS tipos_operacion (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    codigo TEXT NOT NULL UNIQUE,
    descripcion TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS tipos_pago (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    codigo TEXT NOT NULL UNIQUE,
    descripcion TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS tipos_comprobante (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    codigo TEXT NOT NULL UNIQUE,
    descripcion TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS comprobantes (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    fecha_de_emision TEXT NOT NULL,                  -- ISO 8601: YYYY-MM-DD HH:MM
    cliente TEXT NOT NULL,
    numero_comprobante TEXT NOT NULL UNIQUE,
    estado_validez TEXT NOT NULL DEFAULT 'registrado' CHECK (estado_validez IN ('registrado', 'rechazado', 'aceptado', 'anulado')),
    estado_pago TEXT NOT NULL DEFAULT 'pendiente' CHECK (estado_pago IN ('pendiente', 'parcial', 'pagado')),
    xml_firmado TEXT,
    moneda TEXT NOT NULL DEFAULT 'PEN',
    tipo_cambio REAL,
    gravado REAL NOT NULL DEFAULT 0,
    igv REAL NOT NULL DEFAULT 0,
    total REAL NOT NULL DEFAULT 0,
    forma_pago TEXT NOT NULL DEFAULT 'Contado' REFERENCES tipos_pago(codigo),
    monto_neto_pendiente REAL,
    fecha_vencimiento TEXT,
    estado BOOLEAN NOT NULL DEFAULT 1,
    hash_cpe TEXT,
    estado_sunat INTEGER NOT NULL DEFAULT 0,  -- 0=Pendiente, 1=En proceso, 2=Aceptado, 3=Rechazado, 4=Anulado, 5=Observado
    codigo_cdr TEXT,
    descripcion_cdr TEXT,
    xml_cdr TEXT
);
CREATE TABLE IF NOT EXISTS comprobantes_detalles (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    comprobante_id INTEGER NOT NULL,
    producto_id INTEGER,
    descripcion TEXT NOT NULL DEFAULT '',
    cantidad REAL NOT NULL CHECK (cantidad > 0), -- Cantidad que ve el cliente
    precio_unitario REAL NOT NULL,               -- Precio de venta pactado
    afectacion_venta TEXT NOT NULL,              -- FK a afectaciones_venta
    igv REAL NOT NULL DEFAULT 0,
    total REAL NOT NULL DEFAULT 0,
    FOREIGN KEY(comprobante_id) REFERENCES comprobantes(id),
    FOREIGN KEY(producto_id) REFERENCES productos(id),
    FOREIGN KEY(afectacion_venta) REFERENCES afectaciones_venta(codigo)
);
CREATE TABLE IF NOT EXISTS compras (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    fecha_emision TEXT NOT NULL,
    proveedor_id INTEGER NOT NULL,
    tipo_comprobante TEXT NOT NULL, -- '01' Factura, '03' Boleta, etc.
    serie TEXT NOT NULL,
    numero TEXT NOT NULL,
    moneda TEXT NOT NULL DEFAULT 'PEN',
    tipo_cambio REAL DEFAULT 1.0,
    gravado REAL NOT NULL DEFAULT 0,
    igv REAL NOT NULL DEFAULT 0,
    total REAL NOT NULL DEFAULT 0,
    FOREIGN KEY(proveedor_id) REFERENCES proveedores(id)
);

CREATE TABLE IF NOT EXISTS compras_detalles (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    compra_id INTEGER NOT NULL,
    producto_id INTEGER NOT NULL,
    cantidad_compra REAL NOT NULL CHECK (cantidad_compra > 0), -- Ej: 2 (Cajas)
    codigo_unidad_compra TEXT NOT NULL,                        -- Ej: 'BX'
    precio_unitario_compra REAL NOT NULL DEFAULT 0,            -- Precio de la caja
    total REAL NOT NULL DEFAULT 0,
    FOREIGN KEY(compra_id) REFERENCES compras(id),
    FOREIGN KEY(producto_id) REFERENCES productos(id),
    FOREIGN KEY(codigo_unidad_compra) REFERENCES unidades(codigo)
);

CREATE INDEX IF NOT EXISTS idx_comprobantes_numero ON comprobantes(numero_comprobante);
CREATE INDEX IF NOT EXISTS idx_comprobantes_estado_validez ON comprobantes(estado_validez);
CREATE INDEX IF NOT EXISTS idx_comprobantes_fecha_emision ON comprobantes(fecha_de_emision);
CREATE INDEX IF NOT EXISTS idx_comprobantes_estado_sunat ON comprobantes(estado_sunat);
CREATE INDEX IF NOT EXISTS idx_comprobantes_detalles_comprobante ON comprobantes_detalles(comprobante_id);
CREATE INDEX IF NOT EXISTS idx_comprobantes_detalles_producto ON comprobantes_detalles(producto_id);
CREATE INDEX IF NOT EXISTS idx_compras_detalles_compra ON compras_detalles(compra_id);
CREATE INDEX IF NOT EXISTS idx_compras_detalles_producto ON compras_detalles(producto_id);

-- ============================================================================
-- COBRANZA (CUENTAS POR COBRAR)
-- El total del comprobante NUNCA se modifica para "restar" abonos. Los pagos
-- se registran aparte y los siguientes triggers mantienen sincronizados:
--   comprobantes.monto_neto_pendiente
--   comprobantes.estado_pago  ('pendiente' | 'parcial' | 'pagado')
--   cuotas.estado             ('pendiente' | 'pagado')
-- ============================================================================

-- Cronograma de cuotas. Solo se usa cuando la venta al crédito se pacta en
-- cuotas; una venta al crédito simple puede no tener filas aquí.
CREATE TABLE IF NOT EXISTS cuotas (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    comprobante_id INTEGER NOT NULL REFERENCES comprobantes(id),
    numero INTEGER NOT NULL DEFAULT 1,              -- 1, 2, 3... orden de la cuota
    monto REAL NOT NULL CHECK (monto > 0),
    fecha_vencimiento TEXT NOT NULL,                -- ISO 8601: YYYY-MM-DD
    estado TEXT NOT NULL DEFAULT 'pendiente' CHECK (estado IN ('pendiente', 'pagado')),
    UNIQUE (comprobante_id, numero)
);

-- Abonos / recibos de caja imputados a un comprobante de venta.
-- `cuota_id` es opcional: NULL = pago directo contra el saldo de la venta.
CREATE TABLE IF NOT EXISTS pagos (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    comprobante_id INTEGER NOT NULL REFERENCES comprobantes(id),
    cuota_id INTEGER REFERENCES cuotas(id) ON DELETE SET NULL,
    monto REAL NOT NULL CHECK (monto > 0),
    fecha_pago TEXT NOT NULL DEFAULT (datetime('now')),
    metodo_pago TEXT NOT NULL CHECK (length(trim(metodo_pago)) > 0),
    referencia TEXT,                                -- Nro. de operación / voucher
    nota TEXT
);

CREATE INDEX IF NOT EXISTS idx_cuotas_comprobante ON cuotas(comprobante_id);
CREATE INDEX IF NOT EXISTS idx_cuotas_vencimiento ON cuotas(fecha_vencimiento, estado);
CREATE INDEX IF NOT EXISTS idx_pagos_comprobante ON pagos(comprobante_id);
CREATE INDEX IF NOT EXISTS idx_pagos_cuota ON pagos(cuota_id);
CREATE INDEX IF NOT EXISTS idx_pagos_fecha ON pagos(fecha_pago);

-- ── Recálculo del saldo y estado del comprobante ────────────────────────────
CREATE TRIGGER IF NOT EXISTS trg_pagos_comprobante_ai
AFTER INSERT ON pagos
BEGIN
    UPDATE comprobantes
       SET monto_neto_pendiente = MAX(
               0,
               total - (SELECT COALESCE(SUM(monto), 0) FROM pagos WHERE comprobante_id = NEW.comprobante_id)
           ),
           estado_pago = CASE
               WHEN (SELECT COALESCE(SUM(monto), 0) FROM pagos WHERE comprobante_id = NEW.comprobante_id) >= total
                   THEN 'pagado'
               WHEN (SELECT COALESCE(SUM(monto), 0) FROM pagos WHERE comprobante_id = NEW.comprobante_id) > 0
                   THEN 'parcial'
               ELSE 'pendiente'
           END
     WHERE id = NEW.comprobante_id;
END;

CREATE TRIGGER IF NOT EXISTS trg_pagos_comprobante_au_old
AFTER UPDATE ON pagos
WHEN OLD.comprobante_id <> NEW.comprobante_id
BEGIN
    UPDATE comprobantes
       SET monto_neto_pendiente = MAX(
               0,
               total - (SELECT COALESCE(SUM(monto), 0) FROM pagos WHERE comprobante_id = OLD.comprobante_id)
           ),
           estado_pago = CASE
               WHEN (SELECT COALESCE(SUM(monto), 0) FROM pagos WHERE comprobante_id = OLD.comprobante_id) >= total
                   THEN 'pagado'
               WHEN (SELECT COALESCE(SUM(monto), 0) FROM pagos WHERE comprobante_id = OLD.comprobante_id) > 0
                   THEN 'parcial'
               ELSE 'pendiente'
           END
     WHERE id = OLD.comprobante_id;
END;

CREATE TRIGGER IF NOT EXISTS trg_pagos_comprobante_au_new
AFTER UPDATE ON pagos
BEGIN
    UPDATE comprobantes
       SET monto_neto_pendiente = MAX(
               0,
               total - (SELECT COALESCE(SUM(monto), 0) FROM pagos WHERE comprobante_id = NEW.comprobante_id)
           ),
           estado_pago = CASE
               WHEN (SELECT COALESCE(SUM(monto), 0) FROM pagos WHERE comprobante_id = NEW.comprobante_id) >= total
                   THEN 'pagado'
               WHEN (SELECT COALESCE(SUM(monto), 0) FROM pagos WHERE comprobante_id = NEW.comprobante_id) > 0
                   THEN 'parcial'
               ELSE 'pendiente'
           END
     WHERE id = NEW.comprobante_id;
END;

CREATE TRIGGER IF NOT EXISTS trg_pagos_comprobante_ad
AFTER DELETE ON pagos
BEGIN
    UPDATE comprobantes
       SET monto_neto_pendiente = MAX(
               0,
               total - (SELECT COALESCE(SUM(monto), 0) FROM pagos WHERE comprobante_id = OLD.comprobante_id)
           ),
           estado_pago = CASE
               WHEN (SELECT COALESCE(SUM(monto), 0) FROM pagos WHERE comprobante_id = OLD.comprobante_id) >= total
                   THEN 'pagado'
               WHEN (SELECT COALESCE(SUM(monto), 0) FROM pagos WHERE comprobante_id = OLD.comprobante_id) > 0
                   THEN 'parcial'
               ELSE 'pendiente'
           END
     WHERE id = OLD.comprobante_id;
END;

-- ── Recálculo del estado de la cuota ────────────────────────────────────────
CREATE TRIGGER IF NOT EXISTS trg_pagos_cuota_ai
AFTER INSERT ON pagos
WHEN NEW.cuota_id IS NOT NULL
BEGIN
    UPDATE cuotas
       SET estado = CASE
               WHEN (SELECT COALESCE(SUM(monto), 0) FROM pagos WHERE cuota_id = NEW.cuota_id) >= monto
                   THEN 'pagado'
               ELSE 'pendiente'
           END
     WHERE id = NEW.cuota_id;
END;

CREATE TRIGGER IF NOT EXISTS trg_pagos_cuota_au_old
AFTER UPDATE ON pagos
WHEN OLD.cuota_id IS NOT NULL AND OLD.cuota_id IS NOT NEW.cuota_id
BEGIN
    UPDATE cuotas
       SET estado = CASE
               WHEN (SELECT COALESCE(SUM(monto), 0) FROM pagos WHERE cuota_id = OLD.cuota_id) >= monto
                   THEN 'pagado'
               ELSE 'pendiente'
           END
     WHERE id = OLD.cuota_id;
END;

CREATE TRIGGER IF NOT EXISTS trg_pagos_cuota_au_new
AFTER UPDATE ON pagos
WHEN NEW.cuota_id IS NOT NULL
BEGIN
    UPDATE cuotas
       SET estado = CASE
               WHEN (SELECT COALESCE(SUM(monto), 0) FROM pagos WHERE cuota_id = NEW.cuota_id) >= monto
                   THEN 'pagado'
               ELSE 'pendiente'
           END
     WHERE id = NEW.cuota_id;
END;

CREATE TRIGGER IF NOT EXISTS trg_pagos_cuota_ad
AFTER DELETE ON pagos
WHEN OLD.cuota_id IS NOT NULL
BEGIN
    UPDATE cuotas
       SET estado = CASE
               WHEN (SELECT COALESCE(SUM(monto), 0) FROM pagos WHERE cuota_id = OLD.cuota_id) >= monto
                   THEN 'pagado'
               ELSE 'pendiente'
           END
     WHERE id = OLD.cuota_id;
END;


-- TABLA DE ANULACIONES / COMUNICACIONES DE BAJA
CREATE TABLE IF NOT EXISTS anulaciones (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    comprobante_id INTEGER NOT NULL REFERENCES comprobantes(id),
    tipo TEXT NOT NULL CHECK (tipo IN ('baja', 'nota_credito', 'local')),
    motivo TEXT NOT NULL,
    id_baja TEXT,
    ticket TEXT,
    codigo_cdr TEXT,
    descripcion_cdr TEXT,
    xml_cdr TEXT,
    xml_baja_firmado TEXT,
    fecha_anulacion TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_anulaciones_comprobante ON anulaciones(comprobante_id);
CREATE INDEX IF NOT EXISTS idx_anulaciones_ticket ON anulaciones(ticket);

-- ============================================================================
-- ============================================================================
-- CATÁLOGOS SUNAT PARA INVENTARIO Y GUÍAS DE REMISIÓN
-- ============================================================================

-- TABLA 12 SUNAT: Tipos de Operación para Kardex / Inventario Permanente
CREATE TABLE IF NOT EXISTS tipos_operacion_kardex (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    codigo TEXT NOT NULL UNIQUE,       -- '01', '02', '05', '11', '12', etc.
    descripcion TEXT NOT NULL,
    tipo_movimiento TEXT NOT NULL CHECK (tipo_movimiento IN ('entrada', 'salida', 'ambos'))
);

INSERT OR IGNORE INTO tipos_operacion_kardex (codigo, descripcion, tipo_movimiento) VALUES
('01', 'Venta', 'salida'),
('02', 'Compra', 'entrada'),
('03', 'Consignación recibida', 'entrada'),
('04', 'Consignación entregada', 'salida'),
('05', 'Devolución recibida', 'entrada'),
('06', 'Devolución entregada', 'salida'),
('07', 'Bonificación / Promoción', 'salida'),
('08', 'Premio', 'salida'),
('09', 'Donación', 'ambos'),
('10', 'Salida a producción / Consumo interno', 'salida'),
('11', 'Mermas (pérdidas físicas sustentadas)', 'salida'),
('12', 'Desmedros (pérdida de calidad/obsolescencia)', 'salida'),
('13', 'Destrucción', 'salida'),
('14', 'Retiro de bienes', 'salida'),
('16', 'Saldo inicial', 'entrada'),
('21', 'Entrada por traslado entre almacenes', 'entrada'),
('22', 'Salida por traslado entre almacenes', 'salida'),
('99', 'Otros / Ajustes de inventario', 'ambos');

-- TABLA 20 SUNAT: Motivos de Traslado para Guía de Remisión (GRE)
CREATE TABLE IF NOT EXISTS motivos_traslado_gre (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    codigo TEXT NOT NULL UNIQUE,       -- '01', '02', '04', etc.
    descripcion TEXT NOT NULL
);

INSERT OR IGNORE INTO motivos_traslado_gre (codigo, descripcion) VALUES
('01', 'Venta'),
('02', 'Compra'),
('04', 'Traslado entre establecimientos de la misma empresa'),
('08', 'Importación'),
('09', 'Exportación'),
('13', 'Otros'),
('14', 'Venta sujeta a confirmación del comprador'),
('17', 'Traslado de bienes para transformación'),
('18', 'Traslado emisor itinerante de comprobantes de pago'),
('19', 'Traslado a zona primaria');

-- GUÍAS DE REMISIÓN ELECTRÓNICA (GRE - SUNAT)
CREATE TABLE IF NOT EXISTS guias_remision (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    tipo_documento TEXT NOT NULL DEFAULT '09', -- '09' Guía Remitente, '31' Guía Transportista
    serie TEXT NOT NULL,                        -- T001
    numero INTEGER NOT NULL,
    fecha_emision TEXT NOT NULL,
    fecha_inicio_traslado TEXT NOT NULL,
    codigo_motivo_traslado TEXT NOT NULL REFERENCES motivos_traslado_gre(codigo),
    descripcion_motivo TEXT,
    modalidad_traslado TEXT NOT NULL DEFAULT '02', -- '01' Público, '02' Privado
    peso_bruto_total REAL NOT NULL DEFAULT 0,
    unidad_peso TEXT NOT NULL DEFAULT 'KGM',
    numero_bultos INTEGER NOT NULL DEFAULT 1,
    codigo_sede_origen TEXT NOT NULL REFERENCES sedes(codigo),
    ubigeo_partida TEXT NOT NULL,
    direccion_partida TEXT NOT NULL,
    codigo_sede_destino TEXT REFERENCES sedes(codigo),
    ubigeo_llegada TEXT NOT NULL,
    direccion_llegada TEXT NOT NULL,
    destinatario_tipo_doc TEXT NOT NULL,        -- '6' RUC, '1' DNI
    destinatario_num_doc TEXT NOT NULL,
    destinatario_nombre TEXT NOT NULL,
    transportista_ruc TEXT,
    transportista_razon_social TEXT,
    vehiculo_placa TEXT,
    conductor_tipo_doc TEXT,
    conductor_num_doc TEXT,
    conductor_nombre TEXT,
    conductor_licencia TEXT,
    -- Vinculación con CPE / Comprobante de origen o Compra de sustento
    comprobante_id INTEGER REFERENCES comprobantes(id),
    compra_id INTEGER REFERENCES compras(id),
    doc_relacionado_tipo TEXT,                  -- '01' Factura, '03' Boleta, etc.
    doc_relacionado_serie TEXT,
    doc_relacionado_numero TEXT,
    estado_envio TEXT NOT NULL DEFAULT 'borrador' CHECK (estado_envio IN ('borrador', 'emitido', 'enviado', 'aceptado', 'rechazado', 'anulado')),
    estado_sunat INTEGER NOT NULL DEFAULT 0,  -- 0=Pendiente, 1=Enviado, 2=Aceptado, 3=Rechazado, 4=Anulado
    codigo_cdr TEXT,
    descripcion_cdr TEXT,
    xml_firmado TEXT,
    hash_cpe TEXT,
    fecha_registro TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS guias_remision_detalles (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    guia_remision_id INTEGER NOT NULL REFERENCES guias_remision(id),
    producto_id INTEGER NOT NULL REFERENCES productos(id),
    cantidad REAL NOT NULL CHECK (cantidad > 0),
    codigo_unidad TEXT NOT NULL REFERENCES unidades(codigo),
    descripcion TEXT NOT NULL,
    FOREIGN KEY(guia_remision_id) REFERENCES guias_remision(id),
    FOREIGN KEY(producto_id) REFERENCES productos(id),
    FOREIGN KEY(codigo_unidad) REFERENCES unidades(codigo)
);

CREATE INDEX IF NOT EXISTS idx_guias_remision_numero ON guias_remision(serie, numero);
CREATE INDEX IF NOT EXISTS idx_guias_remision_fecha ON guias_remision(fecha_emision);
CREATE INDEX IF NOT EXISTS idx_guias_remision_cpe ON guias_remision(comprobante_id);
CREATE INDEX IF NOT EXISTS idx_guias_detalles_guia ON guias_remision_detalles(guia_remision_id);

-- ALMACENES FÍSICOS (Soporte multi-almacén dentro de las Sedes para traslados y control físico)
CREATE TABLE IF NOT EXISTS almacenes (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    codigo TEXT NOT NULL UNIQUE,                -- 'ALM-01', 'ALM-COCINA', etc.
    codigo_sede TEXT NOT NULL DEFAULT '0000',
    nombre TEXT NOT NULL,
    direccion TEXT,
    es_principal BOOLEAN NOT NULL DEFAULT 0,
    activo BOOLEAN NOT NULL DEFAULT 1,
    FOREIGN KEY(codigo_sede) REFERENCES sedes(codigo)
);

-- ============================================================================
-- INVENTARIO (CORE)
-- Motor genérico de existencias alineado con SUNAT (Kardex / Libros Electrónicos).
-- TODO movimiento se registra en la unidad base del producto.
-- Permite trazabilidad total vinculando CPE (Facturas/Boletas) y GRE (Guías de Remisión).
-- ============================================================================
CREATE TABLE IF NOT EXISTS movimientos_inventario (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    producto_id INTEGER NOT NULL,
    codigo_sede TEXT NOT NULL DEFAULT '0000',
    codigo_almacen TEXT NOT NULL DEFAULT 'ALM-01',
    -- Clasificación básica: 'entrada' (compra/reposición), 'salida' (venta/consumo),
    -- 'ajuste' (merma, corrección, inventario inicial).
    tipo TEXT NOT NULL CHECK (tipo IN ('entrada', 'salida', 'ajuste')),
    -- Delta firmado sobre el stock, siempre en unidad base.
    -- entrada > 0, salida < 0, ajuste puede ser positivo o negativo.
    cantidad_base REAL NOT NULL,
    -- Costo por unidad base al momento del movimiento (kardex valorizado).
    costo_unitario_base REAL NOT NULL DEFAULT 0,
    -- Catálogo 12 SUNAT: tipo de operación obligatorio para Kardex valorizado
    codigo_tipo_operacion TEXT NOT NULL DEFAULT '99' REFERENCES tipos_operacion_kardex(codigo),
    -- Vinculación con Comprobantes de Pago Electrónicos (CPE) o Guías (GRE)
    tipo_comprobante TEXT,       -- '01' Factura, '03' Boleta, '07' NC, '08' ND, '09' GRE, '00' Otro
    serie_comprobante TEXT,      -- Serie del CPE/GRE (ej. F001, B001, T001)
    numero_comprobante TEXT,     -- Correlativo del CPE/GRE (ej. 00000123)
    comprobante_id INTEGER REFERENCES comprobantes(id),
    compra_id INTEGER REFERENCES compras(id),
    guia_remision_id INTEGER REFERENCES guias_remision(id),
    -- Trazabilidad adicional
    referencia_tipo TEXT,
    referencia_id INTEGER,
    descripcion TEXT,
    fecha TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY(producto_id) REFERENCES productos(id),
    FOREIGN KEY(codigo_sede) REFERENCES sedes(codigo),
    FOREIGN KEY(codigo_almacen) REFERENCES almacenes(codigo),
    CHECK (
        (tipo = 'entrada' AND cantidad_base > 0) OR
        (tipo = 'salida'  AND cantidad_base < 0) OR
        (tipo = 'ajuste')
    )
);

CREATE INDEX IF NOT EXISTS idx_mov_inv_producto_sede ON movimientos_inventario(producto_id, codigo_sede);
CREATE INDEX IF NOT EXISTS idx_mov_inv_almacen ON movimientos_inventario(codigo_almacen);
CREATE INDEX IF NOT EXISTS idx_mov_inv_referencia ON movimientos_inventario(referencia_tipo, referencia_id);
CREATE INDEX IF NOT EXISTS idx_mov_inv_cpe ON movimientos_inventario(tipo_comprobante, serie_comprobante, numero_comprobante);
CREATE INDEX IF NOT EXISTS idx_mov_inv_operacion ON movimientos_inventario(codigo_tipo_operacion);
CREATE INDEX IF NOT EXISTS idx_mov_inv_fecha ON movimientos_inventario(fecha);

-- Stock derivado por producto, sede y almacén
CREATE VIEW IF NOT EXISTS stock_actual AS
SELECT producto_id, codigo_sede, codigo_almacen, SUM(cantidad_base) AS cantidad_base
FROM movimientos_inventario
GROUP BY producto_id, codigo_sede, codigo_almacen;

-- ============================================================================
-- CORE TAXOR: GESTIÓN DE BORRADORES / PROFORMAS / COTIZACIONES / PREVENTAS
-- Documentos comerciales previos a la facturación formal electrónica.
-- Altamente optimizado para velocidad local, indexación y extensibilidad.
-- ============================================================================
CREATE TABLE IF NOT EXISTS borradores (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    codigo_sede TEXT NOT NULL DEFAULT '0000',
    numero TEXT NOT NULL UNIQUE,                       -- Ej: 'COT-0001', 'PROF-0001', 'BORR-0001'
    tipo TEXT NOT NULL DEFAULT 'cotizacion' CHECK (tipo IN ('cotizacion', 'proforma', 'pedido', 'preventa', 'borrador')),
    cliente_id INTEGER REFERENCES clientes(id),
    cliente_tipo_doc TEXT DEFAULT '1',                 -- '1' DNI, '6' RUC, etc.
    cliente_num_doc TEXT DEFAULT '',
    cliente_nombre TEXT NOT NULL DEFAULT 'CLIENTES VARIOS',
    cliente_direccion TEXT DEFAULT '',
    moneda TEXT NOT NULL DEFAULT 'PEN' REFERENCES monedas(codigo),
    tipo_cambio REAL DEFAULT 1.0,
    forma_pago TEXT NOT NULL DEFAULT 'Contado',
    fecha_emision TEXT NOT NULL DEFAULT (datetime('now', 'localtime')),
    fecha_vencimiento TEXT,
    gravado REAL NOT NULL DEFAULT 0,
    exonerado REAL NOT NULL DEFAULT 0,
    inafecto REAL NOT NULL DEFAULT 0,
    igv REAL NOT NULL DEFAULT 0,
    total REAL NOT NULL DEFAULT 0,
    estado TEXT NOT NULL DEFAULT 'pendiente' CHECK (estado IN ('pendiente', 'aprobado', 'rechazado', 'convertido', 'anulado')),
    comprobante_id INTEGER REFERENCES comprobantes(id), -- Vinculación al emitir comprobante definitivo
    observaciones TEXT,
    origen_plugin TEXT NOT NULL DEFAULT 'taxor',        -- 'taxor', 'restaurante', 'ferreteria', etc.
    metadata_json TEXT,                                 -- Atributos flexibles sin romper el esquema core
    vendedor_id INTEGER REFERENCES vendedores(id),
    creado_en TEXT NOT NULL DEFAULT (datetime('now', 'localtime')),
    actualizado_en TEXT NOT NULL DEFAULT (datetime('now', 'localtime')),
    FOREIGN KEY(codigo_sede) REFERENCES sedes(codigo)
);

CREATE TABLE IF NOT EXISTS borrador_detalles (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    borrador_id INTEGER NOT NULL REFERENCES borradores(id) ON DELETE CASCADE,
    producto_id INTEGER REFERENCES productos(id),
    descripcion TEXT NOT NULL,
    codigo_unidad TEXT NOT NULL DEFAULT 'NIU' REFERENCES unidades(codigo),
    cantidad REAL NOT NULL CHECK (cantidad > 0),
    precio_unitario REAL NOT NULL DEFAULT 0,
    afectacion_venta TEXT NOT NULL DEFAULT '10' REFERENCES afectaciones_venta(codigo),
    igv REAL NOT NULL DEFAULT 0,
    total REAL NOT NULL DEFAULT 0,
    notas TEXT,
    metadata_json TEXT
);

CREATE INDEX IF NOT EXISTS idx_borradores_numero ON borradores(numero);
CREATE INDEX IF NOT EXISTS idx_borradores_tipo ON borradores(tipo);
CREATE INDEX IF NOT EXISTS idx_borradores_estado ON borradores(estado);
CREATE INDEX IF NOT EXISTS idx_borradores_fecha ON borradores(fecha_emision);
CREATE INDEX IF NOT EXISTS idx_borradores_cliente ON borradores(cliente_id);
CREATE INDEX IF NOT EXISTS idx_borradores_comprobante ON borradores(comprobante_id);
CREATE INDEX IF NOT EXISTS idx_borrador_detalles_borrador ON borrador_detalles(borrador_id);
CREATE INDEX IF NOT EXISTS idx_borrador_detalles_producto ON borrador_detalles(producto_id);

-- Vista 'borrador' para compatibilidad nominal
CREATE VIEW IF NOT EXISTS borrador AS SELECT * FROM borradores;

-- Configuración local del dispositivo.
-- Pares clave-valor para datos específicos de esta instalación que NO deben
-- vivir en la nube: ruta al certificado .p12, contraseña, etc.
-- Permite que la app funcione sin conexión a internet una vez configurada.
CREATE TABLE IF NOT EXISTS config_local (
    clave   TEXT PRIMARY KEY,
    valor   TEXT
);

-- ═════════════════════════════════════════════════════════════════════════════
-- CONTROL DE CAJA CHICA Y TURNOS (PUNTO DE VENTA)
-- ═════════════════════════════════════════════════════════════════════════════
CREATE TABLE IF NOT EXISTS cajas (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    nombre      TEXT NOT NULL UNIQUE COLLATE NOCASE,
    ip          TEXT,                        -- IP o dominio asignado al punto de venta (opcional)
    activo      INTEGER NOT NULL DEFAULT 1,
    creado_en   TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);

INSERT OR IGNORE INTO cajas (id, nombre) VALUES
    (1, 'Admin'),
    (2, 'CAJA-1'),
    (3, 'CAJA-2'),
    (4, 'CAJA-3');

CREATE TABLE IF NOT EXISTS cajas_sesiones (
    id                          INTEGER PRIMARY KEY AUTOINCREMENT,
    nombre                      TEXT NOT NULL DEFAULT 'Caja Principal',
    caja_id                     INTEGER REFERENCES cajas(id),
    vendedor_id                 INTEGER REFERENCES vendedores(id),
    vendedor_nombre             TEXT NOT NULL,
    fecha_apertura              TEXT NOT NULL DEFAULT (datetime('now', 'localtime')),
    monto_apertura              REAL NOT NULL DEFAULT 0.0 CHECK (monto_apertura >= 0),
    fecha_cierre                TEXT,
    monto_cierre_efectivo       REAL,
    monto_esperado_efectivo     REAL,
    diferencia_efectivo         REAL,
    total_ventas_efectivo       REAL NOT NULL DEFAULT 0.0,
    total_ventas_tarjeta        REAL NOT NULL DEFAULT 0.0,
    total_ventas_billetera      REAL NOT NULL DEFAULT 0.0,
    total_ventas_transferencia  REAL NOT NULL DEFAULT 0.0,
    total_ingresos_manuales     REAL NOT NULL DEFAULT 0.0,
    total_egresos_manuales      REAL NOT NULL DEFAULT 0.0,
    estado                      TEXT NOT NULL DEFAULT 'abierta' CHECK (estado IN ('abierta', 'cerrada')),
    nota_apertura               TEXT,
    nota_cierre                 TEXT
);

CREATE TABLE IF NOT EXISTS cajas_movimientos (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    sesion_id       INTEGER NOT NULL REFERENCES cajas_sesiones(id) ON DELETE CASCADE,
    tipo            TEXT NOT NULL CHECK (tipo IN ('ingreso', 'egreso')),
    origen          TEXT NOT NULL CHECK (origen IN ('apertura', 'venta', 'pago', 'devolucion', 'manual')),
    metodo_pago     TEXT NOT NULL DEFAULT 'Efectivo',
    monto           REAL NOT NULL CHECK (monto > 0),
    comprobante_id  INTEGER REFERENCES comprobantes(id),
    motivo          TEXT NOT NULL,
    fecha           TEXT NOT NULL DEFAULT (datetime('now', 'localtime')),
    usuario         TEXT
);

CREATE INDEX IF NOT EXISTS idx_cajas_sesiones_estado ON cajas_sesiones(estado);
CREATE UNIQUE INDEX IF NOT EXISTS idx_cajas_sesiones_abierta_por_caja
    ON cajas_sesiones(caja_id) WHERE estado = 'abierta';
CREATE INDEX IF NOT EXISTS idx_cajas_movimientos_sesion ON cajas_movimientos(sesion_id);
CREATE INDEX IF NOT EXISTS idx_cajas_movimientos_comprobante ON cajas_movimientos(comprobante_id);
CREATE INDEX IF NOT EXISTS idx_cajas_movimientos_fecha ON cajas_movimientos(fecha);

-- ═════════════════════════════════════════════════════════════════════════════
-- CHAT INTERNO CON VENDEDORES
-- ═════════════════════════════════════════════════════════════════════════════
-- `destino` es el usuario de un vendedor o 'todos'. El emisor es el usuario
-- del vendedor que escribe o 'Administrador' cuando se envía desde el servidor.
CREATE TABLE IF NOT EXISTS chat_mensajes (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    emisor     TEXT NOT NULL,
    destino    TEXT NOT NULL,
    mensaje    TEXT NOT NULL,
    fecha      TEXT NOT NULL DEFAULT (datetime('now', 'localtime')),
    -- 1 si el mensaje se envió con una mención explícita (@usuario, @todos/all).
    es_mencion INTEGER NOT NULL DEFAULT 0
);

CREATE INDEX IF NOT EXISTS idx_chat_mensajes_destino ON chat_mensajes(destino, id);
CREATE INDEX IF NOT EXISTS idx_chat_mensajes_emisor ON chat_mensajes(emisor, id);

-- ═════════════════════════════════════════════════════════════════════════════
-- SESIONES DE VENDEDOR (CAJAS)
-- ═════════════════════════════════════════════════════════════════════════════
-- Solo se guarda el SHA-256 del token de sesión; el token en claro vive en la
-- caja y viaja en la cabecera X-Taxorium-Session.
CREATE TABLE IF NOT EXISTS sesiones_vendedor (
    token_hash  TEXT PRIMARY KEY,
    vendedor_id INTEGER NOT NULL REFERENCES vendedores(id) ON DELETE CASCADE,
    creada_en   TEXT NOT NULL DEFAULT (datetime('now', 'localtime')),
    expira_en   TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_sesiones_vendedor_vendedor ON sesiones_vendedor(vendedor_id);
CREATE INDEX IF NOT EXISTS idx_sesiones_vendedor_expira ON sesiones_vendedor(expira_en);
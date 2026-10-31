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
    tipo_documento TEXT NOT NULL,
    numero_actual INTEGER NOT NULL DEFAULT 1,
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
    FOREIGN KEY(codigo_sede) REFERENCES sedes(codigo),
    FOREIGN KEY(moneda) REFERENCES monedas(codigo),
    FOREIGN KEY(afectacion_venta) REFERENCES afectaciones_venta(codigo),
    FOREIGN KEY(afectacion_compra) REFERENCES afectaciones_compra(codigo),
    -- Si la unidad de compra es la unidad base, el factor debe ser exactamente 1.
    CHECK (codigo_unidad_compra <> codigo_unidad OR factor_a_unidad_base = 1.0)
);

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
    fecha_de_emision TEXT NOT NULL,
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
    estado_sunat INTEGER NOT NULL DEFAULT 0,
    codigo_cdr TEXT,
    descripcion_cdr TEXT,
    xml_cdr TEXT
);
CREATE TABLE IF NOT EXISTS comprobantes_detalles (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    comprobante_id INTEGER NOT NULL,
    producto_id INTEGER NOT NULL,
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
-- INVENTARIO (CORE)
-- Motor genérico de existencias. TODO movimiento se registra en la unidad base
-- del producto (productos.codigo_unidad). La conversión desde la unidad de
-- compra se aplica UNA sola vez al registrar el movimiento:
--     cantidad_base = cantidad_compra * productos.factor_a_unidad_base
-- Los addons (mesas, despiece, etc.) consumen este motor y NUNCA llevan su
-- propio inventario.
-- ============================================================================
CREATE TABLE IF NOT EXISTS movimientos_inventario (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    producto_id INTEGER NOT NULL,
    codigo_sede TEXT NOT NULL DEFAULT '0000',
    -- Clasificación: 'entrada' (compra/reposición), 'salida' (venta/consumo),
    -- 'ajuste' (merma, corrección, inventario inicial).
    tipo TEXT NOT NULL CHECK (tipo IN ('entrada', 'salida', 'ajuste')),
    -- Delta firmado sobre el stock, siempre en unidad base.
    -- entrada > 0, salida < 0, ajuste puede ser positivo o negativo.
    cantidad_base REAL NOT NULL,
    -- Costo por unidad base al momento del movimiento (kardex valorizado).
    costo_unitario_base REAL NOT NULL DEFAULT 0,
    -- Origen del movimiento para trazabilidad (ej. 'compra', 'venta', 'ajuste').
    referencia_tipo TEXT,
    referencia_id INTEGER,
    descripcion TEXT,
    fecha TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY(producto_id) REFERENCES productos(id),
    FOREIGN KEY(codigo_sede) REFERENCES sedes(codigo),
    CHECK (
        (tipo = 'entrada' AND cantidad_base > 0) OR
        (tipo = 'salida'  AND cantidad_base < 0) OR
        (tipo = 'ajuste')
    )
);

CREATE INDEX IF NOT EXISTS idx_mov_inv_producto_sede ON movimientos_inventario(producto_id, codigo_sede);
CREATE INDEX IF NOT EXISTS idx_mov_inv_referencia ON movimientos_inventario(referencia_tipo, referencia_id);
CREATE INDEX IF NOT EXISTS idx_mov_inv_fecha ON movimientos_inventario(fecha);

-- Stock derivado. Se puede materializar más adelante si el volumen lo exige
-- sin cambiar el modelo de datos.
CREATE VIEW IF NOT EXISTS stock_actual AS
SELECT producto_id, codigo_sede, SUM(cantidad_base) AS cantidad_base
FROM movimientos_inventario
GROUP BY producto_id, codigo_sede;

-- Configuración local del dispositivo.
-- Pares clave-valor para datos específicos de esta instalación que NO deben
-- vivir en la nube: ruta al certificado .p12, contraseña, etc.
-- Permite que la app funcione sin conexión a internet una vez configurada.
CREATE TABLE IF NOT EXISTS config_local (
    clave   TEXT PRIMARY KEY,
    valor   TEXT
);
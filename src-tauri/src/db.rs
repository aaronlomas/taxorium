use crate::emit;
use crate::models::tax_types::{DESTINO_AFECTACION_COMPRAS, TIPOS_AFECTACION_VENTAS};
use crate::models::branch::SEDES;
use crate::models::catalogs::{TIPOS_COMPROBANTE, TIPOS_OPERACION, TIPOS_PAGO};
use crate::models::currency::TIPO_MONEDA;
use crate::models::series::SERIES_DEFECTO;
use crate::models::units::UNITS;
use rusqlite::{params, Connection};
use rusqlite_migration::{Migrations, M};
use std::fs;
use tauri::{AppHandle, Manager};

pub(crate) fn obtener_migraciones() -> Migrations<'static> {
    Migrations::new(vec![
        M::up(include_str!("../migrations/01_esquema_inicial.sql")),
        // Migración 2: Amplía el CHECK constraint de estado_validez para incluir
        // 'anulado'. SQLite no permite ALTER COLUMN, por lo que se usa el patrón
        // estándar: renombrar → recrear → copiar → eliminar temporal.
        M::up(
            "PRAGMA foreign_keys = OFF;
             ALTER TABLE comprobantes RENAME TO _comprobantes_old;
             CREATE TABLE comprobantes (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 fecha_de_emision TEXT NOT NULL,
                 cliente TEXT NOT NULL,
                 numero_comprobante TEXT NOT NULL UNIQUE,
                 estado_validez TEXT NOT NULL DEFAULT 'registrado'
                     CHECK (estado_validez IN ('registrado', 'rechazado', 'aceptado', 'anulado')),
                 estado_pago TEXT NOT NULL DEFAULT 'pendiente'
                     CHECK (estado_pago IN ('pendiente', 'pagado')),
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
             INSERT INTO comprobantes SELECT * FROM _comprobantes_old;
             DROP TABLE _comprobantes_old;
             CREATE INDEX IF NOT EXISTS idx_comprobantes_numero ON comprobantes(numero_comprobante);
             CREATE INDEX IF NOT EXISTS idx_comprobantes_estado_validez ON comprobantes(estado_validez);
             PRAGMA foreign_keys = ON;",
        ),
        // Migración 3: Tabla anulaciones para almacenar historial, tickets y
        // CDRs devueltos por SUNAT al procesar una Comunicación de Baja o anulación.
        M::up(
            "DROP TABLE IF EXISTS anulaciones;
             CREATE TABLE anulaciones (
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
             CREATE INDEX IF NOT EXISTS idx_anulaciones_ticket ON anulaciones(ticket);",
        ),
        // Migración 4: cobranza (cuotas y abonos) y estado de pago 'parcial'.
        //
        // La migración 2 recrea `comprobantes` con el patrón rename→create→copy→drop.
        // SQLite reescribe las FK de las tablas hijas hacia `_comprobantes_old`, por
        // lo que aquí se reparan `comprobantes_detalles` y se recrean `cuotas`/`pagos`
        // (creadas por el esquema inicial) apuntando ya a la tabla definitiva.
        //
        // Para no volver a romper las FK de `anulaciones`, `comprobantes` se sustituye
        // con una tabla nueva + DROP + RENAME (no se renombra la tabla original). Las
        // claves foráneas se desactivan desde `run_migrations` antes de ejecutar las
        // migraciones, porque un PRAGMA dentro de la transacción no tendría efecto.
        M::up(
            r#"DROP TRIGGER IF EXISTS trg_pagos_comprobante_ai;
               DROP TRIGGER IF EXISTS trg_pagos_comprobante_au_old;
               DROP TRIGGER IF EXISTS trg_pagos_comprobante_au_new;
               DROP TRIGGER IF EXISTS trg_pagos_comprobante_ad;
               DROP TRIGGER IF EXISTS trg_pagos_cuota_ai;
               DROP TRIGGER IF EXISTS trg_pagos_cuota_au_old;
               DROP TRIGGER IF EXISTS trg_pagos_cuota_au_new;
               DROP TRIGGER IF EXISTS trg_pagos_cuota_ad;

               CREATE TABLE comprobantes_nuevo (
                   id INTEGER PRIMARY KEY AUTOINCREMENT,
                   fecha_de_emision TEXT NOT NULL,
                   cliente TEXT NOT NULL,
                   numero_comprobante TEXT NOT NULL UNIQUE,
                   estado_validez TEXT NOT NULL DEFAULT 'registrado'
                       CHECK (estado_validez IN ('registrado', 'rechazado', 'aceptado', 'anulado')),
                   estado_pago TEXT NOT NULL DEFAULT 'pendiente'
                       CHECK (estado_pago IN ('pendiente', 'parcial', 'pagado')),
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
               INSERT INTO comprobantes_nuevo (
                   id, fecha_de_emision, cliente, numero_comprobante, estado_validez,
                   estado_pago, xml_firmado, moneda, tipo_cambio, gravado, igv, total,
                   forma_pago, monto_neto_pendiente, fecha_vencimiento, estado, hash_cpe,
                   estado_sunat, codigo_cdr, descripcion_cdr, xml_cdr
               )
               SELECT
                   id, fecha_de_emision, cliente, numero_comprobante, estado_validez,
                   estado_pago, xml_firmado, moneda, tipo_cambio, gravado, igv, total,
                   forma_pago, monto_neto_pendiente, fecha_vencimiento, estado, hash_cpe,
                   estado_sunat, codigo_cdr, descripcion_cdr, xml_cdr
               FROM comprobantes;
               DROP TABLE comprobantes;
               ALTER TABLE comprobantes_nuevo RENAME TO comprobantes;
               CREATE INDEX IF NOT EXISTS idx_comprobantes_numero ON comprobantes(numero_comprobante);
               CREATE INDEX IF NOT EXISTS idx_comprobantes_estado_validez ON comprobantes(estado_validez);

               -- Reparar la FK de comprobantes_detalles (quedó apuntando a _comprobantes_old).
               CREATE TABLE comprobantes_detalles_nuevo (
                   id INTEGER PRIMARY KEY AUTOINCREMENT,
                   comprobante_id INTEGER NOT NULL,
                   producto_id INTEGER NOT NULL,
                   cantidad REAL NOT NULL CHECK (cantidad > 0),
                   precio_unitario REAL NOT NULL,
                   afectacion_venta TEXT NOT NULL,
                   igv REAL NOT NULL DEFAULT 0,
                   total REAL NOT NULL DEFAULT 0,
                   FOREIGN KEY(comprobante_id) REFERENCES comprobantes(id),
                   FOREIGN KEY(producto_id) REFERENCES productos(id),
                   FOREIGN KEY(afectacion_venta) REFERENCES afectaciones_venta(codigo)
               );
               INSERT INTO comprobantes_detalles_nuevo (
                   id, comprobante_id, producto_id, cantidad, precio_unitario,
                   afectacion_venta, igv, total
               )
               SELECT
                   id, comprobante_id, producto_id, cantidad, precio_unitario,
                   afectacion_venta, igv, total
               FROM comprobantes_detalles;
               DROP TABLE comprobantes_detalles;
               ALTER TABLE comprobantes_detalles_nuevo RENAME TO comprobantes_detalles;

               -- Recrear cobranza apuntando a la tabla comprobantes definitiva.
               DROP TABLE IF EXISTS pagos;
               DROP TABLE IF EXISTS cuotas;

               CREATE TABLE cuotas (
                   id INTEGER PRIMARY KEY AUTOINCREMENT,
                   comprobante_id INTEGER NOT NULL REFERENCES comprobantes(id),
                   numero INTEGER NOT NULL DEFAULT 1,
                   monto REAL NOT NULL CHECK (monto > 0),
                   fecha_vencimiento TEXT NOT NULL,
                   estado TEXT NOT NULL DEFAULT 'pendiente' CHECK (estado IN ('pendiente', 'pagado')),
                   UNIQUE (comprobante_id, numero)
               );

               CREATE TABLE pagos (
                   id INTEGER PRIMARY KEY AUTOINCREMENT,
                   comprobante_id INTEGER NOT NULL REFERENCES comprobantes(id),
                   cuota_id INTEGER REFERENCES cuotas(id) ON DELETE SET NULL,
                   monto REAL NOT NULL CHECK (monto > 0),
                   fecha_pago TEXT NOT NULL DEFAULT (datetime('now')),
                   metodo_pago TEXT NOT NULL CHECK (length(trim(metodo_pago)) > 0),
                   referencia TEXT,
                   nota TEXT
               );

               CREATE INDEX IF NOT EXISTS idx_cuotas_comprobante ON cuotas(comprobante_id);
               CREATE INDEX IF NOT EXISTS idx_cuotas_vencimiento ON cuotas(fecha_vencimiento, estado);
               CREATE INDEX IF NOT EXISTS idx_pagos_comprobante ON pagos(comprobante_id);
               CREATE INDEX IF NOT EXISTS idx_pagos_cuota ON pagos(cuota_id);
               CREATE INDEX IF NOT EXISTS idx_pagos_fecha ON pagos(fecha_pago);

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
               END;"#,
        ),
        // Migración 5: unifica `comprobantes.fecha_de_emision` en ISO 8601.
        //
        // Las versiones anteriores guardaban `DD/MM/YYYY [HH:MM]`, lo que rompía
        // filtros y agrupaciones cronológicas. Se conserva la hora si existe.
        M::up(
            "UPDATE comprobantes
                SET fecha_de_emision =
                    substr(fecha_de_emision, 7, 4) || '-' ||
                    substr(fecha_de_emision, 4, 2) || '-' ||
                    substr(fecha_de_emision, 1, 2) ||
                    CASE
                        WHEN length(fecha_de_emision) > 10
                        THEN substr(fecha_de_emision, 11)
                        ELSE ''
                    END
              WHERE fecha_de_emision LIKE '__/__/____%';",
        ),
    ])
}

#[cfg(test)]
mod tests {
    use super::asegurar_esquema_inventario;
    use super::obtener_migraciones;

    #[test]
    fn migraciones_validas() {
        let migraciones = obtener_migraciones();
        assert!(migraciones.validate().is_ok());
    }

    #[test]
    fn migraciones_aplican_en_memoria() {
        let migraciones = obtener_migraciones();
        let mut conn = rusqlite::Connection::open_in_memory().unwrap();
        migraciones.to_latest(&mut conn).unwrap();
    }

    #[test]
    fn migracion_normaliza_fechas_dd_mm_yyyy_a_iso() {
        let migraciones = obtener_migraciones();
        let mut conn = rusqlite::Connection::open_in_memory().unwrap();
        // Versión previa a la migración que normaliza fechas.
        migraciones.to_version(&mut conn, 4).unwrap();

        conn.execute(
            "INSERT INTO tipos_pago (codigo, descripcion) VALUES ('Contado', 'Pago al contado')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO comprobantes (fecha_de_emision, cliente, numero_comprobante, gravado, igv, total)
             VALUES ('03/11/2026 14:30', 'CLIENTE', 'F001-00000001', 100.0, 18.0, 118.0)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO comprobantes (fecha_de_emision, cliente, numero_comprobante, gravado, igv, total)
             VALUES ('2026-10-15', 'CLIENTE', 'F001-00000002', 50.0, 9.0, 59.0)",
            [],
        )
        .unwrap();

        migraciones.to_latest(&mut conn).unwrap();

        let con_hora: String = conn
            .query_row(
                "SELECT fecha_de_emision FROM comprobantes WHERE numero_comprobante = 'F001-00000001'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        let sin_hora: String = conn
            .query_row(
                "SELECT fecha_de_emision FROM comprobantes WHERE numero_comprobante = 'F001-00000002'",
                [],
                |row| row.get(0),
            )
            .unwrap();

        assert_eq!(con_hora, "2026-11-03 14:30");
        assert_eq!(sin_hora, "2026-10-15");
    }

    /// Regresión: bases creadas con una versión anterior del esquema ya no
    /// vuelven a ejecutar la migración inicial, así que las columnas nuevas de
    /// `movimientos_inventario` deben añadirse antes de crear sus índices/vista.
    #[test]
    fn repara_esquema_de_inventario_antiguo() {
        let conn = rusqlite::Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE productos (id INTEGER PRIMARY KEY, nombre TEXT NOT NULL);
             CREATE TABLE guias_remision (id INTEGER PRIMARY KEY);
             CREATE TABLE movimientos_inventario (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                producto_id INTEGER NOT NULL,
                codigo_sede TEXT NOT NULL DEFAULT '0000',
                tipo TEXT NOT NULL CHECK (tipo IN ('entrada', 'salida', 'ajuste')),
                cantidad_base REAL NOT NULL,
                costo_unitario_base REAL NOT NULL DEFAULT 0,
                referencia_tipo TEXT,
                referencia_id INTEGER,
                descripcion TEXT,
                fecha TEXT NOT NULL DEFAULT (datetime('now'))
             );
             INSERT INTO movimientos_inventario (producto_id, tipo, cantidad_base)
             VALUES (1, 'entrada', 5);",
        )
        .unwrap();

        asegurar_esquema_inventario(&conn).unwrap();

        let columnas = [
            "codigo_almacen",
            "codigo_tipo_operacion",
            "tipo_comprobante",
            "serie_comprobante",
            "numero_comprobante",
            "comprobante_id",
            "compra_id",
            "guia_remision_id",
        ];

        for columna in columnas {
            let existe: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM pragma_table_info('movimientos_inventario') WHERE name = ?1",
                    [columna],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(existe, 1, "falta la columna {columna}");
        }

        let existe_existencia: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM pragma_table_info('productos') WHERE name = 'codigo_tipo_existencia'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(existe_existencia, 1, "falta productos.codigo_tipo_existencia");

        // Las filas existentes reciben los valores por defecto.
        let (almacen, operacion): (String, String) = conn
            .query_row(
                "SELECT codigo_almacen, codigo_tipo_operacion FROM movimientos_inventario",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(almacen, "ALM-01");
        assert_eq!(operacion, "99");

        // La vista se recrea con la nueva estructura sin perder los datos.
        let total: f64 = conn
            .query_row("SELECT cantidad_base FROM stock_actual", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(total, 5.0);
    }

    #[test]
    fn tabla_anulaciones_funciona() {
        let migraciones = obtener_migraciones();
        let mut conn = rusqlite::Connection::open_in_memory().unwrap();
        migraciones.to_latest(&mut conn).unwrap();

        // Poblar catálogo requerido por FK de comprobantes
        conn.execute(
            "INSERT INTO tipos_pago (codigo, descripcion) VALUES ('Contado', 'Pago al contado')",
            [],
        )
        .unwrap();

        // Insertar comprobante de prueba
        conn.execute(
            "INSERT INTO comprobantes (fecha_de_emision, cliente, numero_comprobante, gravado, igv, total)
             VALUES ('2026-10-22', 'CLIENTE DE PRUEBA', 'F001-00000001', 100.0, 18.0, 118.0)",
            [],
        )
        .unwrap();
        let voucher_id = conn.last_insert_rowid();

        // Insertar anulación con CDR
        conn.execute(
            "INSERT INTO anulaciones (
                comprobante_id, tipo, motivo, id_baja, ticket,
                codigo_cdr, descripcion_cdr, xml_cdr, xml_baja_firmado
            ) VALUES (?1, 'baja', 'Error en el RUC', 'RA-20261022-1', '1234567890', '0', 'La baja ha sido aceptada', '<xml_cdr/>', '<xml_baja/>')",
            rusqlite::params![voucher_id],
        )
        .unwrap();

        // Verificar consulta
        let (tipo, motivo, ticket, codigo_cdr): (String, String, Option<String>, Option<String>) = conn
            .query_row(
                "SELECT tipo, motivo, ticket, codigo_cdr FROM anulaciones WHERE comprobante_id = ?1",
                rusqlite::params![voucher_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .unwrap();

        assert_eq!(tipo, "baja");
        assert_eq!(motivo, "Error en el RUC");
        assert_eq!(ticket.as_deref(), Some("1234567890"));
        assert_eq!(codigo_cdr.as_deref(), Some("0"));
    }

    #[test]
    fn migracion_repara_fk_de_detalles() {
        let migraciones = obtener_migraciones();
        let mut conn = rusqlite::Connection::open_in_memory().unwrap();
        migraciones.to_latest(&mut conn).unwrap();

        let tabla_padre: String = conn
            .query_row(
                "SELECT \"table\" FROM pragma_foreign_key_list('comprobantes_detalles')
                 WHERE \"from\" = 'comprobante_id'",
                [],
                |row| row.get(0),
            )
            .unwrap();

        assert_eq!(tabla_padre, "comprobantes");
    }

    #[test]
    fn cobranza_actualiza_estado_y_saldo() {
        let migraciones = obtener_migraciones();
        let mut conn = rusqlite::Connection::open_in_memory().unwrap();
        migraciones.to_latest(&mut conn).unwrap();
        conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();

        conn.execute(
            "INSERT INTO tipos_pago (codigo, descripcion) VALUES ('Credito', 'Pago al crédito')",
            [],
        )
        .unwrap();

        conn.execute(
            "INSERT INTO comprobantes (fecha_de_emision, cliente, numero_comprobante, estado_pago, total, forma_pago)
             VALUES ('2026-10-28', 'CLIENTE DE PRUEBA', 'F001-00000001', 'pendiente', 100.0, 'Credito')",
            [],
        )
        .unwrap();
        let comprobante_id = conn.last_insert_rowid();

        conn.execute(
            "INSERT INTO cuotas (comprobante_id, numero, monto, fecha_vencimiento)
             VALUES (?1, 1, 100.0, '2026-11-28')",
            rusqlite::params![comprobante_id],
        )
        .unwrap();
        let cuota_id = conn.last_insert_rowid();

        // Abono parcial: el total no cambia, el saldo y el estado sí.
        conn.execute(
            "INSERT INTO pagos (comprobante_id, cuota_id, monto, metodo_pago)
             VALUES (?1, ?2, 30.0, 'Efectivo')",
            rusqlite::params![comprobante_id, cuota_id],
        )
        .unwrap();

        let (estado, saldo): (String, f64) = conn
            .query_row(
                "SELECT estado_pago, monto_neto_pendiente FROM comprobantes WHERE id = ?1",
                rusqlite::params![comprobante_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(estado, "parcial");
        assert!((saldo - 70.0).abs() < f64::EPSILON);

        // Segundo abono imputado a la cuota: se completa la venta y la cuota.
        conn.execute(
            "INSERT INTO pagos (comprobante_id, cuota_id, monto, metodo_pago)
             VALUES (?1, ?2, 70.0, 'Yape')",
            rusqlite::params![comprobante_id, cuota_id],
        )
        .unwrap();

        let (estado, saldo): (String, f64) = conn
            .query_row(
                "SELECT estado_pago, monto_neto_pendiente FROM comprobantes WHERE id = ?1",
                rusqlite::params![comprobante_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        let estado_cuota: String = conn
            .query_row(
                "SELECT estado FROM cuotas WHERE id = ?1",
                rusqlite::params![cuota_id],
                |row| row.get(0),
            )
            .unwrap();

        assert_eq!(estado, "pagado");
        assert!(saldo.abs() < f64::EPSILON);
        assert_eq!(estado_cuota, "pagado");

        // Al eliminar el último abono, ambos estados se recalculan.
        conn.execute(
            "DELETE FROM pagos WHERE comprobante_id = ?1 AND monto = 70.0",
            rusqlite::params![comprobante_id],
        )
        .unwrap();

        let estado: String = conn
            .query_row(
                "SELECT estado_pago FROM comprobantes WHERE id = ?1",
                rusqlite::params![comprobante_id],
                |row| row.get(0),
            )
            .unwrap();
        let estado_cuota: String = conn
            .query_row(
                "SELECT estado FROM cuotas WHERE id = ?1",
                rusqlite::params![cuota_id],
                |row| row.get(0),
            )
            .unwrap();

        assert_eq!(estado, "parcial");
        assert_eq!(estado_cuota, "pendiente");
    }
}

pub fn init_db(app: &AppHandle, password: &str) -> Result<Connection, String> {
    let app_dir = app.path().app_data_dir().map_err(|e| {
        let msg = format!("No se pudo obtener el directorio de datos de la app: {e}");
        emit::error(app, "db", &msg);
        msg
    })?;

    if !app_dir.exists() {
        fs::create_dir_all(&app_dir).map_err(|e| e.to_string())?;
    }

    let db_path = app_dir.join("taxorium.db");
    let mut conn = Connection::open(&db_path).map_err(|e| e.to_string())?;

    conn.pragma_update(None, "key", &password)
        .map_err(|e| e.to_string())?;

    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA synchronous = NORMAL;
         PRAGMA foreign_keys = ON;",
    )
    .map_err(|e| e.to_string())?;

    // Validar encriptación
    conn.query_row("SELECT count(*) FROM sqlite_master", [], |_| Ok(()))
        .map_err(|_| "Clave de encriptación incorrecta".to_string())?;

    // Ejecutar migraciones y sembrados
    run_migrations(&mut conn, app)?;
    seed_monedas(&mut conn, app)?;
    seed_units(&mut conn, app)?;
    seed_sedes(&mut conn, app)?;
    seed_almacenes(&mut conn, app)?;
    seed_afectaciones(&mut conn, app)?;
    seed_tipos_operacion(&mut conn, app)?;
    seed_tipos_pago(&mut conn, app)?;
    seed_tipos_comprobante(&mut conn, app)?;
    seed_series(&mut conn, app)?;
    seed_restaurant(&mut conn, app)?;

    Ok(conn)
}

fn run_migrations(conn: &mut Connection, app: &AppHandle) -> Result<(), String> {
    let migraciones = obtener_migraciones();

    // Las migraciones recrean tablas (rename/create/copy/drop). Con las FK activas,
    // SQLite rechaza el DROP de una tabla padre que aún tiene filas hijas. El
    // `PRAGMA foreign_keys` dentro de una migración no tiene efecto porque cada
    // migración corre en su propia transacción, así que se desactiva aquí.
    conn.execute_batch("PRAGMA foreign_keys = OFF;")
        .map_err(|e| e.to_string())?;

    let resultado = migraciones.to_latest(conn);

    conn.execute_batch("PRAGMA foreign_keys = ON;")
        .map_err(|e| e.to_string())?;

    resultado.map_err(|e| {
        let msg = format!("Error ejecutando migraciones iniciales: {e}");
        emit::error(app, "db", &msg);
        msg
    })?;

    // Bases creadas con la primera versión del esquema no tienen esta columna.
    // `rusqlite_migration` ya marcó la migración inicial como aplicada, así que se
    // agrega de forma idempotente para no obligar a recrear la base.
    let ya_existe: bool = conn
        .query_row(
            "SELECT COUNT(*) FROM pragma_table_info('comprobantes') WHERE name = 'tipo_cambio'",
            [],
            |row| row.get::<_, i64>(0),
        )
        .map(|n| n > 0)
        .map_err(|e| e.to_string())?;

    if !ya_existe {
        conn.execute("ALTER TABLE comprobantes ADD COLUMN tipo_cambio REAL", [])
            .map_err(|e| e.to_string())?;
    }

    let tiene_forma_pago: bool = conn
        .query_row(
            "SELECT COUNT(*) FROM pragma_table_info('comprobantes') WHERE name = 'forma_pago'",
            [],
            |row| row.get::<_, i64>(0),
        )
        .map(|n| n > 0)
        .map_err(|e| e.to_string())?;

    if !tiene_forma_pago {
        conn.execute(
            "ALTER TABLE comprobantes ADD COLUMN forma_pago TEXT NOT NULL DEFAULT 'Contado'",
            [],
        )
        .map_err(|e| e.to_string())?;
    }

    let tiene_monto_pendiente: bool = conn
        .query_row(
            "SELECT COUNT(*) FROM pragma_table_info('comprobantes') WHERE name = 'monto_neto_pendiente'",
            [],
            |row| row.get::<_, i64>(0),
        )
        .map(|n| n > 0)
        .map_err(|e| e.to_string())?;

    if !tiene_monto_pendiente {
        conn.execute("ALTER TABLE comprobantes ADD COLUMN monto_neto_pendiente REAL", [])
            .map_err(|e| e.to_string())?;
    }

    let tiene_fecha_venc: bool = conn
        .query_row(
            "SELECT COUNT(*) FROM pragma_table_info('comprobantes') WHERE name = 'fecha_vencimiento'",
            [],
            |row| row.get::<_, i64>(0),
        )
        .map(|n| n > 0)
        .map_err(|e| e.to_string())?;

    if !tiene_fecha_venc {
        conn.execute("ALTER TABLE comprobantes ADD COLUMN fecha_vencimiento TEXT", [])
            .map_err(|e| e.to_string())?;
    }

    // Asegurar catálogos y tablas SUNAT para Inventario y GRE
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS tipos_operacion_kardex (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            codigo TEXT NOT NULL UNIQUE,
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

        CREATE TABLE IF NOT EXISTS motivos_traslado_gre (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            codigo TEXT NOT NULL UNIQUE,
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

        CREATE TABLE IF NOT EXISTS guias_remision (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            tipo_documento TEXT NOT NULL DEFAULT '09',
            serie TEXT NOT NULL,
            numero INTEGER NOT NULL,
            fecha_emision TEXT NOT NULL,
            fecha_inicio_traslado TEXT NOT NULL,
            codigo_motivo_traslado TEXT NOT NULL REFERENCES motivos_traslado_gre(codigo),
            descripcion_motivo TEXT,
            modalidad_traslado TEXT NOT NULL DEFAULT '02',
            peso_bruto_total REAL NOT NULL DEFAULT 0,
            unidad_peso TEXT NOT NULL DEFAULT 'KGM',
            numero_bultos INTEGER NOT NULL DEFAULT 1,
            codigo_sede_origen TEXT NOT NULL REFERENCES sedes(codigo),
            ubigeo_partida TEXT NOT NULL,
            direccion_partida TEXT NOT NULL,
            codigo_sede_destino TEXT REFERENCES sedes(codigo),
            ubigeo_llegada TEXT NOT NULL,
            direccion_llegada TEXT NOT NULL,
            destinatario_tipo_doc TEXT NOT NULL,
            destinatario_num_doc TEXT NOT NULL,
            destinatario_nombre TEXT NOT NULL,
            transportista_ruc TEXT,
            transportista_razon_social TEXT,
            vehiculo_placa TEXT,
            conductor_tipo_doc TEXT,
            conductor_num_doc TEXT,
            conductor_nombre TEXT,
            conductor_licencia TEXT,
            estado_envio TEXT NOT NULL DEFAULT 'borrador' CHECK (estado_envio IN ('borrador', 'emitido', 'enviado', 'aceptado', 'rechazado', 'anulado')),
            estado_sunat INTEGER NOT NULL DEFAULT 0,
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

        CREATE TABLE IF NOT EXISTS movimientos_inventario (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            producto_id INTEGER NOT NULL,
            codigo_sede TEXT NOT NULL DEFAULT '0000',
            codigo_almacen TEXT NOT NULL DEFAULT 'ALM-01',
            tipo TEXT NOT NULL CHECK (tipo IN ('entrada', 'salida', 'ajuste')),
            cantidad_base REAL NOT NULL,
            costo_unitario_base REAL NOT NULL DEFAULT 0,
            codigo_tipo_operacion TEXT NOT NULL DEFAULT '99' REFERENCES tipos_operacion_kardex(codigo),
            tipo_comprobante TEXT,
            serie_comprobante TEXT,
            numero_comprobante TEXT,
            comprobante_id INTEGER REFERENCES comprobantes(id),
            compra_id INTEGER REFERENCES compras(id),
            guia_remision_id INTEGER REFERENCES guias_remision(id),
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

        CREATE TABLE IF NOT EXISTS tipos_existencia (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            codigo TEXT NOT NULL UNIQUE,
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

        CREATE TABLE IF NOT EXISTS almacenes (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            codigo TEXT NOT NULL UNIQUE,
            codigo_sede TEXT NOT NULL DEFAULT '0000',
            nombre TEXT NOT NULL,
            direccion TEXT,
            es_principal BOOLEAN NOT NULL DEFAULT 0,
            activo BOOLEAN NOT NULL DEFAULT 1,
            FOREIGN KEY(codigo_sede) REFERENCES sedes(codigo)
        );

        CREATE TABLE IF NOT EXISTS producto_insumos (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            producto_id INTEGER NOT NULL REFERENCES productos(id),
            insumo_id INTEGER NOT NULL REFERENCES productos(id),
            cantidad REAL NOT NULL CHECK (cantidad > 0),
            codigo_unidad TEXT NOT NULL REFERENCES unidades(codigo),
            merma_porcentaje REAL NOT NULL DEFAULT 0,
            activo BOOLEAN NOT NULL DEFAULT 1,
            UNIQUE (producto_id, insumo_id)
        );
        CREATE INDEX IF NOT EXISTS idx_producto_insumos_prod ON producto_insumos(producto_id);
        CREATE INDEX IF NOT EXISTS idx_producto_insumos_insumo ON producto_insumos(insumo_id);

        CREATE TABLE IF NOT EXISTS ambientes_mesas (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            codigo_sede TEXT NOT NULL DEFAULT '0000',
            nombre TEXT NOT NULL,
            activo BOOLEAN NOT NULL DEFAULT 1,
            FOREIGN KEY(codigo_sede) REFERENCES sedes(codigo)
        );

        CREATE TABLE IF NOT EXISTS mesas (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            ambiente_id INTEGER NOT NULL REFERENCES ambientes_mesas(id),
            numero TEXT NOT NULL,
            capacidad INTEGER NOT NULL DEFAULT 4,
            estado TEXT NOT NULL DEFAULT 'libre' CHECK (estado IN ('libre', 'ocupada', 'reservada', 'cuenta_solicitada', 'sucia')),
            activo BOOLEAN NOT NULL DEFAULT 1,
            UNIQUE(ambiente_id, numero)
        );

        CREATE TABLE IF NOT EXISTS comandas (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            mesa_id INTEGER NOT NULL REFERENCES mesas(id),
            numero_comanda TEXT NOT NULL,
            numero_personas INTEGER NOT NULL DEFAULT 1,
            codigo_sede TEXT NOT NULL DEFAULT '0000',
            mozo TEXT,
            estado TEXT NOT NULL DEFAULT 'abierta' CHECK (estado IN ('abierta', 'en_preparacion', 'servida', 'facturada', 'anulada')),
            fecha_apertura TEXT NOT NULL DEFAULT (datetime('now')),
            fecha_cierre TEXT,
            comprobante_id INTEGER REFERENCES comprobantes(id),
            FOREIGN KEY(codigo_sede) REFERENCES sedes(codigo)
        );

        CREATE TABLE IF NOT EXISTS comandas_detalles (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            comanda_id INTEGER NOT NULL REFERENCES comandas(id),
            producto_id INTEGER NOT NULL REFERENCES productos(id),
            cantidad REAL NOT NULL CHECK (cantidad > 0),
            precio_unitario REAL NOT NULL DEFAULT 0,
            importe REAL NOT NULL DEFAULT 0,
            notas TEXT,
            estado TEXT NOT NULL DEFAULT 'pedido' CHECK (estado IN ('pedido', 'cocinando', 'servido', 'anulado'))
        );

        CREATE TABLE IF NOT EXISTS ventas_borrador (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            mesa_id INTEGER NOT NULL REFERENCES mesas(id),
            numero_venta TEXT NOT NULL,
            codigo_sede TEXT NOT NULL DEFAULT '0000',
            mozo TEXT,
            estado TEXT NOT NULL DEFAULT 'abierta' CHECK (estado IN ('abierta', 'en_preparacion', 'servida', 'cobrada', 'anulada')),
            fecha_apertura TEXT NOT NULL DEFAULT (datetime('now')),
            fecha_cierre TEXT,
            forma_pago TEXT NOT NULL DEFAULT 'contado' CHECK (forma_pago IN ('contado', 'credito')),
            total REAL NOT NULL DEFAULT 0,
            FOREIGN KEY(codigo_sede) REFERENCES sedes(codigo)
        );

        CREATE TABLE IF NOT EXISTS detalles_borrador (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            venta_borrador_id INTEGER NOT NULL REFERENCES ventas_borrador(id),
            producto_id INTEGER NOT NULL REFERENCES productos(id),
            cantidad REAL NOT NULL CHECK (cantidad > 0),
            precio_unitario REAL NOT NULL DEFAULT 0,
            importe REAL NOT NULL DEFAULT 0,
            notas_cocina TEXT,
            estado_producto TEXT NOT NULL DEFAULT 'pedido' CHECK (estado_producto IN ('pedido', 'en_cocina', 'entregado', 'anulado')),
            fecha_creacion TEXT NOT NULL DEFAULT (datetime('now'))
        );

        CREATE INDEX IF NOT EXISTS idx_mesas_ambiente ON mesas(ambiente_id);
        CREATE INDEX IF NOT EXISTS idx_comandas_mesa ON comandas(mesa_id);
        CREATE INDEX IF NOT EXISTS idx_comandas_estado ON comandas(estado);
        CREATE INDEX IF NOT EXISTS idx_comandas_detalles_comanda ON comandas_detalles(comanda_id);
        CREATE INDEX IF NOT EXISTS idx_ventas_borrador_mesa ON ventas_borrador(mesa_id);
        CREATE INDEX IF NOT EXISTS idx_ventas_borrador_estado ON ventas_borrador(estado);
        CREATE INDEX IF NOT EXISTS idx_detalles_borrador_venta ON detalles_borrador(venta_borrador_id);
        CREATE INDEX IF NOT EXISTS idx_detalles_borrador_estado ON detalles_borrador(estado_producto);",
    )
    .map_err(|e| e.to_string())?;

    // Reparar columnas de tablas que ya existían en versiones anteriores del
    // esquema. Debe ejecutarse después de crear las tablas nuevas y antes de los
    // índices/vistas que dependen de esas columnas.
    asegurar_esquema_inventario(conn)?;
    asegurar_esquema_restaurant(conn)?;

    Ok(())
}

/// Ajusta bases de datos creadas con versiones anteriores del esquema.
///
/// `rusqlite_migration` no vuelve a ejecutar migraciones ya aplicadas, por lo que
/// las columnas añadidas después a `01_esquema_inicial.sql` deben crearse aquí de
/// forma idempotente antes de construir los índices y la vista `stock_actual`.
fn asegurar_esquema_inventario(conn: &Connection) -> Result<(), String> {
    // Asegurar columnas nuevas en movimientos_inventario si ya existía la tabla
    let columnas_a_verificar = [
        ("codigo_tipo_operacion", "TEXT NOT NULL DEFAULT '99'"),
        ("codigo_almacen", "TEXT NOT NULL DEFAULT 'ALM-01'"),
        ("tipo_comprobante", "TEXT"),
        ("serie_comprobante", "TEXT"),
        ("numero_comprobante", "TEXT"),
        ("comprobante_id", "INTEGER"),
        ("compra_id", "INTEGER"),
        ("guia_remision_id", "INTEGER"),
    ];

    for (columna, def) in columnas_a_verificar {
        let existe: bool = conn
            .query_row(
                &format!(
                    "SELECT COUNT(*) FROM pragma_table_info('movimientos_inventario') WHERE name = '{}'",
                    columna
                ),
                [],
                |row| row.get::<_, i64>(0),
            )
            .map(|n| n > 0)
            .unwrap_or(false);

        if !existe {
            conn.execute(
                &format!(
                    "ALTER TABLE movimientos_inventario ADD COLUMN {} {}",
                    columna, def
                ),
                [],
            )
            .map_err(|e| e.to_string())?;
        }
    }

    // Asegurar columna codigo_tipo_existencia en productos
    let existe_col_existencia: bool = conn
        .query_row(
            "SELECT COUNT(*) FROM pragma_table_info('productos') WHERE name = 'codigo_tipo_existencia'",
            [],
            |row| row.get::<_, i64>(0),
        )
        .map(|n| n > 0)
        .unwrap_or(false);

    if !existe_col_existencia {
        conn.execute(
            "ALTER TABLE productos ADD COLUMN codigo_tipo_existencia TEXT NOT NULL DEFAULT '01'",
            [],
        )
        .map_err(|e| e.to_string())?;
    }

    // Asegurar columnas de vinculación con CPE en guias_remision
    let columnas_guias = [
        ("comprobante_id", "INTEGER"),
        ("compra_id", "INTEGER"),
        ("doc_relacionado_tipo", "TEXT"),
        ("doc_relacionado_serie", "TEXT"),
        ("doc_relacionado_numero", "TEXT"),
    ];

    for (columna, def) in columnas_guias {
        let existe: bool = conn
            .query_row(
                &format!(
                    "SELECT COUNT(*) FROM pragma_table_info('guias_remision') WHERE name = '{}'",
                    columna
                ),
                [],
                |row| row.get::<_, i64>(0),
            )
            .map(|n| n > 0)
            .unwrap_or(false);

        if !existe {
            conn.execute(
                &format!("ALTER TABLE guias_remision ADD COLUMN {} {}", columna, def),
                [],
            )
            .map_err(|e| e.to_string())?;
        }
    }

    // Los índices y la vista dependen de las columnas reparadas arriba; se crean
    // después de garantizar que existan también en bases de datos antiguas.
    conn.execute_batch(
        "CREATE INDEX IF NOT EXISTS idx_mov_inv_cpe ON movimientos_inventario(tipo_comprobante, serie_comprobante, numero_comprobante);
         CREATE INDEX IF NOT EXISTS idx_mov_inv_operacion ON movimientos_inventario(codigo_tipo_operacion);
         CREATE INDEX IF NOT EXISTS idx_mov_inv_almacen ON movimientos_inventario(codigo_almacen);
         DROP VIEW IF EXISTS stock_actual;
         CREATE VIEW stock_actual AS
         SELECT producto_id, codigo_sede, codigo_almacen, SUM(cantidad_base) AS cantidad_base
         FROM movimientos_inventario
         GROUP BY producto_id, codigo_sede, codigo_almacen;",
    )
    .map_err(|e| e.to_string())?;

    Ok(())
}

/// Ajusta bases de datos del módulo restaurant creadas con versiones anteriores del esquema.
///
/// Añade columnas faltantes de forma idempotente.
fn asegurar_esquema_restaurant(conn: &Connection) -> Result<(), String> {
    // mesas: añadir estado 'sucia' ya se maneja via CHECK en CREATE TABLE IF NOT EXISTS
    // pero para tablas existentes que no tienen la columna, usamos ALTER TABLE
    // (el CHECK no se puede alterar sin recrear la tabla, pero la columna sí se puede añadir)

    // comandas: columnas nuevas
    let columnas_comandas: &[(&str, &str)] = &[
        ("numero_personas", "INTEGER NOT NULL DEFAULT 1"),
        ("codigo_sede", "TEXT NOT NULL DEFAULT '0000'"),
    ];
    for (col, def) in columnas_comandas {
        let existe: bool = conn
            .query_row(
                &format!(
                    "SELECT COUNT(*) FROM pragma_table_info('comandas') WHERE name = '{}'",
                    col
                ),
                [],
                |row| row.get::<_, i64>(0),
            )
            .map(|n| n > 0)
            .unwrap_or(false);
        if !existe {
            conn.execute(
                &format!("ALTER TABLE comandas ADD COLUMN {} {}", col, def),
                [],
            )
            .map_err(|e| e.to_string())?;
        }
    }

    // comandas_detalles: columna importe
    let existe_importe: bool = conn
        .query_row(
            "SELECT COUNT(*) FROM pragma_table_info('comandas_detalles') WHERE name = 'importe'",
            [],
            |row| row.get::<_, i64>(0),
        )
        .map(|n| n > 0)
        .unwrap_or(false);
    if !existe_importe {
        conn.execute(
            "ALTER TABLE comandas_detalles ADD COLUMN importe REAL NOT NULL DEFAULT 0",
            [],
        )
        .map_err(|e| e.to_string())?;
    }

    // ventas_borrador y detalles_borrador: esquema draft para ventas asincrónicas
    let tablas_borrador = [
        (
            "ventas_borrador",
            "CREATE TABLE IF NOT EXISTS ventas_borrador (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                mesa_id INTEGER NOT NULL REFERENCES mesas(id),
                numero_venta TEXT NOT NULL,
                codigo_sede TEXT NOT NULL DEFAULT '0000',
                mozo TEXT,
                estado TEXT NOT NULL DEFAULT 'abierta' CHECK (estado IN ('abierta', 'en_preparacion', 'servida', 'cobrada', 'anulada')),
                fecha_apertura TEXT NOT NULL DEFAULT (datetime('now')),
                fecha_cierre TEXT,
                forma_pago TEXT NOT NULL DEFAULT 'contado' CHECK (forma_pago IN ('contado', 'credito')),
                total REAL NOT NULL DEFAULT 0,
                FOREIGN KEY(codigo_sede) REFERENCES sedes(codigo)
            )",
        ),
        (
            "detalles_borrador",
            "CREATE TABLE IF NOT EXISTS detalles_borrador (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                venta_borrador_id INTEGER NOT NULL REFERENCES ventas_borrador(id),
                producto_id INTEGER NOT NULL REFERENCES productos(id),
                cantidad REAL NOT NULL CHECK (cantidad > 0),
                precio_unitario REAL NOT NULL DEFAULT 0,
                importe REAL NOT NULL DEFAULT 0,
                notas_cocina TEXT,
                estado_producto TEXT NOT NULL DEFAULT 'pedido' CHECK (estado_producto IN ('pedido', 'en_cocina', 'entregado', 'anulado')),
                fecha_creacion TEXT NOT NULL DEFAULT (datetime('now'))
            )",
        ),
    ];

    for (nombre_tabla, ddl) in tablas_borrador {
        let existe_tabla: bool = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
                [nombre_tabla],
                |row| row.get::<_, i64>(0),
            )
            .map(|n| n > 0)
            .unwrap_or(false);

        if !existe_tabla {
            conn.execute_batch(ddl).map_err(|e| e.to_string())?;
        }
    }

    let columnas_borrador = [
        ("ventas_borrador", "codigo_sede", "TEXT NOT NULL DEFAULT '0000'"),
        ("ventas_borrador", "forma_pago", "TEXT NOT NULL DEFAULT 'contado'"),
        ("detalles_borrador", "notas_cocina", "TEXT"),
        ("detalles_borrador", "estado_producto", "TEXT NOT NULL DEFAULT 'pedido'"),
    ];

    for (tabla, columna, definicion) in columnas_borrador {
        let existe: bool = conn
            .query_row(
                &format!(
                    "SELECT COUNT(*) FROM pragma_table_info('{}') WHERE name = '{}'",
                    tabla, columna
                ),
                [],
                |row| row.get::<_, i64>(0),
            )
            .map(|n| n > 0)
            .unwrap_or(false);

        if !existe {
            conn.execute(
                &format!("ALTER TABLE {} ADD COLUMN {} {}", tabla, columna, definicion),
                [],
            )
            .map_err(|e| e.to_string())?;
        }
    }

    Ok(())
}

fn seed_monedas(conn: &mut Connection, app: &AppHandle) -> Result<(), String> {
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM monedas", [], |row| row.get(0))
        .unwrap_or(0);

    if count > 0 {
        return Ok(());
    }

    let tx = conn.transaction().map_err(|e| e.to_string())?;
    {
        let mut stmt = tx
            .prepare("INSERT INTO monedas (codigo, descripcion, simbolo) VALUES (?1, ?2, ?3)")
            .map_err(|e| e.to_string())?;

        for moneda in TIPO_MONEDA {
            stmt.execute(params![moneda.codigo, moneda.descripcion, moneda.simbolo])
                .map_err(|e| e.to_string())?;
        }
    }
    tx.commit().map_err(|e| e.to_string())?;

    emit::info(
        app,
        "db",
        format!("Se sembraron {} monedas", TIPO_MONEDA.len()),
    );
    Ok(())
}

fn seed_units(conn: &mut Connection, app: &AppHandle) -> Result<(), String> {
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM unidades", [], |row| row.get(0))
        .unwrap_or(0);

    if count > 0 {
        return Ok(());
    }

    let tx = conn.transaction().map_err(|e| e.to_string())?;
    {
        let mut stmt = tx
            .prepare("INSERT INTO unidades (codigo, descripcion, simbolo) VALUES (?1, ?2, ?3)")
            .map_err(|e| e.to_string())?;

        for unit in UNITS {
            stmt.execute(params![unit.codigo, unit.descripcion, unit.simbolo])
                .map_err(|e| e.to_string())?;
        }
    }
    tx.commit().map_err(|e| e.to_string())?;

    emit::info(app, "db", format!("Se sembraron {} unidades", UNITS.len()));
    Ok(())
}

fn seed_sedes(conn: &mut Connection, app: &AppHandle) -> Result<(), String> {
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM sedes", [], |row| row.get(0))
        .unwrap_or(0);

    if count > 0 {
        return Ok(());
    }

    let tx = conn.transaction().map_err(|e| e.to_string())?;
    {
        let mut stmt = tx
            .prepare("INSERT INTO sedes (codigo, label) VALUES (?1, ?2)")
            .map_err(|e| e.to_string())?;

        for sede in SEDES {
            stmt.execute(params![sede.codigo, sede.label])
                .map_err(|e| e.to_string())?;
        }
    }
    tx.commit().map_err(|e| e.to_string())?;

    emit::info(app, "db", format!("Se sembraron {} sedes", SEDES.len()));
    Ok(())
}

fn seed_almacenes(conn: &mut Connection, app: &AppHandle) -> Result<(), String> {
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM almacenes", [], |row| row.get(0))
        .unwrap_or(0);

    if count > 0 {
        return Ok(());
    }

    let tx = conn.transaction().map_err(|e| e.to_string())?;
    {
        let mut stmt = tx
            .prepare("INSERT INTO almacenes (codigo, codigo_sede, nombre, es_principal) VALUES (?1, ?2, ?3, ?4)")
            .map_err(|e| e.to_string())?;

        // Debe sembrarse después de `sedes`: el almacén principal referencia la
        // sede '0000' y el FK está activo durante la siembra.
        stmt.execute(params!["ALM-01", "0000", "Almacén Principal", 1])
            .map_err(|e| e.to_string())?;
    }
    tx.commit().map_err(|e| e.to_string())?;

    emit::info(app, "db", "Se sembró el almacén principal".to_string());
    Ok(())
}

fn seed_afectaciones(conn: &mut Connection, app: &AppHandle) -> Result<(), String> {
    // Se siembra con `INSERT OR IGNORE` y sin guarda de "tabla vacía" para que los
    // códigos añadidos después lleguen también a las bases de datos ya creadas, sin
    // duplicar los existentes.
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    {
        // 1. Sembrar Afectaciones de Venta
        let mut stmt_v = tx
            .prepare(
                "INSERT OR IGNORE INTO afectaciones_venta (codigo, descripcion) VALUES (?1, ?2)",
            )
            .map_err(|e| e.to_string())?;

        for item in TIPOS_AFECTACION_VENTAS {
            stmt_v
                .execute(params![item.codigo, item.descripcion])
                .map_err(|e| e.to_string())?;
        }

        // 2. Sembrar Afectaciones de Compra
        let mut stmt_c = tx
            .prepare(
                "INSERT OR IGNORE INTO afectaciones_compra (codigo, descripcion) VALUES (?1, ?2)",
            )
            .map_err(|e| e.to_string())?;

        for item in DESTINO_AFECTACION_COMPRAS {
            stmt_c
                .execute(params![item.codigo, item.descripcion])
                .map_err(|e| e.to_string())?;
        }
    }
    tx.commit().map_err(|e| e.to_string())?;

    emit::info(
        app,
        "db",
        "Se sembraron los catálogos de afectación de ventas y compras SUNAT".to_string(),
    );
    Ok(())
}

fn seed_tipos_operacion(conn: &mut Connection, app: &AppHandle) -> Result<(), String> {
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM tipos_operacion", [], |row| row.get(0))
        .unwrap_or(0);

    if count > 0 {
        return Ok(());
    }

    let tx = conn.transaction().map_err(|e| e.to_string())?;
    {
        let mut stmt = tx
            .prepare("INSERT INTO tipos_operacion (codigo, descripcion) VALUES (?1, ?2)")
            .map_err(|e| e.to_string())?;

        for item in TIPOS_OPERACION {
            stmt.execute(params![item.0, item.1])
                .map_err(|e| e.to_string())?;
        }
    }
    tx.commit().map_err(|e| e.to_string())?;

    emit::info(
        app,
        "db",
        format!("Se sembraron {} tipos de operación", TIPOS_OPERACION.len()),
    );
    Ok(())
}

fn seed_tipos_pago(conn: &mut Connection, app: &AppHandle) -> Result<(), String> {
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM tipos_pago", [], |row| row.get(0))
        .unwrap_or(0);

    if count > 0 {
        return Ok(());
    }

    let tx = conn.transaction().map_err(|e| e.to_string())?;
    {
        let mut stmt = tx
            .prepare("INSERT INTO tipos_pago (codigo, descripcion) VALUES (?1, ?2)")
            .map_err(|e| e.to_string())?;

        for item in TIPOS_PAGO {
            stmt.execute(params![item.0, item.1])
                .map_err(|e| e.to_string())?;
        }
    }
    tx.commit().map_err(|e| e.to_string())?;

    emit::info(
        app,
        "db",
        format!("Se sembraron {} tipos de pago", TIPOS_PAGO.len()),
    );
    Ok(())
}

fn seed_tipos_comprobante(conn: &mut Connection, app: &AppHandle) -> Result<(), String> {
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM tipos_comprobante", [], |row| {
            row.get(0)
        })
        .unwrap_or(0);

    if count > 0 {
        return Ok(());
    }

    let tx = conn.transaction().map_err(|e| e.to_string())?;
    {
        let mut stmt = tx
            .prepare("INSERT INTO tipos_comprobante (codigo, descripcion) VALUES (?1, ?2)")
            .map_err(|e| e.to_string())?;

        for item in TIPOS_COMPROBANTE {
            stmt.execute(params![item.0, item.1])
                .map_err(|e| e.to_string())?;
        }
    }
    tx.commit().map_err(|e| e.to_string())?;

    emit::info(
        app,
        "db",
        format!(
            "Se sembraron {} tipos de comprobante",
            TIPOS_COMPROBANTE.len()
        ),
    );
    Ok(())
}

fn seed_series(conn: &mut Connection, app: &AppHandle) -> Result<(), String> {
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM series", [], |row| row.get(0))
        .unwrap_or(0);

    if count > 0 {
        return Ok(());
    }

    let tx = conn.transaction().map_err(|e| e.to_string())?;
    {
        let mut stmt = tx
            .prepare(
                "INSERT INTO series (codigo, tipo_documento, numero_actual) VALUES (?1, ?2, ?3)",
            )
            .map_err(|e| e.to_string())?;

        for item in SERIES_DEFECTO {
            stmt.execute(params![item.0, item.1, 1])
                .map_err(|e| e.to_string())?;
        }
    }
    tx.commit().map_err(|e| e.to_string())?;

    emit::info(
        app,
        "db",
        format!("Se sembraron {} series por defecto", SERIES_DEFECTO.len()),
    );
    Ok(())
}

fn seed_restaurant(conn: &mut Connection, app: &AppHandle) -> Result<(), String> {
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM ambientes_mesas", [], |row| {
            row.get(0)
        })
        .unwrap_or(0);

    if count > 0 {
        return Ok(());
    }

    let tx = conn.transaction().map_err(|e| e.to_string())?;
    {
        // 1. Salón Principal
        tx.execute(
            "INSERT INTO ambientes_mesas (codigo_sede, nombre, activo) VALUES ('0000', 'Salón Principal', 1)",
            [],
        )
        .map_err(|e| e.to_string())?;
        let salon_id = tx.last_insert_rowid();

        for i in 1..=8 {
            tx.execute(
                "INSERT INTO mesas (ambiente_id, numero, capacidad, estado, activo) VALUES (?1, ?2, 4, 'libre', 1)",
                params![salon_id, i.to_string()],
            )
            .map_err(|e| e.to_string())?;
        }

        // 2. Terraza
        tx.execute(
            "INSERT INTO ambientes_mesas (codigo_sede, nombre, activo) VALUES ('0000', 'Terraza', 1)",
            [],
        )
        .map_err(|e| e.to_string())?;
        let terraza_id = tx.last_insert_rowid();

        for i in 101..=104 {
            tx.execute(
                "INSERT INTO mesas (ambiente_id, numero, capacidad, estado, activo) VALUES (?1, ?2, 4, 'libre', 1)",
                params![terraza_id, i.to_string()],
            )
            .map_err(|e| e.to_string())?;
        }
    }
    tx.commit().map_err(|e| e.to_string())?;

    emit::info(app, "db", "Se sembraron ambientes y mesas por defecto para pollería");
    Ok(())
}

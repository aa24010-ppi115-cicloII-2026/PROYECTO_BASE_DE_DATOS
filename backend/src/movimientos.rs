use chrono::{DateTime, SecondsFormat, Utc};
use serde::{Deserialize, Serialize};

use crate::{
    ApiError,
    productos::{Producto, Unidad, codigo_normalizado},
};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Clase {
    Entrada,
    Salida,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Motivo {
    InventarioInicial,
    Reposicion,
    Venta,
    Devolucion,
    Correccion,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NuevoMovimiento {
    pub operacion_id: String,
    pub codigo_producto: String,
    pub clase: Clase,
    pub unidad: Unidad,
    pub cantidad_milesimas: i64,
    pub motivo: Motivo,
    #[serde(default)]
    pub observacion: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Movimiento {
    #[serde(rename = "_id")]
    pub id: String,
    #[serde(rename = "_rev", skip_serializing_if = "Option::is_none")]
    pub revision: Option<String>,
    pub tipo: String,
    pub schema_version: u8,
    pub producto_id: String,
    pub clase: Clase,
    pub unidad: Unidad,
    pub cantidad_milesimas: i64,
    pub motivo: Motivo,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub observacion: String,
    pub actor_id: String,
    pub creado_en: String,
    #[serde(rename = "_conflicts", default, skip_serializing)]
    pub conflictos: Vec<String>,
}

pub fn operacion_normalizada(value: &str) -> Result<String, ApiError> {
    let id = value.trim().to_ascii_lowercase();
    if id.len() != 36
        || !id.bytes().enumerate().all(|(i, c)| {
            if [8, 13, 18, 23].contains(&i) {
                c == b'-'
            } else {
                c.is_ascii_hexdigit()
            }
        })
        || id == "00000000-0000-0000-0000-000000000000"
    {
        return Err(ApiError::validation(
            "operacion_id debe ser un UUID no nulo; reutilízalo al reintentar la misma operación.",
        ));
    }
    Ok(id)
}

fn validar_campos(
    clase: Clase,
    motivo: Motivo,
    unidad: Unidad,
    cantidad: i64,
    observacion: &str,
) -> Result<(), ApiError> {
    if !(1..=1_000_000_000).contains(&cantidad)
        || (matches!(unidad, Unidad::Unidad | Unidad::Bolsa) && cantidad % 1000 != 0)
    {
        return Err(ApiError::validation(
            "La cantidad debe ser positiva, hasta 1000000000 milésimas; bolsas y unidades requieren múltiplos de 1000.",
        ));
    }
    let compatible = match motivo {
        Motivo::Venta => clase == Clase::Salida,
        Motivo::Correccion => true,
        _ => clase == Clase::Entrada,
    };
    if !compatible {
        return Err(ApiError::validation(
            "Venta requiere salida; inventario inicial, reposición y devolución requieren entrada.",
        ));
    }
    if observacion.chars().count() > 500
        || observacion.chars().any(char::is_control)
        || (motivo == Motivo::Correccion && observacion.trim().is_empty())
    {
        return Err(ApiError::validation(
            "La observación admite hasta 500 caracteres sin controles y es obligatoria para correcciones.",
        ));
    }
    Ok(())
}

impl NuevoMovimiento {
    pub fn preparar(self) -> Result<Movimiento, ApiError> {
        let id = operacion_normalizada(&self.operacion_id)?;
        let codigo = codigo_normalizado(&self.codigo_producto)?;
        let observacion = self.observacion.trim().to_owned();
        validar_campos(
            self.clase,
            self.motivo,
            self.unidad,
            self.cantidad_milesimas,
            &observacion,
        )?;
        Ok(Movimiento {
            id: format!("movimiento:{id}"),
            revision: None,
            tipo: "movimiento".into(),
            schema_version: 1,
            producto_id: format!("producto:{codigo}"),
            clase: self.clase,
            unidad: self.unidad,
            cantidad_milesimas: self.cantidad_milesimas,
            motivo: self.motivo,
            observacion,
            // Identidad del acceso autenticado actual, nunca un actor proporcionado por el cliente.
            actor_id: "servicio:api-admin".into(),
            creado_en: Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true),
            conflictos: vec![],
        })
    }
}

impl Movimiento {
    pub fn comprobar_lectura(&self) -> Result<(), ApiError> {
        if !self.conflictos.is_empty() {
            return Err(ApiError::conflict(
                "conflicto_replicacion",
                "Hay un movimiento con revisiones en conflicto; requiere revisión.",
            ));
        }
        let id_valido = self
            .id
            .strip_prefix("movimiento:")
            .is_some_and(|id| operacion_normalizada(id).is_ok_and(|normal| normal == id));
        let producto_valido = self
            .producto_id
            .strip_prefix("producto:")
            .is_some_and(|code| codigo_normalizado(code).is_ok_and(|normal| normal == code));
        if self.tipo != "movimiento"
            || self.schema_version != 1
            || !id_valido
            || !producto_valido
            || self.actor_id.trim().is_empty()
            || DateTime::parse_from_rfc3339(&self.creado_en).is_err()
            || validar_campos(
                self.clase,
                self.motivo,
                self.unidad,
                self.cantidad_milesimas,
                &self.observacion,
            )
            .is_err()
        {
            return Err(ApiError::unavailable(
                "Un movimiento almacenado no cumple el modelo v1; revisa el historial.",
            ));
        }
        Ok(())
    }

    pub fn misma_operacion(&self, other: &Self) -> bool {
        self.id == other.id
            && self.producto_id == other.producto_id
            && self.clase == other.clase
            && self.unidad == other.unidad
            && self.cantidad_milesimas == other.cantidad_milesimas
            && self.motivo == other.motivo
            && self.observacion == other.observacion
            && self.actor_id == other.actor_id
    }

    pub fn validar_producto(&self, product: &Producto) -> Result<(), ApiError> {
        if self.producto_id != product.id || self.unidad != product.unidad {
            return Err(ApiError::validation(
                "La unidad del movimiento debe coincidir con la del producto.",
            ));
        }
        if !product.activo
            && !(self.clase == Clase::Entrada
                && matches!(self.motivo, Motivo::Devolucion | Motivo::Correccion))
        {
            return Err(ApiError::conflict(
                "producto_inactivo",
                "Un producto inactivo solo admite entradas de devolución o corrección.",
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Existencias {
    pub producto_id: String,
    pub codigo: String,
    pub unidad: Unidad,
    pub entradas_milesimas: i64,
    pub salidas_milesimas: i64,
    pub saldo_milesimas: i64,
    pub stock_minimo_milesimas: i64,
    pub alerta_stock_minimo: bool,
    pub cantidad_movimientos: u64,
}

impl Existencias {
    pub fn nuevas(product: &Producto) -> Self {
        Self {
            producto_id: product.id.clone(),
            codigo: product.codigo.clone(),
            unidad: product.unidad,
            entradas_milesimas: 0,
            salidas_milesimas: 0,
            saldo_milesimas: 0,
            stock_minimo_milesimas: product.stock_minimo_milesimas,
            alerta_stock_minimo: true,
            cantidad_movimientos: 0,
        }
    }

    pub fn agregar(&mut self, movement: &Movimiento) -> Result<(), ApiError> {
        movement.comprobar_lectura()?;
        if movement.producto_id != self.producto_id || movement.unidad != self.unidad {
            return Err(ApiError::unavailable(
                "El historial contiene un producto o unidad incompatible.",
            ));
        }
        let total = match movement.clase {
            Clase::Entrada => &mut self.entradas_milesimas,
            Clase::Salida => &mut self.salidas_milesimas,
        };
        *total = total
            .checked_add(movement.cantidad_milesimas)
            .ok_or_else(|| {
                ApiError::unavailable("El historial supera el límite de cálculo de existencias.")
            })?;
        self.cantidad_movimientos += 1;
        self.saldo_milesimas = self.entradas_milesimas - self.salidas_milesimas;
        self.alerta_stock_minimo = self.saldo_milesimas <= self.stock_minimo_milesimas;
        Ok(())
    }
}

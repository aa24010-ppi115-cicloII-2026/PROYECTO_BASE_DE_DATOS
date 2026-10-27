use std::collections::HashSet;

use chrono::{DateTime, Duration, SecondsFormat, Utc};
use serde::{Deserialize, Serialize};

use crate::{
    ApiError,
    couchdb::CouchDb,
    movimientos::operacion_normalizada,
    productos::{Unidad, codigo_normalizado},
};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NuevaLinea {
    pub codigo_producto: String,
    pub cantidad_milesimas: i64,
}

fn siete() -> u32 {
    7
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NuevaCotizacion {
    pub operacion_id: String,
    #[serde(default = "siete")]
    pub vigencia_dias: u32,
    pub lineas: Vec<NuevaLinea>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Linea {
    pub producto_id: String,
    pub codigo: String,
    pub descripcion: String,
    pub unidad: Unidad,
    pub cantidad_milesimas: i64,
    pub precio_unitario_centavos: i64,
    pub subtotal_centavos: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Cotizacion {
    #[serde(rename = "_id")]
    pub id: String,
    #[serde(rename = "_rev", skip_serializing_if = "Option::is_none")]
    pub revision: Option<String>,
    pub tipo: String,
    pub schema_version: u8,
    pub creado_en: String,
    pub valida_hasta: String,
    pub actor_id: String,
    pub moneda: String,
    pub lineas: Vec<Linea>,
    pub total_centavos: i64,
    #[serde(rename = "_conflicts", default, skip_serializing)]
    pub conflictos: Vec<String>,
}

pub fn incierta() -> ApiError {
    ApiError::unavailable(
        "No se pudo confirmar la cotización. Consulta o reintenta con el mismo operacion_id y contenido; no generes otra operación.",
    )
}

fn subtotal(cantidad: i64, precio: i64, unidad: Unidad) -> Result<i64, ApiError> {
    if !(1..=1_000_000_000).contains(&cantidad)
        || !(0..=100_000_000).contains(&precio)
        || (matches!(unidad, Unidad::Bolsa | Unidad::Unidad) && cantidad % 1000 != 0)
    {
        return Err(ApiError::validation(
            "Revisa cantidad y precio: bolsas y unidades requieren múltiplos de 1000; la cantidad debe ser positiva y hasta 1000000000 milésimas.",
        ));
    }
    // Límites anteriores garantizan que producto y redondeo caben en i64.
    Ok((cantidad * precio + 500) / 1000)
}

impl NuevaCotizacion {
    pub fn normalizar(mut self) -> Result<Self, ApiError> {
        self.operacion_id = operacion_normalizada(&self.operacion_id)?;
        if !(1..=30).contains(&self.vigencia_dias) || !(1..=100).contains(&self.lineas.len()) {
            return Err(ApiError::validation(
                "La cotización requiere de 1 a 100 líneas y vigencia de 1 a 30 días.",
            ));
        }
        let mut codigos = HashSet::new();
        for linea in &mut self.lineas {
            linea.codigo_producto = codigo_normalizado(&linea.codigo_producto)?;
            if !codigos.insert(linea.codigo_producto.clone())
                || !(1..=1_000_000_000).contains(&linea.cantidad_milesimas)
            {
                return Err(ApiError::validation(
                    "No repitas productos; cada cantidad debe estar entre 1 y 1000000000 milésimas.",
                ));
            }
        }
        Ok(self)
    }

    pub fn comprobar_reintento(&self, saved: &Cotizacion, actor: &str) -> Result<(), ApiError> {
        let creado =
            DateTime::parse_from_rfc3339(&saved.creado_en).map_err(|_| ApiError::database())?;
        let hasta =
            DateTime::parse_from_rfc3339(&saved.valida_hasta).map_err(|_| ApiError::database())?;
        if saved.id != format!("cotizacion:{}", self.operacion_id)
            || saved.actor_id != actor
            || hasta - creado != Duration::days(self.vigencia_dias.into())
            || saved.lineas.len() != self.lineas.len()
            || !saved.lineas.iter().zip(&self.lineas).all(|(a, b)| {
                a.codigo == b.codigo_producto && a.cantidad_milesimas == b.cantidad_milesimas
            })
        {
            return Err(ApiError::conflict(
                "operacion_reutilizada",
                "Este operacion_id ya se utilizó con otro contenido; la cotización original se conserva.",
            ));
        }
        Ok(())
    }

    pub async fn emitir(self, db: &CouchDb, actor: &str) -> Result<(Cotizacion, bool), ApiError> {
        let input = self.normalizar()?;
        let id = format!("cotizacion:{}", input.operacion_id);
        // Antes de consultar precios: un reintento conserva la emisión original,
        // aunque el catálogo haya cambiado o el producto ahora esté inactivo.
        if let Some(saved) = db.cotizacion(&id).await? {
            input.comprobar_reintento(&saved, actor)?;
            return Ok((saved, false));
        }
        let mut lineas = Vec::with_capacity(input.lineas.len());
        let mut total = 0;
        for requested in &input.lineas {
            let product = db.get(&requested.codigo_producto).await?;
            if !product.activo {
                return Err(ApiError::conflict(
                    "producto_inactivo",
                    "Un producto inactivo no admite nuevas cotizaciones.",
                ));
            }
            let amount = subtotal(
                requested.cantidad_milesimas,
                product.precio_centavos,
                product.unidad,
            )?;
            total += amount;
            if total > 1_000_000_000_000 {
                return Err(ApiError::validation(
                    "El total máximo es 1000000000000 centavos.",
                ));
            }
            lineas.push(Linea {
                producto_id: product.id,
                codigo: product.codigo,
                descripcion: product.descripcion,
                unidad: product.unidad,
                cantidad_milesimas: requested.cantidad_milesimas,
                precio_unitario_centavos: product.precio_centavos,
                subtotal_centavos: amount,
            });
        }
        let now = Utc::now();
        let quote = Cotizacion {
            id,
            revision: None,
            tipo: "cotizacion".into(),
            schema_version: 1,
            creado_en: now.to_rfc3339_opts(SecondsFormat::Millis, true),
            valida_hasta: (now + Duration::days(input.vigencia_dias.into()))
                .to_rfc3339_opts(SecondsFormat::Millis, true),
            actor_id: actor.to_owned(),
            moneda: "USD".into(),
            lineas,
            total_centavos: total,
            conflictos: vec![],
        };
        quote.comprobar_lectura()?;
        let (saved, created) = db.guardar_cotizacion(&quote).await?;
        input.comprobar_reintento(&saved, actor)?;
        Ok((saved, created))
    }
}

impl Cotizacion {
    pub fn comprobar_lectura(&self) -> Result<(), ApiError> {
        if !self.conflictos.is_empty() {
            return Err(ApiError::conflict(
                "conflicto_replicacion",
                "Hay una cotización con revisiones en conflicto; requiere revisión.",
            ));
        }
        let invalid = || {
            ApiError::unavailable(
                "La cotización almacenada no cumple el modelo v1; requiere revisión.",
            )
        };
        let creado = DateTime::parse_from_rfc3339(&self.creado_en).map_err(|_| invalid())?;
        let hasta = DateTime::parse_from_rfc3339(&self.valida_hasta).map_err(|_| invalid())?;
        if self.tipo != "cotizacion"
            || self.schema_version != 1
            || self.moneda != "USD"
            || self.actor_id.trim().is_empty()
            || !(1..=100).contains(&self.lineas.len())
            || hasta <= creado
            || hasta - creado > Duration::days(30)
            || !self
                .id
                .strip_prefix("cotizacion:")
                .is_some_and(|id| operacion_normalizada(id).is_ok_and(|normal| normal == id))
        {
            return Err(invalid());
        }
        let mut seen = HashSet::new();
        let mut total = 0;
        for line in &self.lineas {
            if !codigo_normalizado(&line.codigo).is_ok_and(|code| code == line.codigo)
                || line.producto_id != format!("producto:{}", line.codigo)
                || !seen.insert(&line.codigo)
                || line.descripcion.trim().is_empty()
                || line.descripcion.chars().count() > 160
                || line.descripcion.chars().any(char::is_control)
                || subtotal(
                    line.cantidad_milesimas,
                    line.precio_unitario_centavos,
                    line.unidad,
                )
                .map_err(|_| invalid())?
                    != line.subtotal_centavos
            {
                return Err(invalid());
            }
            total += line.subtotal_centavos;
        }
        if total > 1_000_000_000_000 || total != self.total_centavos {
            return Err(invalid());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn redondea_por_linea_y_respeta_limites() {
        assert_eq!(subtotal(1250, 125, Unidad::Metro).unwrap(), 156);
        assert_eq!(subtotal(1500, 1, Unidad::Metro).unwrap(), 2);
        assert_eq!(subtotal(1499, 1, Unidad::Metro).unwrap(), 1);
        assert_eq!(subtotal(1000, 0, Unidad::Unidad).unwrap(), 0);
        assert!(subtotal(1250, 125, Unidad::Bolsa).is_err());
        assert!(subtotal(i64::MAX, i64::MAX, Unidad::Metro).is_err());
        assert!(subtotal(0, 125, Unidad::Metro).is_err());
        assert!(subtotal(1000, -1, Unidad::Metro).is_err());
    }
}

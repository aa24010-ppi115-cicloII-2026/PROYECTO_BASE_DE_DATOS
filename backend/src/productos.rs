use chrono::{SecondsFormat, Utc};
use serde::{Deserialize, Serialize};
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

use crate::ApiError;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Unidad {
    Unidad,
    Bolsa,
    Metro,
    Libra,
    Galon,
}

/// Solo los campos que el administrador puede proporcionar.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NuevoProducto {
    pub codigo: String,
    pub descripcion: String,
    pub unidad: Unidad,
    pub precio_centavos: i64,
    pub stock_minimo_milesimas: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Producto {
    #[serde(rename = "_id")]
    pub id: String,
    #[serde(rename = "_rev", skip_serializing_if = "Option::is_none")]
    pub revision: Option<String>,
    pub tipo: String,
    pub schema_version: u8,
    pub codigo: String,
    pub descripcion: String,
    pub descripcion_busqueda: String,
    pub unidad: Unidad,
    pub moneda: String,
    pub precio_centavos: i64,
    pub stock_minimo_milesimas: i64,
    pub activo: bool,
    pub creado_en: String,
    pub actualizado_en: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub creado_por: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actualizado_por: Option<String>,
    #[serde(rename = "_conflicts", default, skip_serializing)]
    pub conflictos: Vec<String>,
}

pub fn codigo_normalizado(value: &str) -> Result<String, ApiError> {
    let code = value.trim().to_ascii_uppercase();
    if code.is_empty()
        || code.len() > 32
        || !code.as_bytes()[0].is_ascii_alphanumeric()
        || !code
            .bytes()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == b'-')
    {
        return Err(ApiError::validation(
            "El código debe tener de 1 a 32 letras, números o guiones y comenzar con letra o número.",
        ));
    }
    Ok(code)
}

pub fn normalizar_busqueda(value: &str) -> String {
    value
        .nfkd()
        .filter(|c| !is_combining_mark(*c))
        .collect::<String>()
        .to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

impl NuevoProducto {
    pub fn preparar(self) -> Result<Producto, ApiError> {
        let codigo = codigo_normalizado(&self.codigo)?;
        let descripcion = self.descripcion.trim().to_owned();
        if descripcion.is_empty()
            || descripcion.chars().count() > 160
            || descripcion.chars().any(char::is_control)
        {
            return Err(ApiError::validation(
                "La descripción debe tener de 1 a 160 caracteres sin caracteres de control.",
            ));
        }
        if !(0..=100_000_000).contains(&self.precio_centavos) {
            return Err(ApiError::validation(
                "El precio debe estar entre 0 y 100000000 centavos.",
            ));
        }
        if !(0..=1_000_000_000).contains(&self.stock_minimo_milesimas) {
            return Err(ApiError::validation(
                "El stock mínimo debe estar entre 0 y 1000000000 milésimas.",
            ));
        }
        if matches!(self.unidad, Unidad::Unidad | Unidad::Bolsa)
            && self.stock_minimo_milesimas % 1000 != 0
        {
            return Err(ApiError::validation(
                "Las bolsas y unidades requieren cantidades enteras: múltiplos de 1000 milésimas.",
            ));
        }
        let descripcion_busqueda = normalizar_busqueda(&descripcion);
        if descripcion_busqueda.is_empty() || descripcion_busqueda.chars().count() > 320 {
            return Err(ApiError::validation(
                "La descripción normalizada debe tener entre 1 y 320 caracteres.",
            ));
        }
        let now = Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true);
        Ok(Producto {
            id: format!("producto:{codigo}"),
            revision: None,
            tipo: "producto".into(),
            schema_version: 1,
            codigo,
            descripcion,
            descripcion_busqueda,
            unidad: self.unidad,
            moneda: "USD".into(),
            precio_centavos: self.precio_centavos,
            stock_minimo_milesimas: self.stock_minimo_milesimas,
            activo: true,
            creado_en: now.clone(),
            actualizado_en: now,
            creado_por: None,
            actualizado_por: None,
            conflictos: vec![],
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EditarProducto {
    pub revision: String,
    pub descripcion: String,
    pub precio_centavos: i64,
    pub stock_minimo_milesimas: i64,
    pub activo: bool,
}
impl EditarProducto {
    pub fn aplicar(self, mut product: Producto, actor: &str) -> Result<Producto, ApiError> {
        if self.revision.is_empty() || self.revision.len() > 128 {
            return Err(ApiError::validation(
                "Envía la revisión actual del producto.",
            ));
        }
        if product.revision.as_deref() != Some(&self.revision) {
            return Err(ApiError::conflict(
                "revision_desactualizada",
                "El producto cambió; vuelve a consultarlo antes de editar.",
            ));
        }
        let checked = NuevoProducto {
            codigo: product.codigo.clone(),
            descripcion: self.descripcion,
            unidad: product.unidad,
            precio_centavos: self.precio_centavos,
            stock_minimo_milesimas: self.stock_minimo_milesimas,
        }
        .preparar()?;
        product.descripcion = checked.descripcion;
        product.descripcion_busqueda = checked.descripcion_busqueda;
        product.precio_centavos = checked.precio_centavos;
        product.stock_minimo_milesimas = checked.stock_minimo_milesimas;
        product.activo = self.activo;
        product.actualizado_en = checked.actualizado_en;
        product.actualizado_por = Some(actor.to_owned());
        Ok(product)
    }
}

impl Producto {
    pub fn comprobar_lectura(&self) -> Result<(), ApiError> {
        if !self.conflictos.is_empty() {
            return Err(ApiError::conflict(
                "conflicto_replicacion",
                "Hay un producto con revisiones en conflicto; requiere revisión.",
            ));
        }
        if self.tipo != "producto"
            || self.schema_version != 1
            || self.id != format!("producto:{}", self.codigo)
            || self.moneda != "USD"
        {
            return Err(ApiError::unavailable(
                "El documento almacenado no corresponde al modelo de producto v1.",
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn input() -> NuevoProducto {
        NuevoProducto {
            codigo: " cem-001 ".into(),
            descripcion: " Cemento gris ".into(),
            unidad: Unidad::Bolsa,
            precio_centavos: 925,
            stock_minimo_milesimas: 10000,
        }
    }
    #[test]
    fn normaliza_y_genera_datos_del_servidor() {
        let p = input().preparar().unwrap();
        assert_eq!(p.id, "producto:CEM-001");
        assert_eq!(p.descripcion, "Cemento gris");
        assert_eq!(p.moneda, "USD");
        assert!(p.activo);
        assert_eq!(p.creado_en, p.actualizado_en);
        assert!(p.revision.is_none());
    }
    #[test]
    fn busca_sin_tildes_y_con_espacios_normalizados() {
        assert_eq!(
            normalizar_busqueda("  CABLE   ELÉCTRICO  "),
            "cable electrico"
        );
        assert_eq!(normalizar_busqueda("PIN\u{303}ATA"), "pinata");
    }
    #[test]
    fn rechaza_codigos_que_podrian_cambiar_la_ruta() {
        for code in ["", "../_users", "A/B", "-ABC", "Ñ-1", "A B", "A?x=1"] {
            assert!(codigo_normalizado(code).is_err(), "{code}");
        }
        assert!(codigo_normalizado(&"A".repeat(33)).is_err());
    }
    #[test]
    fn comprueba_limites_y_unidades() {
        for price in [-1, 100_000_001] {
            let mut i = input();
            i.precio_centavos = price;
            assert!(i.preparar().is_err());
        }
        for quantity in [-1, 1500, 1_000_000_001] {
            let mut i = input();
            i.stock_minimo_milesimas = quantity;
            assert!(i.preparar().is_err());
        }
        let mut i = input();
        i.unidad = Unidad::Metro;
        i.stock_minimo_milesimas = 1250;
        assert!(i.preparar().is_ok());
    }
    #[test]
    fn rechaza_descripciones_vacias_largas_y_control() {
        for desc in [
            " ".into(),
            "x".repeat(161),
            "algo\nmas".into(),
            "\u{301}".into(),
        ] {
            let mut i = input();
            i.descripcion = desc;
            assert!(i.preparar().is_err());
        }
        let mut i = input();
        i.descripcion = "á".repeat(160);
        assert!(i.preparar().is_ok());
    }
    #[test]
    fn no_admite_campos_calculados_ni_decimales() {
        let valid = serde_json::json!({"codigo":"A", "descripcion":"Algo", "unidad":"unidad", "precio_centavos":1, "stock_minimo_milesimas":0});
        for field in ["_id", "stock_actual", "creado_en", "activo", "moneda"] {
            let mut v = valid.clone();
            v[field] = serde_json::json!("forzado");
            assert!(serde_json::from_value::<NuevoProducto>(v).is_err());
        }
        let mut v = valid;
        v["precio_centavos"] = serde_json::json!(9.25);
        assert!(serde_json::from_value::<NuevoProducto>(v).is_err());
    }
    #[test]
    fn no_oculta_conflictos_de_replicacion() {
        let mut p = input().preparar().unwrap();
        p.conflictos.push("2-otro".into());
        assert!(p.comprobar_lectura().is_err());
    }
}

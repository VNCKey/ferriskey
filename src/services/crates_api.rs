//! Cliente mínimo de la API pública de crates.io.

use std::fmt;

use serde::de::DeserializeOwned;

use crate::core::crate_registry::{
    CrateApiItem, CrateFullDetailResponse, CratesApiResponse, SummaryApiResponse,
};

const API: &str = "https://crates.io/api/v1";
/// crates.io exige que los clientes automáticos se identifiquen.
const USER_AGENT: &str = "FerrisPE-Desktop/0.1 (learning-rust-platform)";
const RESULTADOS_POR_BUSQUEDA: usize = 10;

#[derive(Debug)]
pub enum CratesApiError {
    /// La petición no llegó a completarse (red, DNS, código HTTP de error…).
    Request(String),
    /// La respuesta llegó, pero no tenía la forma esperada.
    InvalidJson,
}

impl fmt::Display for CratesApiError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Request(message) => formatter.write_str(message),
            Self::InvalidJson => {
                formatter.write_str("No se pudo interpretar la respuesta JSON de Crates.io.")
            }
        }
    }
}

impl std::error::Error for CratesApiError {}

fn get_json<T: DeserializeOwned>(url: &str) -> Result<T, CratesApiError> {
    let mut response = ureq::get(url)
        .header("User-Agent", USER_AGENT)
        .call()
        .map_err(|error| CratesApiError::Request(error.to_string()))?;
    response
        .body_mut()
        .read_json()
        .map_err(|_| CratesApiError::InvalidJson)
}

/// Portada de crates.io: novedades, más descargados, categorías y keywords.
pub fn summary() -> Result<SummaryApiResponse, CratesApiError> {
    get_json(&format!("{API}/summary"))
}

/// Busca crates por texto libre.
pub fn search(query: &str) -> Result<Vec<CrateApiItem>, CratesApiError> {
    let url = search_url(query);
    get_json::<CratesApiResponse>(&url).map(|response| response.crates)
}

/// Ficha completa de un crate: versiones, keywords y categorías.
pub fn detail(crate_id: &str) -> Result<CrateFullDetailResponse, CratesApiError> {
    get_json(&format!("{API}/crates/{crate_id}"))
}

fn search_url(query: &str) -> String {
    let encoded = query.trim().replace(' ', "+");
    format!("{API}/crates?q={encoded}&per_page={RESULTADOS_POR_BUSQUEDA}")
}

#[cfg(test)]
mod tests {
    use super::search_url;

    #[test]
    fn search_url_joins_words_with_plus() {
        assert_eq!(
            search_url("  http client "),
            "https://crates.io/api/v1/crates?q=http+client&per_page=10"
        );
    }
}

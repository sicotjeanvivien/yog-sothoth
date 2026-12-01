//! The resource `protocols`: the catalogue, and the name every response gives a protocol.

mod catalog;
mod catalog_page;
mod protocol_response;

pub(crate) use catalog::ProtocolCatalogResponse;
pub(crate) use catalog_page::ProtocolCatalogPageResponse;
pub(in crate::http::dto::response) use protocol_response::ProtocolResponse;

use async_trait::async_trait;

use crate::models::product::Product;

/// Upper bound for a single barcode and for one search request.
pub const MAX_BARCODE_LEN: usize = 64;
pub const MAX_PRODUCT_BATCH: usize = 100;

#[derive(Debug)]
pub enum ProductTraitError {
    NotFound,
    DatabaseError(String),
}

#[async_trait]
pub trait ProductTrait: Send + Sync {
    async fn get_product_info(&self, barcode: String) -> Result<Product, ProductTraitError>;
    async fn get_products_info(&self, barcodes: Vec<String>) -> Result<Vec<Product>, ProductTraitError>;
}
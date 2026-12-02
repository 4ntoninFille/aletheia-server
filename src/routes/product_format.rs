use serde::Deserialize;

use crate::db::product_trait::{MAX_BARCODE_LEN, MAX_PRODUCT_BATCH};

#[derive(Deserialize)]
pub struct SearchPayload {
    pub products: Vec<String>,
}

pub fn validate_barcode(code: &str) -> Result<(), &'static str> {
    if code.is_empty() || code.len() > MAX_BARCODE_LEN {
        return Err("invalid barcode");
    }
    if !code.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return Err("invalid barcode");
    }
    Ok(())
}

pub fn validate_barcodes(codes: &[String]) -> Result<(), &'static str> {
    if codes.len() > MAX_PRODUCT_BATCH {
        return Err("too many products");
    }
    for code in codes {
        validate_barcode(code)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_ean13() {
        assert!(validate_barcode("3017620422003").is_ok());
    }

    #[test]
    fn rejects_empty_oversized_and_operators() {
        assert!(validate_barcode("").is_err());
        assert!(validate_barcode(&"1".repeat(MAX_BARCODE_LEN + 1)).is_err());
        assert!(validate_barcode("{\"$gt\":\"\"}").is_err());
        assert!(validate_barcode("3017 620").is_err());
    }

    #[test]
    fn caps_search_batch() {
        let ok = vec!["3017620422003".to_string(); MAX_PRODUCT_BATCH];
        assert!(validate_barcodes(&ok).is_ok());
        let mut too_many = ok;
        too_many.push("3017620422003".to_string());
        assert_eq!(validate_barcodes(&too_many), Err("too many products"));
    }
}

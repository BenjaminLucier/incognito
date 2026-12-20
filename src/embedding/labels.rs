//! Mapping from model-specific token-classification labels to crate entity types.

use crate::EntityType;

use super::spec::ModelId;

/// Map a bare model label (without its `B-`/`I-` prefix) to a crate entity type.
///
/// Labels that are outside the crate's canonical entity namespace return `None`; their spans are
/// ignored by the embedding detector.
pub(crate) fn map_label(_model: ModelId, bare_label: &str) -> Option<EntityType> {
    map_gravitee(bare_label)
}

fn map_gravitee(label: &str) -> Option<EntityType> {
    let normalized = label.to_ascii_uppercase();
    match normalized.as_str() {
        "PERSON" => Some(EntityType::PERSON),
        "LOCATION" => Some(EntityType::LOCATION),
        "DATE_TIME" => Some(EntityType::DATE),
        "PASSWORD" => Some(EntityType::SECRET),
        "US_BANK_NUMBER" | "US_DRIVER_LICENSE" | "US_ITIN" | "US_LICENSE_PLATE" | "US_PASSPORT" => {
            Some(EntityType::ID)
        }
        "EMAIL_ADDRESS" => Some(EntityType::EMAIL_ADDRESS),
        "CREDIT_CARD" => Some(EntityType::CREDIT_CARD),
        "IBAN_CODE" => Some(EntityType::IBAN_CODE),
        "IP_ADDRESS" => Some(EntityType::IP_ADDRESS),
        "MAC_ADDRESS" => Some(EntityType::MAC_ADDRESS),
        "US_SSN" => Some(EntityType::US_SSN),
        "PHONE_NUMBER" => Some(EntityType::PHONE_NUMBER),
        "URL" => Some(EntityType::URL),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_known_labels_and_drops_out_of_scope_ones() {
        assert_eq!(
            map_label(ModelId::GraviteeBertSmall, "PERSON"),
            Some(EntityType::PERSON)
        );
        assert_eq!(
            map_label(ModelId::GraviteeBertSmall, "DATE_TIME"),
            Some(EntityType::DATE)
        );
        assert_eq!(
            map_label(ModelId::GraviteeBertSmall, "US_DRIVER_LICENSE"),
            Some(EntityType::ID)
        );
        assert_eq!(map_label(ModelId::GraviteeBertSmall, "ORGANIZATION"), None);
    }
}

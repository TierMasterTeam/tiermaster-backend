use serde::{Deserialize, Serialize};
use validator::{Validate};

use crate::{utils::validators::validate_color, models::Card};

#[derive(
    Debug, Clone, Default, PartialEq,
    Serialize, Deserialize,
    derive_new::new,
    Validate,
)]
#[serde(rename_all="camelCase")]
pub struct Grade {
    #[validate(length(min=1, max=20))]
    pub name: String,
    #[validate(custom(function = "validate_color"))]
    pub color: String,
    #[serde(default)]
    #[validate(nested)]
    pub cards: Vec<Card>
}
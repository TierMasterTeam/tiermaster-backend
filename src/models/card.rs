use serde::{Deserialize, Serialize};
use validator::Validate;

#[derive(
    Debug, Clone, Default, PartialEq,
    Serialize, Deserialize,
    derive_new::new,
    Validate,
)]
#[serde(rename_all="camelCase")]
pub struct Card {
    #[validate(length(min=1, max=20))]
    pub name: String,
    #[validate(url)]
    pub image: Option<String>,
}
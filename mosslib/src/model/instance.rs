use uuid::Uuid;

use crate::model::Loader;

pub struct Instance {
    pub name: String,
    pub id: Uuid,
    pub loader: Loader,
    pub version: String, // TODO: Replace with custom struct,
}

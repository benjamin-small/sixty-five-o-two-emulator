//! TypeScript descriptions of the plain objects. A test checks that none of
//! their fields are missing.

use wasm_bindgen::prelude::*;

#[wasm_bindgen(typescript_custom_section)]
const TYPES: &str = include_str!("types.ts");

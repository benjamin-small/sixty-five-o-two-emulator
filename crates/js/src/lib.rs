//! Turns the emulated computers' parts into plain JavaScript objects, and back.
//!
//! The libraries know nothing about JavaScript, so a package that wraps one describes each of its
//! structs again, field by field. This is what those packages share: reading a part, and changing
//! some of its fields and leaving the rest.

use js_sys::{Array, Object, Reflect};
use serde::Serialize;
use wasm_bindgen::{JsCast, JsValue};

#[doc(hidden)]
pub use {serde_wasm_bindgen, wasm_bindgen};

/// A machine whose parts can be read and replaced by name.
///
/// `Package` is any type of the package that describes the machine. Rust lets a package describe
/// another's machine only if something in the description is its own.
pub trait Parts<Package>: Clone {
    /// What to call it in messages.
    const NAME: &'static str;

    /// One part, by its field name.
    fn read(&self, part: &str) -> Option<JsValue>;

    /// Replace one part with an object that has every field.
    fn write(&mut self, part: &str, value: JsValue) -> Result<(), String>;

    /// Go on sharing whatever is still the same as it was in `before`.
    fn share_with(&mut self, _before: &Self) {}
}

/// Make the changes in an object such as `{ cpu: { a: 5 } }`, leaving
/// everything it doesn't mention alone. Either all of them happen or none do.
pub fn change<Package, M: Parts<Package>>(
    machine: &mut M,
    changes: &JsValue,
) -> Result<(), String> {
    if !is_plain_object(changes) {
        return Err("expected an object such as { cpu: { a: 5 } }".into());
    }
    let mut changed = machine.clone();
    for part in keys(changes) {
        let name = part.as_string().unwrap_or_default();
        let mut value = changed
            .read(&name)
            .ok_or_else(|| format!("the {} has no \"{name}\"", M::NAME))?;
        let change = get(changes, &part);
        if is_plain_object(&value) {
            merge(&value, &change, &name)?;
        } else {
            value = change;
        }
        changed.write(&name, value)?;
    }
    changed.share_with(machine);
    *machine = changed;
    Ok(())
}

/// Copy the values in `changes` over those in `target`.
fn merge(target: &JsValue, changes: &JsValue, path: &str) -> Result<(), String> {
    if !is_plain_object(changes) {
        return Err(format!("{path}: expected an object"));
    }
    for key in keys(changes) {
        let name = key.as_string().unwrap_or_default();
        // A misspelled name would otherwise do nothing, and say nothing.
        if !keys(target).includes(&key, 0) {
            return Err(format!("{path} has no \"{name}\""));
        }
        let (old, new) = (get(target, &key), get(changes, &key));
        if is_plain_object(&old) && is_plain_object(&new) {
            merge(&old, &new, &format!("{path}.{name}"))?;
        } else {
            Reflect::set(target, &key, &new).map_err(|_| format!("{path}: cannot set {name}"))?;
        }
    }
    Ok(())
}

/// The names of an object's fields.
pub fn keys(object: &JsValue) -> Array {
    let object: &Object = object.unchecked_ref();
    Object::keys(object).unchecked_into()
}

/// An object's field, or `undefined`.
pub fn get(object: &JsValue, key: &JsValue) -> JsValue {
    Reflect::get(object, key).unwrap_or(JsValue::UNDEFINED)
}

/// Whether a value is a set of named fields, rather than a list or a number.
pub fn is_plain_object(value: &JsValue) -> bool {
    value.is_object() && !Array::is_array(value) && !js_sys::ArrayBuffer::is_view(value)
}

/// Turn plain data into a JavaScript value. A missing value becomes `null`.
pub fn to_js(value: &impl Serialize) -> JsValue {
    value.serialize(&serializer()).expect("plain data converts")
}

/// How plain data becomes JavaScript: a missing value is `null`.
pub fn serializer() -> serde_wasm_bindgen::Serializer {
    serde_wasm_bindgen::Serializer::new().serialize_missing_as_null(true)
}

/// Say which part an error is about.
pub fn explain(part: &str, error: serde_wasm_bindgen::Error) -> String {
    let message = error.to_string();
    let message = message.strip_prefix("Error: ").unwrap_or(&message);
    format!("{part}: {message}")
}

/// Reads a list that must have an exact length.
pub fn exactly<E: serde::de::Error>(bytes: &[u8], len: usize) -> Result<(), E> {
    if bytes.len() == len {
        Ok(())
    } else {
        let actual = bytes.len();
        Err(E::custom(format!("expected {len} bytes, not {actual}")))
    }
}

/// Lists a machine's parts and how each one is converted.
#[macro_export]
macro_rules! parts {
    ($Machine:ident, $title:literal, { $($name:ident: $state:ident),+ $(,)? } $($more:item)*) => {
        impl $crate::Parts<Package> for $Machine {
            const NAME: &'static str = $title;

            fn read(&self, part: &str) -> Option<$crate::wasm_bindgen::JsValue> {
                let $Machine { $($name),+ } = self;
                match part {
                    $(stringify!($name) => Some(
                        $state::serialize($name, &$crate::serializer()).expect("plain data converts"),
                    ),)+
                    _ => None,
                }
            }

            fn write(&mut self, part: &str, value: $crate::wasm_bindgen::JsValue) -> Result<(), String> {
                let value = $crate::serde_wasm_bindgen::Deserializer::from(value);
                match part {
                    $(stringify!($name) => {
                        self.$name = $state::deserialize(value)
                            .map_err(|error| $crate::explain(part, error))?;
                    })+
                    _ => unreachable!("read() found it"),
                }
                Ok(())
            }

            $($more)*
        }
    };
}

/// Makes a module that converts a list of any length.
#[macro_export]
macro_rules! list {
    ($module:ident, $type:ident, $state:literal) => {
        mod $module {
            use super::*;

            #[derive(Serialize, Deserialize)]
            struct Wrapped(#[serde(with = $state)] $type);

            pub fn serialize<'a, S: Serializer>(
                list: impl IntoIterator<Item = &'a $type>,
                to: S,
            ) -> Result<S::Ok, S::Error> {
                to.collect_seq(list.into_iter().cloned().map(Wrapped))
            }

            pub fn deserialize<'de, D: Deserializer<'de>, List: FromIterator<$type>>(
                from: D,
            ) -> Result<List, D::Error> {
                let list = Vec::<Wrapped>::deserialize(from)?;
                Ok(list.into_iter().map(|wrapped| wrapped.0).collect())
            }
        }
    };
}

/// Makes a module that converts a value that may be missing.
#[macro_export]
macro_rules! optional {
    ($module:ident, $type:ident, $state:literal) => {
        mod $module {
            use super::*;

            #[derive(Serialize, Deserialize)]
            struct Wrapped(#[serde(with = $state)] $type);

            pub fn serialize<S: Serializer>(
                value: &Option<$type>,
                to: S,
            ) -> Result<S::Ok, S::Error> {
                value.map(Wrapped).serialize(to)
            }

            pub fn deserialize<'de, D: Deserializer<'de>>(
                from: D,
            ) -> Result<Option<$type>, D::Error> {
                Ok(Option::<Wrapped>::deserialize(from)?.map(|wrapped| wrapped.0))
            }
        }
    };
}

/// Makes a module that converts a list with a set length.
#[macro_export]
macro_rules! row {
    ($module:ident, $Type:ident, $state:literal, $count:literal) => {
        mod $module {
            use super::*;

            #[derive(Serialize, Deserialize)]
            struct Wrapped(#[serde(with = $state)] $Type);

            pub fn serialize<S: Serializer>(
                row: &[$Type; $count],
                to: S,
            ) -> Result<S::Ok, S::Error> {
                row.clone().map(Wrapped).serialize(to)
            }

            pub fn deserialize<'de, D: Deserializer<'de>>(
                from: D,
            ) -> Result<[$Type; $count], D::Error> {
                Ok(<[Wrapped; $count]>::deserialize(from)?.map(|wrapped| wrapped.0))
            }
        }
    };
}

#![deny(rustdoc::all, missing_docs)]
#![cfg_attr(
    docsrs,
    feature(rustdoc_missing_doc_code_examples),
    deny(rustdoc::missing_doc_code_examples)
)]
//! Cap'n Proto JSON
//!
//! # Serde feature
//!
//! When the `serde` feature is enabled you can deserialize and serialize to `capnp`
//! - [`serde::de::DeserializeSeed`]/[`serde::Serialize`] for [`Builder`], `Serialize` for [`Reader`]
//! - [`serde::Deserializer`]/[`serde::Serializer`] for [`Builder`], `Deserializer` for [`Reader`]
//! - [`Builder::set_from_serde`] and [`Reader::read_into_serde`]
//!
//! ```
//! # #[cfg(feature = "serde")]
//! # fn main() {
//! # use serde::de::Deserialize;
//! # let mut msg = capnp::message::TypedBuilder::<capnp_json::json_capnp::value::Owned, _>::new_default();
//! # msg.init_root().set_string("Hello World!");
//! # let reader = msg.get_root_as_reader().unwrap();
//! let s = String::deserialize(reader).unwrap();
//! assert_eq!("Hello World!", s);
//! # }
//! ```
//!
//! [`Builder`]: json_capnp::value::Builder
//! [`Reader`]: json_capnp::value::Reader
//! [`Builder::set_from_serde`]: json_capnp::value::Builder::set_from_serde
//! [`Reader::read_into_serde`]: json_capnp::value::Reader::read_into_serde
#[cfg(feature = "serde")]
mod serde_impl;

/// Cap'n Proto definitions for JSON.
#[allow(missing_docs)]
#[cfg_attr(docsrs, allow(rustdoc::missing_doc_code_examples))]
pub mod json_capnp {
    include!(concat!(env!("OUT_DIR"), "/json_capnp.rs"));
}

impl<'r> json_capnp::value::Reader<'r> {
    /// If the reader is a string, return the associated text reader. Returns `None` otherwise.
    ///
    /// ```
    /// let mut msg = capnp::message::TypedBuilder::<capnp_json::json_capnp::value::Owned, _>::new_default();
    /// msg.init_root().set_string("Hello World!");
    /// let reader = msg.get_root_as_reader().unwrap();
    ///
    /// assert_eq!("Hello World!", reader.as_string().unwrap().to_str().unwrap());
    ///
    /// msg.init_root().set_number(12.0);
    /// let reader = msg.get_root_as_reader().unwrap();
    ///
    /// assert!(reader.as_string().is_none());
    /// ```
    pub fn as_string(self) -> Option<capnp::text::Reader<'r>> {
        match self.which().ok()? {
            json_capnp::value::Which::String(reader) => Some(reader.ok()?),
            _ => None,
        }
    }

    /// If the reader is an array, return the associated struct list reader. Returns `None` otherwise.
    ///
    /// ```
    /// let mut msg = capnp::message::TypedBuilder::<capnp_json::json_capnp::value::Owned, _>::new_default();
    /// msg.init_root().init_array(1).get(0).set_string("Hello World!");
    /// let reader = msg.get_root_as_reader().unwrap();
    ///
    /// assert_eq!("Hello World!", reader.as_array().unwrap().get(0).as_string().unwrap().to_str().unwrap());
    ///
    /// msg.init_root().set_number(12.0);
    /// let reader = msg.get_root_as_reader().unwrap();
    ///
    /// assert!(reader.as_array().is_none());
    /// ```
    pub fn as_array(self) -> Option<capnp::struct_list::Reader<'r, json_capnp::value::Owned>> {
        match self.which().ok()? {
            json_capnp::value::Which::Array(reader) => Some(reader.ok()?),
            _ => None,
        }
    }

    /// If the reader is an object, return the associated struct list reader. Returns `None` otherwise.
    ///
    /// ```
    /// let mut msg = capnp::message::TypedBuilder::<capnp_json::json_capnp::value::Owned, _>::new_default();
    /// let mut b = msg.init_root().init_object(1).get(0);
    /// b.set_name("Hello ");
    /// b.init_value().set_string("World!");
    /// let reader = msg.get_root_as_reader().unwrap();
    ///
    /// assert_eq!("Hello ", reader.as_object().unwrap().get(0).get_name().unwrap().to_str().unwrap());
    ///
    /// msg.init_root().set_number(12.0);
    /// let reader = msg.get_root_as_reader().unwrap();
    ///
    /// assert!(reader.as_object().is_none());
    /// ```
    pub fn as_object(
        self,
    ) -> Option<capnp::struct_list::Reader<'r, json_capnp::value::field::Owned>> {
        match self.which().ok()? {
            json_capnp::value::Which::Object(reader) => Some(reader.ok()?),
            _ => None,
        }
    }

    /// If the reader is a boolean, return the associated `bool`. Returns `None` otherwise.
    ///
    /// ```
    /// let mut msg = capnp::message::TypedBuilder::<capnp_json::json_capnp::value::Owned, _>::new_default();
    /// msg.init_root().set_boolean(true);
    /// let reader = msg.get_root_as_reader().unwrap();
    ///
    /// assert!(reader.as_boolean().unwrap());
    ///
    /// msg.init_root().set_string("Hello World!");
    /// let reader = msg.get_root_as_reader().unwrap();
    ///
    /// assert!(reader.as_boolean().is_none());
    /// ```
    pub fn as_boolean(self) -> Option<bool> {
        match self.which().ok()? {
            json_capnp::value::Which::Boolean(value) => Some(value),
            _ => None,
        }
    }

    /// If the reader is a number, return the associated `f64`. Returns `None` otherwise.
    ///
    /// ```
    /// let mut msg = capnp::message::TypedBuilder::<capnp_json::json_capnp::value::Owned, _>::new_default();
    /// msg.init_root().set_number(12.0);
    /// let reader = msg.get_root_as_reader().unwrap();
    ///
    /// assert_eq!(12.0, reader.as_number().unwrap());
    ///
    /// msg.init_root().set_string("Hello World!");
    /// let reader = msg.get_root_as_reader().unwrap();
    ///
    /// assert!(reader.as_number().is_none());
    /// ```
    pub fn as_number(self) -> Option<f64> {
        match self.which().ok()? {
            json_capnp::value::Which::Number(value) => Some(value),
            _ => None,
        }
    }
}

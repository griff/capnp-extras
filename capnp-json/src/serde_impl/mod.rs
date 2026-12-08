use std::fmt;

use serde::{Deserialize, Serialize};

mod de;
mod ser;

impl crate::json_capnp::value::Builder<'_> {
    /// Populate a builder by serializing a value into it.
    ///
    /// ```
    /// # #[cfg(feature = "serde")]
    /// # fn main() {
    /// # let mut msg = capnp::message::TypedBuilder::<capnp_json::json_capnp::value::Owned, _>::new_default();
    /// # let mut builder = msg.init_root();
    /// builder.reborrow().set_from_serde("Hello World!").unwrap();
    /// let s = builder.into_reader().as_string().unwrap().to_str().unwrap();
    /// assert_eq!("Hello World!", s);
    /// # }
    /// ```
    pub fn set_from_serde<V>(self, value: &V) -> Result<(), capnp::Error>
    where
        V: Serialize + ?Sized,
    {
        value.serialize(self).map_err(|err| err.0)
    }
}

impl<'de> crate::json_capnp::value::Reader<'de> {
    /// Convert a reader into a value using [`serde::Deserialize`].
    ///
    /// ```
    /// # #[cfg(feature = "serde")]
    /// # fn main() {
    /// # let mut msg = capnp::message::TypedBuilder::<capnp_json::json_capnp::value::Owned, _>::new_default();
    /// # msg.init_root().set_string("Hello World!");
    /// # let reader = msg.get_root_as_reader().unwrap();
    /// let s : String = reader.read_into_serde().unwrap();
    /// assert_eq!("Hello World!", s);
    /// # }
    /// ```
    pub fn read_into_serde<V>(self) -> Result<V, capnp::Error>
    where
        V: Deserialize<'de>,
    {
        V::deserialize(self).map_err(|err| err.0)
    }
}

pub struct CapnpJsonError(capnp::Error);

impl fmt::Display for CapnpJsonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

impl fmt::Debug for CapnpJsonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.0, f)
    }
}

impl std::error::Error for CapnpJsonError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.0.source()
    }

    fn description(&self) -> &str {
        #[expect(deprecated)]
        self.0.description()
    }

    fn cause(&self) -> Option<&dyn std::error::Error> {
        #[expect(deprecated)]
        self.0.cause()
    }
}

impl serde::de::Error for CapnpJsonError {
    fn custom<T>(msg: T) -> Self
    where
        T: fmt::Display,
    {
        Self(capnp::Error::failed(msg.to_string()))
    }
}

impl serde::ser::Error for CapnpJsonError {
    fn custom<T>(msg: T) -> Self
    where
        T: fmt::Display,
    {
        Self(capnp::Error::failed(msg.to_string()))
    }
}

impl From<capnp::Error> for CapnpJsonError {
    fn from(value: capnp::Error) -> Self {
        Self(value)
    }
}

impl From<serde_json::Error> for CapnpJsonError {
    fn from(value: serde_json::Error) -> Self {
        Self(capnp::Error::failed(value.to_string()))
    }
}

impl From<capnp::NotInSchema> for CapnpJsonError {
    fn from(value: capnp::NotInSchema) -> Self {
        Self(capnp::Error::failed(value.to_string()))
    }
}

impl From<CapnpJsonError> for capnp::Error {
    fn from(value: CapnpJsonError) -> Self {
        value.0
    }
}

#[cfg(test)]
mod test {
    use capnp::message::TypedBuilder;
    use pretty_assertions::assert_eq;
    use rstest::rstest;
    use serde::de::DeserializeSeed;
    use serde_json::{Value, json};

    #[rstest]
    #[case::string(json!("Test"))]
    #[case::number(json!(12.0))]
    #[case::null(json!(null))]
    #[case::boolean_true(json!(true))]
    #[case::boolean_false(json!(false))]
    #[case::array_single(json!(["testing"]))]
    #[case::array_multiple(json!(["testing", 33.0, null]))]
    #[case::array_empty(json!([]))]
    #[case::object_empty(json!({}))]
    #[case::object_single(json!({"hello": "world"}))]
    #[case::object_multiple(json!({"hello": "world", "there": 12.0, "with": null}))]
    #[case::nested(json!({"hello": ["testing", 33.0, null, {}], "there": {"hello": "world"}, "with": null}))]
    fn test_serializer_deserializer(#[case] expected: Value) {
        let mut msg = TypedBuilder::<crate::json_capnp::value::Owned, _>::new_default();
        msg.init_root()
            .set_from_serde(&expected)
            .expect("building works");
        let actual = msg
            .get_root_as_reader()
            .expect("reading works")
            .read_into_serde::<Value>()
            .expect("reading works");
        assert_eq!(expected, actual);
    }

    #[rstest]
    #[case::string(json!("Test"))]
    #[case::number(json!(12.0))]
    #[case::null(json!(null))]
    #[case::boolean_true(json!(true))]
    #[case::boolean_false(json!(false))]
    #[case::array_single(json!(["testing"]))]
    #[case::array_multiple(json!(["testing", 33.0, null]))]
    #[case::array_empty(json!([]))]
    #[case::object_empty(json!({}))]
    #[case::object_single(json!({"hello": "world"}))]
    #[case::object_multiple(json!({"hello": "world", "there": 12.0, "with": null}))]
    #[case::nested(json!({"hello": ["testing", 33.0, null, {}], "there": {"hello": "world"}, "with": null}))]
    fn test_deserialize_serialize(#[case] expected: Value) {
        let mut msg = TypedBuilder::<crate::json_capnp::value::Owned, _>::new_default();
        msg.init_root()
            .deserialize(expected.clone())
            .expect("building works");
        let actual = serde_json::to_value(msg.get_root_as_reader().expect("reading works"))
            .expect("reading works");
        assert_eq!(expected, actual);
    }
}

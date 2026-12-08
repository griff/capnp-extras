use std::{borrow::Cow, fmt};

use capnp::traits::ListIter;
use serde::{
    de::{
        self, Deserialize, DeserializeSeed, Deserializer as _, EnumAccess, Expected,
        IntoDeserializer, MapAccess, SeqAccess, Unexpected, VariantAccess, Visitor,
    },
    forward_to_deserialize_any,
};

use super::CapnpJsonError;

macro_rules! visit_float {
    ($method:ident, $value:ty) => {
        #[inline]
        fn $method<E>(self, v: $value) -> Result<Self::Value, E>
        where
            E: de::Error,
        {
            let value: f64 = v.try_into().map_err(|_| {
                E::invalid_type(Unexpected::Signed(v as i64), &"a 64 bit float value")
            })?;
            self.visit_f64(value)
        }
    };
    ($method:ident, $value:ty, unsigned) => {
        #[inline]
        fn $method<E>(self, v: $value) -> Result<Self::Value, E>
        where
            E: de::Error,
        {
            let value: f64 = v.try_into().map_err(|_| {
                E::invalid_type(Unexpected::Unsigned(v as u64), &"a 64 bit float value")
            })?;
            self.visit_f64(value)
        }
    };
}

impl<'de, 'b> DeserializeSeed<'de> for crate::json_capnp::value::Builder<'b> {
    type Value = Self;

    fn deserialize<D>(mut self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct ValueVisitor<'b>(crate::json_capnp::value::Builder<'b>);

        impl<'de, 'b> Visitor<'de> for ValueVisitor<'b> {
            type Value = ();

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("any valid JSON value")
            }

            #[inline]
            fn visit_bool<E>(mut self, value: bool) -> Result<Self::Value, E> {
                self.0.set_boolean(value);
                Ok(())
            }

            visit_float!(visit_i8, i8);
            visit_float!(visit_i16, i16);
            visit_float!(visit_i32, i32);
            visit_float!(visit_u8, u8, unsigned);
            visit_float!(visit_u16, u16, unsigned);
            visit_float!(visit_u32, u32, unsigned);

            #[inline]
            fn visit_i64<E>(self, value: i64) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                let value: i32 = value.try_into().map_err(|_| {
                    E::invalid_type(Unexpected::Signed(value), &"a valid signed 32 bit value")
                })?;
                self.visit_i32(value)
            }

            #[inline]
            fn visit_u64<E>(self, value: u64) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                let value: u32 = value.try_into().map_err(|_| {
                    E::invalid_type(
                        Unexpected::Unsigned(value),
                        &"a valid unsigned 32 bit value",
                    )
                })?;
                self.visit_u32(value)
            }

            #[inline]
            fn visit_f64<E>(mut self, value: f64) -> Result<Self::Value, E> {
                self.0.set_number(value);
                Ok(())
            }

            #[inline]
            fn visit_str<E>(mut self, value: &str) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                self.0.set_string(value);
                Ok(())
            }

            #[inline]
            fn visit_none<E>(mut self) -> Result<Self::Value, E> {
                self.0.set_null(());
                Ok(())
            }

            #[inline]
            fn visit_some<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                self.0.deserialize(deserializer)?;
                Ok(())
            }

            #[inline]
            fn visit_unit<E>(mut self) -> Result<Self::Value, E> {
                self.0.set_null(());
                Ok(())
            }

            #[inline]
            fn visit_seq<V>(self, mut visitor: V) -> Result<Self::Value, V::Error>
            where
                V: SeqAccess<'de>,
            {
                if let Some(len) = visitor.size_hint() {
                    let mut b = self.0.init_array(len as u32);
                    for index in 0..(len as u32) {
                        let bi = b.reborrow().get(index);
                        if visitor.next_element_seed(bi)?.is_none() {
                            return Err(<V::Error as de::Error>::invalid_length(
                                index as usize,
                                &"more elements in array",
                            ));
                        }
                    }
                } else {
                    let mut vec = Vec::new();
                    while let Some(elem) = visitor.next_element()? {
                        vec.push(elem);
                    }
                    let value = serde_json::Value::Array(vec);
                    self.0
                        .deserialize(value)
                        .map_err(<V::Error as de::Error>::custom)?;
                }
                Ok(())
            }

            fn visit_map<V>(self, mut visitor: V) -> Result<Self::Value, V::Error>
            where
                V: MapAccess<'de>,
            {
                if let Some(len) = visitor.size_hint() {
                    let mut b = self.0.init_object(len as u32);
                    for index in 0..(len as u32) {
                        let mut bi = b.reborrow().get(index);
                        let Some(key): Option<BorrowCowString> = visitor.next_key()? else {
                            return Err(<V::Error as de::Error>::invalid_length(
                                index as usize,
                                &"more elements in array",
                            ));
                        };
                        bi.set_name(key.0.as_ref());
                        visitor.next_value_seed(bi.init_value())?;
                    }
                } else {
                    let mut values = serde_json::Map::new();
                    while let Some((key, value)) = visitor.next_entry()? {
                        values.insert(key, value);
                    }
                    let value = serde_json::Value::Object(values);
                    self.0
                        .deserialize(value)
                        .map_err(<V::Error as de::Error>::custom)?;
                }
                Ok(())
            }
        }

        deserializer.deserialize_any(ValueVisitor(self.reborrow()))?;
        Ok(self)
    }
}

struct BorrowCowString<'a>(Cow<'a, str>);
impl<'de> Deserialize<'de> for BorrowCowString<'de> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: de::Deserializer<'de>,
    {
        struct CowVisitor;
        impl<'de> Visitor<'de> for CowVisitor {
            type Value = Cow<'de, str>;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a borrowed or owned string")
            }

            fn visit_borrowed_str<E>(self, v: &'de str) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                Ok(Cow::Borrowed(v))
            }

            fn visit_string<E>(self, v: String) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                Ok(Cow::Owned(v))
            }

            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                self.visit_string(v.to_owned())
            }

            fn visit_borrowed_bytes<E>(self, v: &'de [u8]) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                let s = match str::from_utf8(v) {
                    Ok(s) => s,
                    Err(_) => {
                        return Err(E::invalid_value(Unexpected::Bytes(v), &self));
                    }
                };
                self.visit_borrowed_str(s)
            }

            fn visit_byte_buf<E>(self, v: Vec<u8>) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                let s = match String::from_utf8(v) {
                    Ok(s) => s,
                    Err(e) => {
                        return Err(E::invalid_value(Unexpected::Bytes(&e.into_bytes()), &self));
                    }
                };
                self.visit_string(s)
            }

            fn visit_bytes<E>(self, v: &[u8]) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                self.visit_byte_buf(v.to_owned())
            }
        }
        deserializer
            .deserialize_string(CowVisitor)
            .map(BorrowCowString)
    }
}

macro_rules! deserialize_into {
    ($method:ident) => {
        fn $method<V>(self, visitor: V) -> Result<V::Value, Self::Error>
        where
            V: Visitor<'de>,
        {
            self.into_reader().$method(visitor)
        }
    };
}

impl<'de> serde::Deserializer<'de> for crate::json_capnp::value::Builder<'de> {
    type Error = CapnpJsonError;

    deserialize_into!(deserialize_any);
    deserialize_into!(deserialize_bool);
    deserialize_into!(deserialize_i8);
    deserialize_into!(deserialize_i16);
    deserialize_into!(deserialize_i32);
    deserialize_into!(deserialize_i64);
    deserialize_into!(deserialize_i128);
    deserialize_into!(deserialize_u8);
    deserialize_into!(deserialize_u16);
    deserialize_into!(deserialize_u32);
    deserialize_into!(deserialize_u64);
    deserialize_into!(deserialize_u128);
    deserialize_into!(deserialize_f32);
    deserialize_into!(deserialize_f64);
    deserialize_into!(deserialize_char);
    deserialize_into!(deserialize_str);
    deserialize_into!(deserialize_string);
    deserialize_into!(deserialize_bytes);
    deserialize_into!(deserialize_byte_buf);
    deserialize_into!(deserialize_option);
    deserialize_into!(deserialize_unit);
    deserialize_into!(deserialize_seq);
    deserialize_into!(deserialize_map);
    deserialize_into!(deserialize_identifier);
    deserialize_into!(deserialize_ignored_any);

    fn deserialize_unit_struct<V>(
        self,
        name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        self.into_reader().deserialize_unit_struct(name, visitor)
    }

    fn deserialize_newtype_struct<V>(
        self,
        name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        self.into_reader().deserialize_newtype_struct(name, visitor)
    }

    fn deserialize_tuple<V>(self, len: usize, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        self.into_reader().deserialize_tuple(len, visitor)
    }

    fn deserialize_tuple_struct<V>(
        self,
        name: &'static str,
        len: usize,
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        self.into_reader()
            .deserialize_tuple_struct(name, len, visitor)
    }

    fn deserialize_struct<V>(
        self,
        name: &'static str,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        self.into_reader().deserialize_struct(name, fields, visitor)
    }

    fn deserialize_enum<V>(
        self,
        name: &'static str,
        variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        self.into_reader().deserialize_enum(name, variants, visitor)
    }

    fn is_human_readable(&self) -> bool {
        self.reborrow_as_reader().is_human_readable()
    }
}

impl<'de> serde::Deserializer<'de> for crate::json_capnp::value::Reader<'de> {
    type Error = CapnpJsonError;

    fn deserialize_any<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        match self.which()? {
            crate::json_capnp::value::Which::Null(_) => visitor.visit_unit(),
            crate::json_capnp::value::Which::Boolean(value) => visitor.visit_bool(value),
            crate::json_capnp::value::Which::Number(value) => visitor.visit_f64(value),
            crate::json_capnp::value::Which::String(value) => {
                let value = value?;
                if let Ok(s) = value.to_str() {
                    visitor.visit_borrowed_str(s)
                } else {
                    visitor.visit_borrowed_bytes(value.as_bytes())
                }
            }
            crate::json_capnp::value::Which::Array(value) => visit_array(value?, visitor),
            crate::json_capnp::value::Which::Object(object) => {
                ObjectDeserializer(object?).deserialize_any(visitor)
            }
            crate::json_capnp::value::Which::Raw(value) => {
                let mut deserializer = serde_json::de::Deserializer::from_slice(value?.as_bytes());
                let value = deserializer.deserialize_any(visitor)?;
                Ok(value)
            }

            crate::json_capnp::value::Which::Call(_) => Err(CapnpJsonError(
                capnp::Error::unimplemented("json call is not supported".into()),
            )),
        }
    }

    fn deserialize_f64<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        match self.which()? {
            crate::json_capnp::value::Which::Number(value) => visitor.visit_f64(value),
            w => Err(w.invalid_type(&visitor)),
        }
    }

    fn deserialize_i8<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        self.deserialize_f64(visitor)
    }

    fn deserialize_i16<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        self.deserialize_f64(visitor)
    }

    fn deserialize_i32<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        self.deserialize_f64(visitor)
    }

    fn deserialize_i64<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        self.deserialize_f64(visitor)
    }

    fn deserialize_u8<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        self.deserialize_f64(visitor)
    }

    fn deserialize_u16<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        self.deserialize_f64(visitor)
    }

    fn deserialize_u32<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        self.deserialize_f64(visitor)
    }

    fn deserialize_u64<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        self.deserialize_f64(visitor)
    }

    fn deserialize_f32<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        self.deserialize_f64(visitor)
    }

    fn deserialize_option<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        match self.which()? {
            crate::json_capnp::value::Which::Null(_) => visitor.visit_none(),
            _ => visitor.visit_some(self),
        }
    }

    fn deserialize_enum<V>(
        self,
        name: &'static str,
        variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        match self.which()? {
            crate::json_capnp::value::Which::Object(object) => {
                ObjectDeserializer(object?).deserialize_enum(name, variants, visitor)
            }
            crate::json_capnp::value::Which::String(variant) => {
                visitor.visit_enum(EnumRefDeserializer {
                    variant: variant?,
                    value: None,
                })
            }
            other => Err(serde::de::Error::invalid_type(
                other.unexpected(),
                &"string or map",
            )),
        }
    }

    #[inline]
    fn deserialize_newtype_struct<V>(
        self,
        name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        let _ = name;
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_bool<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        match self.which()? {
            crate::json_capnp::value::Which::Boolean(value) => visitor.visit_bool(value),
            w => Err(w.invalid_type(&visitor)),
        }
    }

    fn deserialize_str<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        match self.which()? {
            crate::json_capnp::value::Which::String(value) => {
                let value = value?;
                if let Ok(s) = value.to_str() {
                    visitor.visit_borrowed_str(s)
                } else {
                    visitor.visit_borrowed_bytes(value.as_bytes())
                }
            }
            w => Err(w.invalid_type(&visitor)),
        }
    }

    fn deserialize_char<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        self.deserialize_str(visitor)
    }

    fn deserialize_string<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        self.deserialize_str(visitor)
    }

    fn deserialize_bytes<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        match self.which()? {
            crate::json_capnp::value::Which::String(value) => {
                let value = value?;
                if let Ok(s) = value.to_str() {
                    visitor.visit_borrowed_str(s)
                } else {
                    visitor.visit_borrowed_bytes(value.as_bytes())
                }
            }
            crate::json_capnp::value::Which::Array(value) => visit_array(value?, visitor),
            w => Err(w.invalid_type(&visitor)),
        }
    }

    fn deserialize_byte_buf<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        self.deserialize_bytes(visitor)
    }

    fn deserialize_unit<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        match self.which()? {
            crate::json_capnp::value::Which::Null(_) => visitor.visit_unit(),
            w => Err(w.invalid_type(&visitor)),
        }
    }

    fn deserialize_unit_struct<V>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        self.deserialize_unit(visitor)
    }

    fn deserialize_seq<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        match self.which()? {
            crate::json_capnp::value::Which::Array(value) => visit_array(value?, visitor),
            w => Err(w.invalid_type(&visitor)),
        }
    }

    fn deserialize_tuple<V>(self, _len: usize, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        self.deserialize_seq(visitor)
    }

    fn deserialize_tuple_struct<V>(
        self,
        _name: &'static str,
        _len: usize,
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        self.deserialize_seq(visitor)
    }

    fn deserialize_map<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        match self.which()? {
            crate::json_capnp::value::Which::Object(object) => {
                ObjectDeserializer(object?).deserialize_any(visitor)
            }
            w => Err(w.invalid_type(&visitor)),
        }
    }

    fn deserialize_struct<V>(
        self,
        _name: &'static str,
        _fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        match self.which()? {
            crate::json_capnp::value::Which::Array(value) => visit_array(value?, visitor),
            crate::json_capnp::value::Which::Object(object) => {
                ObjectDeserializer(object?).deserialize_any(visitor)
            }
            w => Err(w.invalid_type(&visitor)),
        }
    }

    fn deserialize_identifier<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        self.deserialize_str(visitor)
    }

    fn deserialize_ignored_any<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        visitor.visit_unit()
    }
}

impl crate::json_capnp::value::WhichReader<'_> {
    #[cold]
    fn invalid_type<E>(&self, exp: &dyn Expected) -> E
    where
        E: serde::de::Error,
    {
        serde::de::Error::invalid_type(self.unexpected(), exp)
    }

    #[cold]
    fn unexpected(&self) -> Unexpected<'_> {
        match self {
            crate::json_capnp::value::Which::Null(_) => Unexpected::Unit,
            crate::json_capnp::value::Which::Boolean(value) => Unexpected::Bool(*value),
            crate::json_capnp::value::Which::Number(value) => Unexpected::Float(*value),
            crate::json_capnp::value::Which::String(value) => match value {
                Ok(s) => {
                    if let Ok(s) = s.to_str() {
                        Unexpected::Str(s)
                    } else {
                        Unexpected::Bytes(s.as_bytes())
                    }
                }
                Err(_) => Unexpected::Seq,
            },
            crate::json_capnp::value::Which::Array(_) => Unexpected::Seq,
            crate::json_capnp::value::Which::Object(_) => Unexpected::Map,
            crate::json_capnp::value::Which::Call(_) => Unexpected::Other("json call"),
            crate::json_capnp::value::Which::Raw(_) => Unexpected::Other("json raw"),
        }
    }
}

fn visit_array<'de, V>(
    array: capnp::struct_list::Reader<'de, crate::json_capnp::value::Owned>,
    visitor: V,
) -> Result<V::Value, CapnpJsonError>
where
    V: Visitor<'de>,
{
    let len = array.len();
    let mut deserializer = SeqRefDeserializer::new(array);
    let seq = visitor.visit_seq(&mut deserializer)?;
    let remaining = deserializer.iter.len();
    if remaining == 0 {
        Ok(seq)
    } else {
        Err(serde::de::Error::invalid_length(
            len as usize,
            &"fewer elements in array",
        ))
    }
}

pub struct ObjectDeserializer<'de>(
    capnp::struct_list::Reader<'de, crate::json_capnp::value::field::Owned>,
);

impl<'de> serde::Deserializer<'de> for ObjectDeserializer<'de> {
    type Error = CapnpJsonError;

    fn deserialize_any<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        let len = self.0.len();
        let mut deserializer = MapRefDeserializer::new(self.0);
        let map = visitor.visit_map(&mut deserializer)?;
        let remaining = deserializer.iter.len();
        if remaining == 0 {
            Ok(map)
        } else {
            Err(serde::de::Error::invalid_length(
                len as usize,
                &"fewer elements in map",
            ))
        }
    }

    fn deserialize_enum<V>(
        self,
        _name: &'static str,
        _variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        let mut iter = self.0.into_iter();
        let (variant, value) = match iter.next() {
            Some(v) => (v.get_name()?, v.get_value()?),
            None => {
                return Err(serde::de::Error::invalid_value(
                    Unexpected::Map,
                    &"map with a single key",
                ));
            }
        };
        // enums are encoded in json as maps with a single key:value pair
        if iter.next().is_some() {
            return Err(serde::de::Error::invalid_value(
                Unexpected::Map,
                &"map with a single key",
            ));
        }

        visitor.visit_enum(EnumRefDeserializer {
            variant,
            value: Some(value),
        })
    }

    fn deserialize_ignored_any<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        let _ = self;
        visitor.visit_unit()
    }

    forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf option unit unit_struct newtype_struct seq tuple
        tuple_struct map struct identifier
    }
}

pub struct SeqRefDeserializer<'de> {
    iter: ListIter<
        capnp::struct_list::Reader<'de, crate::json_capnp::value::Owned>,
        crate::json_capnp::value::Reader<'de>,
    >,
}

impl<'de> SeqRefDeserializer<'de> {
    pub fn new(array: capnp::struct_list::Reader<'de, crate::json_capnp::value::Owned>) -> Self {
        let iter = array.iter();
        Self { iter }
    }
}

impl<'de> SeqAccess<'de> for SeqRefDeserializer<'de> {
    type Error = CapnpJsonError;

    fn next_element_seed<T>(&mut self, seed: T) -> Result<Option<T::Value>, Self::Error>
    where
        T: DeserializeSeed<'de>,
    {
        match self.iter.next() {
            Some(value) => seed.deserialize(value).map(Some),
            None => Ok(None),
        }
    }

    fn next_element<T>(&mut self) -> Result<Option<T>, Self::Error>
    where
        T: Deserialize<'de>,
    {
        self.next_element_seed(std::marker::PhantomData)
    }

    fn size_hint(&self) -> Option<usize> {
        Some(self.iter.len())
    }
}

pub struct EnumRefDeserializer<'de> {
    variant: capnp::text::Reader<'de>,
    value: Option<crate::json_capnp::value::Reader<'de>>,
}

impl<'de> EnumAccess<'de> for EnumRefDeserializer<'de> {
    type Error = CapnpJsonError;
    type Variant = VariantDeserializer<'de>;

    fn variant_seed<V>(self, seed: V) -> Result<(V::Value, Self::Variant), Self::Error>
    where
        V: DeserializeSeed<'de>,
    {
        let visitor = VariantDeserializer { value: self.value };
        if let Ok(s) = self.variant.to_str() {
            let variant = s.into_deserializer();
            seed.deserialize(variant).map(|v| (v, visitor))
        } else {
            let variant = self.variant.as_bytes().into_deserializer();
            seed.deserialize(variant).map(|v| (v, visitor))
        }
    }
}

pub struct VariantDeserializer<'de> {
    value: Option<crate::json_capnp::value::Reader<'de>>,
}

impl<'de> VariantAccess<'de> for VariantDeserializer<'de> {
    type Error = CapnpJsonError;

    fn unit_variant(self) -> Result<(), Self::Error> {
        match self.value {
            Some(value) => Deserialize::deserialize(value),
            None => Ok(()),
        }
    }

    fn newtype_variant_seed<T>(self, seed: T) -> Result<T::Value, Self::Error>
    where
        T: DeserializeSeed<'de>,
    {
        match self.value {
            Some(value) => seed.deserialize(value),
            None => Err(serde::de::Error::invalid_type(
                Unexpected::UnitVariant,
                &"newtype variant",
            )),
        }
    }

    fn tuple_variant<V>(self, _len: usize, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        let Some(value) = self.value else {
            return Err(serde::de::Error::invalid_type(
                Unexpected::UnitVariant,
                &"tuple variant",
            ));
        };
        match value.which()? {
            crate::json_capnp::value::Which::Array(value) => {
                let value = value?;
                if value.is_empty() {
                    visitor.visit_unit()
                } else {
                    visit_array(value, visitor)
                }
            }
            other => Err(serde::de::Error::invalid_type(
                other.unexpected(),
                &"tuple variant",
            )),
        }
    }

    fn struct_variant<V>(
        self,
        _fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        let Some(value) = self.value else {
            return Err(serde::de::Error::invalid_type(
                Unexpected::UnitVariant,
                &"struct variant",
            ));
        };
        match value.which()? {
            crate::json_capnp::value::Which::Object(object) => {
                ObjectDeserializer(object?).deserialize_any(visitor)
            }
            other => Err(serde::de::Error::invalid_type(
                other.unexpected(),
                &"struct variant",
            )),
        }
    }
}

pub struct MapRefDeserializer<'de> {
    iter: ListIter<
        capnp::struct_list::Reader<'de, crate::json_capnp::value::field::Owned>,
        crate::json_capnp::value::field::Reader<'de>,
    >,
    value: Option<crate::json_capnp::value::Reader<'de>>,
}

impl<'de> MapRefDeserializer<'de> {
    pub fn new(
        object: capnp::struct_list::Reader<'de, crate::json_capnp::value::field::Owned>,
    ) -> Self {
        Self {
            iter: object.iter(),
            value: None,
        }
    }
}

impl<'de> MapAccess<'de> for MapRefDeserializer<'de> {
    type Error = CapnpJsonError;

    fn next_key_seed<K>(&mut self, seed: K) -> Result<Option<K::Value>, Self::Error>
    where
        K: DeserializeSeed<'de>,
    {
        match self.iter.next() {
            Some(field) => {
                self.value = Some(field.get_value()?);
                let key_de = MapKeyDeserializer {
                    key: field.get_name()?,
                };
                seed.deserialize(key_de).map(Some)
            }
            None => Ok(None),
        }
    }

    fn next_value_seed<V>(&mut self, seed: V) -> Result<V::Value, Self::Error>
    where
        V: DeserializeSeed<'de>,
    {
        match self.value.take() {
            Some(value) => seed.deserialize(value),
            None => Err(serde::de::Error::custom("value is missing")),
        }
    }

    fn size_hint(&self) -> Option<usize> {
        Some(self.iter.len())
    }
}

pub struct MapKeyDeserializer<'de> {
    key: capnp::text::Reader<'de>,
}

macro_rules! deserialize_numeric_key {
    ($method:ident) => {
        fn $method<V>(self, visitor: V) -> Result<V::Value, CapnpJsonError>
        where
            V: Visitor<'de>,
        {
            let mut de = serde_json::Deserializer::from_slice(self.key.as_bytes());
            de.$method::<V>(visitor).map_err(CapnpJsonError::from)
        }
    };
}

impl<'de> serde::Deserializer<'de> for MapKeyDeserializer<'de> {
    type Error = CapnpJsonError;

    fn deserialize_any<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        if let Ok(s) = self.key.to_str() {
            visitor.visit_borrowed_str(s)
        } else {
            visitor.visit_borrowed_bytes(self.key.as_bytes())
        }
    }

    deserialize_numeric_key!(deserialize_i8);
    deserialize_numeric_key!(deserialize_i16);
    deserialize_numeric_key!(deserialize_i32);
    deserialize_numeric_key!(deserialize_i64);
    deserialize_numeric_key!(deserialize_i128);
    deserialize_numeric_key!(deserialize_u8);
    deserialize_numeric_key!(deserialize_u16);
    deserialize_numeric_key!(deserialize_u32);
    deserialize_numeric_key!(deserialize_u64);
    deserialize_numeric_key!(deserialize_u128);
    deserialize_numeric_key!(deserialize_f32);
    deserialize_numeric_key!(deserialize_f64);

    fn deserialize_bool<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        if self.key.as_bytes() == b"true" {
            visitor.visit_bool(true)
        } else if self.key.as_bytes() == b"false" {
            visitor.visit_bool(false)
        } else if let Ok(s) = self.key.to_str() {
            Err(serde::de::Error::invalid_type(Unexpected::Str(s), &visitor))
        } else {
            Err(serde::de::Error::invalid_type(
                Unexpected::Bytes(self.key.as_bytes()),
                &visitor,
            ))
        }
    }

    #[inline]
    fn deserialize_option<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        // Map keys cannot be null.
        visitor.visit_some(self)
    }

    #[inline]
    fn deserialize_newtype_struct<V>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_enum<V>(
        self,
        name: &'static str,
        variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        if let Ok(s) = self.key.to_str() {
            s.into_deserializer()
                .deserialize_enum(name, variants, visitor)
        } else {
            self.key
                .as_bytes()
                .into_deserializer()
                .deserialize_enum(name, variants, visitor)
        }
    }

    forward_to_deserialize_any! {
        char str string bytes byte_buf unit unit_struct seq tuple tuple_struct
        map struct identifier ignored_any
    }
}

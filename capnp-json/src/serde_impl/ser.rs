use serde::ser::{self, Error as _, Impossible, Serialize, SerializeMap as _, Serializer};

use super::CapnpJsonError;

impl<'b> Serialize for crate::json_capnp::value::Builder<'b> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.reborrow_as_reader().serialize(serializer)
    }
}

impl<'r> Serialize for crate::json_capnp::value::Reader<'r> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self
            .reborrow()
            .which()
            .map_err(<S::Error as ser::Error>::custom)?
        {
            crate::json_capnp::value::Which::Null(_) => serializer.serialize_unit(),
            crate::json_capnp::value::Which::Boolean(value) => serializer.serialize_bool(value),
            crate::json_capnp::value::Which::Number(value) => serializer.serialize_f64(value),
            crate::json_capnp::value::Which::String(value) => {
                let value = value.map_err(<S::Error as ser::Error>::custom)?;
                if let Ok(s) = value.to_str() {
                    serializer.serialize_str(s)
                } else {
                    serializer.serialize_bytes(value.as_bytes())
                }
            }
            crate::json_capnp::value::Which::Array(value) => {
                let value = value.map_err(<S::Error as ser::Error>::custom)?;
                serializer.collect_seq(value.iter())
            }
            crate::json_capnp::value::Which::Object(value) => {
                let value = value.map_err(<S::Error as ser::Error>::custom)?;
                ObjectSerializer(value).serialize(serializer)
            }
            crate::json_capnp::value::Which::Raw(raw_value) => {
                let raw_value = raw_value.map_err(<S::Error as ser::Error>::custom)?;
                let value = serde_json::from_slice::<serde_json::Value>(raw_value.as_bytes())
                    .map_err(<S::Error as ser::Error>::custom)?;
                value.serialize(serializer)
            }
            crate::json_capnp::value::Which::Call(_) => Err(<S::Error as ser::Error>::custom(
                "json call is not supported",
            )),
        }
    }
}

pub struct ObjectSerializer<'de>(
    capnp::struct_list::Reader<'de, crate::json_capnp::value::field::Owned>,
);

impl<'r> Serialize for ObjectSerializer<'r> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut map = serializer.serialize_map(Some(self.0.len() as usize))?;
        for ri in self.0.reborrow().iter() {
            let key = ri.get_name().map_err(<S::Error as ser::Error>::custom)?;
            if let Ok(s) = key.to_str() {
                map.serialize_key(s)?;
            } else {
                map.serialize_key(key.as_bytes())?;
            }
            let value = ri.get_value().map_err(<S::Error as ser::Error>::custom)?;
            map.serialize_value(&value)?;
        }
        map.end()
    }
}

impl<'b> Serializer for crate::json_capnp::value::Builder<'b> {
    type Ok = ();

    type Error = CapnpJsonError;

    type SerializeSeq = SerializeArray<'b>;

    type SerializeTuple = SerializeArray<'b>;

    type SerializeTupleStruct = SerializeArray<'b>;

    type SerializeTupleVariant = SerializeArray<'b>;

    type SerializeMap = SerializeMap<'b>;

    type SerializeStruct = SerializeMap<'b>;

    type SerializeStructVariant = SerializeMap<'b>;

    fn serialize_bool(mut self, v: bool) -> Result<Self::Ok, Self::Error> {
        self.set_boolean(v);
        Ok(())
    }

    fn serialize_i8(self, v: i8) -> Result<Self::Ok, Self::Error> {
        self.serialize_f64(v.into())
    }

    fn serialize_i16(self, v: i16) -> Result<Self::Ok, Self::Error> {
        self.serialize_f64(v.into())
    }

    fn serialize_i32(self, v: i32) -> Result<Self::Ok, Self::Error> {
        self.serialize_f64(v.into())
    }

    fn serialize_i64(self, v: i64) -> Result<Self::Ok, Self::Error> {
        let value: i32 = v.try_into().map_err(CapnpJsonError::custom)?;
        self.serialize_i32(value)
    }

    fn serialize_u8(self, v: u8) -> Result<Self::Ok, Self::Error> {
        self.serialize_f64(v.into())
    }

    fn serialize_u16(self, v: u16) -> Result<Self::Ok, Self::Error> {
        self.serialize_f64(v.into())
    }

    fn serialize_u32(self, v: u32) -> Result<Self::Ok, Self::Error> {
        self.serialize_f64(v.into())
    }

    fn serialize_u64(self, v: u64) -> Result<Self::Ok, Self::Error> {
        let value: u32 = v.try_into().map_err(CapnpJsonError::custom)?;
        self.serialize_u32(value)
    }

    fn serialize_f32(self, v: f32) -> Result<Self::Ok, Self::Error> {
        self.serialize_f64(v.into())
    }

    fn serialize_f64(mut self, v: f64) -> Result<Self::Ok, Self::Error> {
        self.set_number(v);
        Ok(())
    }

    fn serialize_char(self, v: char) -> Result<Self::Ok, Self::Error> {
        let b = self.init_string(v.len_utf8() as u32).as_bytes_mut();
        v.encode_utf8(b);
        Ok(())
    }

    fn serialize_str(mut self, v: &str) -> Result<Self::Ok, Self::Error> {
        self.set_string(v);
        Ok(())
    }

    fn serialize_bytes(self, v: &[u8]) -> Result<Self::Ok, Self::Error> {
        self.collect_seq(v)
    }

    fn serialize_none(mut self) -> Result<Self::Ok, Self::Error> {
        self.set_null(());
        Ok(())
    }

    fn serialize_some<T>(self, value: &T) -> Result<Self::Ok, Self::Error>
    where
        T: ?Sized + Serialize,
    {
        value.serialize(self)
    }

    fn serialize_unit(mut self) -> Result<Self::Ok, Self::Error> {
        self.set_null(());
        Ok(())
    }

    fn serialize_unit_struct(mut self, _name: &'static str) -> Result<Self::Ok, Self::Error> {
        self.set_null(());
        Ok(())
    }

    fn serialize_unit_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
    ) -> Result<Self::Ok, Self::Error> {
        self.serialize_str(variant)
    }

    fn serialize_newtype_struct<T>(
        self,
        _name: &'static str,
        value: &T,
    ) -> Result<Self::Ok, Self::Error>
    where
        T: ?Sized + Serialize,
    {
        value.serialize(self)
    }

    fn serialize_newtype_variant<T>(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
        value: &T,
    ) -> Result<Self::Ok, Self::Error>
    where
        T: ?Sized + Serialize,
    {
        let mut bo = self.init_object(1).get(0);
        bo.set_name(variant);
        value.serialize(bo.init_value())
    }

    fn serialize_seq(self, len: Option<usize>) -> Result<Self::SerializeSeq, Self::Error> {
        if let Some(len) = len {
            Ok(SerializeArray {
                list: self.init_array(len as u32),
                index: 0,
            })
        } else {
            Err(Self::Error::custom(
                "only sequences with known lengths are supported",
            ))
        }
    }

    fn serialize_tuple(self, len: usize) -> Result<Self::SerializeTuple, Self::Error> {
        Ok(SerializeArray {
            list: self.init_array(len as u32),
            index: 0,
        })
    }

    fn serialize_tuple_struct(
        self,
        _name: &'static str,
        len: usize,
    ) -> Result<Self::SerializeTupleStruct, Self::Error> {
        Ok(SerializeArray {
            list: self.init_array(len as u32),
            index: 0,
        })
    }

    fn serialize_tuple_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
        len: usize,
    ) -> Result<Self::SerializeTupleVariant, Self::Error> {
        let mut bo = self.init_object(1).get(0);
        bo.set_name(variant);
        let list = bo.init_value().init_array(len as u32);
        Ok(SerializeArray { list, index: 0 })
    }

    fn serialize_map(self, len: Option<usize>) -> Result<Self::SerializeMap, Self::Error> {
        if let Some(len) = len {
            Ok(SerializeMap {
                list: self.init_object(len as u32),
                index: 0,
            })
        } else {
            Err(Self::Error::custom(
                "only maps with known lengths are supported",
            ))
        }
    }

    fn serialize_struct(
        self,
        _name: &'static str,
        len: usize,
    ) -> Result<Self::SerializeStruct, Self::Error> {
        Ok(SerializeMap {
            list: self.init_object(len as u32),
            index: 0,
        })
    }

    fn serialize_struct_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
        len: usize,
    ) -> Result<Self::SerializeStructVariant, Self::Error> {
        let mut bo = self.init_object(1).get(0);
        bo.set_name(variant);
        let list = bo.init_value().init_object(len as u32);
        Ok(SerializeMap { list, index: 0 })
    }
}

pub struct SerializeArray<'b> {
    list: capnp::struct_list::Builder<'b, crate::json_capnp::value::Owned>,
    index: u32,
}

impl<'b> ser::SerializeSeq for SerializeArray<'b> {
    type Ok = ();
    type Error = CapnpJsonError;

    fn serialize_element<T>(&mut self, value: &T) -> Result<(), Self::Error>
    where
        T: ?Sized + Serialize,
    {
        let Some(bi) = self.list.reborrow().try_get(self.index) else {
            return Err(Self::Error::custom("too many elements added to array"));
        };
        value.serialize(bi)?;
        self.index += 1;
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        if self.index < self.list.len() {
            Err(Self::Error::custom("missing elements in array"))
        } else {
            Ok(())
        }
    }
}

impl<'b> ser::SerializeTuple for SerializeArray<'b> {
    type Ok = <Self as serde::ser::SerializeSeq>::Ok;
    type Error = <Self as serde::ser::SerializeSeq>::Error;

    fn serialize_element<T>(&mut self, value: &T) -> Result<(), Self::Error>
    where
        T: ?Sized + Serialize,
    {
        ser::SerializeSeq::serialize_element(self, value)
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        ser::SerializeSeq::end(self)
    }
}

impl<'b> ser::SerializeTupleStruct for SerializeArray<'b> {
    type Ok = <Self as serde::ser::SerializeSeq>::Ok;
    type Error = <Self as serde::ser::SerializeSeq>::Error;

    fn serialize_field<T>(&mut self, value: &T) -> Result<(), Self::Error>
    where
        T: ?Sized + Serialize,
    {
        serde::ser::SerializeSeq::serialize_element(self, value)
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        serde::ser::SerializeSeq::end(self)
    }
}

impl<'b> ser::SerializeTupleVariant for SerializeArray<'b> {
    type Ok = <Self as serde::ser::SerializeSeq>::Ok;
    type Error = <Self as serde::ser::SerializeSeq>::Error;

    fn serialize_field<T>(&mut self, value: &T) -> Result<(), Self::Error>
    where
        T: ?Sized + Serialize,
    {
        serde::ser::SerializeSeq::serialize_element(self, value)
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        serde::ser::SerializeSeq::end(self)
    }
}

pub struct SerializeMap<'b> {
    list: capnp::struct_list::Builder<'b, crate::json_capnp::value::field::Owned>,
    index: u32,
}

impl<'b> ser::SerializeMap for SerializeMap<'b> {
    type Ok = ();
    type Error = CapnpJsonError;

    fn serialize_key<T>(&mut self, key: &T) -> Result<(), Self::Error>
    where
        T: ?Sized + Serialize,
    {
        let Some(bi) = self.list.reborrow().try_get(self.index) else {
            return Err(Self::Error::custom("too many elements added to object"));
        };
        key.serialize(MapKeySerializer(bi))?;
        Ok(())
    }

    fn serialize_value<T>(&mut self, value: &T) -> Result<(), Self::Error>
    where
        T: ?Sized + Serialize,
    {
        let Some(bi) = self.list.reborrow().try_get(self.index) else {
            return Err(Self::Error::custom("too many elements added to object"));
        };
        value.serialize(bi.init_value())?;
        self.index += 1;
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        if self.index < self.list.len() {
            Err(Self::Error::custom("missing elements in object"))
        } else {
            Ok(())
        }
    }
}

impl<'b> ser::SerializeStructVariant for SerializeMap<'b> {
    type Ok = <Self as ser::SerializeMap>::Ok;
    type Error = <Self as ser::SerializeMap>::Error;

    fn serialize_field<T>(&mut self, key: &'static str, value: &T) -> Result<(), Self::Error>
    where
        T: ?Sized + Serialize,
    {
        ser::SerializeMap::serialize_entry(self, key, value)
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        ser::SerializeMap::end(self)
    }
}

struct MapKeySerializer<'b>(crate::json_capnp::value::field::Builder<'b>);

fn key_must_be_a_string() -> CapnpJsonError {
    CapnpJsonError::custom("key must be a string")
}

fn float_key_must_be_finite() -> CapnpJsonError {
    CapnpJsonError::custom("float key must be finite")
}

impl<'b> serde::Serializer for MapKeySerializer<'b> {
    type Ok = ();
    type Error = CapnpJsonError;

    type SerializeSeq = Impossible<Self::Ok, Self::Error>;
    type SerializeTuple = Impossible<Self::Ok, Self::Error>;
    type SerializeTupleStruct = Impossible<Self::Ok, Self::Error>;
    type SerializeTupleVariant = Impossible<Self::Ok, Self::Error>;
    type SerializeMap = Impossible<Self::Ok, Self::Error>;
    type SerializeStruct = Impossible<Self::Ok, Self::Error>;
    type SerializeStructVariant = Impossible<Self::Ok, Self::Error>;

    #[inline]
    fn serialize_unit_variant(
        mut self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
    ) -> Result<Self::Ok, Self::Error> {
        self.0.set_name(variant);
        Ok(())
    }

    #[inline]
    fn serialize_newtype_struct<T>(
        self,
        _name: &'static str,
        value: &T,
    ) -> Result<Self::Ok, Self::Error>
    where
        T: ?Sized + Serialize,
    {
        value.serialize(self)
    }

    fn serialize_bool(mut self, value: bool) -> Result<Self::Ok, Self::Error> {
        self.0.set_name(if value { "true" } else { "false" });
        Ok(())
    }

    fn serialize_i8(self, value: i8) -> Result<Self::Ok, Self::Error> {
        self.serialize_str(itoa::Buffer::new().format(value))
    }

    fn serialize_i16(self, value: i16) -> Result<Self::Ok, Self::Error> {
        self.serialize_str(itoa::Buffer::new().format(value))
    }

    fn serialize_i32(self, value: i32) -> Result<Self::Ok, Self::Error> {
        self.serialize_str(itoa::Buffer::new().format(value))
    }

    fn serialize_i64(self, value: i64) -> Result<Self::Ok, Self::Error> {
        self.serialize_str(itoa::Buffer::new().format(value))
    }

    fn serialize_i128(self, value: i128) -> Result<Self::Ok, Self::Error> {
        self.serialize_str(itoa::Buffer::new().format(value))
    }

    fn serialize_u8(self, value: u8) -> Result<Self::Ok, Self::Error> {
        self.serialize_str(itoa::Buffer::new().format(value))
    }

    fn serialize_u16(self, value: u16) -> Result<Self::Ok, Self::Error> {
        self.serialize_str(itoa::Buffer::new().format(value))
    }

    fn serialize_u32(self, value: u32) -> Result<Self::Ok, Self::Error> {
        self.serialize_str(itoa::Buffer::new().format(value))
    }

    fn serialize_u64(self, value: u64) -> Result<Self::Ok, Self::Error> {
        self.serialize_str(itoa::Buffer::new().format(value))
    }

    fn serialize_u128(self, value: u128) -> Result<Self::Ok, Self::Error> {
        self.serialize_str(itoa::Buffer::new().format(value))
    }

    fn serialize_f32(self, value: f32) -> Result<Self::Ok, Self::Error> {
        if value.is_finite() {
            self.serialize_str(zmij::Buffer::new().format_finite(value))
        } else {
            Err(float_key_must_be_finite())
        }
    }

    fn serialize_f64(self, value: f64) -> Result<Self::Ok, Self::Error> {
        if value.is_finite() {
            self.serialize_str(zmij::Buffer::new().format_finite(value))
        } else {
            Err(float_key_must_be_finite())
        }
    }

    #[inline]
    fn serialize_char(self, value: char) -> Result<Self::Ok, Self::Error> {
        value.encode_utf8(self.0.init_name(value.len_utf8() as u32).as_bytes_mut());
        Ok(())
    }

    #[inline]
    fn serialize_str(mut self, value: &str) -> Result<Self::Ok, Self::Error> {
        self.0.set_name(value);
        Ok(())
    }

    fn serialize_bytes(self, _value: &[u8]) -> Result<Self::Ok, Self::Error> {
        Err(key_must_be_a_string())
    }

    fn serialize_unit(self) -> Result<Self::Ok, Self::Error> {
        Err(key_must_be_a_string())
    }

    fn serialize_unit_struct(self, _name: &'static str) -> Result<Self::Ok, Self::Error> {
        Err(key_must_be_a_string())
    }

    fn serialize_newtype_variant<T>(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _value: &T,
    ) -> Result<Self::Ok, Self::Error>
    where
        T: ?Sized + Serialize,
    {
        Err(key_must_be_a_string())
    }

    fn serialize_none(self) -> Result<Self::Ok, Self::Error> {
        Err(key_must_be_a_string())
    }

    fn serialize_some<T>(self, _value: &T) -> Result<Self::Ok, Self::Error>
    where
        T: ?Sized + Serialize,
    {
        Err(key_must_be_a_string())
    }

    fn serialize_seq(self, _len: Option<usize>) -> Result<Self::SerializeSeq, Self::Error> {
        Err(key_must_be_a_string())
    }

    fn serialize_tuple(self, _len: usize) -> Result<Self::SerializeTuple, Self::Error> {
        Err(key_must_be_a_string())
    }

    fn serialize_tuple_struct(
        self,
        _name: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleStruct, Self::Error> {
        Err(key_must_be_a_string())
    }

    fn serialize_tuple_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleVariant, Self::Error> {
        Err(key_must_be_a_string())
    }

    fn serialize_map(self, _len: Option<usize>) -> Result<Self::SerializeMap, Self::Error> {
        Err(key_must_be_a_string())
    }

    fn serialize_struct(
        self,
        _name: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStruct, Self::Error> {
        Err(key_must_be_a_string())
    }

    fn serialize_struct_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStructVariant, Self::Error> {
        Err(key_must_be_a_string())
    }
}

impl<'b> ser::SerializeStruct for SerializeMap<'b> {
    type Ok = <Self as serde::ser::SerializeMap>::Ok;
    type Error = <Self as serde::ser::SerializeMap>::Error;

    fn serialize_field<T>(&mut self, key: &'static str, value: &T) -> Result<(), Self::Error>
    where
        T: ?Sized + Serialize,
    {
        serde::ser::SerializeMap::serialize_entry(self, key, value)
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        serde::ser::SerializeMap::end(self)
    }
}

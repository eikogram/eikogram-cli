//! Shared helpers: keyword argument access and Ruby value coercions.

use std::borrow::Cow;

use magnus::prelude::*;
use magnus::r_hash::ForEach;
use magnus::scan_args::scan_args;
use magnus::typed_data::{Obj, TypedData};
use magnus::value::{Qfalse, Qtrue};
use magnus::{Error, RArray, RHash, RString, Ruby, Symbol, Value};

pub(crate) fn type_error(ruby: &Ruby, message: impl Into<Cow<'static, str>>) -> Error {
    Error::new(ruby.exception_type_error(), message)
}

pub(crate) fn arg_error(ruby: &Ruby, message: impl Into<Cow<'static, str>>) -> Error {
    Error::new(ruby.exception_arg_error(), message)
}

pub(crate) fn coerce_string(ruby: &Ruby, value: Value, name: &str) -> Result<String, Error> {
    if let Some(string) = RString::from_value(value) {
        return string.to_string();
    }
    if let Some(symbol) = Symbol::from_value(value) {
        return Ok(symbol.name()?.into_owned());
    }
    Err(type_error(
        ruby,
        format!("{name} must be a String or Symbol"),
    ))
}

pub(crate) fn float_arg(ruby: &Ruby, value: Value, name: &str) -> Result<f64, Error> {
    f64::try_convert(value).map_err(|_| type_error(ruby, format!("{name} must be a Numeric")))
}

pub(crate) fn integer_arg(ruby: &Ruby, value: Value, name: &str) -> Result<i64, Error> {
    i64::try_convert(value).map_err(|_| type_error(ruby, format!("{name} must be an Integer")))
}

pub(crate) fn u8_arg(ruby: &Ruby, value: Value, name: &str) -> Result<u8, Error> {
    let n = integer_arg(ruby, value, name)?;
    u8::try_from(n).map_err(|_| arg_error(ruby, format!("{name} must be in 0..255")))
}

pub(crate) fn u32_arg(ruby: &Ruby, value: Value, name: &str) -> Result<u32, Error> {
    let n = integer_arg(ruby, value, name)?;
    u32::try_from(n).map_err(|_| arg_error(ruby, format!("{name} must be in 0..2^32-1")))
}

pub(crate) fn u64_arg(ruby: &Ruby, value: Value, name: &str) -> Result<u64, Error> {
    let n = integer_arg(ruby, value, name)?;
    u64::try_from(n).map_err(|_| arg_error(ruby, format!("{name} must be a non-negative Integer")))
}

pub(crate) fn i32_arg(ruby: &Ruby, value: Value, name: &str) -> Result<i32, Error> {
    let n = integer_arg(ruby, value, name)?;
    i32::try_from(n).map_err(|_| arg_error(ruby, format!("{name} is out of range")))
}

pub(crate) fn bool_arg(ruby: &Ruby, value: Value, name: &str) -> Result<bool, Error> {
    if Qtrue::from_value(value).is_some() {
        Ok(true)
    } else if Qfalse::from_value(value).is_some() {
        Ok(false)
    } else {
        Err(type_error(ruby, format!("{name} must be true or false")))
    }
}

pub(crate) fn array_arg(ruby: &Ruby, value: Value, name: &str) -> Result<RArray, Error> {
    RArray::from_value(value).ok_or_else(|| type_error(ruby, format!("{name} must be an Array")))
}

/// A raw byte payload: a String (copied immediately) or an Array of Integers
/// in 0..255.
pub(crate) fn bytes_arg(ruby: &Ruby, value: Value, name: &str) -> Result<Vec<u8>, Error> {
    if let Some(string) = RString::from_value(value) {
        // Copy the bytes; no Ruby call happens while the slice is borrowed.
        return Ok(unsafe { string.as_slice().to_vec() });
    }
    if let Some(array) = RArray::from_value(value) {
        let mut bytes = Vec::with_capacity(array.len());
        for index in 0..array.len() {
            let item: Value = array.entry(index as isize)?;
            let number = integer_arg(ruby, item, name)?;
            let byte = u8::try_from(number)
                .map_err(|_| arg_error(ruby, format!("{name} must contain Integers in 0..255")))?;
            bytes.push(byte);
        }
        return Ok(bytes);
    }
    Err(type_error(
        ruby,
        format!("{name} must be a String or an Array of byte Integers"),
    ))
}

pub(crate) fn obj_arg<T>(
    ruby: &Ruby,
    value: Value,
    name: &str,
    class_name: &str,
) -> Result<Obj<T>, Error>
where
    T: TypedData,
{
    Obj::<T>::try_convert(value)
        .map_err(|_| type_error(ruby, format!("{name} must be an Eikogram::{class_name}")))
}

/// Keyword arguments of a constructor or method: a strict accessor that
/// rejects unknown keywords with an ArgumentError.
pub(crate) struct Kw<'a> {
    ruby: &'a Ruby,
    hash: RHash,
}

impl<'a> Kw<'a> {
    pub(crate) fn new(ruby: &'a Ruby, args: &[Value], allowed: &[&str]) -> Result<Self, Error> {
        let args = scan_args::<(), (), (), (), RHash, ()>(args)?;
        let mut unknown: Option<String> = None;
        args.keywords.foreach(|key: Symbol, _value: Value| {
            let name = key.name()?.into_owned();
            if allowed.contains(&name.as_str()) {
                Ok(ForEach::Continue)
            } else {
                unknown = Some(name);
                Ok(ForEach::Stop)
            }
        })?;
        if let Some(name) = unknown {
            return Err(arg_error(
                ruby,
                format!(
                    "unknown keyword `{name}` (expected one of: {})",
                    allowed.join(", ")
                ),
            ));
        }
        Ok(Self {
            ruby,
            hash: args.keywords,
        })
    }

    pub(crate) fn get(&self, name: &str) -> Option<Value> {
        let symbol = self.ruby.to_symbol(name);
        self.hash.get(symbol).filter(|value| !value.is_nil())
    }

    pub(crate) fn required(&self, name: &str) -> Result<Value, Error> {
        self.get(name)
            .ok_or_else(|| arg_error(self.ruby, format!("missing required keyword `{name}`")))
    }

    pub(crate) fn opt_float(&self, name: &str) -> Result<Option<f64>, Error> {
        match self.get(name) {
            None => Ok(None),
            Some(value) => float_arg(self.ruby, value, name).map(Some),
        }
    }

    pub(crate) fn float(&self, name: &str, default: f64) -> Result<f64, Error> {
        Ok(self.opt_float(name)?.unwrap_or(default))
    }

    pub(crate) fn req_float(&self, name: &str) -> Result<f64, Error> {
        let value = self.required(name)?;
        float_arg(self.ruby, value, name)
    }

    pub(crate) fn opt_integer(&self, name: &str) -> Result<Option<i64>, Error> {
        match self.get(name) {
            None => Ok(None),
            Some(value) => integer_arg(self.ruby, value, name).map(Some),
        }
    }

    pub(crate) fn opt_u64(&self, name: &str) -> Result<Option<u64>, Error> {
        match self.get(name) {
            None => Ok(None),
            Some(value) => u64_arg(self.ruby, value, name).map(Some),
        }
    }

    pub(crate) fn opt_i32(&self, name: &str) -> Result<Option<i32>, Error> {
        match self.get(name) {
            None => Ok(None),
            Some(value) => i32_arg(self.ruby, value, name).map(Some),
        }
    }

    pub(crate) fn req_u32(&self, name: &str) -> Result<u32, Error> {
        let value = self.required(name)?;
        u32_arg(self.ruby, value, name)
    }

    pub(crate) fn req_i64(&self, name: &str) -> Result<i64, Error> {
        let value = self.required(name)?;
        integer_arg(self.ruby, value, name)
    }

    pub(crate) fn req_i32(&self, name: &str) -> Result<i32, Error> {
        let value = self.required(name)?;
        i32_arg(self.ruby, value, name)
    }

    pub(crate) fn opt_bool(&self, name: &str) -> Result<Option<bool>, Error> {
        match self.get(name) {
            None => Ok(None),
            Some(value) => bool_arg(self.ruby, value, name).map(Some),
        }
    }

    pub(crate) fn bool(&self, name: &str, default: bool) -> Result<bool, Error> {
        Ok(self.opt_bool(name)?.unwrap_or(default))
    }

    pub(crate) fn req_bool(&self, name: &str) -> Result<bool, Error> {
        let value = self.required(name)?;
        bool_arg(self.ruby, value, name)
    }

    pub(crate) fn opt_string(&self, name: &str) -> Result<Option<String>, Error> {
        match self.get(name) {
            None => Ok(None),
            Some(value) => coerce_string(self.ruby, value, name).map(Some),
        }
    }

    pub(crate) fn req_string(&self, name: &str) -> Result<String, Error> {
        let value = self.required(name)?;
        coerce_string(self.ruby, value, name)
    }

    pub(crate) fn opt_object<T>(
        &self,
        name: &str,
        class_name: &str,
    ) -> Result<Option<Obj<T>>, Error>
    where
        T: TypedData,
    {
        match self.get(name) {
            None => Ok(None),
            Some(value) => obj_arg::<T>(self.ruby, value, name, class_name).map(Some),
        }
    }

    pub(crate) fn req_object<T>(&self, name: &str, class_name: &str) -> Result<Obj<T>, Error>
    where
        T: TypedData,
    {
        let value = self.required(name)?;
        obj_arg::<T>(self.ruby, value, name, class_name)
    }
}
